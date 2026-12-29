use std::cell::RefCell;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::airports::{lookup_airport, search_airports, AirportEntry, AIRPORTS_CATALOG};
use crate::data::{
    MapLabel, Theme, AIRPORT_IAD, AIRPORT_PHX, AMBIENT_TRAFFIC, EXTRA_US_LANDMARKS,
    PA_ANNOUNCEMENTS, ROUTE_LANDMARKS, SCHEDULE, THEMES, US_AVIATION_HUBS, US_COASTLINE_POLY,
    US_STATE_BORDERS, US_STATE_LABELS, US_WATER_POLYS,
};
use crate::geo::{
    build_vertical_profile_svg_for, compute_bearing, default_waypoints, find_nearest_region_for,
    format_commas, great_circle_points, haversine_miles, relative_seat_side,
    route_cum_miles_for, sample_route_for, sample_vertical_profile_for, OwnedWaypoint,
    VerticalProfileSvg,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OwnedAirport {
    pub icao: String,
    pub iata: String,
    pub name: String,
    pub city: String,
    pub lat: f64,
    pub lon: f64,
    #[serde(rename = "elevFt")]
    pub elev_ft: f64,
    pub tz: String,
    pub gate: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OwnedLandmark {
    pub id: String,
    pub name: String,
    pub emoji: String,
    pub lat: f64,
    pub lon: f64,
    pub f: f64,
    pub side: String,
    pub vibe: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OwnedSchedule {
    #[serde(rename = "inboundArrMs")]
    pub inbound_arr_ms: f64,
    #[serde(rename = "gateDepMs")]
    pub gate_dep_ms: f64,
    #[serde(rename = "takeoffMs")]
    pub takeoff_ms: f64,
    #[serde(rename = "landingMs")]
    pub landing_ms: f64,
    #[serde(rename = "gateArrMs")]
    pub gate_arr_ms: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OwnedTraffic {
    pub cs: String,
    #[serde(rename = "type")]
    pub ac_type: String,
    pub hub: String,
    pub status: String,
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub gs: f64,
    pub hdg: f64,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct TripRequest {
    pub flight: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    #[serde(rename = "depMs")]
    pub dep_ms: Option<f64>,
    #[serde(rename = "arrMs")]
    pub arr_ms: Option<f64>,
    #[serde(rename = "depGate")]
    pub dep_gate: Option<String>,
    #[serde(rename = "arrGate")]
    pub arr_gate: Option<String>,
    pub aircraft: Option<String>,
    #[serde(rename = "inboundFlight")]
    pub inbound_flight: Option<String>,
    #[serde(rename = "nowMs")]
    pub now_ms: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ResolvedTrip {
    pub flight: String,
    #[serde(rename = "inboundFlight")]
    pub inbound_flight: Option<String>,
    pub aircraft: String,
    #[serde(rename = "isDefault")]
    pub is_default: bool,
    pub origin: OwnedAirport,
    pub destination: OwnedAirport,
    pub schedule: OwnedSchedule,
    #[serde(rename = "cruiseAltFt")]
    pub cruise_alt_ft: f64,
    #[serde(rename = "cruiseGsKt")]
    pub cruise_gs_kt: f64,
    #[serde(rename = "totalMiles")]
    pub total_miles: i64,
    #[serde(rename = "routeString")]
    pub route_string: String,
    pub waypoints: Vec<OwnedWaypoint>,
    pub landmarks: Vec<OwnedLandmark>,
    #[serde(rename = "ambientTraffic")]
    pub ambient_traffic: Vec<OwnedTraffic>,
    #[serde(rename = "queryString")]
    pub query_string: String,
}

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
    pub reg: Option<String>,
    #[serde(rename = "acType")]
    pub ac_type: Option<String>,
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
    #[serde(rename = "phaseKey")]
    pub phase_key: String,
    #[serde(rename = "phaseLabel")]
    pub phase_label: String,
    #[serde(rename = "paAnnouncement")]
    pub pa_announcement: String,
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
    #[serde(rename = "liveReg")]
    pub live_reg: Option<String>,
    #[serde(rename = "liveType")]
    pub live_type: Option<String>,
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
    #[serde(rename = "airportCount")]
    pub airport_count: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct BootstrapPayload {
    pub engine: EngineInfo,
    pub themes: Vec<Theme>,
    pub trip: ResolvedTrip,
    pub airports: &'static [AirportEntry],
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

thread_local! {
    static ACTIVE_TRIP: RefCell<ResolvedTrip> = RefCell::new(default_trip());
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

pub fn default_trip() -> ResolvedTrip {
    let waypoints = default_waypoints();
    let total = route_cum_miles_for(&waypoints)
        .last()
        .copied()
        .unwrap_or(1969.0)
        .round() as i64;
    ResolvedTrip {
        flight: "UAL1017".to_string(),
        inbound_flight: Some("UAL709".to_string()),
        aircraft: "B739".to_string(),
        is_default: true,
        origin: OwnedAirport {
            icao: AIRPORT_PHX.icao.to_string(),
            iata: AIRPORT_PHX.iata.to_string(),
            name: AIRPORT_PHX.name.to_string(),
            city: "Phoenix, AZ".to_string(),
            lat: AIRPORT_PHX.lat,
            lon: AIRPORT_PHX.lon,
            elev_ft: AIRPORT_PHX.elev_ft,
            tz: "America/Phoenix".to_string(),
            gate: AIRPORT_PHX.gate.to_string(),
        },
        destination: OwnedAirport {
            icao: AIRPORT_IAD.icao.to_string(),
            iata: AIRPORT_IAD.iata.to_string(),
            name: AIRPORT_IAD.name.to_string(),
            city: "Dulles, VA".to_string(),
            lat: AIRPORT_IAD.lat,
            lon: AIRPORT_IAD.lon,
            elev_ft: AIRPORT_IAD.elev_ft,
            tz: "America/New_York".to_string(),
            gate: AIRPORT_IAD.gate.to_string(),
        },
        schedule: OwnedSchedule {
            inbound_arr_ms: SCHEDULE.inbound_arr_ms,
            gate_dep_ms: SCHEDULE.gate_dep_ms,
            takeoff_ms: SCHEDULE.takeoff_ms,
            landing_ms: SCHEDULE.landing_ms,
            gate_arr_ms: SCHEDULE.gate_arr_ms,
        },
        cruise_alt_ft: 29000.0,
        cruise_gs_kt: 468.0,
        total_miles: total,
        route_string: "BROAK1 MAXXO CNX KA30Y LIONS KF33E CACAL KM36K OMDUE KM39O SWAPP HVQ GIBBZ6"
            .to_string(),
        waypoints,
        landmarks: ROUTE_LANDMARKS
            .iter()
            .map(|lm| OwnedLandmark {
                id: lm.id.to_string(),
                name: lm.name.to_string(),
                emoji: lm.emoji.to_string(),
                lat: lm.lat,
                lon: lm.lon,
                f: lm.f,
                side: lm.side.to_string(),
                vibe: lm.vibe.to_string(),
            })
            .collect(),
        ambient_traffic: AMBIENT_TRAFFIC
            .iter()
            .map(|t| OwnedTraffic {
                cs: t.cs.to_string(),
                ac_type: t.ac_type.to_string(),
                hub: t.hub.to_string(),
                status: t.status.to_string(),
                lat: t.lat,
                lon: t.lon,
                alt: t.alt,
                gs: t.gs,
                hdg: t.hdg,
            })
            .collect(),
        query_string: String::new(),
    }
}

fn airport_to_owned(entry: &AirportEntry, custom_gate: Option<&str>) -> OwnedAirport {
    let gate = custom_gate
        .map(str::trim)
        .filter(|g| !g.is_empty())
        .unwrap_or(entry.default_gate)
        .to_string();
    OwnedAirport {
        icao: entry.icao.to_string(),
        iata: entry.iata.to_string(),
        name: entry.name.to_string(),
        city: entry.city.to_string(),
        lat: entry.lat,
        lon: entry.lon,
        elev_ft: entry.elev_ft,
        tz: entry.tz.to_string(),
        gate,
    }
}

fn generate_ambient_traffic(orig: &OwnedAirport, dest: &OwnedAirport) -> Vec<OwnedTraffic> {
    let orig_specs = [
        ("SWA241", "B738", "ARR", 0.06, 0.22, 5400.0, 215.0, 262.0),
        ("AAL190", "A321", "DEP", -0.04, -0.21, 7800.0, 265.0, 255.0),
        ("SKW331", "E75L", "ARR", 0.19, -0.08, 9200.0, 240.0, 175.0),
        ("DAL112", "A320", "DEP", -0.16, 0.13, 11400.0, 295.0, 120.0),
    ];
    let dest_specs = [
        ("UAL882", "B772", "ARR", -0.20, -0.06, 4600.0, 195.0, 12.0),
        ("UAL142", "B39M", "DEP", 0.17, 0.08, 8900.0, 270.0, 28.0),
        ("BAW217", "A35K", "ARR", 0.13, 0.24, 6800.0, 225.0, 245.0),
        ("ASH604", "CRJ9", "ARR", -0.08, -0.26, 5900.0, 210.0, 75.0),
    ];
    let mut out = Vec::with_capacity(8);
    for (cs, ac, st, dlat, dlon, alt, gs, hdg) in orig_specs {
        out.push(OwnedTraffic {
            cs: cs.to_string(),
            ac_type: ac.to_string(),
            hub: orig.iata.clone(),
            status: format!("{} {st}", orig.iata),
            lat: orig.lat + dlat,
            lon: orig.lon + dlon,
            alt,
            gs,
            hdg,
        });
    }
    for (cs, ac, st, dlat, dlon, alt, gs, hdg) in dest_specs {
        out.push(OwnedTraffic {
            cs: cs.to_string(),
            ac_type: ac.to_string(),
            hub: dest.iata.clone(),
            status: format!("{} {st}", dest.iata),
            lat: dest.lat + dlat,
            lon: dest.lon + dlon,
            alt,
            gs,
            hdg,
        });
    }
    out
}

fn select_corridor_landmarks(waypoints: &[OwnedWaypoint], orig: &OwnedAirport, dest: &OwnedAirport) -> Vec<OwnedLandmark> {
    let total_pts = waypoints.len().max(1);
    let mut matches: Vec<(f64, OwnedLandmark)> = Vec::new();
    let pool = ROUTE_LANDMARKS.iter().chain(EXTRA_US_LANDMARKS.iter());

    for lm in pool {
        let mut best_d = f64::INFINITY;
        let mut best_i = 0usize;
        for (i, wp) in waypoints.iter().enumerate() {
            let d = haversine_miles(wp.lat, wp.lon, lm.lat, lm.lon);
            if d < best_d {
                best_d = d;
                best_i = i;
            }
        }
        if best_d <= 165.0 {
            let f = if total_pts > 1 {
                best_i as f64 / (total_pts - 1) as f64
            } else {
                0.5
            };
            let next_i = (best_i + 1).min(total_pts - 1);
            let prev_i = best_i.saturating_sub(1);
            let route_hdg = compute_bearing(
                waypoints[prev_i].lat,
                waypoints[prev_i].lon,
                waypoints[next_i].lat,
                waypoints[next_i].lon,
            );
            let brg_to_lm = compute_bearing(
                waypoints[best_i].lat,
                waypoints[best_i].lon,
                lm.lat,
                lm.lon,
            );
            let side = relative_seat_side(route_hdg, brg_to_lm, best_d);
            matches.push((
                f,
                OwnedLandmark {
                    id: lm.id.to_string(),
                    name: lm.name.to_string(),
                    emoji: lm.emoji.to_string(),
                    lat: lm.lat,
                    lon: lm.lon,
                    f,
                    side: side.to_string(),
                    vibe: lm.vibe.to_string(),
                },
            ));
        }
    }

    matches.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    matches.dedup_by(|a, b| a.1.id == b.1.id);
    let mut selected: Vec<OwnedLandmark> = matches.into_iter().take(10).map(|(_, l)| l).collect();

    if selected.is_empty() {
        selected.push(OwnedLandmark {
            id: "dep-climbout".to_string(),
            name: format!("{} Climbout", orig.city),
            emoji: "🛫".to_string(),
            lat: orig.lat,
            lon: orig.lon,
            f: 0.05,
            side: "BOTH SIDES".to_string(),
            vibe: format!("Wheels up out of {} — first round cleared.", orig.iata),
        });
        selected.push(OwnedLandmark {
            id: "arr-approach".to_string(),
            name: format!("{} Final Approach", dest.city),
            emoji: "🛬".to_string(),
            lat: dest.lat,
            lon: dest.lon,
            f: 0.95,
            side: "BOTH SIDES".to_string(),
            vibe: format!("Final call descending into {}.", dest.iata),
        });
    }
    selected
}

pub fn resolve_trip(req: &TripRequest) -> ResolvedTrip {
    let flight_clean = req
        .flight
        .as_deref()
        .map(sanitize_callsign)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "UAL1017".to_string());
    let from_code = req
        .from
        .as_deref()
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "PHX".to_string());
    let to_code = req
        .to
        .as_deref()
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "IAD".to_string());

    let orig_entry = lookup_airport(&from_code).unwrap_or_else(|| lookup_airport("PHX").unwrap());
    let dest_entry = lookup_airport(&to_code).unwrap_or_else(|| lookup_airport("IAD").unwrap());

    let is_default = flight_clean == "UAL1017"
        && orig_entry.iata == "PHX"
        && dest_entry.iata == "IAD"
        && req.dep_ms.is_none()
        && req.arr_ms.is_none()
        && req.dep_gate.as_deref().map(str::trim).unwrap_or("").is_empty()
        && req.arr_gate.as_deref().map(str::trim).unwrap_or("").is_empty();

    if is_default {
        return default_trip();
    }

    let orig = airport_to_owned(orig_entry, req.dep_gate.as_deref());
    let dest = airport_to_owned(dest_entry, req.arr_gate.as_deref());

    let gc = great_circle_points(orig.lat, orig.lon, dest.lat, dest.lon, 14);
    let waypoints: Vec<OwnedWaypoint> = gc
        .into_iter()
        .enumerate()
        .map(|(i, (lat, lon))| {
            let id = if i == 0 {
                orig.icao.clone()
            } else if i == 14 {
                dest.icao.clone()
            } else {
                format!("GC{i:02}")
            };
            let region = if i == 0 {
                orig.city.clone()
            } else if i == 14 {
                dest.city.clone()
            } else {
                format!("Enroute {}/{}", orig.iata, dest.iata)
            };
            OwnedWaypoint { id, lat, lon, region }
        })
        .collect();

    let total_mi_f = route_cum_miles_for(&waypoints)
        .last()
        .copied()
        .unwrap_or(0.0);
    let total_miles = total_mi_f.round() as i64;
    let cruise_alt_ft = if total_mi_f < 500.0 {
        27000.0
    } else if total_mi_f < 1200.0 {
        33000.0
    } else {
        35000.0
    };
    let cruise_gs_kt = if total_mi_f < 500.0 { 430.0 } else { 475.0 };

    // Estimate realistic block times if caller didn't supply explicit dep/arr timestamps
    let est_air_ms = ((total_mi_f / (cruise_gs_kt * 1.15078)).max(0.55) * 3_600_000.0).round();
    let now_ref = req.now_ms.unwrap_or(SCHEDULE.takeoff_ms + 3_600_000.0);
    let (takeoff_ms, landing_ms) = match (req.dep_ms, req.arr_ms) {
        (Some(d), Some(a)) if a > d => (d, a),
        (Some(d), None) => (d, d + est_air_ms),
        (None, Some(a)) => (a - est_air_ms, a),
        _ => (now_ref - est_air_ms * 0.42, now_ref + est_air_ms * 0.58),
    };
    let schedule = OwnedSchedule {
        inbound_arr_ms: takeoff_ms - 55.0 * 60_000.0,
        gate_dep_ms: takeoff_ms - 10.0 * 60_000.0,
        takeoff_ms,
        landing_ms,
        gate_arr_ms: landing_ms + 12.0 * 60_000.0,
    };

    let aircraft = req
        .aircraft
        .as_deref()
        .map(sanitize_callsign)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "B738".to_string());
    let inbound_flight = req
        .inbound_flight
        .as_deref()
        .map(sanitize_callsign)
        .filter(|s| !s.is_empty());

    let landmarks = select_corridor_landmarks(&waypoints, &orig, &dest);
    let ambient_traffic = generate_ambient_traffic(&orig, &dest);
    let route_string = format!("{} DCT (GREAT CIRCLE {} MI) {}", orig.icao, format_commas(total_miles), dest.icao);

    let mut params = vec![
        format!("flight={flight_clean}"),
        format!("from={}", orig.iata),
        format!("to={}", dest.iata),
    ];
    if let Some(d) = req.dep_ms {
        params.push(format!("dep={}", d.round() as i64));
    }
    if let Some(a) = req.arr_ms {
        params.push(format!("arr={}", a.round() as i64));
    }
    if let Some(g) = req.dep_gate.as_deref().map(str::trim).filter(|g| !g.is_empty()) {
        params.push(format!("dgate={}", g.replace(' ', "+")));
    }
    if let Some(g) = req.arr_gate.as_deref().map(str::trim).filter(|g| !g.is_empty()) {
        params.push(format!("agate={}", g.replace(' ', "+")));
    }
    let query_string = format!("?{}", params.join("&"));

    ResolvedTrip {
        flight: flight_clean,
        inbound_flight,
        aircraft,
        is_default: false,
        origin: orig,
        destination: dest,
        schedule,
        cruise_alt_ft,
        cruise_gs_kt,
        total_miles,
        route_string,
        waypoints,
        landmarks,
        ambient_traffic,
        query_string,
    }
}

pub fn set_active_trip(req: &TripRequest) -> ResolvedTrip {
    let trip = resolve_trip(req);
    ACTIVE_TRIP.with(|slot| {
        *slot.borrow_mut() = trip.clone();
    });
    trip
}

pub fn get_active_trip() -> ResolvedTrip {
    ACTIVE_TRIP.with(|slot| slot.borrow().clone())
}

pub fn bootstrap_payload() -> BootstrapPayload {
    let trip = get_active_trip();
    BootstrapPayload {
        engine: EngineInfo {
            name: "skydrinking-core",
            lang: "Rust/WASM",
            version: env!("CARGO_PKG_VERSION"),
            airport_count: AIRPORTS_CATALOG.len(),
        },
        themes: THEMES.to_vec(),
        trip,
        airports: AIRPORTS_CATALOG,
        pa_announcements: PA_ANNOUNCEMENTS.to_vec(),
        us_coastline_poly: US_COASTLINE_POLY,
        us_water_polys: US_WATER_POLYS,
        us_state_borders: US_STATE_BORDERS,
        us_state_labels: US_STATE_LABELS,
        us_aviation_hubs: US_AVIATION_HUBS,
    }
}

pub fn search_airports_owned(query: &str, limit: usize) -> Vec<&'static AirportEntry> {
    search_airports(query, limit)
}

pub fn compute_flight_frame(req: &FlightTickRequest) -> FlightFrame {
    let trip = get_active_trip();
    let sched = &trip.schedule;
    let orig = &trip.origin;
    let dest = &trip.destination;
    let air_duration_ms = (sched.landing_ms - sched.takeoff_ms).max(60_000.0);
    let now_ms = req.now_ms;
    let callsign = if req.callsign.trim().is_empty() {
        trip.flight.clone()
    } else {
        req.callsign.trim().to_uppercase()
    };
    let fl_cruise = (trip.cruise_alt_ft / 100.0).round() as i64;

    let (f, mut phase_key, mut phase_label, is_taxi, scrubber_value, scrub_label) =
        if req.is_scrubbing || req.is_playing_sim {
            let f = req.scrub_fraction.clamp(0.0, 1.0);
            let (pk, label) = if f <= 0.0 {
                ("boarding", format!("Preview: At {} {}", orig.iata, orig.gate))
            } else if f >= 1.0 {
                ("arrived", format!("Preview: Arrived at {} {}", dest.iata, dest.gate))
            } else if f < 0.11 {
                ("climb", format!("Preview: Climbout from {}", orig.iata))
            } else if f > 0.85 {
                ("descent", format!("Preview: Descent into {}", dest.iata))
            } else {
                ("cruise", format!("Preview: Enroute Cruise (FL{fl_cruise})"))
            };
            let pct = (f * 100.0).round() as i64;
            (
                f,
                pk.to_string(),
                label,
                false,
                (f * 1000.0).round() as i64,
                format!("Preview ({pct}%)"),
            )
        } else {
            let (f, pk, label, taxi) = if now_ms < sched.gate_dep_ms {
                (0.0, "boarding", format!("Boarding / Prep at {} {}", orig.iata, orig.gate), false)
            } else if now_ms < sched.takeoff_ms {
                (0.0, "taxi_dep", format!("Pushback & Taxiing ({})", orig.iata), true)
            } else if now_ms <= sched.landing_ms {
                let f = ((now_ms - sched.takeoff_ms) / air_duration_ms).clamp(0.0, 1.0);
                let (pk, label) = if f < 0.11 {
                    ("climb", format!("Climbing out of {}", orig.iata))
                } else if f > 0.85 {
                    ("descent", format!("Descending into {}", dest.iata))
                } else {
                    ("cruise", format!("Cruising Enroute (FL{fl_cruise})"))
                };
                (f, pk, label, false)
            } else if now_ms < sched.gate_arr_ms {
                (1.0, "taxi_arr", format!("Landed — Taxiing to {} {}", dest.iata, dest.gate), true)
            } else {
                (1.0, "arrived", format!("Arrived at {} {}", dest.iata, dest.gate), false)
            };
            (
                f,
                pk.to_string(),
                label,
                taxi,
                (f * 1000.0).round() as i64,
                "Real-Time Clock".to_string(),
            )
        };

    let sim_now_ms = if req.is_scrubbing || req.is_playing_sim {
        sched.takeoff_ms + f * air_duration_ms
    } else {
        now_ms
    };

    let hud_elapsed = if sim_now_ms < sched.takeoff_ms {
        format!("T-minus {}", format_duration(sched.takeoff_ms - sim_now_ms))
    } else {
        format!(
            "Flown {}",
            format_duration((sim_now_ms - sched.takeoff_ms).min(air_duration_ms))
        )
    };
    let hud_eta = if sim_now_ms < sched.landing_ms {
        format!("ETA {}", format_duration(sched.landing_ms - sim_now_ms))
    } else {
        "At Destination".to_string()
    };

    let use_live = req.live_adsb.is_some() && !req.is_scrubbing && !req.is_playing_sim;
    let live_source = req
        .live_source
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "adsb.lol".to_string());

    let mut live_reg = None;
    let mut live_type = None;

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
        live_reg = ac.reg.clone();
        live_type = ac.ac_type.clone();
        let alt_ft = if ac.on_ground { 0.0 } else { ac.alt_ft };
        let dist_rem = haversine_miles(ac.lat, ac.lon, dest.lat, dest.lon);
        let dist_flown = haversine_miles(orig.lat, orig.lon, ac.lat, ac.lon);
        let vs_text = if ac.on_ground {
            "On Ground (ADS-B)".to_string()
        } else if ac.vrate != 0 {
            format!("{} {} fpm", if ac.vrate > 0 { "↗" } else { "↘" }, ac.vrate)
        } else {
            "Airborne (ADS-B)".to_string()
        };
        phase_key = if ac.on_ground { "live_gnd" } else { "live_air" }.to_string();
        phase_label = if ac.on_ground {
            format!("On Ground ({live_source})")
        } else {
            format!("Live Transponder ({live_source})")
        };
        let region_text = find_nearest_region_for(&trip.waypoints, ac.lat, ac.lon);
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
        let sample = sample_route_for(&trip.waypoints, f);
        let vert = sample_vertical_profile_for(
            f,
            is_taxi,
            orig.elev_ft,
            dest.elev_ft,
            trip.cruise_alt_ft,
            trip.cruise_gs_kt,
            &orig.iata,
            &dest.iata,
            &orig.gate,
            &dest.gate,
        );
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
            ("schedule", "SCHEDULE")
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

    let vertical_svg = build_vertical_profile_svg_for(
        effective_f,
        orig.elev_ft,
        dest.elev_ft,
        trip.cruise_alt_ft.max(alt_ft),
    );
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
        "CLIMBOUT • TRAY TABLES UP".to_string()
    } else if (0.08..0.45).contains(&effective_f) {
        "FIRST POUR SERVICE 🍸".to_string()
    } else if (0.45..0.85).contains(&effective_f) {
        format!("PEAK SKYDRINKING (FL{fl_cruise}) 🥂")
    } else if effective_f >= 0.85 && effective_f < 1.0 {
        "FINAL CALL • COLLECTING CUPS".to_string()
    } else if effective_f >= 1.0 {
        "LANDED • POST-FLIGHT VICTORY".to_string()
    } else {
        "PRE-FLIGHT AIRPORT BAR".to_string()
    };

    let next_lm = trip
        .landmarks
        .iter()
        .find(|lm| lm.f >= effective_f - 0.015)
        .unwrap_or(&trip.landmarks[trip.landmarks.len() - 1]);
    let dist_to_lm = haversine_miles(lat, lon, next_lm.lat, next_lm.lon).round() as i64;
    let next_landmark = NextLandmarkInfo {
        id: next_lm.id.clone(),
        name: next_lm.name.clone(),
        emoji: next_lm.emoji.clone(),
        side: next_lm.side.clone(),
        vibe: next_lm.vibe.clone(),
        dist_mi: dist_to_lm,
    };

    let journey_percent = (effective_f * 100.0).round() as i64;
    let journey_steps = vec![
        JourneyStep {
            title: match &trip.inbound_flight {
                Some(inb) => format!("Inbound Aircraft ({inb})"),
                None => format!("Aircraft Positioning ({})", orig.iata),
            },
            time: format!("{} • {}", orig.city, orig.gate),
            done: sim_now_ms >= sched.inbound_arr_ms,
            active: sim_now_ms < sched.gate_dep_ms
                && sim_now_ms >= sched.inbound_arr_ms - 3_600_000.0,
        },
        JourneyStep {
            title: format!("Boarding & Pushback from {}", orig.iata),
            time: orig.gate.clone(),
            done: sim_now_ms >= sched.takeoff_ms,
            active: sim_now_ms >= sched.gate_dep_ms && sim_now_ms < sched.takeoff_ms,
        },
        JourneyStep {
            title: format!("Wheels Up & Climbout ({})", orig.iata),
            time: format!("Target FL{fl_cruise}"),
            done: effective_f >= 0.11,
            active: sim_now_ms >= sched.takeoff_ms && effective_f < 0.11,
        },
        JourneyStep {
            title: format!("Enroute Cruise ({} → {})", orig.iata, dest.iata),
            time: format!("{} mi • FL{fl_cruise}", format_commas(trip.total_miles)),
            done: effective_f >= 0.85,
            active: (0.11..0.85).contains(&effective_f),
        },
        JourneyStep {
            title: format!("Descent into {}", dest.city),
            time: format!("Approaching {}", dest.iata),
            done: effective_f >= 1.0,
            active: effective_f >= 0.85 && effective_f < 1.0,
        },
        JourneyStep {
            title: format!("Arrival at {} {}", dest.iata, dest.gate),
            time: dest.name.clone(),
            done: sim_now_ms >= sched.gate_arr_ms,
            active: effective_f >= 1.0 && sim_now_ms < sched.gate_arr_ms,
        },
    ];

    let pa_announcement = match phase_key.as_str() {
        "live_air" => format!(
            "Attention terminal: live transponder locked for {callsign}, altitude {} feet, speed {gs_mph} miles per hour, {hud_eta}.",
            format_commas(alt_ft.round() as i64)
        ),
        "live_gnd" => format!("Attention terminal: {callsign} is live on the ground near {region_text}."),
        "climb" => format!("Wheels up on {callsign} departing {}. Seat belts off shortly, first pour incoming.", orig.iata),
        "cruise" => format!("{callsign} is cruising at flight level {fl_cruise}, {speed_display}, {dist_rem_display} remaining to {}.", dest.iata),
        "descent" => format!("Final call for {callsign}. Beginning descent into {}, {hud_eta}.", dest.iata),
        "taxi_dep" => format!("{callsign} is pushing back from {} {}.", orig.iata, orig.gate),
        "taxi_arr" => format!("{callsign} has touched down at {}. Taxiing to {}.", dest.iata, dest.gate),
        "arrived" => format!("Welcome to {}. {callsign} has arrived at {}.", dest.city, dest.gate),
        _ => format!("Now boarding {callsign} at {} {} bound for {}.", orig.iata, orig.gate, dest.iata),
    };

    let share_status_text = format!(
        "🍸✈️ get in nerd, we're skydrinking. [{callsign} {}→{}] {region_text} | Alt: {alt_display} | Speed: {speed_display} | {hud_eta} | Next View: {} {}",
        orig.iata, dest.iata, next_landmark.emoji, next_landmark.name
    );

    FlightFrame {
        f,
        effective_f,
        use_live,
        scrubber_value,
        phase_key,
        phase_label,
        pa_announcement,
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
        live_reg,
        live_type,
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
        Some(c) => format!(
            "{}°F ({}°C)",
            (c * 9.0 / 5.0 + 32.0).round() as i64,
            c.round() as i64
        ),
        None => "N/A".to_string(),
    };

    let wind_kmh = p
        .get("windSpeed")
        .and_then(|v| v.get("value"))
        .and_then(Value::as_f64);
    let wind_kt = wind_kmh
        .map(|k| (k * 0.539957).round() as i64)
        .unwrap_or(0);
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
        (
            "LIFR",
            "bg-fuchsia-500/20 text-fuchsia-300 border-fuchsia-400/30",
        )
    } else if vis_mi < 3.0 {
        ("IFR", "bg-rose-500/20 text-rose-300 border-rose-400/30")
    } else if vis_mi < 5.0 {
        ("MVFR", "bg-sky-500/20 text-sky-300 border-sky-400/30")
    } else {
        (
            "VFR",
            "bg-emerald-500/20 text-emerald-300 border-emerald-400/30",
        )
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
    let track = ac
        .get("track")
        .and_then(Value::as_f64)
        .unwrap_or(fallback_hdg);
    let vrate = ac
        .get("baro_rate")
        .and_then(Value::as_f64)
        .map(|v| v.round() as i64)
        .unwrap_or(0);
    let squawk = ac.get("squawk").and_then(Value::as_str).map(str::to_string);
    let hex = ac.get("hex").and_then(Value::as_str).map(str::to_string);
    let reg = ac.get("r").and_then(Value::as_str).map(str::to_string);
    let ac_type = ac.get("t").and_then(Value::as_str).map(str::to_string);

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
        reg,
        ac_type,
    })
}

pub fn parse_opensky_states(
    raw_json: &str,
    callsign: &str,
    fallback_hdg: f64,
) -> Option<LiveAdsbData> {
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
        let track = arr
            .get(10)
            .and_then(Value::as_f64)
            .unwrap_or(fallback_hdg);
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
            reg: None,
            ac_type: None,
        });
    }
    None
}

pub fn step_ambient_traffic(phase: f64) -> Vec<TrafficPoint> {
    let trip = get_active_trip();
    trip.ambient_traffic
        .iter()
        .enumerate()
        .map(|(idx, t)| {
            let drift = ((phase + idx as f64 * 0.13) % 0.18) - 0.09;
            let rad = t.hdg.to_radians();
            TrafficPoint {
                cs: t.cs.clone(),
                ac_type: t.ac_type.clone(),
                hub: t.hub.clone(),
                status: t.status.clone(),
                lat: t.lat + rad.cos() * drift,
                lon: t.lon + rad.sin() * drift,
                alt: t.alt.round() as i64,
                gs: t.gs.round() as i64,
                hdg: t.hdg,
            }
        })
        .collect()
}
