//! The functions through `dbdcx-driver`, which answers their requests with the files of tests/answers:
//! the first two features of a query, with shortened geometries.

use std::cell::RefCell;
use std::sync::{Arc, LazyLock};

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Float64Type, Int64Type};
use dbdcx::arrow_array::{Array, ListArray, RecordBatch};
use dbdcx::arrow_schema::DataType;
use dbdcx_driver::{Argument, Call, Extension, Host, HttpRequest, HttpResponse, Kind, Output, Result};

static EXTENSION: LazyLock<Extension> = LazyLock::new(|| {
    let path = std::env::var_os("EXTENSION_WASM").expect("EXTENSION_WASM is set by bazel test");
    Extension::load_file(path).unwrap()
});

/// Answers requests with a function that also gets the number of the requests before, and keeps them.
struct Source<F> {
    answer: F,
    requests: RefCell<Vec<HttpRequest>>,
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Source<F> {
    fn new(answer: F) -> Self {
        Self {
            answer,
            requests: RefCell::default(),
        }
    }
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Host for Source<F> {
    fn http(&self, request: HttpRequest) -> Result<HttpResponse> {
        let count = self.requests.borrow().len();
        self.requests.borrow_mut().push(request.clone());
        Ok((self.answer)(&request, count))
    }
}

fn respond(status: u16, body: impl Into<Vec<u8>>) -> HttpResponse {
    HttpResponse {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

fn file(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/answers/{name}")).unwrap()
}

fn bbox(numbers: &[f64]) -> Argument {
    let numbers = numbers.iter().copied().map(Some);
    Argument::Constant(Arc::new(ListArray::from_iter_primitive::<Float64Type, _, _>([Some(
        numbers,
    )])))
}

fn run(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> Result<Output> {
    let mut call = Call::new(Kind::Table, function);
    call.arguments = arguments.into();
    let output = EXTENSION.run(&call, host)?;
    assert_eq!(output.live_http_requests, 0, "every request was dropped");
    Ok(output)
}

fn error(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> String {
    match run(function, arguments, host) {
        Ok(_) => panic!("{function} did not fail"),
        Err(error) => error.0,
    }
}

/// The values of a column as texts, `NULL` for NULL.
fn column(output: &Output, name: &str) -> Vec<String> {
    let values = |batch: RecordBatch| {
        let column = batch
            .column_by_name(name)
            .unwrap_or_else(|| panic!("a column {name}"))
            .clone();
        let value = move |row| match column.data_type() {
            _ if column.is_null(row) => "NULL".to_owned(),
            DataType::Int64 => column.as_primitive::<Int64Type>().value(row).to_string(),
            _ => column.as_string::<i32>().value(row).to_owned(),
        };
        (0..batch.num_rows()).map(value).collect::<Vec<_>>()
    };
    output.batches().unwrap().into_iter().flat_map(values).collect()
}

/// Runs a function whose requests go to the URL and are answered with the file, and compares some columns.
fn reads(function: &str, arguments: impl Into<Vec<Argument>>, url: &str, answer: &str, columns: &[(&str, &[&str])]) {
    let source = Source::new(|_, _| respond(200, file(answer)));
    let output = run(function, arguments, &source).unwrap();
    for request in source.requests.borrow().iter() {
        assert!(
            request.method == "GET" && request.url.starts_with(url),
            "{}",
            request.url
        );
        // The most that ArcGIS servers take is 2048
        assert!(request.url.len() < 1500, "{}", request.url);
    }
    for (name, values) in columns {
        assert_eq!(column(&output, name), *values, "{name}");
    }
}

#[test]
fn reads_bts_airports() {
    reads(
        "bts_airports",
        [bbox(&[-95.6, 29.6, -95.2, 29.9])],
        "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Aviation_Facilities/FeatureServer/0/query",
        "bts_airports.json",
        &[
            ("OBJECTID", &["15384", "15386"]),
            ("SITE_NO", &["24067.115", "24067.19"]),
            ("ARPT_ID", &["40XA", "0TA5"]),
        ],
    );
}

#[test]
fn reads_bts_alt_fuel_corridors() {
    reads(
        "bts_alt_fuel_corridors",
        [bbox(&[-95.6, 29.6, -95.2, 29.9])],
        "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Alternative_Fuel_Corridors/FeatureServer/0/query",
        "bts_alt_fuel_corridors.json",
        &[
            ("OBJECTID", &["623", "624"]),
            ("AFC_NUMBER", &["8", "69"]),
            ("ROADTYPE", &["S", "I"]),
        ],
    );
}

#[test]
fn reads_bts_amtrak_stations() {
    reads(
        "bts_amtrak_stations",
        [bbox(&[-95.6, 29.6, -95.2, 29.9])],
        "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Amtrak_Stations/FeatureServer/0/query",
        "bts_amtrak_stations.json",
        &[
            ("OBJECTID", &["374", "379"]),
            ("StnType", &["BUS", "TRAIN"]),
            ("ZipCode", &["77011", "77002"]),
        ],
    );
}

#[test]
fn reads_bts_bridges() {
    reads(
        "bts_bridges",
        [bbox(&[-95.6, 29.6, -95.2, 29.9])],
        "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_National_Bridge_Inventory/FeatureServer/0/query",
        "bts_bridges.json",
        &[
            ("OBJECTID", &["533314", "533910"]),
            ("STRUCTURE_NUMBER_008", &["120200017803055", "120800002708021"]),
            ("SERVICE_LEVEL_005C", &["1", "2"]),
        ],
    );
}

#[test]
fn reads_bts_fatal_crashes() {
    reads(
        "bts_fatal_crashes",
        [bbox(&[-95.6, 29.6, -95.2, 29.9])],
        "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Fatality_Analysis_Reporting_System_FinalRelease_Accidents/FeatureServer/0/query",
        "bts_fatal_crashes.json",
        &[
            ("OBJECTID", &["31105", "31114"]),
            ("ST_CASE", &["480002", "480012"]),
            ("PEDS", &["1", "0"]),
        ],
    );
}

#[test]
fn reads_bts_grade_crossings() {
    reads(
        "bts_grade_crossings",
        [bbox(&[-95.6, 29.6, -95.2, 29.9])],
        "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Railroad_Grade_Crossings/FeatureServer/0/query",
        "bts_grade_crossings.json",
        &[
            ("OBJECTID", &["200900", "200908"]),
            ("CrossingID", &["920985K", "920984D"]),
            ("HighwayName", &["IH 0045", "US 0059"]),
        ],
    );
}

#[test]
fn reads_bts_rail_lines() {
    reads(
        "bts_rail_lines",
        [bbox(&[-95.6, 29.6, -95.2, 29.9])],
        "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer/0/query",
        "bts_rail_lines.json",
        &[
            ("OBJECTID", &["104217", "104218"]),
            ("FRAARCID", &["423463", "423464"]),
            ("FRFRANODE", &["370188", "370098"]),
        ],
    );
}

#[test]
fn reads_bts_transit_stops() {
    reads(
        "bts_transit_stops",
        [bbox(&[-95.45, 29.7125, -95.35, 29.7875])],
        "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_National_Transit_Map_Stops/FeatureServer/0/query",
        "bts_transit_stops.json",
        &[
            ("OBJECTID", &["27902", "27903"]),
            ("stop_id", &["10397", "10452"]),
            ("stop_name", &["W Gray St @ Dunlavy St", "Elgin St @ Smith St"]),
        ],
    );
}

#[test]
fn reads_bts_truck_parking() {
    reads(
        "bts_truck_parking",
        [bbox(&[-95.6, 29.6, -95.2, 29.9])],
        "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Truck_Stop_Parking/FeatureServer/0/query",
        "bts_truck_parking.json",
        &[
            ("OBJECTID", &["1", "2"]),
            (
                "nhs_rest_stop",
                &["Grand Bay Welcome Center", "Baldwin County Welcome Center"],
            ),
            ("highway_route", &["I-10 EB", "I-10 WB"]),
        ],
    );
}

#[test]
fn reads_bts_tunnels() {
    reads(
        "bts_tunnels",
        [bbox(&[-123.0, 37.0, -121.0, 38.5])],
        "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_National_Tunnel_Inventory/FeatureServer/0/query",
        "bts_tunnels.json",
        &[
            ("OBJECTID", &["28", "29"]),
            ("tunnel_number_i1", &["27 0040L", "27 0040R"]),
            ("route_direction_i8", &["3", "1"]),
        ],
    );
}

/// `count` features, and whether the server says that there are more.
fn features(count: u64, more: bool) -> String {
    let features = vec![r#"{"properties": {}}"#; count as usize].join(", ");
    format!(r#"{{"features": [{features}], "exceededTransferLimit": {more}}}"#)
}

fn offset(url: &str) -> u64 {
    url.rsplit_once("resultOffset=").unwrap().1.parse().unwrap()
}

#[test]
fn reads_pages_until_one_is_not_full() {
    let arguments = |size| {
        [
            bbox(&[0.0, 0.0, 1.0, 1.0]),
            Argument::Null,
            Argument::Null,
            Argument::Integer(size),
        ]
    };
    let source = Source::new(|request, _| match offset(&request.url) {
        // Behind the end, the server fails
        offset if offset > 250 => respond(400, "behind the end"),
        offset => respond(200, features((250 - offset).min(100), false)),
    });
    assert_eq!(
        run("bts_airports", arguments(100), &source)
            .unwrap()
            .row_count()
            .unwrap(),
        250
    );
    let offsets: Vec<_> = source
        .requests
        .borrow()
        .iter()
        .map(|request| offset(&request.url))
        .collect();
    assert_eq!(offsets[..3], [0, 100, 200]);
    // The server returns fewer than it was asked for: 30 at a time
    let source = Source::new(|request, _| {
        let left = 100 - offset(&request.url).min(100);
        respond(200, features(left.min(30), left > 30))
    });
    assert_eq!(
        run("bts_airports", arguments(50), &source)
            .unwrap()
            .row_count()
            .unwrap(),
        100
    );
}

#[test]
fn checks_arguments_without_requests() {
    let source = Source::new(|_, _| panic!("a request"));
    let message = error("bts_airports", [bbox(&[1.0, 2.0, 3.0])], &source);
    assert!(
        message.contains("bbox must be ARRAY[west, south, east, north]"),
        "{message}"
    );
    let size = error(
        "bts_airports",
        [
            bbox(&[0.0, 0.0, 1.0, 1.0]),
            Argument::Null,
            Argument::Null,
            Argument::Integer(0),
        ],
        &source,
    );
    assert!(size.contains("page_size must be at least 1"), "{size}");
}

#[test]
fn errors_with_the_status_200_fail() {
    let source = Source::new(|_, _| respond(200, r#"{"error": {"code": 400, "message": "Cannot perform query"}}"#));
    let message = error("bts_airports", [bbox(&[0.0, 0.0, 1.0, 1.0])], &source);
    assert!(message.contains("Cannot perform query"), "{message}");
}

#[test]
fn retries_when_the_server_fails() {
    let source = Source::new(|_, count| match count {
        0 | 1 => respond(503, "busy"),
        _ => respond(200, file("bts_airports.json")),
    });
    run("bts_airports", [bbox(&[-95.6, 29.6, -95.2, 29.9])], &source).unwrap();
    let source = Source::new(|_, _| respond(503, "busy"));
    let message = error("bts_airports", [bbox(&[-95.6, 29.6, -95.2, 29.9])], &source);
    assert!(message.contains("HTTP 503") && message.contains("busy"), "{message}");
    assert_eq!(source.requests.borrow().len(), 3);
    let source = Source::new(|_, _| respond(404, "gone"));
    assert!(error("bts_airports", [bbox(&[-95.6, 29.6, -95.2, 29.9])], &source).contains("HTTP 404"));
    assert_eq!(source.requests.borrow().len(), 1);
}
