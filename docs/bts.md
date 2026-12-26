# bts

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. Airports, bridges, tunnels, rail lines, grade crossings, stations, transit stops, truck parking and fatal crashes in the United States, from the National Transportation Atlas Database of the Bureau of Transportation Statistics.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`bts_airports`](#bts_airports) | Aviation Facilities |
| [`bts_alt_fuel_corridors`](#bts_alt_fuel_corridors) | Alternative Fuel Corridors |
| [`bts_amtrak_stations`](#bts_amtrak_stations) | Amtrak Stations |
| [`bts_bridges`](#bts_bridges) | National Bridge Inventory |
| [`bts_fatal_crashes`](#bts_fatal_crashes) | Fatal crashes of the Fatality Analysis Reporting System (FARS) |
| [`bts_grade_crossings`](#bts_grade_crossings) | Railroad Grade Crossings |
| [`bts_rail_lines`](#bts_rail_lines) | North American Rail Network Lines |
| [`bts_transit_stops`](#bts_transit_stops) | National Transit Map Stops |
| [`bts_truck_parking`](#bts_truck_parking) | Truck Stop Parking |
| [`bts_tunnels`](#bts_tunnels) | National Tunnel Inventory |

An argument that is left out or NULL has its default. Some names are words of SQL and need quotes, e.g. `"where" => …`.

Geometries are WKT. SQL casts them: `geometry::geography`.

A value that does not have the type of its column is NULL.

Dates that the source has as text, in different formats, stay text.

## Access

The host has to grant the functions the origin `https://services.arcgis.com`. In a browser the source also has to allow requests from other origins (CORS).

## Functions

### bts_airports

`bts_airports(bbox, where => …, max_allowable_offset => …, page_size => …)`: Aviation Facilities.

```sql
SELECT * FROM bts_airports(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `EFF_DATE` | varchar | Effective date of the FAA NASR data cycle this record comes from. |
| `SITE_NO` | varchar | FAA landing facility site number; unique key of the airport record in the NFDC (5010) database. |
| `SITE_TYPE_CODE` | varchar | Landing facility type: A = airport, B = balloonport, C = seaplane base, G = gliderport, H = heliport, U = ultralight. |
| `STATE_CODE` | varchar | Two-letter USPS code of the state or territory of the facility. |
| `ARPT_ID` | varchar | FAA location identifier: unique 3-4 character alphanumeric id of the landing facility (FAA Order 7350.9). |
| `CITY` | varchar | Associated city name. |
| `COUNTRY_CODE` | varchar | Country code where the facility is located. |
| `REGION_CODE` | varchar | FAA region: AAL = Alaska, ACE = Central, AEA = Eastern, AGL = Great Lakes, ANE = New England, ANM = Northwest Mountain, ASO = Southern, ASW = Southwest, AWP = Western-Pacific. |
| `ADO_CODE` | varchar | FAA Airports District or Field Office responsible for the facility, e.g. ATL = Atlanta ADO, CHI = Chicago ADO, DEN = Denver ADO, … |
| `STATE_NAME` | varchar | Associated state name. |
| `COUNTY_NAME` | varchar | Associated county or parish name (for non-U.S. facilities, territory or province). |
| `COUNTY_ASSOC_STATE` | varchar | Postal code of the state containing the associated county; may differ from the associated city's state. |
| `ARPT_NAME` | varchar | Official facility name. |
| `OWNERSHIP_TYPE_CODE` | varchar | Owner type: PU = publicly owned, PR = privately owned, MA = Air Force, MN = Navy, MR = Army, CG = Coast Guard. |
| `FACILITY_USE_CODE` | varchar | Facility use: PU = open to the public, PR = private. |
| `LAT_DEG` | bigint | Degrees part of the airport reference point latitude. |
| `LAT_MIN` | bigint | Minutes part of the airport reference point latitude. |
| `LAT_SEC` | double | Seconds part of the airport reference point latitude. |
| `LAT_HEMIS` | varchar | Latitude hemisphere of the airport reference point: N = north, S = south. |
| `LAT_DECIMAL` | double | Airport reference point latitude in decimal degrees. |
| `LONG_DEG` | bigint | Degrees part of the airport reference point longitude. |
| `LONG_MIN` | bigint | Minutes part of the airport reference point longitude. |
| `LONG_SEC` | double | Seconds part of the airport reference point longitude. |
| `LONG_HEMIS` | varchar | Longitude hemisphere of the airport reference point: W = west, E = east. |
| `LONG_DECIMAL` | double | Airport reference point longitude in decimal degrees. |
| `SURVEY_METHOD_CODE` | varchar | How the airport reference point was determined: E = estimated, S = surveyed. |
| `ELEV` | double | Airport elevation in feet above mean sea level (nearest tenth), measured at the highest point on the centerline of the usable landing surface. |
| `ELEV_METHOD_CODE` | varchar | How the airport elevation was determined: E = estimated, S = surveyed. |
| `MAG_VARN` | bigint | Magnetic variation at the airport, in degrees. |
| `MAG_HEMIS` | varchar | Direction of the magnetic variation: E = east, W = west. |
| `MAG_VARN_YEAR` | bigint | Epoch year of the magnetic variation. |
| `TPA` | bigint | Traffic pattern altitude, in whole feet above ground level. |
| `CHART_NAME` | varchar | Aeronautical sectional chart on which the facility appears. |
| `DIST_CITY_TO_AIRPORT` | bigint | Distance from the central business district of the associated city to the airport, in nautical miles. |
| `DIRECTION_CODE` | varchar | Direction of the airport from the associated city's central business district, to the nearest 1/8 compass point (N, NNE, NE, …). |
| `ACREAGE` | bigint | Land area covered by the airport, in acres. |
| `RESP_ARTCC_ID` | varchar | Identifier of the responsible Air Route Traffic Control Center (ARTCC), the FAA center with control over the airport. |
| `COMPUTER_ID` | varchar | FAA computer identifier of the responsible ARTCC. |
| `ARTCC_NAME` | varchar | Name of the responsible ARTCC. |
| `FSS_ON_ARPT_FLAG` | varchar | Whether the tie-in flight service station is physically on the airport: Y = yes, N = no. |
| `FSS_ID` | varchar | Identifier of the tie-in flight service station (FSS). |
| `FSS_NAME` | varchar | Name of the tie-in flight service station. |
| `PHONE_NO` | varchar | Local phone number from the airport to the FSS for administrative services. |
| `TOLL_FREE_NO` | varchar | Toll-free phone number from the airport to the FSS for pilot briefing services. |
| `ALT_FSS_ID` | varchar | Identifier of the full-time alternate FSS that takes over the airport during the off hours of a part-time primary FSS. |
| `ALT_FSS_NAME` | varchar | Name of the alternate FSS. |
| `ALT_TOLL_FREE_NO` | varchar | Toll-free phone number from the airport to the alternate FSS for pilot briefing services. |
| `NOTAM_ID` | varchar | Identifier of the facility responsible for issuing NOTAMs and weather information for the airport. |
| `NOTAM_FLAG` | varchar | Whether NOTAM 'D' service is available at the airport: Y = yes, N = no. |
| `ACTIVATION_DATE` | varchar | Year and month (YYYY/MM) the facility was added to the NFDC airport database; only available for facilities opened since 1981. |
| `ARPT_STATUS` | varchar | Airport status: O = operational, CI = closed indefinitely, CP = closed permanently. |
| `FAR_139_TYPE_CODE` | varchar | 14 CFR Part 139 certification: class (I-IV) followed by ARFF index A-E for full certificates, or L for limited certification; blank if not certificated. |
| `FAR_139_CARRIER_SER_CODE` | varchar | Part 139 carrier service code: S = receives scheduled air carrier service, U = no scheduled service. |
| `ARFF_CERT_TYPE_DATE` | varchar | Date of the airport's ARFF (Part 139) certification, YYYY/MM. |
| `NASP_CODE` | varchar | NPIAS/federal agreements code: 1-7 letters for the federal agreements at the airport, e.g. N = NPIAS, G = grant agreements under FAAP/ADAP/AIP, P/R = surplus property, … |
| `ASP_ANLYS_DTRM_CODE` | varchar | Airport airspace analysis determination: CONDL = conditional, NOT ANALYZED, NO OBJECTION, OBJECTIONABLE. |
| `CUST_FLAG` | varchar | Whether DHS designates the facility an international airport of entry for customs: Y = yes, N = no. |
| `LNDG_RIGHTS_FLAG` | varchar | Whether DHS designates the facility a customs landing rights airport: Y = yes, N = no. |
| `JOINT_USE_FLAG` | varchar | Whether a military/civil joint use agreement allows civil operations at a military airport: Y = yes, N = no. |
| `MIL_LNDG_FLAG` | varchar | Whether the airport has an agreement granting landing rights to the military: Y = yes, N = no. |
| `INSPECT_METHOD_CODE` | varchar | Airport inspection method: F = federal, S = state, C = contractor, 1 = 5010-1 public use mailout, 2 = 5010-2 private use mailout. |
| `INSPECTOR_CODE` | varchar | Who performed the physical inspection: F = FAA airports field personnel, S = state aeronautical personnel, C = private contractor, N = owner. |
| `LAST_INSPECTION` | varchar | Date of the last physical inspection, YYYY/MM/DD. |
| `LAST_INFO_RESPONSE` | varchar | Date the facility owner or manager last completed an information request, YYYY/MM/DD. |
| `FUEL_TYPES` | varchar | Fuel types available for public use, e.g. 100LL = low-lead avgas, A = Jet A, A1 = Jet A-1, MOGAS = auto gasoline, UL94 = unleaded 94, … |
| `AIRFRAME_REPAIR_SER_CODE` | varchar | Airframe repair service available: MAJOR, MINOR or NONE. |
| `PWR_PLANT_REPAIR_SER` | varchar | Power plant (engine) repair service available: MAJOR, MINOR or NONE. |
| `BOTTLED_OXY_TYPE` | varchar | Bottled oxygen available (replacement bottle pressure): HIGH, LOW, HIGH/LOW or NONE. |
| `BULK_OXY_TYPE` | varchar | Bulk oxygen available (cylinder pressure): HIGH, LOW, HIGH/LOW or NONE. |
| `LGT_SKED` | varchar | Local times the standard airport lights operate, e.g. SS-SR = sunset to sunrise; SEE RMK = details in a facility remark. |
| `BCN_LGT_SKED` | varchar | Local times the rotating airport beacon operates, e.g. SS-SR = sunset to sunrise; SEE RMK = details in a facility remark. |
| `TWR_TYPE_CODE` | varchar | Air traffic control tower type: ATCT = tower, NON-ATCT = no tower, ATCT-A/C = tower plus approach control, ATCT-TRACON, ATCT-RAPCON, ATCT-RATCF. |
| `SEG_CIRCLE_MKR_FLAG` | varchar | Segmented circle airport marker system on the airport: Y = yes, N = no, Y-L = yes, lighted. |
| `BCN_LENS_COLOR` | varchar | Lens color of the operable beacon: WG = white-green (lighted land airport), WY = white-yellow (lighted seaplane base), WGY = heliport, SWG = military, … |
| `LNDG_FEE_FLAG` | varchar | Whether a landing fee is charged to non-commercial users: Y = yes, N = no. |
| `MEDICAL_USE_FLAG` | varchar | Whether the landing facility is used for medical purposes: Y = yes, N = no. |
| `ARPT_PSN_SOURCE` | varchar | Source of the airport position, e.g. FAA, NGS, STATE, OWNER, FAA-EST, MILITARY, 3RD PARTY SURVEY, … |
| `POSITION_SRC_DATE` | varchar | Date of the airport position source, YYYY/MM/DD. |
| `ARPT_ELEV_SOURCE` | varchar | Source of the airport elevation, e.g. FAA, NGS, STATE, OWNER, FAA-EST, MILITARY, 3RD PARTY SURVEY, … |
| `ELEVATION_SRC_DATE` | varchar | Date of the airport elevation source, YYYY/MM/DD. |
| `CONTR_FUEL_AVBL` | varchar | Whether contract fuel is available: Y = yes, N = no. |
| `TRNS_STRG_BUOY_FLAG` | varchar | Whether buoy transient storage is available: Y = yes, N = no. |
| `TRNS_STRG_HGR_FLAG` | varchar | Whether hangar transient storage is available: Y = yes, N = no. |
| `TRNS_STRG_TIE_FLAG` | varchar | Whether tie-down transient storage is available: Y = yes, N = no. |
| `OTHER_SERVICES` | varchar | Comma-separated list of other services at the airport, e.g. AFRT = air freight, AGRI = crop dusting, AMB = air ambulance, AVNCS = avionics, CHTR = charter, INSTR = pilot instruction, RNTL = aircraft rental, … |
| `WIND_INDCR_FLAG` | varchar | Wind indicator at the airport: N = none, Y = unlighted, Y-L = lighted. |
| `ICAO_ID` | varchar | ICAO airport identifier. |
| `MIN_OP_NETWORK` | varchar | Whether the airport is part of the Minimum Operational Network (MON): Y = yes, N = no. |
| `USER_FEE_FLAG` | varchar | Customs user fee airport designation; 'US CUSTOMS USER FEE ARPT.' when flagged in NASR. |
| `CTA` | varchar | Cold temperature airport: altitude correction required at or below the temperature given, in degrees Celsius. |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### bts_alt_fuel_corridors

`bts_alt_fuel_corridors(bbox, where => …, max_allowable_offset => …, page_size => …)`: Alternative Fuel Corridors.

```sql
SELECT * FROM bts_alt_fuel_corridors(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `LENGTH` | double | Feature length calculated by Esri, in miles. |
| `AFC_NUMBER` | varchar | Highway number (numeric identifier). |
| `ROADTYPE` | varchar | Road type: I = Interstate, U = US route, S = state route, P = parkway or forest route marker. |
| `NUMBER` | varchar | Highway number (numeric identifier). |
| `PRIMARY_NA` | varchar | Highway name: ROADTYPE and NUMBER concatenated. |
| `ALT_NAME_1` | varchar | Alternative highway name 1. |
| `ALT_NAME_2` | varchar | Alternative highway name 2. |
| `LOCAL_NAME` | varchar | Local name of the highway. |
| `STATE` | varchar | Two-letter USPS code of the U.S. state (or Canadian province/territory). |
| `ALTFUEL_RO` | bigint | FHWA alternative fuel corridor designation round (1-8). |
| `EV_ROUND` | bigint | Most recent FHWA designation round (1-8) for Electric vehicle charging (EV). |
| `EV` | bigint | Electric vehicle charging (EV) corridor designation: 0 = no designation, 1 = ready, 2 = pending. |
| `ELECTRICVE` | varchar | EV designation as text: Signage Ready (signage designates the corridor as EV-compatible) or Signage Pending. |
| `CNG_ROUND` | bigint | Most recent FHWA designation round (1-8) for Compressed natural gas (CNG). |
| `CNG` | bigint | Compressed natural gas (CNG) corridor designation: 0 = no designation, 1 = ready, 2 = pending. |
| `COMNATURAL` | varchar | CNG designation as text: Signage Ready or Signage Pending. |
| `LNG_ROUND` | bigint | Most recent FHWA designation round (1-8) for Liquefied natural gas (LNG). |
| `LNG` | bigint | Liquefied natural gas (LNG) corridor designation: 0 = no designation, 1 = ready, 2 = pending. |
| `LIQNATURAL` | varchar | LNG designation as text: Signage Ready or Signage Pending. |
| `LPG_ROUND` | bigint | Most recent FHWA designation round (1-8) for Propane (LPG). |
| `LPG` | bigint | Propane (LPG) corridor designation: 0 = no designation, 1 = ready, 2 = pending. |
| `PROPANE` | varchar | Propane (LPG) designation as text: Signage Ready, Signage Pending or Corridor Pending (not enough facilities for LPG travel); N/A or 0 = not applicable / no information. |
| `HY_ROUND` | bigint | Most recent FHWA designation round (1-8) for Hydrogen (HY). |
| `HY` | bigint | Hydrogen (HY) corridor designation: 0 = no designation, 1 = ready, 2 = pending. |
| `HYDROGEN` | varchar | Hydrogen designation as text: Signage Ready, Signage Pending or Corridor Pending (not enough facilities for hydrogen travel); None, N/A or 0 = no designation / not applicable / no information. |
| `Len_miles` | double | Length of the corridor segment, in miles. |
| `NOT_NHS` | bigint | Whether the corridor is off the National Highway System: 0 = part of the NHS, 1 = not part of the NHS. |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### bts_amtrak_stations

`bts_amtrak_stations(bbox, where => …, max_allowable_offset => …, page_size => …)`: Amtrak Stations.

```sql
SELECT * FROM bts_amtrak_stations(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `StaType` | varchar | Station structure type: Station Building (with waiting room), Platform with Shelter, Platform only (no shelter), Curbside Bus Stop only (no shelter). |
| `StnType` | varchar | Station service type: TRAIN = train station, BUS = bus station. |
| `ZipCode` | varchar | Station ZIP code. |
| `State` | varchar | Two-letter USPS state abbreviation. |
| `City` | varchar | City the station is in. |
| `Address2` | varchar | Second address line of the station. |
| `Address1` | varchar | First address line of the station. |
| `Name` | varchar | Common name of the station or of the place where it is located. |
| `Code` | varchar | Unique Amtrak station code. |
| `StationName` | varchar | City and state of the station. |
| `StationFacilityName` | varchar | Official name of the station. |
| `StationAliases` | varchar | Alternate names for the station. |
| `DateModif` | varchar | Date and time of last modification (YYYY-MM-DDTHH:MM:SS). |
| `lon` | double | Station longitude in decimal degrees. |
| `lat` | double | Station latitude in decimal degrees. |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### bts_bridges

`bts_bridges(bbox, where => …, max_allowable_offset => …, page_size => …)`: National Bridge Inventory.

```sql
SELECT * FROM bts_bridges(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `STATE_CODE_001` | varchar | State where the bridge is located, as a 2-digit FIPS state code (item 1; the Coding Guide's 3-digit code is FIPS plus an FHWA region digit), e.g. 06 = California, 36 = New York, 72 = Puerto Rico. |
| `STRUCTURE_NUMBER_008` | varchar | Official structure number assigned by the reporting agency; unique within the state and the same on the 'on' and all 'under' records of a structure (item 8, up to 15 characters). |
| `RECORD_TYPE_005A` | varchar | Inventory route record type (item 5A): 1 = route carried on the structure; 2 = single route under the structure; A-Z = first, second, ... of multiple routes under the structure. |
| `ROUTE_PREFIX_005B` | varchar | Route signing prefix of the inventory route (item 5B): 1 = Interstate, 2 = U.S. numbered highway, 3 = State highway, 4 = County highway, 5 = City street, 6 = Federal lands road, 7 = State lands road, 8 = Other (incl. toll roads). |
| `SERVICE_LEVEL_005C` | varchar | Designated level of service of the inventory route (item 5C): 0 = none of these, 1 = Mainline, 2 = Alternate, 3 = Bypass, 4 = Spur, 6 = Business, 7 = Ramp/wye/connector, 8 = Service or unclassified frontage road. |
| `ROUTE_NUMBER_005D` | varchar | Route number of the inventory route, 5 characters, right-justified with leading zeros; 00000 for roads without route numbers (item 5D). |
| `DIRECTION_005E` | varchar | Directional suffix of the inventory route number (item 5E): 0 = not applicable, 1 = North, 2 = East, 3 = South, 4 = West. |
| `HIGHWAY_DISTRICT_002` | varchar | Highway agency (State or Federal) district in which the bridge is located, 2-character code (item 2). |
| `COUNTY_CODE_003` | varchar | FIPS county (parish) code of the bridge location, 3 digits (item 3). |
| `PLACE_CODE_004` | varchar | FIPS place code of the city, town, township, village or other census-designated place where the bridge is located; all zeros if none (item 4). |
| `FEATURES_DESC_006A` | varchar | Name(s) of the features intersected by the structure, e.g. 'I 81, US 51, MILL ROAD' or 'MISSISSIPPI RIVER'; for 'under' records, the route/features under the structure (item 6A, up to 24 characters). |
| `CRITICAL_FACILITY_006B` | varchar | Critical facility indicator (item 6B); no longer coded per FHWA errata, so it is blank. |
| `FACILITY_CARRIED_007` | varchar | Facility carried on the structure, e.g. 'US 66', 'MAIN STREET', 'C & O RAILROAD' (item 7, up to 18 characters). |
| `LOCATION_009` | varchar | Narrative description of the bridge location keyed to a distinguishable feature, e.g. '6 km SW. OF RICHMOND' (item 9, up to 25 characters). |
| `MIN_VERT_CLR_010` | double | Minimum vertical clearance over the inventory route (on or under the structure), in meters; 99.99 means no restriction or 30 m or more (item 10). |
| `KILOPOINT_011` | double | Linear referencing system kilometerpoint of the bridge on the inventory route, in kilometers, consistent with HPMS; 0 when not provided (item 11). |
| `BASE_HWY_NETWORK_012` | varchar | Whether the inventory route is on the Base Highway Network (NHS, principal arterial and rural minor arterial mainline): 0 = not on, 1 = on (item 12). |
| `LRS_INV_ROUTE_013A` | varchar | State linear referencing system (LRS) inventory route number as reported to HPMS, 10 characters; blank if item 12 is 0 (item 13A). |
| `SUBROUTE_NO_013B` | varchar | LRS subroute number identifying route portions with duplicate kilometerpoints, 2 digits; 00 if none (item 13B). |
| `LAT_016` | varchar | Latitude of the bridge as DDMMSSss (degrees, minutes, seconds to hundredths, no separators), e.g. 35271855 = 35°27'18.55" (item 16). |
| `LONG_017` | varchar | Longitude of the bridge as DDDMMSSss (degrees, minutes, seconds to hundredths; west longitude, no sign), e.g. 081055065 = 81°5'50.65" (item 17). |
| `DETOUR_KILOS_019` | bigint | Bypass/detour length in kilometers: total additional travel if the bridge were closed; 0 = ground-level bypass available, 199 = 199 km or more (item 19). |
| `TOLL_020` | varchar | Toll status (item 20): 1 = toll bridge, 2 = on toll road, 3 = on free road, 4 = on Interstate toll segment under Secretarial Agreement, 5 = toll bridge segment under Secretarial Agreement. |
| `MAINTENANCE_021` | varchar | Type of agency primarily responsible for maintaining the structure (item 21): 01 = State highway agency, 02 = County, 03 = Town/township, 04 = City/municipal, 26 = Private, 27 = Railroad, 31 = State toll authority, 60-79 = Federal agencies, 80 = Other/unknown, ... |
| `OWNER_022` | varchar | Type of agency that is the primary owner of the structure, same codes as item 21 (item 22): 01 = State highway agency, 02 = County, 03 = Town/township, 04 = City/municipal, 26 = Private, 27 = Railroad, 31 = State toll authority, 60-79 = Federal agencies, ... |
| `FUNCTIONAL_CLASS_026` | varchar | Functional class of the inventory route (item 26). Rural: 01 = Interstate, 02 = Other princ. arterial, 06 = Minor arterial, 07 = Major collector, 08 = Minor collector, 09 = Local; urban: 11 = Interstate, 12 = Other freeway/expressway, 14 = Other princ. arterial, 16 = Minor arterial, 17 = Collector, 19 = Local. |
| `YEAR_BUILT_027` | bigint | Year construction of the structure was completed; a best estimate if unknown (item 27). |
| `TRAFFIC_LANES_ON_028A` | varchar | Number of highway traffic lanes carried on the structure (item 28A). |
| `TRAFFIC_LANES_UND_028B` | varchar | Number of highway traffic lanes under the structure; for 'on' records the total of all inventoried routes under it (item 28B). |
| `ADT_029` | bigint | Average daily traffic volume (vehicles/day, trucks included) for the inventory route, most recent count (item 29). |
| `YEAR_ADT_030` | bigint | Year the average daily traffic in item 29 represents (item 30). |
| `DESIGN_LOAD_031` | varchar | Live load the structure was designed for (item 31): 1 = H 10, 2 = H 15, 3 = HS 15, 4 = H 20, 5 = HS 20, 6 = HS 20+Mod, 7 = Pedestrian, 8 = Railroad, 9 = HS 25 or greater, A = HL 93, B = greater than HL 93, C = Other, 0 = Unknown. |
| `APPR_WIDTH_MT_032` | double | Normal usable width of the approach roadway (traffic lanes plus shoulders), in meters; the most restrictive approach (item 32). |
| `MEDIAN_CODE_033` | varchar | Bridge median (item 33): 0 = no median, 1 = open median, 2 = closed median (no barrier), 3 = closed median with non-mountable barriers. |
| `DEGREES_SKEW_034` | bigint | Skew angle between the centerline of a pier and a line normal to the roadway centerline, in degrees; 99 = major variation in skews (item 34). |
| `STRUCTURE_FLARED_035` | varchar | Whether the structure width varies (flared): 0 = no flare, 1 = yes, flared (item 35). |
| `RAILINGS_036A` | varchar | Bridge railings meet currently acceptable standards (item 36A): 0 = do not meet or required but none provided, 1 = meet standards, N = not applicable/not required. |
| `TRANSITIONS_036B` | varchar | Transitions from approach guardrail to bridge railing meet currently acceptable standards (item 36B): 0 = no, 1 = yes, N = not applicable. |
| `APPR_RAIL_036C` | varchar | Approach guardrail meets currently acceptable standards (item 36C): 0 = no, 1 = yes, N = not applicable. |
| `APPR_RAIL_END_036D` | varchar | Approach guardrail ends meet currently acceptable standards (item 36D): 0 = no, 1 = yes, N = not applicable. |
| `HISTORY_037` | varchar | Historical significance (item 37): 1 = on the National Register of Historic Places, 2 = eligible, 3 = possibly eligible or on a State/local register, 4 = not determinable, 5 = not eligible. |
| `NAVIGATION_038` | varchar | Navigation control (item 38): N = no waterway, 0 = no navigation control (bridge permit not required), 1 = navigation control (bridge permit required). |
| `NAV_VERT_CLR_MT_039` | double | Minimum navigation vertical clearance allowed by the navigation permit, in meters (lift bridges in the raised position); 0 if no navigation control (item 39). |
| `NAV_HORR_CLR_MT_040` | double | Navigation horizontal clearance shown on the navigation permit, in meters; 0 if no navigation control (item 40). |
| `OPEN_CLOSED_POSTED_041` | varchar | Operational status (item 41): A = open, no restriction; B = posting recommended but not implemented; D = open only due to temporary shoring; E = temporary structure in place; G = new, not yet open; K = closed to all traffic; P = posted for load; R = posted for other restriction. |
| `SERVICE_ON_042A` | varchar | Type of service on the bridge (item 42A): 1 = Highway, 2 = Railroad, 3 = Pedestrian-bicycle, 4 = Highway-railroad, 5 = Highway-pedestrian, 6 = Overpass at interchange/second level, 7 = Third level, 8 = Fourth level, 9 = Building or plaza, 0 = Other. |
| `SERVICE_UND_042B` | varchar | Type of service under the bridge (item 42B): 1 = Highway, 2 = Railroad, 3 = Pedestrian-bicycle, 4 = Highway-railroad, 5 = Waterway, 6 = Highway-waterway, 7 = Railroad-waterway, 8 = Highway-waterway-railroad, 9 = Relief for waterway, 0 = Other. |
| `STRUCTURE_KIND_043A` | varchar | Main span material/design (item 43A): 1 = Concrete, 2 = Concrete continuous, 3 = Steel, 4 = Steel continuous, 5 = Prestressed concrete, 6 = Prestressed concrete continuous, 7 = Wood/timber, 8 = Masonry, 9 = Aluminum/wrought or cast iron, 0 = Other. |
| `STRUCTURE_TYPE_043B` | varchar | Main span type of design/construction (item 43B): 01 = Slab, 02 = Stringer/multi-beam or girder, 03 = Girder and floorbeam, 04 = Tee beam, 05/06 = Box beam, 09/10 = Truss, 11/12 = Arch, 13 = Suspension, 19 = Culvert, ... |
| `APPR_KIND_044A` | varchar | Approach spans material/design, same codes as item 43A (item 44A): 1 = Concrete, 3 = Steel, 5 = Prestressed concrete, 7 = Wood/timber, ...; 0 when not applicable. |
| `APPR_TYPE_044B` | varchar | Approach spans type of design/construction, same codes as item 43B plus 20 = mixed types (item 44B); 00 when not applicable. |
| `MAIN_UNIT_SPANS_045` | bigint | Number of spans in the main or major unit (item 45). |
| `APPR_SPANS_046` | bigint | Number of approach spans, or spans of material different from the main unit (item 46). |
| `HORR_CLR_MT_047` | double | Total horizontal clearance for the inventory route between restrictive features (curbs, rails, walls, piers), in meters; 99.9 = 100 m or more (item 47). |
| `MAX_SPAN_LEN_MT_048` | double | Length of the maximum span, measured along the bridge centerline, in meters (item 48). |
| `STRUCTURE_LEN_MT_049` | double | Length of roadway supported on the structure (back to back of abutment backwalls), in meters; culverts and tunnels along the roadway centerline (item 49). |
| `LEFT_CURB_MT_050A` | double | Width of the left curb or sidewalk, in meters; left relative to the direction of inventory (item 50A). |
| `RIGHT_CURB_MT_050B` | double | Width of the right curb or sidewalk, in meters; right relative to the direction of inventory (item 50B). |
| `ROADWAY_WIDTH_MT_051` | double | Bridge roadway width curb-to-curb: most restrictive minimum distance between curbs or rails, in meters; 0 for roadway on fill over a culvert (item 51). |
| `DECK_WIDTH_MT_052` | double | Deck width out-to-out, in meters (lateral clearance between superstructure members for through structures); 0 for roadway on fill over a culvert (item 52). |
| `VERT_CLR_OVER_MT_053` | double | Minimum vertical clearance over the bridge roadway (including shoulders) to any superstructure restriction, in meters; 99.99 = no restriction or 30 m or more (item 53). |
| `VERT_CLR_UND_REF_054A` | varchar | Reference feature for the minimum vertical underclearance (item 54A): H = highway beneath structure, R = railroad beneath structure, N = feature not a highway or railroad. |
| `VERT_CLR_UND_054B` | double | Minimum vertical underclearance from the roadway or railroad track beneath to the underside of the superstructure, in meters; 0 if the feature is not a highway or railroad (item 54B). |
| `LAT_UND_REF_055A` | varchar | Reference feature for the minimum lateral underclearance on the right (item 55A): H = highway beneath structure, R = railroad beneath structure, N = feature not a highway or railroad. |
| `LAT_UND_MT_055B` | double | Minimum lateral underclearance on the right, from the roadway edge or track centerline to the nearest substructure unit, rigid barrier or steep slope, in meters (item 55B). |
| `LEFT_LAT_UND_MT_056` | double | Minimum lateral underclearance on the left (median side) for divided highways, one-way streets and ramps, in meters; 0 = not applicable (item 56). |
| `DECK_COND_058` | varchar | Deck condition rating (item 58): 9 = excellent, 8 = very good, 7 = good, 6 = satisfactory, 5 = fair, 4 = poor, 3 = serious, 2 = critical, 1 = imminent failure, 0 = failed, N = not applicable (e.g. culverts). |
| `SUPERSTRUCTURE_COND_059` | varchar | Superstructure condition rating (item 59): 9 = excellent, 8 = very good, 7 = good, 6 = satisfactory, 5 = fair, 4 = poor, 3 = serious, 2 = critical, 1 = imminent failure, 0 = failed, N = not applicable (culverts). |
| `SUBSTRUCTURE_COND_060` | varchar | Substructure (piers, abutments, piles, footings) condition rating (item 60): 9 = excellent, 8 = very good, 7 = good, 6 = satisfactory, 5 = fair, 4 = poor, 3 = serious, 2 = critical, 1 = imminent failure, 0 = failed, N = not applicable (culverts). |
| `CHANNEL_COND_061` | varchar | Channel and channel protection condition rating, 9 (no deficiencies) down to 0 (bridge closed because of channel failure, replacement necessary); N = not over a waterway (item 61). |
| `CULVERT_COND_062` | varchar | Culvert condition rating, 9 (no deficiencies) down to 0 (bridge closed, replacement necessary); N = structure is not a culvert (item 62). |
| `OPR_RATING_METH_063` | varchar | Load rating method for the operating rating (item 63): 0 = field evaluation/engineering judgment, 1 = Load Factor, 2 = Allowable Stress, 3 = LRFR, 4 = Load testing, 5 = no rating performed, 6-8 = LF/AS/LRFR as rating factor, A-F = assigned ratings. |
| `OPERATING_RATING_064` | double | Operating rating: absolute maximum permissible load for the rating vehicle, in metric tons of total vehicle mass (MS loading); 99.9 = structure under fill not affected by live load (item 64). |
| `INV_RATING_METH_065` | varchar | Load rating method for the inventory rating (item 65): 0 = field evaluation/engineering judgment, 1 = Load Factor, 2 = Allowable Stress, 3 = LRFR, 4 = Load testing, 5 = no rating performed, 6-8 = LF/AS/LRFR as rating factor, A-F = assigned ratings. |
| `INVENTORY_RATING_066` | double | Inventory rating: load level the structure can safely carry for an indefinite period, in metric tons of total vehicle mass (MS loading); 99.9 = structure under fill not affected by live load (item 66). |
| `STRUCTURAL_EVAL_067` | varchar | Structural evaluation appraisal rating computed by FHWA from items 59, 60, 62 and the inventory rating vs. ADT (item 67): 9 = superior to desirable criteria ... 4 = meets minimum tolerable limits, 3 = intolerable, correct, 2 = intolerable, replace, 0 = closed. |
| `DECK_GEOMETRY_EVAL_068` | varchar | Deck geometry appraisal rating computed by FHWA from curb-to-curb width and vertical clearance over the deck (item 68): 9 = superior to desirable criteria ... 4 = meets minimum tolerable limits, 3 = intolerable, correct, 2 = intolerable, replace, 0 = closed. |
| `UNDCLRENCE_EVAL_069` | varchar | Vertical and horizontal underclearance appraisal rating computed by FHWA (item 69): 9 = superior to desirable criteria ... 4 = meets minimum tolerable limits, 3 = intolerable, correct, 2 = intolerable, replace, 0 = closed, N = not over a highway or railroad. |
| `POSTING_EVAL_070` | varchar | Bridge posting requirement based on operating rating vs. State legal load (item 70): 5 = no posting required (at or above legal loads), 4 = 0.1-9.9% below, 3 = 10-19.9% below, 2 = 20-29.9% below, 1 = 30-39.9% below, 0 = more than 39.9% below. |
| `WATERWAY_EVAL_071` | varchar | Waterway adequacy appraisal of the opening for flow through the bridge (item 71): 9 = overtopping chance remote, 8 = slight chance of overtopping approaches, ... 2 = frequent/severe overtopping, 0 = bridge closed, N = not over a waterway. |
| `APPR_ROAD_EVAL_072` | varchar | Approach roadway alignment appraisal relative to the existing highway (item 72): 8 = no speed reduction required, 6 = very minor speed reduction, 3 or less = substantial speed reduction (intolerable), 0 = bridge closed. |
| `WORK_PROPOSED_075A` | varchar | Type of improvement work proposed (item 75A): 31 = replacement (load capacity/geometry), 32 = replacement (road relocation), 33 = widening without deck work, 34 = widening with deck work, 35 = rehabilitation, 36 = deck rehabilitation, 37 = deck replacement, 38 = other structural work. |
| `WORK_DONE_BY_075B` | varchar | Who will do the proposed work (item 75B): 1 = by contract, 2 = by owner's forces; blank if no work proposed. |
| `IMP_LEN_MT_076` | varchar | Length of the proposed structure improvement, in meters (item 76). |
| `DATE_OF_INSPECT_090` | varchar | Month and year of the last routine inspection as MMYY, e.g. 1192 = November 1992; the leading zero of the month may be dropped (item 90). |
| `INSPECT_FREQ_MONTHS_091` | bigint | Designated number of months between routine inspections, e.g. 24 (item 91). |
| `FRACTURE_092A` | varchar | Fracture critical details special inspection (item 92A): Y followed by the inspection interval in months (e.g. Y24), or N if not needed. |
| `UNDWATER_LOOK_SEE_092B` | varchar | Underwater special inspection (item 92B): Y followed by the inspection interval in months (e.g. Y60), or N if not needed. |
| `SPEC_INSPECT_092C` | varchar | Other special inspection (item 92C): Y followed by the inspection interval in months (e.g. Y06), or N if not needed. |
| `FRACTURE_LAST_DATE_093A` | varchar | Month and year (MMYY) of the last fracture critical details inspection; blank if item 92A is N (item 93A). |
| `UNDWATER_LAST_DATE_093B` | varchar | Month and year (MMYY) of the last underwater inspection; blank if item 92B is N (item 93B). |
| `SPEC_LAST_DATE_093C` | varchar | Month and year (MMYY) of the last other special inspection; blank if item 92C is N (item 93C). |
| `BRIDGE_IMP_COST_094` | varchar | Estimated cost of the proposed bridge improvement (bridge construction only), in thousands of US dollars (item 94). |
| `ROADWAY_IMP_COST_095` | varchar | Estimated cost of the proposed roadway improvement (roadway construction only), in thousands of US dollars (item 95). |
| `TOTAL_IMP_COST_096` | varchar | Estimated total project cost of the proposed improvement, including incidental costs, in thousands of US dollars (item 96). |
| `YEAR_OF_IMP_097` | varchar | Base year of the improvement cost estimates in items 94-96 (item 97). |
| `OTHER_STATE_CODE_098A` | varchar | For border bridges, the neighboring State's 3-digit NBI state code, or CAN/MEX for Canada/Mexico; blank if not a border bridge (item 98A). |
| `OTHER_STATE_PCNT_098B` | varchar | For border bridges, percent of improvement funding the neighboring State is responsible for; 99 = this State has no responsibility (item 98B). |
| `OTHR_STATE_STRUC_NO_099` | varchar | For border bridges, the neighboring State's 15-character NBI structure number (item 99). |
| `STRAHNET_HIGHWAY_100` | varchar | Strategic Highway Network designation of the inventory route (item 100): 0 = not STRAHNET, 1 = Interstate STRAHNET route, 2 = non-Interstate STRAHNET route, 3 = STRAHNET connector. |
| `PARALLEL_STRUCTURE_101` | varchar | Parallel structure designation (item 101): R = right structure of parallel bridges (direction of inventory), L = left structure (opposite direction), N = no parallel structure. |
| `TRAFFIC_DIRECTION_102` | varchar | Direction of traffic on the inventory route (item 102): 0 = highway traffic not carried, 1 = one-way, 2 = two-way, 3 = one-lane bridge for two-way traffic. |
| `TEMP_STRUCTURE_103` | varchar | Temporary structure designation (item 103): T = temporary structure(s) or conditions (shoring, temporary repairs, runarounds) exist; blank otherwise. |
| `HIGHWAY_SYSTEM_104` | varchar | Whether the inventory route is on the National Highway System (item 104): 0 = not on NHS, 1 = on NHS. |
| `FEDERAL_LANDS_105` | varchar | Federal Lands Highways designation (item 105): 0 = not applicable, 1 = Indian Reservation Road, 2 = Forest Highway, 3 = Land Management Highway System, 4 = IRR and FH, 5 = IRR and LMHS, 6 = FH and LMHS, 9 = IRR, FH and LMHS. |
| `YEAR_RECONSTRUCTED_106` | bigint | Year the most recent reconstruction of the structure was completed; 0 if never reconstructed (item 106). |
| `DECK_STRUCTURE_TYPE_107` | varchar | Predominant deck type (item 107): 1 = concrete cast-in-place, 2 = concrete precast panels, 3 = open grating, 4 = closed grating, 5 = steel plate, 6 = corrugated steel, 7 = aluminum, 8 = wood/timber, 9 = other, N = not applicable. |
| `SURFACE_TYPE_108A` | varchar | Deck wearing surface type (item 108A): 1 = monolithic concrete, 2 = integral concrete, 3 = latex concrete, 4 = low slump concrete, 5 = epoxy overlay, 6 = bituminous, 7 = wood/timber, 8 = gravel, 9 = other, 0 = none, N = no deck. |
| `MEMBRANE_TYPE_108B` | varchar | Deck membrane type (item 108B): 1 = built-up, 2 = preformed fabric, 3 = epoxy, 8 = unknown, 9 = other, 0 = none, N = no deck. |
| `DECK_PROTECTION_108C` | varchar | Deck protection (item 108C): 1 = epoxy coated reinforcing, 2 = galvanized reinforcing, 3 = other coated reinforcing, 4 = cathodic protection, 6 = polymer impregnated, 7 = internally sealed, 8 = unknown, 9 = other, 0 = none, N = no deck. |
| `PERCENT_ADT_TRUCK_109` | bigint | Truck traffic as a percentage of the average daily traffic in item 29, excluding vans, pickups and light delivery trucks (item 109). |
| `NATIONAL_NETWORK_110` | varchar | Whether the inventory route is part of the national network for trucks (23 CFR 658) (item 110): 0 = no, 1 = yes. |
| `PIER_PROTECTION_111` | varchar | Pier or abutment protection for navigation (item 111): 1 = not required, 2 = in place and functioning, 3 = in place but deteriorated, 4 = in place but design reevaluation suggested, 5 = none present but reevaluation suggested; blank if no navigation control. |
| `BRIDGE_LEN_IND_112` | varchar | Whether the structure meets the NBIS bridge length (opening of more than 20 ft / 6.1 m) (item 112): Y = yes, N = no. |
| `SCOUR_CRITICAL_113` | varchar | Scour vulnerability (item 113): N = not over waterway, U = unknown foundation, T = tidal, not evaluated, 9 = dry land, 8/5 = stable, 7 = countermeasures installed, 6 = not evaluated, 4 = action required, 3 = scour critical, 2-0 = scour critical, extensive scour/failure. |
| `FUTURE_ADT_114` | bigint | Forecast average daily traffic for the inventory route, projected 17-22 years from the inspection year (item 114). |
| `YEAR_OF_FUTURE_ADT_115` | bigint | Year the forecast average daily traffic in item 114 represents (item 115). |
| `MIN_NAV_CLR_MT_116` | double | Minimum navigation vertical clearance of a vertical lift bridge in the dropped/closed position, in meters (item 116). |
| `FED_AGENCY` | varchar | Federal agency indicator (Y/N) for the record; an FHWA download-only field not part of the NBI submittal. |
| `SUBMITTED_BY` | varchar | Who submitted the record: State code or owner code; an FHWA download-only field not part of the NBI submittal. |
| `BRIDGE_CONDITION` | varchar | Bridge condition class per 23 CFR 490 Subpart D, from the lowest of items 58, 59, 60 (or 62 for culverts): G = Good (7-9), F = Fair (5-6), P = Poor (4 or less). |
| `LOWEST_RATING` | bigint | Lowest condition code among items 58 (deck), 59 (superstructure), 60 (substructure) and 62 (culvert). |
| `DECK_AREA` | double | Deck area per 23 CFR 490 Subpart D, in square meters: structure length (item 49) times deck width (item 52), or approach roadway width (item 32) for culverts under fill. |
| `STATUS` | varchar |  |
| `DATE` | varchar |  |
| `LATDD` | double |  |
| `LONGDD` | double |  |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### bts_fatal_crashes

`bts_fatal_crashes(bbox, where => …, max_allowable_offset => …, page_size => …)`: Fatal crashes of the Fatality Analysis Reporting System (FARS).

```sql
SELECT * FROM bts_fatal_crashes(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `STATE` | bigint | State of the crash, GSA geographic location code (FIPS-equivalent), e.g. 1 = Alabama, 6 = California, 48 = Texas. |
| `STATENAME` | varchar | Name of the state of the crash. |
| `ST_CASE` | bigint | Unique case number of the crash: 2-digit state code followed by a 4-digit case number; key for joining other FARS files of the same year. |
| `PEDS` | bigint | Number of person forms for people not in motor vehicles (non-occupants) in the crash. |
| `PERNOTMVIT` | bigint | Number of non-motorists in the crash (pedestrians, cyclists, occupants of vehicles not in transport, and other non-motorists). |
| `VE_TOTAL` | bigint | Number of motor vehicles in the crash, in transport and not in transport (parked/working). |
| `VE_FORMS` | bigint | Number of motor vehicles in transport involved in the crash; legally parked vehicles are excluded. |
| `PVH_INVL` | bigint | Number of parked and working vehicles involved in the crash. |
| `PERSONS` | bigint | Number of person forms for motor vehicle occupants in the crash. |
| `PERMVIT` | bigint | Number of motorists in the crash (drivers, passengers and unknown occupants of motor vehicles in transport). |
| `COUNTY` | bigint | County of the crash, GSA geographic location code; 0 = not applicable, 997 = other, 998 = not reported, 999 = unknown. |
| `COUNTYNAME` | varchar | Text label for COUNTY. |
| `CITY` | bigint | City of the crash, GSA geographic location code; 0 = not applicable, 9997 = other, 9898 = not reported, 9999 = unknown. |
| `CITYNAME` | varchar | Text label for CITY. |
| `MONTH` | bigint | Month of the crash, 1-12. |
| `MONTHNAME` | varchar | Text label for MONTH. |
| `DAY` | bigint | Day of the month of the crash, 1-31. |
| `DAYNAME` | varchar | Text label for DAY. |
| `DAY_WEEK` | bigint | Day of the week of the crash: 1 = Sunday, 2 = Monday, … 7 = Saturday. |
| `DAY_WEEKNAME` | varchar | Text label for DAY_WEEK. |
| `YEAR` | bigint | Year of the crash. |
| `HOUR` | bigint | Hour of the crash, 0-23; 99 = unknown. |
| `HOURNAME` | varchar | Text label for HOUR. |
| `MINUTE` | bigint | Minute after the hour of the crash, 0-59; 99 = unknown. |
| `MINUTENAME` | varchar | Text label for MINUTE. |
| `TWAY_ID` | varchar | Trafficway on which the crash occurred: posted number, assigned number or common name. |
| `TWAY_ID2` | varchar | Second trafficway identifier, for intersection and intersection-related crashes. |
| `ROUTE` | bigint | Route signing of the trafficway: 1 = Interstate, 2 = U.S. highway, 3 = state highway, 4 = county, 5 = township, 6 = municipal, … 96 = not in state inventory, 99 = unknown/not reported. |
| `ROUTENAME` | varchar | Text label for ROUTE. |
| `RUR_URB` | bigint | Rural/urban classification of the trafficway segment: 1 = rural, 2 = urban, 6 = not in state inventory, 8 = not reported, 9 = unknown. |
| `RUR_URBNAME` | varchar | Text label for RUR_URB. |
| `FUNC_SYS` | bigint | Functional classification of the trafficway segment: 1 = Interstate, 2 = other freeways and expressways, 3 = other principal arterial, 4 = minor arterial, 5 = major collector, 6 = minor collector, 7 = local, 96/98/99 = not in inventory/not reported/unknown. |
| `FUNC_SYSNAME` | varchar | Text label for FUNC_SYS. |
| `RD_OWNER` | bigint | Legal owner of the trafficway segment: 1 = state highway agency, 2 = county, 3 = town/township, 4 = city/municipal, 26 = private, 31 = state toll road, … 98 = not reported, 99 = unknown. |
| `RD_OWNERNAME` | varchar | Text label for RD_OWNER. |
| `NHS` | bigint | Whether the crash occurred on the National Highway System: 0 = no, 1 = yes, 9 = unknown. |
| `NHSNAME` | varchar | Text label for NHS. |
| `SP_JUR` | bigint | Special jurisdiction of the crash location: 0 = none, 1 = National Park Service, 2 = military, 3 = Indian reservation, 4 = college/university campus, 5 = other federal property, 8 = other, 9 = unknown. |
| `SP_JURNAME` | varchar | Text label for SP_JUR. |
| `MILEPT` | bigint | Milepoint nearest the crash, in tenths of a mile (12345 = 1234.5); 0 = none, 99998 = not reported, 99999 = unknown. |
| `MILEPTNAME` | varchar | Text label for MILEPT. |
| `LATITUDE` | double | Crash latitude in decimal degrees; 77.7777 = not reported, 88.8888 = not available, 99.9999 = reported as unknown. |
| `LATITUDENAME` | varchar | Text label for LATITUDE. |
| `LONGITUD` | double | Crash longitude in decimal degrees; 777.7777 = not reported, 888.8888 = not available, 999.9999 = reported as unknown. |
| `LONGITUDNAME` | varchar | Text label for LONGITUD. |
| `HARM_EV` | bigint | First injury- or damage-producing event of the crash: 1 = rollover, 8 = pedestrian, 9 = pedalcyclist, 12 = motor vehicle in transport, 14 = parked vehicle, 42 = tree, … 99 = unknown. |
| `HARM_EVNAME` | varchar | Text label for HARM_EV. |
| `MAN_COLL` | bigint | Manner of collision of the first harmful event: 0 = not a collision with a motor vehicle in transport, 1 = front-to-rear, 2 = front-to-front, 6 = angle, 7 = sideswipe same direction, 8 = sideswipe opposite direction, … 98/99 = not reported/unknown. |
| `MAN_COLLNAME` | varchar | Text label for MAN_COLL. |
| `RELJCT1` | bigint | Whether the first harmful event was within an interchange area: 0 = no, 1 = yes, 8 = not reported, 9 = reported as unknown. |
| `RELJCT1NAME` | varchar | Text label for RELJCT1. |
| `RELJCT2` | bigint | Crash location relative to a junction: 1 = non-junction, 2 = intersection, 3 = intersection related, 4 = driveway access, 5 = ramp related, 6 = railway grade crossing, … 98/99 = not reported/unknown. |
| `RELJCT2NAME` | varchar | Text label for RELJCT2. |
| `TYP_INT` | bigint | Type of intersection: 1 = not an intersection, 2 = four-way, 3 = T, 4 = Y, 5 = traffic circle, 6 = roundabout, 7 = five-point or more, 10 = L, 11 = other, 98/99 = not reported/unknown. |
| `TYP_INTNAME` | varchar | Text label for TYP_INT. |
| `REL_ROAD` | bigint | Location of the first harmful event relative to the trafficway: 1 = on roadway, 2 = shoulder, 3 = median, 4 = roadside, 5 = outside trafficway, 7 = parking lane/zone, 8 = gore, … 98/99 = not reported/unknown. |
| `REL_ROADNAME` | varchar | Text label for REL_ROAD. |
| `WRK_ZONE` | bigint | Work zone at the first harmful event: 0 = none, 1 = construction, 2 = maintenance, 3 = utility, 4 = work zone, type unknown. |
| `WRK_ZONENAME` | varchar | Text label for WRK_ZONE. |
| `LGT_COND` | bigint | Light condition at the time of the crash: 1 = daylight, 2 = dark - not lighted, 3 = dark - lighted, 4 = dawn, 5 = dusk, 6 = dark - unknown lighting, 7 = other, 8/9 = not reported/unknown. |
| `LGT_CONDNAME` | varchar | Text label for LGT_COND. |
| `WEATHER` | bigint | Prevailing atmospheric conditions: 1 = clear, 2 = rain, 3 = sleet/hail, 4 = snow, 5 = fog/smog/smoke, 10 = cloudy, 11 = blowing snow, 12 = freezing rain, … 98/99 = not reported/unknown. |
| `WEATHERNAME` | varchar | Text label for WEATHER. |
| `SCH_BUS` | bigint | Whether a school bus (or vehicle functioning as one) is related to the crash: 0 = no, 1 = yes. |
| `SCH_BUSNAME` | varchar | Text label for SCH_BUS. |
| `RAIL` | varchar | FRA rail grade crossing id (six digits and a letter) if the crash occurred in or near a crossing; 0000000 = not applicable, 9999999 = unknown. |
| `RAILNAME` | varchar | Text label for RAIL. |
| `NOT_HOUR` | bigint | Hour emergency medical service was notified, 0-23; 88 = not applicable or not notified, 99 = unknown. |
| `NOT_HOURNAME` | varchar | Text label for NOT_HOUR. |
| `NOT_MIN` | bigint | Minute EMS was notified, 0-59; 88 = not applicable or not notified, 98 = unknown if notified, 99 = unknown. |
| `NOT_MINNAME` | varchar | Text label for NOT_MIN. |
| `ARR_HOUR` | bigint | Hour EMS arrived at the crash scene, 0-23; 88 = not applicable or not notified, 99 = unknown. |
| `ARR_HOURNAME` | varchar | Text label for ARR_HOUR. |
| `ARR_MIN` | bigint | Minute EMS arrived at the scene, 0-59; 88 = not applicable or not notified, 97 = officially cancelled, 98 = unknown if arrived, 99 = unknown. |
| `ARR_MINNAME` | varchar | Text label for ARR_MIN. |
| `HOSP_HR` | bigint | Hour EMS arrived at the treatment facility with crash victims, 0-23; 88 = not applicable or not notified, 99 = unknown. |
| `HOSP_HRNAME` | varchar | Text label for HOSP_HR. |
| `HOSP_MN` | bigint | Minute EMS arrived at the treatment facility, 0-59; 88 = not applicable, 96 = terminated transport, 97 = officially cancelled, 98 = unknown if transported, 99 = unknown. |
| `HOSP_MNNAME` | varchar | Text label for HOSP_MN. |
| `FATALS` | bigint | Number of people fatally injured in the crash. |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### bts_grade_crossings

`bts_grade_crossings(bbox, where => …, max_allowable_offset => …, page_size => …)`: Railroad Grade Crossings.

```sql
SELECT * FROM bts_grade_crossings(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `CrossingID` | varchar | U.S. DOT crossing inventory number; unique id of the crossing. |
| `ReasonCode` | varchar | Reason for the latest inventory update (Form 6180.71 box C): 14 = change in data, 15 = new crossing, 16 = closed, 19 = re-open, 20 = date change only, 21 = change in primary operating RR, 22 = admin correction, 23 = quiet zone update, 24 = no train traffic. |
| `StateCode` | varchar | FIPS state code. |
| `STATENAME` | varchar | StateName |
| `CountyCode` | varchar | FIPS county code. |
| `COUNTYNAME` | varchar | CountyName |
| `CityCode` | varchar | Code of the city of the crossing. |
| `CITYNAME` | varchar | CityName |
| `StateAbbreviation` | varchar | Two-letter USPS state abbreviation. |
| `RailroadCode` | varchar | FRA code of the primary operating railroad. |
| `RailroadDivision` | varchar | Railroad division or region. |
| `RailroadSubdivision` | varchar | Railroad subdivision or district. |
| `HighwayName` | varchar | Highway type and number. |
| `STREET` | varchar | Street |
| `TimetableStation` | varchar | Nearest railroad timetable station. |
| `RailroadMilepostNumber` | varchar | Railroad milepost of the crossing. |
| `CrossingType` | varchar | Crossing type: Public or Private. |
| `CrossingPosition` | varchar | Position of the crossing: At Grade, RR Over (railroad over road) or RR Under (railroad under road). |
| `CrossingPurpose` | varchar | Crossing purpose: Highway, Pathway,Ped. (pedestrian pathway) or Station,Ped. (pedestrian station crossing). |
| `OperatingRailroadType` | varchar | Type of operating railroad for this record, e.g. Primary. |
| `WDCODE` | varchar | WdCode |
| `SignsOrSignals` | varchar | Whether signs or signals are present at the crossing: Yes or No. |
| `ReportingAgencyName` | varchar | Name of the agency that submitted the record. |
| `Longitude` | double | Crossing longitude in decimal degrees. |
| `LATITUDE` | double | Latitude |
| `LatLongSource` | varchar | Source of the coordinates: Actual (measured) or Estimated. |
| `WhistleBan` | varchar | Quiet zone (train horn ban): No, 24 hr, Partial, or Chicago Excused. |
| `RailroadContactTelephoneNumber` | varchar | Railroad contact telephone number. |
| `EmergencyTelephoneNumber` | varchar | Emergency contact telephone number for the crossing, normally the ENS number posted at the crossing. |
| `URL` | varchar | Link to the U.S. DOT Crossing Inventory record for the crossing. |
| `AccURL` | varchar | Link to the U.S. DOT highway-rail grade crossing accident/incident report for the crossing, if any. |
| `AnnualAverageDailyTrafficCount` | varchar | Annual average daily highway traffic (AADT) over the crossing, in vehicles per day. |
| `AnnualAverageDailyTrafficYear` | varchar | Year of the AADT count. |
| `ParentRailroadCode` | varchar | FRA code of the parent railroad of the operating railroad; -1 = none. |
| `NearestTimetableStation` | varchar | Name of the nearest railroad timetable station. |
| `MaximumTimetableSpeed` | varchar | Maximum timetable train speed over the crossing, in mph (Form 6180.71 box II.3.A). |
| `TotalDaylightThruTrains` | bigint | Typical number of daylight through trains (6 AM to 6 PM). |
| `TotalNighttimeThruTrains` | bigint | Typical number of nighttime through trains (6 PM to 6 AM). |
| `NumberOfMainTracks` | bigint | Number of main tracks at the crossing. |
| `NumberOfSidingTracks` | bigint | Number of siding tracks at the crossing. |
| `NumberOfYardTracks` | bigint | Number of yard tracks at the crossing. |
| `NumberOfTransitTracks` | bigint | Number of transit tracks at the crossing. |
| `NumberOfIndistryTracks` | bigint | Number of industry tracks at the crossing. |
| `OTHRTRK` | bigint | OthrTrk |
| `RRCoStartDate` | varchar | Revision date of the crossing record. |
| `RRCoEndDate` | varchar | Date the existing submission was modified. |
| `LATDD` | double | Crossing latitude in decimal degrees. |
| `LONGDD` | double | Crossing longitude in decimal degrees. |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### bts_rail_lines

`bts_rail_lines(bbox, where => …, max_allowable_offset => …, page_size => …)`: North American Rail Network Lines.

```sql
SELECT * FROM bts_rail_lines(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `FRAARCID` | bigint | Unique FRA identifier of the rail line segment. |
| `FRFRANODE` | bigint | FRA node number at the topological start of the segment. |
| `TOFRANODE` | bigint | FRA node number at the topological end of the segment. |
| `STFIPS` | varchar | FIPS state code. |
| `CNTYFIPS` | varchar | FIPS county code. |
| `STCNTYFIPS` | varchar | Combined FIPS state and county code. |
| `STATEAB` | varchar | Two-letter postal state abbreviation. |
| `COUNTRY` | varchar | Country: US = United States, CA = Canada, MX = Mexico. |
| `FRADISTRCT` | bigint | FRA district: 1 = New England/NY/NJ, 2 = DC/DE/MD/OH/PA/VA/WV, 3 = Southeast, 4 = IL/IN/MI/MN/WI, 5 = AR/LA/NM/OK/TX, 6 = CO/IA/KS/MO/NE, 7 = AZ/CA/HI/NV/UT, 8 = Northwest, 99 = outside the U.S. |
| `RROWNER1` | varchar | Reporting mark of the first railroad responsible for dispatching, maintenance and/or ownership of the line. |
| `RROWNER2` | varchar | Reporting mark of the second railroad, if any, responsible for dispatching, maintenance and/or ownership of the line. |
| `RROWNER3` | varchar | Reporting mark of the third railroad, if any, responsible for dispatching, maintenance and/or ownership of the line. |
| `TRKRGHTS1` | varchar | Reporting mark of the first railroad with trackage rights on the line. |
| `TRKRGHTS2` | varchar | Reporting mark of an additional (2nd) railroad with trackage rights on the line. |
| `TRKRGHTS3` | varchar | Reporting mark of an additional (3rd) railroad with trackage rights on the line. |
| `TRKRGHTS4` | varchar | Reporting mark of an additional (4th) railroad with trackage rights on the line. |
| `TRKRGHTS5` | varchar | Reporting mark of an additional (5th) railroad with trackage rights on the line. |
| `TRKRGHTS6` | varchar | Reporting mark of an additional (6th) railroad with trackage rights on the line. |
| `TRKRGHTS7` | varchar | Reporting mark of an additional (7th) railroad with trackage rights on the line. |
| `TRKRGHTS8` | varchar | Reporting mark of an additional (8th) railroad with trackage rights on the line. |
| `TRKRGHTS9` | varchar | Reporting mark of an additional (9th) railroad with trackage rights on the line. |
| `DIVISION` | varchar | Railroad division or region name; #N\A = none. |
| `SUBDIV` | varchar | Railroad subdivision or district name; #N\A = none. |
| `BRANCH` | varchar | Railroad branch or line name; #N\A = none. |
| `YARDNAME` | varchar | Rail yard name; #N\A = none. |
| `PASSNGR` | varchar | Passenger service on the line: A = Amtrak, B = Amtrak and commuter, C = commuter, D = Alaska Railroad, E = intercity HSR and commuter, I = intercity HSR, R = rapid transit, T = tourist/scenic, … |
| `STRACNET` | varchar | Strategic Rail Corridor Network (2018), lines most important to national defense: S = on STRACNET, C = STRACNET connector. |
| `TRACKS` | bigint | Number of main line tracks. |
| `NET` | varchar | Network type: M = main, I = major industrial lead, O = other track, S = passing siding over 4,000 ft, Y = yard, F = rail ferry, X = out of service, A = abandoned, R = removed, T = rail trail. |
| `MILES` | double | Segment length in miles. |
| `KM` | double | Segment length in kilometers. |
| `TIMEZONE` | varchar | Time zone: E = Eastern, C = Central, M = Mountain, P = Pacific, Z = Arizona, K = Alaska, H = Hawaii. |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### bts_transit_stops

`bts_transit_stops(bbox, where => …, max_allowable_offset => …, page_size => …)`: National Transit Map Stops.

```sql
SELECT * FROM bts_transit_stops(ARRAY[-95.45, 29.7125, -95.35, 29.7875]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `ntd_id` | varchar | FTA National Transit Database (NTD) id of the transit agency. |
| `feed_id` | varchar | BTS identifier of the source GTFS feed, linking the NTD id to the data processed for the agency. |
| `stop_id` | varchar | GTFS id of the location: stop/platform, station, entrance/exit, generic node or boarding area. |
| `stop_name` | varchar | Name of the location. |
| `stop_desc` | varchar | Description of the location. |
| `stop_lat` | double | Latitude of the location in decimal degrees. |
| `stop_lon` | double | Longitude of the location in decimal degrees. |
| `zone_id` | varchar | Fare zone of the stop. |
| `stop_url` | varchar | URL of a web page about the location. |
| `stop_code` | varchar | Short rider-facing code or number for the stop, as on signage or phone systems. |
| `location_type` | varchar | GTFS location type: 0 or blank = stop/platform, 1 = station, 2 = entrance/exit, 3 = generic node, 4 = boarding area; null = not in source feed. |
| `parent_station` | varchar | stop_id of the parent station, for locations inside a station. |
| `stop_timezone` | varchar | IANA time zone of the location. |
| `wheelchair_boarding` | varchar | Wheelchair access: 0 or empty = no info (or inherit from parent), 1 = accessible, 2 = not accessible; null = not in source feed. |
| `level_id` | varchar | Level of the location within a station (GTFS levels.txt id). |
| `platform_code` | varchar | Platform identifier for a stop that belongs to a station. |
| `stop_type` | varchar | Composite code of the transit modes serving the stop: 0 = tram/light rail, 1 = subway/metro, 2 = rail, 3 = bus, 4 = ferry, 5 = cable tram, 6 = aerial lift, 7 = funicular. |
| `stop_type_text` | varchar | Text label for stop_type, e.g. Bus, Rail, Subway, Metro. |
| `download_date` | varchar | Date BTS downloaded the agency's GTFS data (MM-DD-YYYY). |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### bts_truck_parking

`bts_truck_parking(bbox, where => …, max_allowable_offset => …, page_size => …)`: Truck Stop Parking.

```sql
SELECT * FROM bts_truck_parking(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `state_number` | varchar | FIPS state code. |
| `nhs_rest_stop` | varchar | Name of the rest stop, weigh station, information/welcome center or other facility; may include highway side and exit. |
| `highway_route` | varchar | National Highway System route the facility is on. |
| `mile_post` | varchar | Mile post where the facility is located. |
| `municipality` | varchar | Municipality of the facility. |
| `county` | varchar | County of the facility. |
| `state` | varchar | Two-letter USPS state abbreviation. |
| `latitude` | double | Latitude in decimal degrees. |
| `longitude` | double | Longitude in decimal degrees. |
| `number_of_spots` | bigint | Number of truck parking spots. |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### bts_tunnels

`bts_tunnels(bbox, where => …, max_allowable_offset => …, page_size => …)`: National Tunnel Inventory.

```sql
SELECT * FROM bts_tunnels(ARRAY[-123.0, 37.0, -121.0, 38.5]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `tunnel_number_i1` | varchar | Unique tunnel number assigned by the agency per its own policy; does not change once assigned (SNTI item I.1, up to 15 characters). |
| `tunnel_name_i2` | varchar | Tunnel name assigned by the agency, e.g. 'Fort Pitt Tunnel'; blank if unnamed (item I.2). |
| `state_code_i3` | varchar | FIPS state code where the tunnel is located, e.g. 06 = California, 42 = Pennsylvania, 72 = Puerto Rico (item I.3). |
| `year` | bigint |  |
| `federal_agency` | varchar |  |
| `county_code_i4` | varchar | FIPS code of the county, parish or borough where the tunnel is located (item I.4). |
| `place_code_i5` | varchar | FIPS place code of the city, town, township, village or census-designated place where the tunnel is located; 0 if none (item I.5). |
| `highway_district_i6` | varchar | State DOT district or region number/abbreviation where the tunnel is located, e.g. 06, NW (item I.6). |
| `route_number_i7` | varchar | Route number of the route carried by the tunnel, including letters that are part of it (e.g. 35W); 0 for roads without route numbers (item I.7). |
| `route_direction_i8` | varchar | Route direction of the route carried (item I.8): 0 = two route directions (undivided, or both directions of a divided highway), 1 = North, 2 = East, 3 = South, 4 = West. |
| `route_type_i9` | varchar | Route type (item I.9): 1 = Interstate, 2 = U.S. numbered highway, 3 = State highway, 4 = County highway, 5 = City street, 6 = Federal lands road, 7 = State lands road, 8 = Other (incl. toll roads). |
| `facility_carried_i10` | varchar | Name of the facility carried through the tunnel, e.g. 'Interstate 90 - Massachusetts Turnpike' (item I.10). |
| `lrs_route_id_i11` | varchar | Linear referencing system (LRS) route ID as reported by the State to HPMS; blank if not available (item I.11). |
| `lrs_mile_point_i12` | double | LRS mile point of the tunnel portal with the lowest mile point, in miles to the nearest thousandth, consistent with HPMS (item I.12). |
| `portal_latitude_i13` | double | Latitude of the tunnel portal in decimal degrees (NAD 83), at the LRS mile point location (item I.13). |
| `portal_longitude_i14` | double | Longitude of the tunnel portal in decimal degrees (NAD 83), at the LRS mile point location (item I.14). |
| `border_state_i15` | varchar | For border tunnels, the neighboring State's FIPS code, or CA = Canada, MX = Mexico; blank otherwise (item I.15). |
| `border_financial_resp_i16` | bigint | For border tunnels, total percent financial responsibility of all entities within this State (item I.16). |
| `border_tunnel_number_i17` | varchar | For border tunnels, the neighboring State's tunnel number (item I.17). |
| `border_inspection_resp_i18` | varchar | For border tunnels, inspection responsibility of entities within this State (item I.18): 0 = none, 1 = shared with bordering State or country, 2 = full. |
| `year_built_a1` | bigint | Year construction was completed and the tunnel could carry traffic (first phase for phased construction) (item A.1). |
| `year_rehabilitated_a2` | bigint | Year the most recent rehabilitation of the tunnel was completed; 0 if never rehabilitated (item A.2). |
| `total_number_of_lanes_a3` | bigint | Number of highway traffic lanes carried through the tunnel (item A.3). |
| `adt_a4` | bigint | Annual average daily traffic (vehicles/day, all traffic including trucks) for the route, most recent count (item A.4). |
| `adtt_a5` | bigint | Annual average daily truck traffic (FHWA vehicle classes 4-13) for the route, most recent count (item A.5). |
| `year_of_average_daily_traffic_a` | bigint | year_of_average_daily_traffic_a6 |
| `detour_length_a7` | bigint | Detour length in miles: total additional travel if the tunnel were closed; 1 for multiple-bore tunnels where another bore can be used; 999 = no detour exists (item A.7). |
| `service_in_tunnel_a8` | bigint | Type of service in the tunnel (item A.8): 1 = Highway, 2 = Highway and railroad, 3 = Highway and pedestrian, 4 = Highway, railroad and pedestrian, 5 = Other. |
| `owner_c1` | bigint | Agency that owns the tunnel (item C.1): 1 = State highway agency, 2 = County, 3 = Town/township, 4 = City/municipal, 26 = Private, 27 = Railroad, 31 = State toll authority, 32 = Local toll authority, 60-79 = Federal agencies, 80 = Unknown, ... |
| `operator_c2` | bigint | Type of agency with primary maintenance responsibility for the tunnel, using the owner codes of item C.1 (item C.2). |
| `direction_of_traffic_c3` | bigint | Direction of traffic (item C.3): 0 = highway traffic not carried, 1 = one-way, 2 = two-way, 3 = variable, 4 = one-lane two-way. |
| `toll_c4` | bigint | Toll status (item C.4): 0 = no tolls, 1 = toll tunnel, 2 = on toll route. |
| `nhs_designation_c5` | bigint | Whether the route is on the National Highway System (item C.5): 0 = no, 1 = yes. |
| `strahnet_designation_c6` | bigint | Whether the route is on the Strategic Highway Network, connectors included (item C.6): 0 = no, 1 = yes. |
| `functional_classification_c7` | bigint | Functional classification of the route (item C.7): 1 = Interstate, 2 = Principal arterial - other freeways and expressways, 3 = Principal arterial - other, 4 = Minor arterial, 5 = Major collector, 6 = Minor collector, 7 = Local. |
| `urban_code_c8` | bigint | HPMS urbanized area code; 99999 = rural (population under 5,000), 99998 = small urban area (5,000-49,999) (item C.8). |
| `tunnel_length_g1` | bigint | Tunnel length along the roadway centerline, in feet; for multiple bores reported as one tunnel, the longest bore (item G.1). |
| `min_vert_clearance_over_tunnel_` | double | min_vert_clearance_over_tunnel_roadway_g2 |
| `roadway_width_curb_to_curb_g3` | double | Most restrictive minimum distance between curbs or rails on the mainline tunnel roadway, in feet (item G.3). |
| `left_sidewalk_width_g4` | double | Minimum width of the left sidewalk from tunnel liner face to curb face, in feet; 0 if none (item G.4). |
| `right_sidewalk_width_g5` | double | Minimum width of the right sidewalk from tunnel liner face to curb face, in feet; 0 if none (item G.5). |
| `routine_inspection_target_date_` | timestamp with time zone | routine_inspection_target_date_d1 |
| `actual_routine_inspection_date_` | timestamp with time zone | actual_routine_inspection_date_d2 |
| `routine_inspection_interval_d3` | bigint | Number of months between designated routine inspections (item D.3). |
| `in_depth_inspection_d4` | bigint | Whether an in-depth inspection is scheduled (item D.4): 0 = not scheduled, 1 = scheduled. |
| `damage_inspection_d5` | bigint | Whether a damage inspection was performed since the previous routine inspection (item D.5): 0 = no, 1 = yes. |
| `special_inspection_d6` | bigint | Whether a special inspection is scheduled (item D.6): 0 = not scheduled, 1 = scheduled. |
| `load_rating_method_l1` | varchar | Load rating method (item L.1): 0 = field evaluation/engineering judgment, 1 = Load Factor, 2 = Allowable Stress, 3 = LRFR, 4 = Load testing, 5 = no rating performed, A = assigned rating, N = load rating not required. |
| `inventory_load_rating_factor_l2` | double | Inventory load rating factor for the AASHTO HS-20 or HL-93 loading (item L.2). |
| `operating_load_rating_factor_l3` | double | Operating load rating factor for the AASHTO HS-20 or HL-93 loading (item L.3). |
| `tunnel_load_posting_status_l4` | varchar | Load posting status (item L.4): A = no restriction, B = posting recommended but not implemented, D = would be posted/closed but for temporary shoring, E = temporary structure in place, G = new, not open, K = closed, P = weight-limit posted, R = other load restriction posted. |
| `posting_load_gross_l5` | bigint | Gross weight limit on the load posting sign, in U.S. tons (item L.5). |
| `posting_load_axle_l6` | bigint | Axle weight limit on the load posting sign, in U.S. tons (item L.6). |
| `posting_load_type_3_l7` | bigint | Posted weight limit for the AASHTO Type 3 vehicle or State equivalent, in U.S. tons (item L.7). |
| `posting_load_type_3S2_l8` | bigint | posting_load_type_3s2_l8 |
| `posting_load_type_33_l9` | bigint | Posted weight limit for the AASHTO Type 3-3 vehicle or State equivalent, in U.S. tons (item L.9). |
| `height_restriction_l10` | bigint | Whether the tunnel has a height restriction (item L.10): 0 = no, 1 = yes. |
| `hazardous_material_restriction_` | bigint | hazardous_material_restriction_l11 |
| `other_restrictions_l12` | bigint | Whether the tunnel has a restriction other than load posting, height or hazardous material, e.g. width or police escort (item L.12): 0 = no, 1 = yes. |
| `under_navigable_waterway_n1` | bigint | Whether a navigable waterway is above the tunnel (item N.1): 0 = no, 1 = yes. |
| `navigable_waterway_clearance_n2` | double | Minimum navigation vertical clearance above the tunnel or its protection system per the navigation permit, in feet; 0 if not under a navigable waterway (item N.2). |
| `tunnel_or_portal_island_protect` | bigint | tunnel_or_portal_island_protection_from_navigation_n3 |
| `number_of_bores_s1` | bigint | Number of bores in the tunnel (item S.1). |
| `tunnel_shape_s2` | bigint | Tunnel shape (item S.2): 1 = Oval, 2 = Horseshoe, 3 = Rectangular, 4 = Circular. |
| `portal_shapes_s3` | bigint | Portal shape (item S.3): 1 = Oval, 2 = Horseshoe, 3 = Rectangular, 4 = Circular, 5 = Other. |
| `ground_conditions_s4` | bigint | Ground conditions around the tunnel (item S.4): 1 = Soil, 2 = Rock, 3 = Mixed face. |
| `complex_s5` | bigint | Whether the tunnel is complex, i.e. has advanced or unique structural elements or functional systems (item S.5): 0 = not complex, 1 = complex. |
| `submitted_by` | varchar |  |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One worker asks the ArcGIS server for pages of GeoJSON with only the columns of the function, or with
all fields if their names are too long for a URL. It asks for one page, then for 2
and 4 at a time, until a page is not full and the server does not say that there is more. Features are parsed a few
MB at a time, because they take several times the memory of their text.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:bts` builds `bazel-bin/bts.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The functions are from [duckdb-opendata](https://github.com/am2222/duckdb-opendata), which is under the
[MIT license](../LICENSE-duckdb-opendata). The data:

| Source | License | Attribution |
| --- | --- | --- |
| [bts_airports](https://www.arcgis.com/home/item.html?id=1551114f78e34d8395fd77bf41cd8a80) | Public Domain (U.S. Government work) | Federal Aviation Administration, via U.S. DOT Bureau of Transportation Statistics, National Transportation Atlas Database (NTAD) |
| [bts_alt_fuel_corridors](https://www.arcgis.com/home/item.html?id=aa7e5a20c7ab4faf9958f708b0d2b452) | Public Domain (U.S. Government work) | Federal Highway Administration, Alternative Fuel Corridors, via U.S. DOT Bureau of Transportation Statistics, National Transportation Atlas Database (NTAD) |
| [bts_amtrak_stations](https://www.arcgis.com/home/item.html?id=1ed62a9f46304679aaa396bed4c8565a) | Public Domain (U.S. Government work) | U.S. DOT Bureau of Transportation Statistics, National Transportation Atlas Database (NTAD) |
| [bts_bridges](https://www.arcgis.com/home/item.html?id=bd1b6ee967134ea68fac351cef461b5e) | Public Domain (U.S. Government work) | Federal Highway Administration, National Bridge Inventory, via U.S. DOT Bureau of Transportation Statistics, National Transportation Atlas Database (NTAD) |
| [bts_fatal_crashes](https://www.arcgis.com/home/item.html?id=22df8ec22d654a8dace27e13f9e053fd) | Public Domain (U.S. Government work) | National Highway Traffic Safety Administration, Fatality Analysis Reporting System (FARS), via U.S. DOT Bureau of Transportation Statistics, National Transportation Atlas Database (NTAD) |
| [bts_grade_crossings](https://www.arcgis.com/home/item.html?id=f51a402931a04fe890a568ef88fb81a6) | Public Domain (U.S. Government work) | Federal Railroad Administration, Highway-Rail Crossing Inventory, via U.S. DOT Bureau of Transportation Statistics, National Transportation Atlas Database (NTAD) |
| [bts_rail_lines](https://www.arcgis.com/home/item.html?id=e143f436d4774402aa8cca1e663b1d24) | Public Domain (U.S. Government work) | Federal Railroad Administration, North American Rail Network, via U.S. DOT Bureau of Transportation Statistics, National Transportation Atlas Database (NTAD) |
| [bts_transit_stops](https://www.arcgis.com/home/item.html?id=959b4adc3ff94bc6a46f2c1d515d09aa) | CC-BY-3.0-US | Transit agencies' GTFS feeds, National Transit Map, via U.S. DOT Bureau of Transportation Statistics, National Transportation Atlas Database (NTAD) |
| [bts_truck_parking](https://www.arcgis.com/home/item.html?id=fff36e0c37c748a5a1773b5784d4d9a5) | Public Domain (U.S. Government work) | U.S. DOT Bureau of Transportation Statistics, National Transportation Atlas Database (NTAD) |
| [bts_tunnels](https://www.arcgis.com/home/item.html?id=77879ddb06eb49d4a4a57298177bcd87) | Public Domain (U.S. Government work) | Federal Highway Administration, National Tunnel Inventory, via U.S. DOT Bureau of Transportation Statistics, National Transportation Atlas Database (NTAD) |
