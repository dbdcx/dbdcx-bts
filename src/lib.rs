//! BTS: U.S. Transportation. layers.rs has the layers of an ArcGIS server, and layer.rs their table function.
//!
//! A port of functions of the DuckDB extension opendata (https://github.com/am2222/duckdb-opendata), MIT license,
//! Copyright 2026 The duckdb-opendata contributors.

mod features;
mod geometry;
mod http;
mod layer;
mod layers;
mod pages;
mod value;

use layer::ReadLayer;

dbdcx::export! {
    table "bts_airports" => ReadLayer,
    table "bts_alt_fuel_corridors" => ReadLayer,
    table "bts_amtrak_stations" => ReadLayer,
    table "bts_bridges" => ReadLayer,
    table "bts_fatal_crashes" => ReadLayer,
    table "bts_grade_crossings" => ReadLayer,
    table "bts_rail_lines" => ReadLayer,
    table "bts_transit_stops" => ReadLayer,
    table "bts_truck_parking" => ReadLayer,
    table "bts_tunnels" => ReadLayer,
}
