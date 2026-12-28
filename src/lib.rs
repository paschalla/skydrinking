pub mod data;
pub mod engine;
pub mod geo;

use std::cell::RefCell;
use std::slice;

use engine::{
    bootstrap_payload, compute_flight_frame, decode_nws_observation, parse_adsb_lol_callsign,
    parse_opensky_states, sanitize_callsign, step_ambient_traffic, FlightTickRequest,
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
    use super::data::{AIRPORT_IAD, AIRPORT_PHX, SCHEDULE};
    use super::engine::{
        bootstrap_payload, compute_flight_frame, decode_nws_observation, parse_adsb_lol_callsign,
        parse_opensky_states, sanitize_callsign, step_ambient_traffic, FlightTickRequest,
        LiveAdsbData,
    };
    use super::geo::{
        build_vertical_profile_svg, compute_bearing, haversine_miles, route_cum_miles,
        sample_route_at, sample_vertical_profile, total_route_miles,
    };

    #[test]
    fn test_geodesic_phx_iad() {
        let d = haversine_miles(AIRPORT_PHX.lat, AIRPORT_PHX.lon, AIRPORT_IAD.lat, AIRPORT_IAD.lon);
        assert!(d > 1900.0 && d < 2050.0, "unexpected PHX->IAD distance: {d}");
        let b = compute_bearing(AIRPORT_PHX.lat, AIRPORT_PHX.lon, AIRPORT_IAD.lat, AIRPORT_IAD.lon);
        assert!(b > 60.0 && b < 90.0, "unexpected PHX->IAD bearing: {b}");
    }

    #[test]
    fn test_route_cum_miles_and_clamping() {
        let cum = route_cum_miles();
        assert_eq!(cum.len(), 15);
        assert_eq!(cum[0], 0.0);
        for i in 1..cum.len() {
            assert!(cum[i] > cum[i - 1], "route cumulative miles must strictly increase");
        }
        let s0 = sample_route_at(-0.5);
        let s1 = sample_route_at(1.5);
        assert!((s0.lat - AIRPORT_PHX.lat).abs() < 1e-6);
        assert!((s1.lat - AIRPORT_IAD.lat).abs() < 1e-6);
        assert!((s0.dist_rem - total_route_miles()).abs() < 1e-6);
        assert_eq!(s1.dist_rem, 0.0);
    }

    #[test]
    fn test_vertical_profile_and_svg() {
        let g = sample_vertical_profile(0.0, false);
        assert_eq!(g.alt, AIRPORT_PHX.elev_ft);
        assert_eq!(g.gs_kt, 0.0);

        let taxi = sample_vertical_profile(0.0, true);
        assert_eq!(taxi.gs_kt, 16.0);

        let climb = sample_vertical_profile(0.05, false);
        assert!(climb.alt > AIRPORT_PHX.elev_ft && climb.alt < 29000.0);
        assert!(climb.vs_text.contains("Climbing"));

        let cruise = sample_vertical_profile(0.5, false);
        assert_eq!(cruise.alt, 29000.0);
        assert_eq!(cruise.gs_kt, 468.0);

        let desc = sample_vertical_profile(0.92, false);
        assert!(desc.alt > AIRPORT_IAD.elev_ft && desc.alt < 29000.0);
        assert!(desc.vs_text.contains("Descending"));

        let arr = sample_vertical_profile(1.0, false);
        assert_eq!(arr.alt, AIRPORT_IAD.elev_ft);

        let svg = build_vertical_profile_svg(0.5);
        assert!(svg.d_line.starts_with('M'));
        assert!(svg.d_area.ends_with('Z'));
        assert!(svg.d_flown.starts_with('M'));
        assert!((svg.dot_x - 180.0).abs() < 0.2);
        assert!(svg.dot_y >= 0.0 && svg.dot_y <= 80.0);
    }

    #[test]
    fn test_compute_flight_frame_modes() {
        let pre = compute_flight_frame(&FlightTickRequest {
            now_ms: SCHEDULE.gate_dep_ms - 600_000.0,
            is_scrubbing: false,
            is_playing_sim: false,
            scrub_fraction: 0.0,
            leg: "outbound".to_string(),
            callsign: "UAL1017".to_string(),
            live_adsb: None,
            live_source: None,
        });
        assert_eq!(pre.f, 0.0);
        assert_eq!(pre.feed_badge_mode, "schedule");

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
        assert!(mid.drink_status.contains("PEAK SKYDRINKING"));

        let scrub = compute_flight_frame(&FlightTickRequest {
            now_ms: SCHEDULE.takeoff_ms,
            is_scrubbing: true,
            is_playing_sim: false,
            scrub_fraction: 1.0,
            leg: "outbound".to_string(),
            callsign: "UAL1017".to_string(),
            live_adsb: None,
            live_source: None,
        });
        assert_eq!(scrub.alt_display, "313 ft");
        assert_eq!(scrub.feed_badge_mode, "preview");

        let live = compute_flight_frame(&FlightTickRequest {
            now_ms: SCHEDULE.takeoff_ms,
            is_scrubbing: false,
            is_playing_sim: false,
            scrub_fraction: 0.0,
            leg: "outbound".to_string(),
            callsign: "UAL1017".to_string(),
            live_adsb: Some(LiveAdsbData {
                lat: 36.15,
                lon: -95.90,
                alt_ft: 29000.0,
                on_ground: false,
                gs_kt: 470.0,
                track: 78.0,
                vrate: 0,
                squawk: Some("1234".to_string()),
                hex: Some("a1b2c3".to_string()),
            }),
            live_source: Some("opensky".to_string()),
        });
        assert!(live.use_live);
        assert_eq!(live.feed_badge_mode, "live");
        assert_eq!(live.transponder_text, "1234 / A1B2C3");
    }

    #[test]
    fn test_nws_and_adsb_parsers() {
        let vfr = r#"{"properties":{"temperature":{"value":20},"windSpeed":{"value":18.52},"windDirection":{"value":270},"visibility":{"value":16093.4},"barometricPressure":{"value":101325},"textDescription":"Sunny"}}"#;
        let w = decode_nws_observation(vfr).unwrap();
        assert_eq!(w.cat, "VFR");
        assert!(w.temp_display.contains("68°F"));
        assert_eq!(w.wind_display, "270° @ 10kt");

        let lifr = r#"{"properties":{"visibility":{"value":800}}}"#;
        assert_eq!(decode_nws_observation(lifr).unwrap().cat, "LIFR");
        let ifr = r#"{"properties":{"visibility":{"value":3200}}}"#;
        assert_eq!(decode_nws_observation(ifr).unwrap().cat, "IFR");
        let mvfr = r#"{"properties":{"visibility":{"value":6400}}}"#;
        assert_eq!(decode_nws_observation(mvfr).unwrap().cat, "MVFR");

        let adsb_gnd = r#"{"ac":[{"lat":33.43,"lon":-112.01,"alt_baro":"ground","gs":12,"track":90,"hex":"abc123"}]}"#;
        let gnd = parse_adsb_lol_callsign(adsb_gnd, 72.0).unwrap();
        assert!(gnd.on_ground);
        assert_eq!(gnd.alt_ft, 0.0);

        let adsb_air = r#"{"ac":[{"lat":36.15,"lon":-95.9,"alt_baro":29000,"gs":468,"track":77,"baro_rate":128,"squawk":"4321","hex":"def456"}]}"#;
        let air = parse_adsb_lol_callsign(adsb_air, 72.0).unwrap();
        assert!(!air.on_ground);
        assert_eq!(air.alt_ft, 29000.0);

        let opensky = r#"{"states":[["a1b2c3","UAL1017 ", "USA", 0, 0, -95.9, 36.15, 8839.2, false, 240.0, 79.0, 0.0, null, null, "5544"]]}"#;
        let os = parse_opensky_states(opensky, "ual1017", 72.0).unwrap();
        assert_eq!(os.hex.as_deref(), Some("a1b2c3"));
        assert!((os.alt_ft - 29000.0).abs() < 5.0);
        assert_eq!(os.squawk.as_deref(), Some("5544"));
    }

    #[test]
    fn test_traffic_callsign_and_bootstrap() {
        assert_eq!(sanitize_callsign(" dal-42! toolong "), "DAL42TOOLO");
        let traffic = step_ambient_traffic(0.05);
        assert_eq!(traffic.len(), 8);

        let boot = bootstrap_payload();
        assert_eq!(boot.themes.len(), 5);
        assert_eq!(boot.route_waypoints.len(), 15);
        assert_eq!(boot.route_landmarks.len(), 10);
        assert_eq!(boot.pa_announcements.len(), 6);
        assert_eq!(boot.us_state_labels.len(), 32);
        assert_eq!(boot.us_aviation_hubs.len(), 15);
    }
}
