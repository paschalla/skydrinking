use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Theme {
    pub key: &'static str,
    pub name: &'static str,
    pub accent: &'static str,
    pub accent2: &'static str,
    pub glow: &'static str,
    pub soft: &'static str,
    pub border: &'static str,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Airport {
    pub icao: &'static str,
    pub iata: &'static str,
    pub name: &'static str,
    pub lat: f64,
    pub lon: f64,
    #[serde(rename = "elevFt")]
    pub elev_ft: f64,
    pub gate: &'static str,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Schedule {
    #[serde(rename = "INBOUND_ARR_MS")]
    pub inbound_arr_ms: f64,
    #[serde(rename = "GATE_DEP_MS")]
    pub gate_dep_ms: f64,
    #[serde(rename = "TAKEOFF_MS")]
    pub takeoff_ms: f64,
    #[serde(rename = "LANDING_MS")]
    pub landing_ms: f64,
    #[serde(rename = "GATE_ARR_MS")]
    pub gate_arr_ms: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Waypoint {
    pub id: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub region: &'static str,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Landmark {
    pub id: &'static str,
    pub name: &'static str,
    pub emoji: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub f: f64,
    pub side: &'static str,
    pub vibe: &'static str,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AmbientTraffic {
    pub cs: &'static str,
    #[serde(rename = "type")]
    pub ac_type: &'static str,
    pub hub: &'static str,
    pub status: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub gs: f64,
    pub hdg: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapLabel {
    pub code: &'static str,
    pub lat: f64,
    pub lon: f64,
}

pub const THEMES: &[Theme] = &[
    Theme { key: "skydrink", name: "Afterhours Neon", accent: "#f472b6", accent2: "#38bdf8", glow: "rgba(244, 114, 182, 0.50)", soft: "rgba(244, 114, 182, 0.14)", border: "rgba(244, 114, 182, 0.38)" },
    Theme { key: "radar", name: "Nocturne ATC", accent: "#38bdf8", accent2: "#fbbf24", glow: "rgba(56, 189, 248, 0.48)", soft: "rgba(56, 189, 248, 0.14)", border: "rgba(56, 189, 248, 0.38)" },
    Theme { key: "bourbon", name: "First Class Amber", accent: "#f59e0b", accent2: "#fb7185", glow: "rgba(245, 158, 11, 0.48)", soft: "rgba(245, 158, 11, 0.14)", border: "rgba(245, 158, 11, 0.38)" },
    Theme { key: "phosphor", name: "Scope Emerald", accent: "#34d399", accent2: "#22d3ee", glow: "rgba(52, 211, 153, 0.48)", soft: "rgba(52, 211, 153, 0.14)", border: "rgba(52, 211, 153, 0.38)" },
    Theme { key: "violet", name: "Red-Eye Violet", accent: "#a78bfa", accent2: "#f472b6", glow: "rgba(167, 139, 250, 0.48)", soft: "rgba(167, 139, 250, 0.14)", border: "rgba(167, 139, 250, 0.38)" },
];

pub const AIRPORT_PHX: Airport = Airport { icao: "KPHX", iata: "PHX", name: "Phoenix Sky Harbor Intl", lat: 33.4343, lon: -112.0116, elev_ft: 1135.0, gate: "Terminal 4 • Gate E9" };
pub const AIRPORT_IAD: Airport = Airport { icao: "KIAD", iata: "IAD", name: "Washington Dulles Intl", lat: 38.9445, lon: -77.4558, elev_ft: 313.0, gate: "Concourse D • Gate D24" };

pub const SCHEDULE: Schedule = Schedule { inbound_arr_ms: 1798491000000.0, gate_dep_ms: 1798493700000.0, takeoff_ms: 1798494300000.0, landing_ms: 1798507920000.0, gate_arr_ms: 1798508820000.0 };

pub const ROUTE_WAYPOINTS: &[Waypoint] = &[
    Waypoint { id: "KPHX", lat: 33.4343, lon: -112.0116, region: "Phoenix, AZ" },
    Waypoint { id: "BROAK", lat: 33.68, lon: -111.25, region: "Superstition Mtns, AZ" },
    Waypoint { id: "MAXXO", lat: 34.35, lon: -109.4, region: "White Mountains, AZ" },
    Waypoint { id: "CNX", lat: 34.37, lon: -105.68, region: "Corona VOR, NM" },
    Waypoint { id: "KA30Y", lat: 35.0, lon: -102.0, region: "Texas Panhandle, TX" },
    Waypoint { id: "LIONS", lat: 35.58, lon: -99.1, region: "Western Oklahoma, OK" },
    Waypoint { id: "KF33E", lat: 36.15, lon: -95.9, region: "Tulsa Metro, OK" },
    Waypoint { id: "CACAL", lat: 36.85, lon: -93.15, region: "Ozark Highlands, MO" },
    Waypoint { id: "KM36K", lat: 37.65, lon: -90.0, region: "Mississippi Valley, MO/IL" },
    Waypoint { id: "OMDUE", lat: 37.98, lon: -87.45, region: "Southern Indiana / KY" },
    Waypoint { id: "KM39O", lat: 38.2, lon: -84.6, region: "Bluegrass Region, KY" },
    Waypoint { id: "SWAPP", lat: 38.25, lon: -82.8, region: "Eastern Kentucky" },
    Waypoint { id: "HVQ", lat: 38.35, lon: -81.77, region: "Charleston VOR, WV" },
    Waypoint { id: "GIBBZ", lat: 38.75, lon: -78.85, region: "Shenandoah Valley, VA" },
    Waypoint { id: "KIAD", lat: 38.9445, lon: -77.4558, region: "Washington Dulles, VA" },
];

pub const ROUTE_LANDMARKS: &[Landmark] = &[
    Landmark { id: "superstition", name: "Superstition Mountains, AZ", emoji: "🏜️", lat: 33.44, lon: -111.35, f: 0.03, side: "RIGHT SEAT", vibe: "Rugged Sonoran climbout cliffs as the seat-belt chime clears for round one." },
    Landmark { id: "meteor", name: "Meteor Crater, AZ", emoji: "☄️", lat: 35.03, lon: -111.02, f: 0.08, side: "LEFT SEAT", vibe: "A giant 50,000-year-old mile-wide asteroid dent in the Arizona plateau." },
    Landmark { id: "painted-desert", name: "Petrified Forest & Painted Desert", emoji: "🌈", lat: 34.91, lon: -109.8, f: 0.13, side: "LEFT SEAT", vibe: "Triassic rainbow badlands as the B739 levels off near FL290." },
    Landmark { id: "cadillac-ranch", name: "Cadillac Ranch, Amarillo TX", emoji: "🚗", lat: 35.19, lon: -101.99, f: 0.29, side: "RIGHT SEAT", vibe: "Ten spray-painted classic Cadillacs buried nose-first along Route 66." },
    Landmark { id: "tulsa", name: "Tulsa & Arkansas River", emoji: "🌆", lat: 36.15, lon: -95.99, f: 0.46, side: "LEFT SEAT", vibe: "Halfway-ish toast over Art Deco Tulsa and the winding Arkansas River." },
    Landmark { id: "ozarks", name: "Ozark Highlands & Table Rock", emoji: "⛰️", lat: 36.6, lon: -93.31, f: 0.54, side: "RIGHT SEAT", vibe: "Twisty limestone hollows and emerald lake arms in southern Missouri." },
    Landmark { id: "arch", name: "Gateway Arch & Mississippi River", emoji: "🌉", lat: 38.62, lon: -90.18, f: 0.63, side: "LEFT SEAT", vibe: "Crossing Old Man River with distant northern views toward St. Louis." },
    Landmark { id: "bourbon-trail", name: "Kentucky Bourbon Trail", emoji: "🥃", lat: 38.05, lon: -84.73, f: 0.77, side: "RIGHT SEAT", vibe: "Direct flyover of Lexington horse country & spiritual home of skydrinking." },
    Landmark { id: "new-river", name: "New River Gorge Bridge, WV", emoji: "🏞️", lat: 38.07, lon: -81.08, f: 0.87, side: "RIGHT SEAT", vibe: "Appalachian canyon ridges as the crew preps the GIBBZ6 arrival descent." },
    Landmark { id: "shenandoah", name: "Shenandoah Valley & Blue Ridge", emoji: "🌲", lat: 38.78, lon: -78.45, f: 0.95, side: "BOTH SIDES", vibe: "Final cups collected over the Blue Ridge before touchdown at Dulles." },
];

pub const AMBIENT_TRAFFIC: &[AmbientTraffic] = &[
    AmbientTraffic { cs: "SWA2418", ac_type: "B738", hub: "PHX", status: "PHX ARR", lat: 33.49, lon: -111.78, alt: 5400.0, gs: 215.0, hdg: 262.0 },
    AmbientTraffic { cs: "AAL1904", ac_type: "A321", hub: "PHX", status: "PHX DEP", lat: 33.41, lon: -112.24, alt: 7800.0, gs: 265.0, hdg: 255.0 },
    AmbientTraffic { cs: "SKW3312", ac_type: "E75L", hub: "PHX", status: "PHX ARR", lat: 33.62, lon: -112.09, alt: 9200.0, gs: 240.0, hdg: 175.0 },
    AmbientTraffic { cs: "DAL1128", ac_type: "A320", hub: "PHX", status: "PHX DEP", lat: 33.27, lon: -111.88, alt: 11400.0, gs: 295.0, hdg: 120.0 },
    AmbientTraffic { cs: "UAL882", ac_type: "B772", hub: "IAD", status: "IAD ARR", lat: 38.74, lon: -77.52, alt: 4600.0, gs: 195.0, hdg: 12.0 },
    AmbientTraffic { cs: "UAL1421", ac_type: "B39M", hub: "IAD", status: "IAD DEP", lat: 39.12, lon: -77.38, alt: 8900.0, gs: 270.0, hdg: 28.0 },
    AmbientTraffic { cs: "BAW217", ac_type: "A35K", hub: "IAD", status: "IAD ARR", lat: 39.08, lon: -77.12, alt: 6800.0, gs: 225.0, hdg: 245.0 },
    AmbientTraffic { cs: "ASH6042", ac_type: "CRJ9", hub: "IAD", status: "IAD ARR", lat: 38.86, lon: -77.78, alt: 5900.0, gs: 210.0, hdg: 75.0 },
];

pub const PA_ANNOUNCEMENTS: &[&str] = &[
    "NOW BOARDING GROUP NERD AT PHX GATE E9 — GET IN NERD, WE'RE SKYDRINKING.",
    "ATTENTION TERMINAL 4: WHITE COURTESY PHONE FOR UAL1017 — YOUR WINDOW SEAT & MINI BOTTLES AWAIT.",
    "CABIN CREW, PREPARE DOORS FOR DEPARTURE AND CROSS-CHECK THE BEVERAGE CART.",
    "WEATHER AT WASHINGTON DULLES GATE D24 IS LOOKING PRIME FOR POST-FLIGHT VICTORY LAPS.",
    "CRUISING AT 29,000 FEET: TRAY TABLES DOWN, SPIRIT LEVELS UP — SKYDRINKING WOOOOO.",
    "CRUISING ON ZERO-COST ABSTRACTIONS: FLIGHT RADAR CORE POWERED BY RUST/WASM — ZERO GARBAGE COLLECTION, MAXIMUM SKYDRINKING.",
];

pub const US_COASTLINE_POLY: &[[f64; 2]] = &[
    [48.38, -124.73],
    [48.99, -122.75],
    [49.0, -117.0],
    [49.0, -110.0],
    [49.0, -104.05],
    [49.0, -97.23],
    [49.0, -95.15],
    [48.55, -93.2],
    [48.0, -89.5],
    [46.8, -92.1],
    [46.5, -84.35],
    [45.8, -84.7],
    [45.0, -87.6],
    [42.5, -87.8],
    [41.65, -87.52],
    [41.8, -86.6],
    [43.0, -86.25],
    [45.75, -84.75],
    [45.3, -83.4],
    [43.6, -82.6],
    [42.33, -83.0],
    [41.7, -83.45],
    [41.45, -82.7],
    [42.1, -80.1],
    [42.9, -78.9],
    [43.25, -79.05],
    [43.55, -76.2],
    [44.15, -76.35],
    [45.0, -74.7],
    [45.0, -71.5],
    [47.45, -69.2],
    [47.2, -67.8],
    [44.8, -66.95],
    [43.65, -70.25],
    [42.36, -71.05],
    [41.7, -70.0],
    [41.3, -71.8],
    [40.6, -74.0],
    [38.95, -74.9],
    [38.45, -75.05],
    [37.1, -75.95],
    [36.85, -76.25],
    [35.22, -75.53],
    [33.85, -78.0],
    [32.78, -79.93],
    [32.0, -80.85],
    [30.7, -81.45],
    [28.5, -80.55],
    [25.75, -80.15],
    [25.15, -81.0],
    [26.15, -81.8],
    [27.95, -82.8],
    [29.9, -84.3],
    [30.35, -87.5],
    [30.2, -88.8],
    [29.2, -89.25],
    [29.7, -93.85],
    [29.3, -94.8],
    [27.8, -97.1],
    [25.95, -97.15],
    [26.4, -99.1],
    [27.5, -99.5],
    [29.35, -100.95],
    [29.75, -101.6],
    [29.0, -103.2],
    [30.6, -104.9],
    [31.78, -106.5],
    [31.78, -108.2],
    [31.33, -108.2],
    [31.33, -111.05],
    [32.5, -114.8],
    [32.53, -117.12],
    [33.75, -118.2],
    [34.45, -120.47],
    [36.8, -121.8],
    [37.77, -122.5],
    [40.44, -124.4],
    [42.0, -124.25],
    [44.6, -124.08],
    [46.25, -124.05],
];

pub const US_WATER_POLYS: &[&[[f64; 2]]] = &[
    &[[46.8, -92.1], [48.1, -89.3], [48.8, -87.0], [47.8, -84.8], [46.5, -84.4], [46.6, -88.0]],
    &[[45.8, -85.0], [45.0, -87.5], [42.0, -87.6], [41.7, -86.9], [43.0, -86.2], [45.6, -85.2]],
    &[[45.9, -84.6], [45.8, -82.0], [44.5, -81.2], [43.0, -82.4], [43.8, -82.7], [45.3, -83.5]],
    &[[42.0, -83.4], [42.9, -78.9], [42.2, -79.8], [41.5, -82.5]],
    &[[43.3, -79.2], [44.1, -76.5], [43.5, -76.2], [43.2, -78.5]],
    &[[37.0, -76.1], [37.7, -76.3], [38.4, -76.45], [39.3, -76.1], [39.2, -75.95], [38.3, -76.1], [37.2, -75.95]],
];

pub const US_STATE_BORDERS: &[&[[f64; 2]]] = &[
    &[[46.25, -124.05], [45.65, -122.7], [45.95, -118.9], [46.0, -116.95]],
    &[[42.0, -124.25], [42.0, -111.05]],
    &[[42.0, -120.0], [39.0, -120.0], [35.0, -114.63]],
    &[[35.0, -114.63], [34.15, -114.3], [32.72, -114.72]],
    &[[42.0, -114.04], [37.0, -114.04], [36.0, -114.73], [35.0, -114.63]],
    &[[49.0, -116.05], [47.5, -115.6], [45.5, -114.5], [44.5, -111.05], [45.0, -111.05], [45.0, -104.05]],
    &[[45.0, -111.05], [41.0, -111.05], [41.0, -104.05]],
    &[[41.0, -109.04], [31.33, -109.04]],
    &[[37.0, -114.04], [37.0, -94.62]],
    &[[49.0, -104.05], [41.0, -104.05]],
    &[[41.0, -102.05], [37.0, -102.05]],
    &[[37.0, -103.0], [32.0, -103.0], [32.0, -106.62]],
    &[[36.5, -103.0], [36.5, -100.0], [34.56, -100.0], [34.35, -99.1], [33.95, -97.9], [33.82, -96.5], [33.63, -94.48]],
    &[[45.94, -104.05], [45.94, -96.56]],
    &[[43.0, -104.05], [43.0, -98.5], [42.5, -96.45]],
    &[[40.0, -102.05], [40.0, -95.3]],
    &[[49.0, -97.23], [45.6, -96.8], [43.5, -96.45], [42.5, -96.45], [40.58, -95.76], [39.1, -94.62], [33.63, -94.48]],
    &[[33.63, -94.48], [33.02, -94.04], [32.0, -94.04], [31.0, -93.55], [29.7, -93.85]],
    &[[43.5, -96.45], [43.5, -91.22]],
    &[[40.58, -95.76], [40.6, -91.42]],
    &[[36.5, -94.62], [36.5, -90.15], [36.0, -90.35], [36.0, -89.7]],
    &[[33.02, -94.04], [33.02, -91.15]],
    &[[44.75, -92.8], [43.5, -91.22], [42.5, -90.65], [41.5, -90.55], [40.6, -91.42], [38.88, -90.18], [37.0, -89.18], [36.0, -89.7], [35.15, -90.06], [33.02, -91.15], [31.0, -91.6], [30.0, -90.0]],
    &[[42.5, -90.65], [42.5, -87.8]],
    &[[41.65, -87.52], [39.35, -87.52], [38.7, -87.5], [37.8, -88.03]],
    &[[41.76, -86.8], [41.7, -83.45]],
    &[[41.7, -84.8], [39.1, -84.82]],
    &[[37.0, -89.18], [37.8, -88.03], [38.25, -85.75], [39.1, -84.82], [38.42, -82.59], [39.3, -81.55], [40.64, -80.52]],
    &[[36.5, -89.5], [36.65, -88.05], [36.6, -83.68]],
    &[[38.42, -82.59], [37.55, -82.0], [36.6, -83.68]],
    &[[42.0, -80.52], [39.72, -80.52], [39.72, -75.79]],
    &[[42.0, -79.76], [42.0, -75.36], [41.36, -74.7], [39.72, -75.55]],
    &[[39.47, -78.35], [38.5, -79.5], [37.25, -80.8], [37.24, -81.97]],
    &[[39.47, -78.35], [39.65, -78.15], [39.32, -77.72], [38.9, -77.04], [38.35, -77.05], [38.03, -76.35]],
    &[[36.55, -83.68], [36.55, -75.87]],
    &[[36.55, -81.7], [35.8, -83.0], [35.0, -84.32]],
    &[[35.0, -90.3], [35.0, -83.1]],
    &[[35.2, -83.1], [35.15, -81.0], [34.8, -80.8], [33.85, -78.55]],
    &[[35.0, -83.1], [34.0, -82.6], [32.05, -80.85]],
    &[[35.0, -85.6], [32.85, -85.18], [31.0, -85.0]],
    &[[35.0, -88.2], [31.0, -88.45], [30.35, -88.4]],
    &[[30.7, -81.45], [30.65, -82.2], [30.71, -84.86], [31.0, -85.0], [31.0, -87.6]],
];

pub const US_STATE_LABELS: &[MapLabel] = &[
    MapLabel { code: "CA", lat: 37.2, lon: -119.6 },
    MapLabel { code: "NV", lat: 39.3, lon: -116.8 },
    MapLabel { code: "UT", lat: 39.3, lon: -111.7 },
    MapLabel { code: "AZ", lat: 34.4, lon: -111.7 },
    MapLabel { code: "NM", lat: 34.4, lon: -106.1 },
    MapLabel { code: "CO", lat: 39.0, lon: -105.5 },
    MapLabel { code: "WY", lat: 43.0, lon: -107.5 },
    MapLabel { code: "MT", lat: 47.0, lon: -109.6 },
    MapLabel { code: "TX", lat: 31.5, lon: -99.3 },
    MapLabel { code: "OK", lat: 35.5, lon: -97.5 },
    MapLabel { code: "KS", lat: 38.5, lon: -98.3 },
    MapLabel { code: "NE", lat: 41.5, lon: -99.8 },
    MapLabel { code: "MO", lat: 38.4, lon: -92.5 },
    MapLabel { code: "AR", lat: 34.8, lon: -92.4 },
    MapLabel { code: "LA", lat: 31.0, lon: -92.0 },
    MapLabel { code: "IA", lat: 42.0, lon: -93.5 },
    MapLabel { code: "IL", lat: 40.0, lon: -89.2 },
    MapLabel { code: "IN", lat: 39.9, lon: -86.2 },
    MapLabel { code: "KY", lat: 37.5, lon: -85.3 },
    MapLabel { code: "TN", lat: 35.8, lon: -86.3 },
    MapLabel { code: "OH", lat: 40.4, lon: -82.7 },
    MapLabel { code: "MI", lat: 43.8, lon: -84.7 },
    MapLabel { code: "WV", lat: 38.9, lon: -80.5 },
    MapLabel { code: "VA", lat: 37.5, lon: -78.8 },
    MapLabel { code: "NC", lat: 35.6, lon: -79.4 },
    MapLabel { code: "SC", lat: 33.8, lon: -80.9 },
    MapLabel { code: "GA", lat: 32.7, lon: -83.4 },
    MapLabel { code: "FL", lat: 28.4, lon: -81.7 },
    MapLabel { code: "PA", lat: 40.9, lon: -77.8 },
    MapLabel { code: "NY", lat: 42.9, lon: -75.5 },
    MapLabel { code: "AL", lat: 32.8, lon: -86.8 },
    MapLabel { code: "MS", lat: 32.7, lon: -89.7 },
];

pub const US_AVIATION_HUBS: &[MapLabel] = &[
    MapLabel { code: "LAX", lat: 33.94, lon: -118.41 },
    MapLabel { code: "LAS", lat: 36.08, lon: -115.15 },
    MapLabel { code: "DEN", lat: 39.86, lon: -104.67 },
    MapLabel { code: "ABQ", lat: 35.04, lon: -106.61 },
    MapLabel { code: "DFW", lat: 32.9, lon: -97.04 },
    MapLabel { code: "MCI", lat: 39.3, lon: -94.71 },
    MapLabel { code: "STL", lat: 38.75, lon: -90.37 },
    MapLabel { code: "ORD", lat: 41.97, lon: -87.91 },
    MapLabel { code: "BNA", lat: 36.12, lon: -86.68 },
    MapLabel { code: "CVG", lat: 39.05, lon: -84.67 },
    MapLabel { code: "ATL", lat: 33.64, lon: -84.43 },
    MapLabel { code: "CLT", lat: 35.21, lon: -80.94 },
    MapLabel { code: "JFK", lat: 40.64, lon: -73.78 },
    MapLabel { code: "MIA", lat: 25.79, lon: -80.29 },
    MapLabel { code: "SEA", lat: 47.45, lon: -122.31 },
];

pub const EXTRA_US_LANDMARKS: &[Landmark] = &[
    Landmark { id: "grand-canyon", name: "Grand Canyon, AZ", emoji: "🏜️", lat: 36.10, lon: -112.11, f: 0.0, side: "WINDOW SEAT", vibe: "A mile-deep slice of geologic time right beneath the wings." },
    Landmark { id: "monument-valley", name: "Monument Valley, UT/AZ", emoji: "🗿", lat: 36.99, lon: -110.10, f: 0.0, side: "WINDOW SEAT", vibe: "Classic western sandstone buttes glowing amber from FL350." },
    Landmark { id: "pikes-peak", name: "Front Range & Pikes Peak, CO", emoji: "🏔️", lat: 38.84, lon: -105.04, f: 0.0, side: "WINDOW SEAT", vibe: "Rocky Mountain crestline dividing plains from high desert." },
    Landmark { id: "golden-gate", name: "Golden Gate Bridge, CA", emoji: "🌉", lat: 37.82, lon: -122.48, f: 0.0, side: "WINDOW SEAT", vibe: "Fog-draped Pacific gatekeeper over San Francisco Bay." },
    Landmark { id: "lake-tahoe", name: "Lake Tahoe, CA/NV", emoji: "💎", lat: 39.09, lon: -120.03, f: 0.0, side: "WINDOW SEAT", vibe: "Sapphire alpine bowl wedged in the Sierra Nevada." },
    Landmark { id: "yellowstone", name: "Yellowstone Plateau, WY", emoji: "🌋", lat: 44.43, lon: -110.59, f: 0.0, side: "WINDOW SEAT", vibe: "Supervolcano basin dotted with thermal lakes and pines." },
    Landmark { id: "rainier", name: "Mount Rainier, WA", emoji: "🗻", lat: 46.85, lon: -121.76, f: 0.0, side: "WINDOW SEAT", vibe: "Glacier-crowned Cascade giant punching above the cloud deck." },
    Landmark { id: "chicago", name: "Chicago Skyline & Lake Michigan", emoji: "🏙️", lat: 41.88, lon: -87.62, f: 0.0, side: "WINDOW SEAT", vibe: "Straight-edge street grid crashing into an inland sea." },
    Landmark { id: "niagara", name: "Niagara Falls, NY/ON", emoji: "💦", lat: 43.09, lon: -79.07, f: 0.0, side: "WINDOW SEAT", vibe: "Misty river plunge connecting Lake Erie and Lake Ontario." },
    Landmark { id: "statue-liberty", name: "Manhattan & Statue of Liberty", emoji: "🗽", lat: 40.69, lon: -74.04, f: 0.0, side: "WINDOW SEAT", vibe: "Island skyline sparkle on final into the NYC metroplex." },
    Landmark { id: "smokies", name: "Great Smoky Mountains, TN/NC", emoji: "🌫️", lat: 35.61, lon: -83.49, f: 0.0, side: "WINDOW SEAT", vibe: "Blue-hazed Appalachian folds rolling toward the Piedmont." },
    Landmark { id: "everglades", name: "Everglades River of Grass, FL", emoji: "🐊", lat: 25.75, lon: -80.93, f: 0.0, side: "WINDOW SEAT", vibe: "Emerald sawgrass channels glittering before South Florida approach." },
    Landmark { id: "cape-canaveral", name: "Space Coast / Cape Canaveral", emoji: "🚀", lat: 28.57, lon: -80.65, f: 0.0, side: "WINDOW SEAT", vibe: "Rocket pads and barrier islands along the Atlantic surf." },
    Landmark { id: "big-bend", name: "Big Bend & Rio Grande, TX", emoji: "🌵", lat: 29.25, lon: -103.25, f: 0.0, side: "WINDOW SEAT", vibe: "Chihuahuan desert canyons curving along the border." },
    Landmark { id: "lake-powell", name: "Lake Powell & Glen Canyon", emoji: "🏞️", lat: 37.07, lon: -111.24, f: 0.0, side: "WINDOW SEAT", vibe: "Electric turquoise fingers carved through red slickrock." },
];
