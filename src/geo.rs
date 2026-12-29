use serde::{Deserialize, Serialize};

use crate::data::ROUTE_WAYPOINTS;

const EARTH_RADIUS_MILES: f64 = 3958.7613;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OwnedWaypoint {
    pub id: String,
    pub lat: f64,
    pub lon: f64,
    pub region: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RouteSample {
    pub lat: f64,
    pub lon: f64,
    pub hdg: f64,
    pub dist_flown: f64,
    pub dist_rem: f64,
    pub region: String,
    pub nearest_fix: String,
    pub flown_coords: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VerticalSample {
    pub alt: f64,
    pub gs_kt: f64,
    pub vs_text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VerticalProfileSvg {
    #[serde(rename = "dLine")]
    pub d_line: String,
    #[serde(rename = "dArea")]
    pub d_area: String,
    #[serde(rename = "dFlown")]
    pub d_flown: String,
    #[serde(rename = "dotX")]
    pub dot_x: f64,
    #[serde(rename = "dotY")]
    pub dot_y: f64,
}

pub fn haversine_miles(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_MILES * a.sqrt().min(1.0).asin()
}

pub fn compute_bearing(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let d_lon = (lon2 - lon1).to_radians();
    let r_lat1 = lat1.to_radians();
    let r_lat2 = lat2.to_radians();
    let y = d_lon.sin() * r_lat2.cos();
    let x = r_lat1.cos() * r_lat2.sin() - r_lat1.sin() * r_lat2.cos() * d_lon.cos();
    (y.atan2(x).to_degrees() + 360.0) % 360.0
}

pub fn great_circle_points(lat1: f64, lon1: f64, lat2: f64, lon2: f64, segments: usize) -> Vec<(f64, f64)> {
    let segs = segments.max(1);
    let rlat1 = lat1.to_radians();
    let rlon1 = lon1.to_radians();
    let rlat2 = lat2.to_radians();
    let rlon2 = lon2.to_radians();

    let x1 = rlat1.cos() * rlon1.cos();
    let y1 = rlat1.cos() * rlon1.sin();
    let z1 = rlat1.sin();

    let x2 = rlat2.cos() * rlon2.cos();
    let y2 = rlat2.cos() * rlon2.sin();
    let z2 = rlat2.sin();

    let dot = (x1 * x2 + y1 * y2 + z1 * z2).clamp(-1.0, 1.0);
    let omega = dot.acos();
    let sin_omega = omega.sin();

    (0..=segs)
        .map(|i| {
            let t = i as f64 / segs as f64;
            if sin_omega.abs() < 1e-6 {
                return (lat1 + (lat2 - lat1) * t, lon1 + (lon2 - lon1) * t);
            }
            let w1 = ((1.0 - t) * omega).sin() / sin_omega;
            let w2 = (t * omega).sin() / sin_omega;
            let x = w1 * x1 + w2 * x2;
            let y = w1 * y1 + w2 * y2;
            let z = w1 * z1 + w2 * z2;
            let lat = z.atan2((x * x + y * y).sqrt()).to_degrees();
            let lon = y.atan2(x).to_degrees();
            (lat, lon)
        })
        .collect()
}

pub fn format_commas(n: i64) -> String {
    let neg = n < 0;
    let digits = n.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + usize::from(neg));
    if neg {
        out.push('-');
    }
    let len = digits.len();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn route_cum_miles_for(waypoints: &[OwnedWaypoint]) -> Vec<f64> {
    let mut cum = Vec::with_capacity(waypoints.len());
    if waypoints.is_empty() {
        return cum;
    }
    cum.push(0.0);
    for i in 1..waypoints.len() {
        let prev = &waypoints[i - 1];
        let curr = &waypoints[i];
        cum.push(cum[i - 1] + haversine_miles(prev.lat, prev.lon, curr.lat, curr.lon));
    }
    cum
}

pub fn default_waypoints() -> Vec<OwnedWaypoint> {
    ROUTE_WAYPOINTS
        .iter()
        .map(|w| OwnedWaypoint {
            id: w.id.to_string(),
            lat: w.lat,
            lon: w.lon,
            region: w.region.to_string(),
        })
        .collect()
}

pub fn total_route_miles() -> f64 {
    let wps = default_waypoints();
    let cum = route_cum_miles_for(&wps);
    *cum.last().unwrap_or(&0.0)
}

pub fn sample_route_for(waypoints: &[OwnedWaypoint], fraction: f64) -> RouteSample {
    if waypoints.is_empty() {
        return RouteSample {
            lat: 0.0,
            lon: 0.0,
            hdg: 0.0,
            dist_flown: 0.0,
            dist_rem: 0.0,
            region: "Unknown".to_string(),
            nearest_fix: "UNK".to_string(),
            flown_coords: vec![],
        };
    }
    let f = fraction.clamp(0.0, 1.0);
    let cum = route_cum_miles_for(waypoints);
    let total = *cum.last().unwrap_or(&0.0);
    let target_mi = f * total;

    let mut seg_idx = 0usize;
    for i in 0..cum.len().saturating_sub(1) {
        if target_mi >= cum[i] {
            seg_idx = i;
        }
    }

    let p1 = &waypoints[seg_idx];
    let next_idx = (seg_idx + 1).min(waypoints.len() - 1);
    let p2 = &waypoints[next_idx];
    let seg_start = cum[seg_idx];
    let seg_end = cum[next_idx];
    let local_t = if seg_end > seg_start {
        (target_mi - seg_start) / (seg_end - seg_start)
    } else {
        0.0
    };

    let lat = p1.lat + (p2.lat - p1.lat) * local_t;
    let lon = p1.lon + (p2.lon - p1.lon) * local_t;
    let hdg = compute_bearing(p1.lat, p1.lon, p2.lat, p2.lon);

    let mut flown_coords: Vec<[f64; 2]> = waypoints[..=seg_idx]
        .iter()
        .map(|w| [w.lat, w.lon])
        .collect();
    flown_coords.push([lat, lon]);

    let nearest_wp = if local_t < 0.5 { p1 } else { p2 };
    RouteSample {
        lat,
        lon,
        hdg,
        dist_flown: target_mi,
        dist_rem: (total - target_mi).max(0.0),
        region: nearest_wp.region.clone(),
        nearest_fix: nearest_wp.id.clone(),
        flown_coords,
    }
}

pub fn find_nearest_region_for(waypoints: &[OwnedWaypoint], lat: f64, lon: f64) -> String {
    if waypoints.is_empty() {
        return "Enroute".to_string();
    }
    let mut best = &waypoints[0];
    let mut min_d = f64::INFINITY;
    for wp in waypoints {
        let d = haversine_miles(lat, lon, wp.lat, wp.lon);
        if d < min_d {
            min_d = d;
            best = wp;
        }
    }
    format!("Near {}", best.region)
}

pub fn relative_seat_side(route_hdg: f64, bearing_to_lm: f64, dist_mi: f64) -> &'static str {
    if dist_mi < 12.0 {
        return "BOTH SIDES";
    }
    let diff = (bearing_to_lm - route_hdg + 540.0) % 360.0 - 180.0;
    if diff >= 0.0 {
        "RIGHT SEAT"
    } else {
        "LEFT SEAT"
    }
}

pub fn sample_vertical_profile_for(
    fraction: f64,
    is_taxi: bool,
    orig_elev: f64,
    dest_elev: f64,
    cruise_alt: f64,
    cruise_gs_kt: f64,
    orig_iata: &str,
    dest_iata: &str,
    orig_gate: &str,
    dest_gate: &str,
) -> VerticalSample {
    let f = fraction.clamp(0.0, 1.0);
    let fl_label = (cruise_alt / 100.0).round() as i64;

    if f <= 0.0 {
        return VerticalSample {
            alt: orig_elev,
            gs_kt: if is_taxi { 16.0 } else { 0.0 },
            vs_text: if is_taxi {
                format!("Taxiing ({orig_iata})")
            } else {
                format!("At {orig_iata} {orig_gate}")
            },
        };
    }
    if f >= 1.0 {
        return VerticalSample {
            alt: dest_elev,
            gs_kt: if is_taxi { 14.0 } else { 0.0 },
            vs_text: if is_taxi {
                format!("Taxiing ({dest_iata})")
            } else {
                format!("At {dest_iata} {dest_gate}")
            },
        };
    }
    if f < 0.11 {
        let t = f / 0.11;
        let ease = 1.0 - (1.0 - t).powi(2);
        let alt = orig_elev + (cruise_alt - orig_elev) * ease;
        let gs_kt = 165.0 + (cruise_gs_kt - 165.0) * ease;
        let fpm = (2400.0 * (1.0 - 0.65 * t)).round() as i64;
        return VerticalSample {
            alt,
            gs_kt,
            vs_text: format!("↗ Climbing +{} fpm", format_commas(fpm)),
        };
    }
    if f > 0.85 {
        let t = (f - 0.85) / 0.15;
        let ease = t * t;
        let alt = cruise_alt - (cruise_alt - dest_elev) * ease;
        let gs_kt = cruise_gs_kt - (cruise_gs_kt - 145.0) * t;
        let fpm = (1800.0 * (0.45 + 0.55 * t)).round() as i64;
        return VerticalSample {
            alt,
            gs_kt,
            vs_text: format!("↘ Descending -{} fpm", format_commas(fpm)),
        };
    }
    VerticalSample {
        alt: cruise_alt,
        gs_kt: cruise_gs_kt,
        vs_text: format!("Level • FL{fl_label} Cruise"),
    }
}

pub fn build_vertical_profile_svg_for(
    progress_fraction: f64,
    orig_elev: f64,
    dest_elev: f64,
    cruise_alt: f64,
) -> VerticalProfileSvg {
    const W: f64 = 360.0;
    const H: f64 = 80.0;
    let max_alt = (cruise_alt * 1.12).max(32000.0);
    let mut pts: Vec<(f64, f64)> = Vec::with_capacity(61);
    for i in 0..=60 {
        let f = i as f64 / 60.0;
        let alt = sample_vertical_profile_for(
            f,
            false,
            orig_elev,
            dest_elev,
            cruise_alt,
            468.0,
            "ORG",
            "DST",
            "",
            "",
        )
        .alt;
        let x = format!("{:.1}", f * W).parse::<f64>().unwrap_or(0.0);
        let y = format!("{:.1}", H - (alt / max_alt) * (H - 8.0))
            .parse::<f64>()
            .unwrap_or(H);
        pts.push((x, y));
    }

    let d_line = pts
        .iter()
        .enumerate()
        .map(|(i, (x, y))| format!("{}{:.1},{:.1}", if i == 0 { "M" } else { "L" }, x, y))
        .collect::<Vec<_>>()
        .join(" ");
    let d_area = format!("{d_line} L{W:.0},{H:.0} L0,{H:.0} Z");

    let clamped_f = progress_fraction.clamp(0.0, 1.0);
    let cutoff_idx = ((clamped_f * 60.0).round() as usize).max(1).min(60);
    let d_flown = pts[..=cutoff_idx]
        .iter()
        .enumerate()
        .map(|(i, (x, y))| format!("{}{:.1},{:.1}", if i == 0 { "M" } else { "L" }, x, y))
        .collect::<Vec<_>>()
        .join(" ");

    let cur_alt = sample_vertical_profile_for(
        clamped_f,
        false,
        orig_elev,
        dest_elev,
        cruise_alt,
        468.0,
        "ORG",
        "DST",
        "",
        "",
    )
    .alt;
    let dot_x = format!("{:.1}", clamped_f * W).parse::<f64>().unwrap_or(0.0);
    let dot_y = format!("{:.1}", H - (cur_alt / max_alt) * (H - 8.0))
        .parse::<f64>()
        .unwrap_or(H);

    VerticalProfileSvg {
        d_line,
        d_area,
        d_flown,
        dot_x,
        dot_y,
    }
}
