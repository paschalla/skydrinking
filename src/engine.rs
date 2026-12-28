use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::data::{
    Airport, AmbientTraffic, Landmark, MapLabel, Schedule, Theme, Waypoint, AIRPORT_IAD,
    AIRPORT_PHX, AMBIENT_TRAFFIC, PA_ANNOUNCEMENTS, ROUTE_LANDMARKS, ROUTE_WAYPOINTS, SCHEDULE,
    THEMES, US_AVIATION_HUBS, US_COASTLINE_POLY, US_STATE_BORDERS, US_STATE_LABELS, US_WATER_POLYS,
};
use crate::geo::{
    build_vertical_profile_svg, find_nearest_region, format_commas, haversine_miles,
    sample_route_at, sample_vertical_profile, total_route_miles, VerticalProfileSvg,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LiveAdsbData {
    pub lat: f64,
    pub lon: f64,
    #[serde(rename = "altFt")]
    pub alt_ft: f64,
    #[serde(rename = "onGround")]
    pub on_ground: bool,
    #[serde(rename = "gsKt")]
    pub gs_kt: f64,
    pub track: f64,
    pub vrate: i64,
    pub squawk: Option<String>,
    pub hex: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FlightTickRequest {
    #[serde(rename = "nowMs")]
    pub now_ms: f64,
    #[serde(rename = "isScrubbing")]
    pub is_scrubbing: bool,
    #[serde(rename = "isPlayingSim")]
    pub is_playing_sim: bool,
    #[serde(rename = "scrubFraction")]
    pub scrub_fraction: f64,
    pub leg: String,
    pub callsign: String,
    #[serde(rename = "liveAdsb")]
    pub live_adsb: Option<LiveAdsbData>,
    #[serde(rename = "liveSource")]
    pub live_source: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct NextLandmarkInfo {
    pub id: String,
    pub name: String,
    pub emoji: String,
    pub side: String,
    pub vibe: String,
    #[serde(rename = "distMi")]
    pub dist_mi: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct JourneyStep {
    pub title: String,
    pub time: String,
    pub done: bool,
    pub active: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct FlightFrame {
    pub f: f64,
    #[serde(rename = "effectiveF")]
    pub effective_f: f64,
    #[serde(rename = "useLive")]
    pub use_live: bool,
    #[serde(rename = "scrubberValue")]
    pub scrubber_value: i64,
    #[serde(rename = "phaseLabel")]
    pub phase_label: String,
    #[serde(rename = "scrubLabel")]
    pub scrub_label: String,
    #[serde(rename = "hudElapsed")]
    pub hud_elapsed: String,
    #[serde(rename = "hudEta")]
    pub hud_eta: String,
    pub lat: f64,
    pub lon: f64,
    pub hdg: f64,
    #[serde(rename = "altFt")]
    pub alt_ft: f64,
    #[serde(rename = "altDisplay")]
    pub alt_display: String,
    #[serde(rename = "altSub")]
    pub alt_sub: String,
    #[serde(rename = "gsKt")]
    pub gs_kt: f64,
    #[serde(rename = "gsMph")]
    pub gs_mph: i64,
    #[serde(rename = "speedDisplay")]
    pub speed_display: String,
    #[serde(rename = "speedSub")]
    pub speed_sub: String,
    #[serde(rename = "headingDisplay")]
    pub heading_display: String,
    #[serde(rename = "coordsDisplay")]
    pub coords_display: String,
    #[serde(rename = "distRemMi")]
    pub dist_rem_mi: f64,
    #[serde(rename = "distFlownMi")]
    pub dist_flown_mi: f64,
    #[serde(rename = "distRemDisplay")]
    pub dist_rem_display: String,
    #[serde(rename = "distFlownDisplay")]
    pub dist_flown_display: String,
    #[serde(rename = "vsText")]
    pub vs_text: String,
    #[serde(rename = "regionText")]
    pub region_text: String,
    #[serde(rename = "tagText")]
    pub tag_text: String,
    #[serde(rename = "iconMode")]
    pub icon_mode: String,
    #[serde(rename = "feedBadgeMode")]
    pub feed_badge_mode: String,
    #[serde(rename = "feedBadgeText")]
    pub feed_badge_text: String,
    #[serde(rename = "transponderText")]
    pub transponder_text: String,
    #[serde(rename = "flownCoords")]
    pub flown_coords: Vec<[f64; 2]>,
    #[serde(rename = "verticalSvg")]
    pub vertical_svg: VerticalProfileSvg,
    #[serde(rename = "drinkStatus")]
    pub drink_status: String,
    #[serde(rename = "nextLandmark")]
    pub next_landmark: NextLandmarkInfo,
    #[serde(rename = "journeyPercent")]
    pub journey_percent: i64,
    #[serde(rename = "journeySteps")]
    pub journey_steps: Vec<JourneyStep>,
    #[serde(rename = "shareStatusText")]
    pub share_status_text: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct DecodedWeather {
    #[serde(rename = "tempDisplay")]
    pub temp_display: String,
    #[serde(rename = "windDisplay")]
    pub wind_display: String,
    #[serde(rename = "baroDisplay")]
    pub baro_display: String,
    pub condition: String,
    pub cat: String,
    #[serde(rename = "catClass")]
    pub cat_class: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TrafficPoint {
    pub cs: String,
    #[serde(rename = "type")]
    pub ac_type: String,
    pub hub: String,
    pub status: String,
    pub lat: f64,
    pub lon: f64,
    pub alt: i64,
    pub gs: i64,
    pub hdg: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct EngineInfo {
    pub name: &'static str,
    pub lang: &'static str,
    pub version: &'static str,
    #[serde(rename = "totalRouteMiles")]
    pub total_route_miles: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct AirportsPayload {
    #[serde(rename = "PHX")]
    pub phx: Airport,
    #[serde(rename = "IAD")]
    pub iad: Airport,
}

#[derive(Clone, Debug, Serialize)]
pub struct BootstrapPayload {
    pub engine: EngineInfo,
    pub themes: Vec<Theme>,
    pub airports: AirportsPayload,
    pub schedule: Schedule,
    #[serde(rename = "routeWaypoints")]
    pub route_waypoints: Vec<Waypoint>,
    #[serde(rename = "routeLandmarks")]
    pub route_landmarks: Vec<Landmark>,
    #[serde(rename = "ambientTraffic")]
    pub ambient_traffic: Vec<AmbientTraffic>,
    #[serde(rename = "paAnnouncements")]
    pub pa_announcements: Vec<&'static str>,
    #[serde(rename = "usCoastlinePoly")]
    pub us_coastline_poly: &'static [[f64; 2]],
    #[serde(rename = "usWaterPolys")]
    pub us_water_polys: &'static [&'static [[f64; 2]]],
    #[serde(rename = "usStateBorders")]
    pub us_state_borders: &'static [&'static [[f64; 2]]],
    #[serde(rename = "usStateLabels")]
    pub us_state_labels: &'static [MapLabel],
    #[serde(rename = "usAviationHubs")]
    pub us_aviation_hubs: &'static [MapLabel],
}

pub fn format_duration(ms: f64) -> String {
    let total_mins = (ms / 60000.0).round().max(0.0) as i64;
    let hrs = total_mins / 60;
    let mins = total_mins % 60;
    if hrs > 0 {
        format!("{hrs}h {mins}m")
    } else {
        format!("{mins}m")
    }
}

pub fn sanitize_callsign(raw: &str) -> String {
    raw.trim()
        .to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(10)
        .collect()
}

pub fn bootstrap_payload() -> BootstrapPayload {
    BootstrapPayload {
        engine: EngineInfo {
            name: "skydrinking-core",
            lang: "Rust/WASM",
            version: env!("CARGO_PKG_VERSION"),
            total_route_miles: total_route_miles(),
        },
        themes: THEMES.to_vec(),
        airports: AirportsPayload {
            phx: AIRPORT_PHX.clone(),
            iad: AIRPORT_IAD.clone(),
        },
        schedule: SCHEDULE.clone(),
        route_waypoints: ROUTE_WAYPOINTS.to_vec(),
        route_landmarks: ROUTE_LANDMARKS.to_vec(),
        ambient_traffic: AMBIENT_TRAFFIC.to_vec(),
        pa_announcements: PA_ANNOUNCEMENTS.to_vec(),
        us_coastline_poly: US_COASTLINE_POLY,
        us_water_polys: US_WATER_POLYS,
        us_state_borders: US_STATE_BORDERS,
        us_state_labels: US_STATE_LABELS,
        us_aviation_hubs: US_AVIATION_HUBS,
    }
}

pub fn compute_flight_frame(req: &FlightTickRequest) -> FlightFrame {
    let air_duration_ms = SCHEDULE.landing_ms - SCHEDULE.takeoff_ms;
    let now_ms = req.now_ms;
    let callsign = if req.callsign.trim().is_empty() {
        "UAL1017".to_string()
    } else {
        req.callsign.trim().to_uppercase()
    };

    let (f, mut phase_label, is_taxi, scrubber_value, scrub_label) =
        if req.is_scrubbing || req.is_playing_sim {
            let f = req.scrub_fraction.clamp(0.0, 1.0);
            let label = if f <= 0.0 {
                "Preview: At PHX Gate E9"
            } else if f >= 1.0 {
                "Preview: Arrived at IAD Gate D24"
            } else if f < 0.11 {
                "Preview: Climbout (BROAK1 SID)"
            } else if f > 0.85 {
                "Preview: Descent (GIBBZ6 Arrival)"
            } else {
                "Preview: Enroute Cruise (FL290)"
            };
            let pct = (f * 100.0).round() as i64;
            (
                f,
                label.to_string(),
                false,
                (f * 1000.0).round() as i64,
                format!("Preview Mode ({pct}%)"),
            )
        } else {
            let (f, label, taxi) = if now_ms < SCHEDULE.gate_dep_ms {
                (0.0, "Boarding / Prep at PHX Gate E9", false)
            } else if now_ms < SCHEDULE.takeoff_ms {
                (0.0, "Pushback & Taxiing for Takeoff (PHX)", true)
            } else if now_ms <= SCHEDULE.landing_ms {
                let f = ((now_ms - SCHEDULE.takeoff_ms) / air_duration_ms).clamp(0.0, 1.0);
                let label = if f < 0.11 {
                    "Climbing Out of Phoenix (BROAK1)"
                } else if f > 0.85 {
                    "Descending into Dulles (GIBBZ6)"
                } else {
                    "Cruising Enroute (FL290)"
                };
                (f, label, false)
            } else if now_ms < SCHEDULE.gate_arr_ms {
                (1.0, "Landed — Taxiing to IAD Gate D24", true)
            } else {
                (1.0, "Arrived at Washington Dulles (Gate D24)", false)
            };
            (
                f,
                label.to_string(),
                taxi,
                (f * 1000.0).round() as i64,
                "Real-Time Clock".to_string(),
            )
        };

    let sim_now_ms = if req.is_scrubbing || req.is_playing_sim {
        SCHEDULE.takeoff_ms + f * air_duration_ms
    } else {
        now_ms
    };

    let hud_elapsed = if sim_now_ms < SCHEDULE.takeoff_ms {
        format!("T-minus {}", format_duration(SCHEDULE.takeoff_ms - sim_now_ms))
    } else {
        format!(
            "Flown {}",
            format_duration((sim_now_ms - SCHEDULE.takeoff_ms).min(air_duration_ms))
        )
    };
    let hud_eta = if sim_now_ms < SCHEDULE.landing_ms {
        format!("ETA {}", format_duration(SCHEDULE.landing_ms - sim_now_ms))
    } else {
        "At Destination".to_string()
    };

    let use_live = req.live_adsb.is_some() && !req.is_scrubbing && !req.is_playing_sim;
    let live_source = req
        .live_source
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "adsb.lol".to_string());

    let (
        lat,
        lon,
        hdg,
        alt_ft,
        gs_kt,
        dist_rem_mi,
        dist_flown_mi,
        vs_text,
        region_text,
        tag_text,
        flown_coords,
        transponder_text,
        feed_badge_mode,
        feed_badge_text,
        icon_mode,
    ) = if let (true, Some(ac)) = (use_live, req.live_adsb.as_ref()) {
        let alt_ft = if ac.on_ground { 0.0 } else { ac.alt_ft };
        let dist_rem = haversine_miles(ac.lat, ac.lon, AIRPORT_IAD.lat, AIRPORT_IAD.lon);
        let dist_flown = haversine_miles(AIRPORT_PHX.lat, AIRPORT_PHX.lon, ac.lat, ac.lon);
        let vs_text = if ac.on_ground {
            "On Ground (ADS-B)".to_string()
        } else if ac.vrate != 0 {
            format!("{} {} fpm", if ac.vrate > 0 { "↗" } else { "↘" }, ac.vrate)
        } else {
            "Airborne (ADS-B)".to_string()
        };
        phase_label = if ac.on_ground {
            format!("On Ground ({live_source})")
        } else {
            format!("Live Transponder ({live_source})")
        };
        let region_text = find_nearest_region(ac.lat, ac.lon);
        let tag_text = if alt_ft > 0.0 {
            format!("{callsign} • FL{}", (alt_ft / 100.0).round() as i64)
        } else {
            format!("{callsign} • GND")
        };
        let squawk = ac.squawk.clone().unwrap_or_else(|| "----".to_string());
        let hex = ac
            .hex
            .clone()
            .unwrap_or_else(|| "------".to_string())
            .to_uppercase();
        (
            ac.lat,
            ac.lon,
            ac.track,
            alt_ft,
            ac.gs_kt,
            dist_rem,
            dist_flown,
            vs_text,
            region_text,
            tag_text,
            vec![[ac.lat, ac.lon]],
            format!("{squawk} / {hex}"),
            "live".to_string(),
            format!("LIVE ADS-B ({})", live_source.to_uppercase()),
            "live".to_string(),
        )
    } else {
        let sample = sample_route_at(f);
        let vert = sample_vertical_profile(f, is_taxi);
        let alt_tag = if vert.alt >= 10000.0 {
            format!("FL{}", (vert.alt / 100.0).round() as i64)
        } else {
            format!("{}ft", format_commas(vert.alt.round() as i64))
        };
        let (badge_mode, badge_text) = if req.is_scrubbing || req.is_playing_sim {
            ("preview", "TIME PREVIEW")
        } else if req.leg == "inbound" {
            ("inbound", "INBOUND TRACK")
        } else {
            ("schedule", "LIVE SCHEDULE")
        };
        let icon_mode = if req.leg == "inbound" {
            "inbound"
        } else {
            "schedule"
        };
        let transponder = if req.is_scrubbing {
            "Preview Sim"
        } else {
            "Waiting for ADS-B"
        };
        (
            sample.lat,
            sample.lon,
            sample.hdg,
            vert.alt,
            vert.gs_kt,
            sample.dist_rem,
            sample.dist_flown,
            vert.vs_text,
            format!("Near {} ({})", sample.region, sample.nearest_fix),
            format!("{callsign} • {alt_tag}"),
            sample.flown_coords,
            transponder.to_string(),
            badge_mode.to_string(),
            badge_text.to_string(),
            icon_mode.to_string(),
        )
    };

    let effective_f = if use_live {
        let denom = dist_flown_mi + dist_rem_mi;
        if denom > 0.0 {
            (dist_flown_mi / denom).clamp(0.0, 1.0)
        } else {
            0.0
        }
    } else {
        f
    };

    let vertical_svg = build_vertical_profile_svg(effective_f);
    let gs_mph = (gs_kt * 1.15078).round() as i64;
    let alt_display = format!("{} ft", format_commas(alt_ft.round() as i64));
    let alt_sub = if alt_ft >= 18000.0 {
        format!("FL{} • Pressure Alt", (alt_ft / 100.0).round() as i64)
    } else {
        "MSL Elevation".to_string()
    };
    let speed_display = format!("{gs_mph} mph");
    let speed_sub = format!("{} kts groundspeed", gs_kt.round() as i64);
    let heading_display = format!("{:03}°", hdg.round() as i64);
    let coords_display = format!("{lat:.3}°N, {:.3}°W", lon.abs());
    let dist_rem_display = format!("{} mi", format_commas(dist_rem_mi.round() as i64));
    let dist_flown_display = format!("{} mi flown", format_commas(dist_flown_mi.round() as i64));

    let drink_status = if effective_f > 0.0 && effective_f < 0.08 {
        "CLIMBOUT • TRAY TABLES UP"
    } else if (0.08..0.45).contains(&effective_f) {
        "FIRST POUR SERVICE 🍸"
    } else if (0.45..0.85).contains(&effective_f) {
        "PEAK SKYDRINKING (FL290) 🥂"
    } else if effective_f >= 0.85 && effective_f < 1.0 {
        "FINAL CALL • COLLECTING CUPS"
    } else if effective_f >= 1.0 {
        "LANDED • POST-FLIGHT VICTORY"
    } else {
        "PRE-FLIGHT AIRPORT BAR"
    }
    .to_string();

    let next_lm = ROUTE_LANDMARKS
        .iter()
        .find(|lm| lm.f >= effective_f - 0.015)
        .unwrap_or(&ROUTE_LANDMARKS[ROUTE_LANDMARKS.len() - 1]);
    let dist_to_lm = haversine_miles(lat, lon, next_lm.lat, next_lm.lon).round() as i64;
    let next_landmark = NextLandmarkInfo {
        id: next_lm.id.to_string(),
        name: next_lm.name.to_string(),
        emoji: next_lm.emoji.to_string(),
        side: next_lm.side.to_string(),
        vibe: next_lm.vibe.to_string(),
        dist_mi: dist_to_lm,
    };

    let journey_percent = (effective_f * 100.0).round() as i64;
    let journey_steps = vec![
        JourneyStep {
            title: "Inbound Aircraft Arrival (UAL709)".to_string(),
            time: "Est ~1:50 PM MST • PHX Gate E9".to_string(),
            done: sim_now_ms >= SCHEDULE.inbound_arr_ms,
            active: sim_now_ms < SCHEDULE.gate_dep_ms
                && sim_now_ms >= SCHEDULE.inbound_arr_ms - 3_600_000.0,
        },
        JourneyStep {
            title: "Boarding & Pushback from PHX".to_string(),
            time: "2:35 PM MST (4:35 PM EST) • Gate E9".to_string(),
            done: sim_now_ms >= SCHEDULE.takeoff_ms,
            active: sim_now_ms >= SCHEDULE.gate_dep_ms && sim_now_ms < SCHEDULE.takeoff_ms,
        },
        JourneyStep {
            title: "Wheels Up & Climbout (BROAK1 SID)".to_string(),
            time: "2:45 PM MST (4:45 PM EST)".to_string(),
            done: effective_f >= 0.11,
            active: sim_now_ms >= SCHEDULE.takeoff_ms && effective_f < 0.11,
        },
        JourneyStep {
            title: "Cross-Country Cruise at 29,000 ft".to_string(),
            time: "AZ → NM → TX → OK → MO → IL → KY → WV".to_string(),
            done: effective_f >= 0.85,
            active: (0.11..0.85).contains(&effective_f),
        },
        JourneyStep {
            title: "GIBBZ6 Descent into Northern VA".to_string(),
            time: "~8:00 PM EST • Approaching Dulles".to_string(),
            done: effective_f >= 1.0,
            active: effective_f >= 0.85 && effective_f < 1.0,
        },
        JourneyStep {
            title: "Touchdown & Arrival at IAD Gate D24".to_string(),
            time: "8:32 PM EST land / 8:47 PM EST gate".to_string(),
            done: sim_now_ms >= SCHEDULE.gate_arr_ms,
            active: effective_f >= 1.0 && sim_now_ms < SCHEDULE.gate_arr_ms,
        },
    ];

    let share_status_text = format!(
        "🍸✈️ get in nerd, we're skydrinking. [{callsign}] {region_text} | Alt: {alt_display} | Speed: {speed_display} | {hud_eta} | Next View: {} {}",
        next_landmark.emoji, next_landmark.name
    );

    FlightFrame {
        f,
        effective_f,
        use_live,
        scrubber_value,
        phase_label,
        scrub_label,
        hud_elapsed,
        hud_eta,
        lat,
        lon,
        hdg,
        alt_ft,
        alt_display,
        alt_sub,
        gs_kt,
        gs_mph,
        speed_display,
        speed_sub,
        heading_display,
        coords_display,
        dist_rem_mi,
        dist_flown_mi,
        dist_rem_display,
        dist_flown_display,
        vs_text,
        region_text,
        tag_text,
        icon_mode,
        feed_badge_mode,
        feed_badge_text,
        transponder_text,
        flown_coords,
        vertical_svg,
        drink_status,
        next_landmark,
        journey_percent,
        journey_steps,
        share_status_text,
    }
}

pub fn decode_nws_observation(raw_json: &str) -> Result<DecodedWeather, String> {
    let val: Value = serde_json::from_str(raw_json).map_err(|e| format!("invalid json: {e}"))?;
    let p = val.get("properties").unwrap_or(&Value::Null);

    let temp_c = p
        .get("temperature")
        .and_then(|v| v.get("value"))
        .and_then(Value::as_f64);
    let temp_display = match temp_c {
        Some(c) => format!("{}°F ({}°C)", (c * 9.0 / 5.0 + 32.0).round() as i64, c.round() as i64),
        None => "N/A".to_string(),
    };

    let wind_kmh = p
        .get("windSpeed")
        .and_then(|v| v.get("value"))
        .and_then(Value::as_f64);
    let wind_kt = wind_kmh.map(|k| (k * 0.539957).round() as i64).unwrap_or(0);
    let wind_dir = match p
        .get("windDirection")
        .and_then(|v| v.get("value"))
        .and_then(Value::as_f64)
    {
        Some(d) => format!("{:03}°", d.round() as i64),
        None => "VRB".to_string(),
    };
    let wind_display = if wind_kt > 0 {
        format!("{wind_dir} @ {wind_kt}kt")
    } else {
        "Calm".to_string()
    };

    let vis_mi_opt = p
        .get("visibility")
        .and_then(|v| v.get("value"))
        .and_then(Value::as_f64)
        .map(|m| m / 1609.34);
    let vis_mi = vis_mi_opt.unwrap_or(10.0);
    let vis_str = format!("{vis_mi:.1}");
    let baro_str = match p
        .get("barometricPressure")
        .and_then(|v| v.get("value"))
        .and_then(Value::as_f64)
    {
        Some(pa) => format!("{:.2}", pa / 3386.39),
        None => "--".to_string(),
    };
    let baro_display = format!("{vis_str}mi • {baro_str}\"");

    let (cat, cat_class) = if vis_mi < 1.0 {
        ("LIFR", "bg-fuchsia-500/20 text-fuchsia-300 border-fuchsia-400/30")
    } else if vis_mi < 3.0 {
        ("IFR", "bg-rose-500/20 text-rose-300 border-rose-400/30")
    } else if vis_mi < 5.0 {
        ("MVFR", "bg-sky-500/20 text-sky-300 border-sky-400/30")
    } else {
        ("VFR", "bg-emerald-500/20 text-emerald-300 border-emerald-400/30")
    };

    let condition = p
        .get("textDescription")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("Clear / Fair")
        .to_string();

    Ok(DecodedWeather {
        temp_display,
        wind_display,
        baro_display,
        condition,
        cat: cat.to_string(),
        cat_class: cat_class.to_string(),
    })
}

pub fn parse_adsb_lol_callsign(raw_json: &str, fallback_hdg: f64) -> Option<LiveAdsbData> {
    let val: Value = serde_json::from_str(raw_json).ok()?;
    let ac = val.get("ac")?.as_array()?.first()?;
    let lat = ac.get("lat")?.as_f64()?;
    let lon = ac.get("lon")?.as_f64()?;

    let alt_baro = ac.get("alt_baro");
    let on_ground = alt_baro.and_then(Value::as_str) == Some("ground");
    let alt_ft = if on_ground {
        0.0
    } else {
        alt_baro
            .and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse::<f64>().ok()))
            .unwrap_or(0.0)
    };
    let gs_kt = ac.get("gs").and_then(Value::as_f64).unwrap_or(0.0);
    let track = ac.get("track").and_then(Value::as_f64).unwrap_or(fallback_hdg);
    let vrate = ac
        .get("baro_rate")
        .and_then(Value::as_f64)
        .map(|v| v.round() as i64)
        .unwrap_or(0);
    let squawk = ac.get("squawk").and_then(Value::as_str).map(str::to_string);
    let hex = ac.get("hex").and_then(Value::as_str).map(str::to_string);

    Some(LiveAdsbData {
        lat,
        lon,
        alt_ft,
        on_ground,
        gs_kt,
        track,
        vrate,
        squawk,
        hex,
    })
}

pub fn parse_opensky_states(raw_json: &str, callsign: &str, fallback_hdg: f64) -> Option<LiveAdsbData> {
    let target = callsign.trim().to_uppercase();
    if target.is_empty() {
        return None;
    }
    let val: Value = serde_json::from_str(raw_json).ok()?;
    let states = val.get("states")?.as_array()?;

    for row in states {
        let arr = match row.as_array() {
            Some(a) => a,
            None => continue,
        };
        let cs = arr
            .get(1)
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_uppercase();
        if cs != target {
            continue;
        }
        let lon = arr.get(5).and_then(Value::as_f64)?;
        let lat = arr.get(6).and_then(Value::as_f64)?;
        let alt_ft = arr
            .get(7)
            .and_then(Value::as_f64)
            .map(|m| (m * 3.28084).round())
            .unwrap_or(0.0);
        let on_ground = arr.get(8).and_then(Value::as_bool).unwrap_or(false);
        let gs_kt = arr
            .get(9)
            .and_then(Value::as_f64)
            .map(|ms| (ms * 1.94384).round())
            .unwrap_or(0.0);
        let track = arr.get(10).and_then(Value::as_f64).unwrap_or(fallback_hdg);
        let vrate = arr
            .get(11)
            .and_then(Value::as_f64)
            .map(|ms| (ms * 196.85).round() as i64)
            .unwrap_or(0);
        let hex = arr.first().and_then(Value::as_str).map(str::to_string);
        let squawk = arr
            .get(14)
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| Some("----".to_string()));

        return Some(LiveAdsbData {
            lat,
            lon,
            alt_ft,
            on_ground,
            gs_kt,
            track,
            vrate,
            squawk,
            hex,
        });
    }
    None
}

pub fn step_ambient_traffic(phase: f64) -> Vec<TrafficPoint> {
    AMBIENT_TRAFFIC
        .iter()
        .enumerate()
        .map(|(idx, t)| {
            let drift = ((phase + idx as f64 * 0.13) % 0.18) - 0.09;
            let rad = t.hdg.to_radians();
            TrafficPoint {
                cs: t.cs.to_string(),
                ac_type: t.ac_type.to_string(),
                hub: t.hub.to_string(),
                status: t.status.to_string(),
                lat: t.lat + rad.cos() * drift,
                lon: t.lon + rad.sin() * drift,
                alt: t.alt.round() as i64,
                gs: t.gs.round() as i64,
                hdg: t.hdg,
            }
        })
        .collect()
}
