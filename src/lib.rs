pub mod airports;
pub mod data;
pub mod engine;
pub mod geo;

use std::cell::RefCell;
use std::slice;

use engine::{
    bootstrap_payload, compute_flight_frame, decode_nws_observation, parse_adsb_lol_callsign,
    parse_opensky_states, sanitize_callsign, search_airports_owned, set_active_trip,
    step_ambient_traffic, FlightTickRequest, TripRequest,
};

thread_local! {
    static OUT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn store_json<T: serde::Serialize>(val: &T) -> usize {
    let bytes = serde_json::to_vec(val).unwrap_or_else(|_| b"null".to_vec());
    let len = bytes.len();
    OUT_BUF.with(|buf| {
        *buf.borrow_mut() = bytes;
    });
    len
}

fn read_utf8<'a>(ptr: *const u8, len: usize) -> &'a str {
    if ptr.is_null() || len == 0 {
        return "";
    }
    // Safety: caller allocated buffer with wasm_alloc and wrote valid UTF-8 bytes of length `len`.
    let bytes = unsafe { slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes).unwrap_or("")
}

#[no_mangle]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[no_mangle]
pub extern "C" fn wasm_dealloc(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    // Safety: pointer was returned by wasm_alloc with capacity `len`.
    unsafe {
        let _ = Vec::from_raw_parts(ptr, 0, len);
    }
}

#[no_mangle]
pub extern "C" fn wasm_result_ptr() -> *const u8 {
    OUT_BUF.with(|buf| buf.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn wasm_result_len() -> usize {
    OUT_BUF.with(|buf| buf.borrow().len())
}

#[no_mangle]
pub extern "C" fn wasm_bootstrap_json() -> usize {
    store_json(&bootstrap_payload())
}

#[no_mangle]
pub extern "C" fn wasm_set_trip(req_ptr: *const u8, req_len: usize) -> usize {
    let raw = read_utf8(req_ptr, req_len);
    let req: TripRequest = serde_json::from_str(raw).unwrap_or_default();
    store_json(&set_active_trip(&req))
}

#[no_mangle]
pub extern "C" fn wasm_search_airports(q_ptr: *const u8, q_len: usize) -> usize {
    let raw = read_utf8(q_ptr, q_len);
    store_json(&search_airports_owned(raw, 12))
}

#[no_mangle]
pub extern "C" fn wasm_compute_frame(req_ptr: *const u8, req_len: usize) -> usize {
    let raw = read_utf8(req_ptr, req_len);
    let req: FlightTickRequest = match serde_json::from_str(raw) {
        Ok(r) => r,
        Err(_) => {
            return store_json(&serde_json::json!({ "error": "invalid FlightTickRequest" }));
        }
    };
    store_json(&compute_flight_frame(&req))
}

#[no_mangle]
pub extern "C" fn wasm_decode_nws(json_ptr: *const u8, json_len: usize) -> usize {
    let raw = read_utf8(json_ptr, json_len);
    match decode_nws_observation(raw) {
        Ok(w) => store_json(&w),
        Err(err) => store_json(&serde_json::json!({ "error": err })),
    }
}

#[no_mangle]
pub extern "C" fn wasm_parse_adsb_lol(
    json_ptr: *const u8,
    json_len: usize,
    fallback_hdg: f64,
) -> usize {
    let raw = read_utf8(json_ptr, json_len);
    store_json(&parse_adsb_lol_callsign(raw, fallback_hdg))
}

#[no_mangle]
pub extern "C" fn wasm_parse_opensky(
    json_ptr: *const u8,
    json_len: usize,
    cs_ptr: *const u8,
    cs_len: usize,
    fallback_hdg: f64,
) -> usize {
    let raw = read_utf8(json_ptr, json_len);
    let cs = read_utf8(cs_ptr, cs_len);
    store_json(&parse_opensky_states(raw, cs, fallback_hdg))
}

#[no_mangle]
pub extern "C" fn wasm_step_ambient_traffic(phase: f64) -> usize {
    store_json(&step_ambient_traffic(phase))
}

#[no_mangle]
pub extern "C" fn wasm_sanitize_callsign(raw_ptr: *const u8, raw_len: usize) -> usize {
    let raw = read_utf8(raw_ptr, raw_len);
    store_json(&sanitize_callsign(raw))
}

#[cfg(test)]
mod tests {
    use super::airports::{lookup_airport, search_airports, AIRPORTS_CATALOG};
    use super::data::{AIRPORT_IAD, AIRPORT_PHX, SCHEDULE};
    use super::engine::{
        bootstrap_payload, compute_flight_frame, decode_nws_observation, parse_adsb_lol_callsign,
        parse_opensky_states, sanitize_callsign, set_active_trip, step_ambient_traffic,
        FlightTickRequest, LiveAdsbData, TripRequest,
    };
    use super::geo::{
        build_vertical_profile_svg_for, compute_bearing, default_waypoints, great_circle_points,
        haversine_miles, route_cum_miles_for, sample_route_for, sample_vertical_profile_for,
        total_route_miles,
    };

    #[test]
    fn test_geodesic_and_great_circle() {
        let d = haversine_miles(AIRPORT_PHX.lat, AIRPORT_PHX.lon, AIRPORT_IAD.lat, AIRPORT_IAD.lon);
        assert!(d > 1900.0 && d < 2050.0, "unexpected PHX->IAD distance: {d}");
        let b = compute_bearing(AIRPORT_PHX.lat, AIRPORT_PHX.lon, AIRPORT_IAD.lat, AIRPORT_IAD.lon);
        assert!(b > 60.0 && b < 90.0, "unexpected PHX->IAD bearing: {b}");

        let gc = great_circle_points(33.9416, -118.4085, 40.6413, -73.7781, 14);
        assert_eq!(gc.len(), 15);
        assert!((gc[0].0 - 33.9416).abs() < 1e-4);
        assert!((gc[14].0 - 40.6413).abs() < 1e-4);
    }

    #[test]
    fn test_airport_catalog_and_search() {
        assert!(AIRPORTS_CATALOG.len() >= 100);
        assert_eq!(lookup_airport("phx").unwrap().icao, "KPHX");
        assert_eq!(lookup_airport("KJFK").unwrap().iata, "JFK");
        let hits = search_airports("dulles", 5);
        assert!(!hits.is_empty());
        assert_eq!(hits[0].iata, "IAD");
    }

    #[test]
    fn test_custom_trip_great_circle_and_default_parity() {
        let def = set_active_trip(&TripRequest::default());
        assert!(def.is_default);
        assert_eq!(def.flight, "UAL1017");
        assert_eq!(def.origin.iata, "PHX");
        assert_eq!(def.destination.iata, "IAD");
        assert_eq!(def.waypoints.len(), 15);

        let custom = set_active_trip(&TripRequest {
            flight: Some("dal-42".to_string()),
            from: Some("LAX".to_string()),
            to: Some("JFK".to_string()),
            now_ms: Some(1_798_500_000_000.0),
            ..TripRequest::default()
        });
        assert!(!custom.is_default);
        assert_eq!(custom.flight, "DAL42");
        assert_eq!(custom.origin.iata, "LAX");
        assert_eq!(custom.destination.iata, "JFK");
        assert_eq!(custom.waypoints.len(), 15);
        assert_eq!(custom.cruise_alt_ft, 35000.0);
        assert!(custom.total_miles > 2400 && custom.total_miles < 2550);
        assert!(!custom.landmarks.is_empty());
        assert_eq!(custom.ambient_traffic.len(), 8);
        assert!(custom.query_string.contains("flight=DAL42"));

        // Restore default for subsequent tests
        let _ = set_active_trip(&TripRequest::default());
    }

    #[test]
    fn test_route_cum_miles_and_clamping() {
        let wps = default_waypoints();
        let cum = route_cum_miles_for(&wps);
        assert_eq!(cum.len(), 15);
        assert_eq!(cum[0], 0.0);
        for i in 1..cum.len() {
            assert!(cum[i] > cum[i - 1], "route cumulative miles must strictly increase");
        }
        let s0 = sample_route_for(&wps, -0.5);
        let s1 = sample_route_for(&wps, 1.5);
        assert!((s0.lat - AIRPORT_PHX.lat).abs() < 1e-6);
        assert!((s1.lat - AIRPORT_IAD.lat).abs() < 1e-6);
        assert!((s0.dist_rem - total_route_miles()).abs() < 1e-6);
        assert_eq!(s1.dist_rem, 0.0);
    }

    #[test]
    fn test_vertical_profile_and_svg() {
        let g = sample_vertical_profile_for(0.0, false, 1135.0, 313.0, 29000.0, 468.0, "PHX", "IAD", "E9", "D24");
        assert_eq!(g.alt, 1135.0);
        assert_eq!(g.gs_kt, 0.0);

        let climb = sample_vertical_profile_for(0.05, false, 1135.0, 313.0, 29000.0, 468.0, "PHX", "IAD", "E9", "D24");
        assert!(climb.vs_text.contains("Climbing"));

        let cruise = sample_vertical_profile_for(0.5, false, 1135.0, 313.0, 29000.0, 468.0, "PHX", "IAD", "E9", "D24");
        assert_eq!(cruise.alt, 29000.0);

        let svg = build_vertical_profile_svg_for(0.5, 1135.0, 313.0, 29000.0);
        assert!(svg.d_line.starts_with('M'));
        assert!(svg.d_area.ends_with('Z'));
        assert!((svg.dot_x - 180.0).abs() < 0.2);
    }

    #[test]
    fn test_compute_flight_frame_and_live_adsb() {
        let _ = set_active_trip(&TripRequest::default());
        let mid = compute_flight_frame(&FlightTickRequest {
            now_ms: SCHEDULE.takeoff_ms + (SCHEDULE.landing_ms - SCHEDULE.takeoff_ms) * 0.5,
            is_scrubbing: false,
            is_playing_sim: false,
            scrub_fraction: 0.0,
            leg: "outbound".to_string(),
            callsign: "UAL1017".to_string(),
            live_adsb: None,
            live_source: None,
        });
        assert_eq!(mid.alt_display, "29,000 ft");
        assert_eq!(mid.phase_key, "cruise");
        assert!(mid.pa_announcement.contains("UAL1017"));

        let real_payload = r#"{"ac":[{"hex":"a445ec","flight":"UAL1017 ","r":"N37462","t":"B739","alt_baro":35000,"gs":556.5,"track":87.63,"baro_rate":0,"squawk":"1552","lat":36.608214,"lon":-85.357458}]}"#;
        let parsed = parse_adsb_lol_callsign(real_payload, 72.0).unwrap();
        assert_eq!(parsed.reg.as_deref(), Some("N37462"));
        assert_eq!(parsed.ac_type.as_deref(), Some("B739"));
        assert_eq!(parsed.alt_ft, 35000.0);

        let live = compute_flight_frame(&FlightTickRequest {
            now_ms: SCHEDULE.takeoff_ms,
            is_scrubbing: false,
            is_playing_sim: false,
            scrub_fraction: 0.0,
            leg: "outbound".to_string(),
            callsign: "UAL1017".to_string(),
            live_adsb: Some(LiveAdsbData { ..parsed }),
            live_source: Some("adsb.lol".to_string()),
        });
        assert!(live.use_live);
        assert_eq!(live.phase_key, "live_air");
        assert_eq!(live.live_reg.as_deref(), Some("N37462"));
        assert_eq!(live.live_type.as_deref(), Some("B739"));
    }

    #[test]
    fn test_nws_opensky_and_bootstrap() {
        let vfr = r#"{"properties":{"temperature":{"value":20},"windSpeed":{"value":18.52},"windDirection":{"value":270},"visibility":{"value":16093.4},"barometricPressure":{"value":101325},"textDescription":"Sunny"}}"#;
        let w = decode_nws_observation(vfr).unwrap();
        assert_eq!(w.cat, "VFR");
        assert!(w.temp_display.contains("68°F"));

        let opensky = r#"{"states":[["a1b2c3","UAL1017 ", "USA", 0, 0, -95.9, 36.15, 8839.2, false, 240.0, 79.0, 0.0, null, null, "5544"]]}"#;
        let os = parse_opensky_states(opensky, "ual1017", 72.0).unwrap();
        assert!((os.alt_ft - 29000.0).abs() < 5.0);

        assert_eq!(sanitize_callsign(" dal-42! toolong "), "DAL42TOOLO");
        assert_eq!(step_ambient_traffic(0.05).len(), 8);

        let boot = bootstrap_payload();
        assert_eq!(boot.themes.len(), 5);
        assert!(boot.airports.len() >= 100);
        assert_eq!(boot.pa_announcements.len(), 6);
        assert_eq!(boot.us_state_labels.len(), 32);
    }
}
