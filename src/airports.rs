use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AirportEntry {
    pub iata: &'static str,
    pub icao: &'static str,
    pub name: &'static str,
    pub city: &'static str,
    pub lat: f64,
    pub lon: f64,
    #[serde(rename = "elevFt")]
    pub elev_ft: f64,
    pub tz: &'static str,
    #[serde(rename = "defaultGate")]
    pub default_gate: &'static str,
}

pub const AIRPORTS_CATALOG: &[AirportEntry] = &[
    // Major US Hubs & Focus Cities
    AirportEntry { iata: "PHX", icao: "KPHX", name: "Phoenix Sky Harbor Intl", city: "Phoenix, AZ", lat: 33.4343, lon: -112.0116, elev_ft: 1135.0, tz: "America/Phoenix", default_gate: "Terminal 4 • Gate E9" },
    AirportEntry { iata: "IAD", icao: "KIAD", name: "Washington Dulles Intl", city: "Dulles, VA", lat: 38.9445, lon: -77.4558, elev_ft: 313.0, tz: "America/New_York", default_gate: "Concourse D • Gate D24" },
    AirportEntry { iata: "DCA", icao: "KDCA", name: "Reagan National", city: "Arlington, VA", lat: 38.8512, lon: -77.0402, elev_ft: 15.0, tz: "America/New_York", default_gate: "Terminal 2 • Gate C28" },
    AirportEntry { iata: "BWI", icao: "KBWI", name: "Baltimore/Washington Intl", city: "Baltimore, MD", lat: 39.1774, lon: -76.6684, elev_ft: 146.0, tz: "America/New_York", default_gate: "Concourse A • Gate A10" },
    AirportEntry { iata: "JFK", icao: "KJFK", name: "John F. Kennedy Intl", city: "New York, NY", lat: 40.6413, lon: -73.7781, elev_ft: 13.0, tz: "America/New_York", default_gate: "Terminal 4 • Gate B24" },
    AirportEntry { iata: "LGA", icao: "KLGA", name: "LaGuardia Airport", city: "New York, NY", lat: 40.7769, lon: -73.8740, elev_ft: 21.0, tz: "America/New_York", default_gate: "Terminal B • Gate 14" },
    AirportEntry { iata: "EWR", icao: "KEWR", name: "Newark Liberty Intl", city: "Newark, NJ", lat: 40.6895, lon: -74.1745, elev_ft: 18.0, tz: "America/New_York", default_gate: "Terminal C • Gate C92" },
    AirportEntry { iata: "BOS", icao: "KBOS", name: "Boston Logan Intl", city: "Boston, MA", lat: 42.3656, lon: -71.0096, elev_ft: 20.0, tz: "America/New_York", default_gate: "Terminal B • Gate B22" },
    AirportEntry { iata: "LAX", icao: "KLAX", name: "Los Angeles Intl", city: "Los Angeles, CA", lat: 33.9416, lon: -118.4085, elev_ft: 125.0, tz: "America/Los_Angeles", default_gate: "Terminal 7 • Gate 73" },
    AirportEntry { iata: "SFO", icao: "KSFO", name: "San Francisco Intl", city: "San Francisco, CA", lat: 37.6213, lon: -122.3790, elev_ft: 13.0, tz: "America/Los_Angeles", default_gate: "Terminal 3 • Gate F12" },
    AirportEntry { iata: "SAN", icao: "KSAN", name: "San Diego Intl", city: "San Diego, CA", lat: 32.7338, lon: -117.1933, elev_ft: 17.0, tz: "America/Los_Angeles", default_gate: "Terminal 2 • Gate 34" },
    AirportEntry { iata: "SEA", icao: "KSEA", name: "Seattle-Tacoma Intl", city: "Seattle, WA", lat: 47.4502, lon: -122.3088, elev_ft: 433.0, tz: "America/Los_Angeles", default_gate: "Concourse N • Gate N10" },
    AirportEntry { iata: "PDX", icao: "KPDX", name: "Portland Intl", city: "Portland, OR", lat: 45.5898, lon: -122.5951, elev_ft: 31.0, tz: "America/Los_Angeles", default_gate: "Concourse E • Gate E4" },
    AirportEntry { iata: "LAS", icao: "KLAS", name: "Harry Reid Intl", city: "Las Vegas, NV", lat: 36.0840, lon: -115.1537, elev_ft: 2181.0, tz: "America/Los_Angeles", default_gate: "Terminal 1 • Gate C16" },
    AirportEntry { iata: "DEN", icao: "KDEN", name: "Denver Intl", city: "Denver, CO", lat: 39.8561, lon: -104.6737, elev_ft: 5431.0, tz: "America/Denver", default_gate: "Concourse B • Gate B32" },
    AirportEntry { iata: "SLC", icao: "KSLC", name: "Salt Lake City Intl", city: "Salt Lake City, UT", lat: 40.7899, lon: -111.9791, elev_ft: 4227.0, tz: "America/Denver", default_gate: "Concourse A • Gate A15" },
    AirportEntry { iata: "ORD", icao: "KORD", name: "Chicago O'Hare Intl", city: "Chicago, IL", lat: 41.9742, lon: -87.9073, elev_ft: 672.0, tz: "America/Chicago", default_gate: "Terminal 1 • Gate B11" },
    AirportEntry { iata: "MDW", icao: "KMDW", name: "Chicago Midway Intl", city: "Chicago, IL", lat: 41.7868, lon: -87.7522, elev_ft: 620.0, tz: "America/Chicago", default_gate: "Concourse B • Gate B14" },
    AirportEntry { iata: "DFW", icao: "KDFW", name: "Dallas/Fort Worth Intl", city: "Dallas, TX", lat: 32.8998, lon: -97.0403, elev_ft: 607.0, tz: "America/Chicago", default_gate: "Terminal C • Gate C18" },
    AirportEntry { iata: "DAL", icao: "KDAL", name: "Dallas Love Field", city: "Dallas, TX", lat: 32.8471, lon: -96.8518, elev_ft: 487.0, tz: "America/Chicago", default_gate: "Gate 9" },
    AirportEntry { iata: "IAH", icao: "KIAH", name: "George Bush Intercontinental", city: "Houston, TX", lat: 29.9902, lon: -95.3368, elev_ft: 97.0, tz: "America/Chicago", default_gate: "Terminal C • Gate C31" },
    AirportEntry { iata: "HOU", icao: "KHOU", name: "William P. Hobby", city: "Houston, TX", lat: 29.6454, lon: -95.2789, elev_ft: 46.0, tz: "America/Chicago", default_gate: "Gate 42" },
    AirportEntry { iata: "AUS", icao: "KAUS", name: "Austin-Bergstrom Intl", city: "Austin, TX", lat: 30.1975, lon: -97.6664, elev_ft: 542.0, tz: "America/Chicago", default_gate: "Gate 17" },
    AirportEntry { iata: "SAT", icao: "KSAT", name: "San Antonio Intl", city: "San Antonio, TX", lat: 29.5337, lon: -98.4698, elev_ft: 809.0, tz: "America/Chicago", default_gate: "Terminal A • Gate A6" },
    AirportEntry { iata: "ATL", icao: "KATL", name: "Hartsfield-Jackson Atlanta", city: "Atlanta, GA", lat: 33.6407, lon: -84.4277, elev_ft: 1026.0, tz: "America/New_York", default_gate: "Concourse B • Gate B18" },
    AirportEntry { iata: "MIA", icao: "KMIA", name: "Miami Intl", city: "Miami, FL", lat: 25.7959, lon: -80.2870, elev_ft: 8.0, tz: "America/New_York", default_gate: "Concourse D • Gate D22" },
    AirportEntry { iata: "FLL", icao: "KFLL", name: "Fort Lauderdale-Hollywood", city: "Fort Lauderdale, FL", lat: 26.0726, lon: -80.1527, elev_ft: 9.0, tz: "America/New_York", default_gate: "Terminal 3 • Gate F5" },
    AirportEntry { iata: "MCO", icao: "KMCO", name: "Orlando Intl", city: "Orlando, FL", lat: 28.4312, lon: -81.3081, elev_ft: 96.0, tz: "America/New_York", default_gate: "Terminal B • Gate 43" },
    AirportEntry { iata: "TPA", icao: "KTPA", name: "Tampa Intl", city: "Tampa, FL", lat: 27.9755, lon: -82.5332, elev_ft: 26.0, tz: "America/New_York", default_gate: "Airside C • Gate C35" },
    AirportEntry { iata: "CLT", icao: "KCLT", name: "Charlotte Douglas Intl", city: "Charlotte, NC", lat: 35.2140, lon: -80.9431, elev_ft: 748.0, tz: "America/New_York", default_gate: "Concourse B • Gate B8" },
    AirportEntry { iata: "RDU", icao: "KRDU", name: "Raleigh-Durham Intl", city: "Raleigh, NC", lat: 35.8801, lon: -78.7880, elev_ft: 435.0, tz: "America/New_York", default_gate: "Terminal 2 • Gate C14" },
    AirportEntry { iata: "DTW", icao: "KDTW", name: "Detroit Metro Wayne County", city: "Detroit, MI", lat: 42.2162, lon: -83.3554, elev_ft: 645.0, tz: "America/Detroit", default_gate: "McNamara • Gate A38" },
    AirportEntry { iata: "MSP", icao: "KMSP", name: "Minneapolis-St. Paul Intl", city: "Minneapolis, MN", lat: 44.8848, lon: -93.2223, elev_ft: 841.0, tz: "America/Chicago", default_gate: "Terminal 1 • Gate F8" },
    AirportEntry { iata: "STL", icao: "KSTL", name: "St. Louis Lambert Intl", city: "St. Louis, MO", lat: 38.7487, lon: -90.3700, elev_ft: 618.0, tz: "America/Chicago", default_gate: "Terminal 2 • Gate E16" },
    AirportEntry { iata: "MCI", icao: "KMCI", name: "Kansas City Intl", city: "Kansas City, MO", lat: 39.2976, lon: -94.7139, elev_ft: 1026.0, tz: "America/Chicago", default_gate: "Concourse B • Gate B45" },
    AirportEntry { iata: "BNA", icao: "KBNA", name: "Nashville Intl", city: "Nashville, TN", lat: 36.1263, lon: -86.6774, elev_ft: 599.0, tz: "America/Chicago", default_gate: "Concourse C • Gate C11" },
    AirportEntry { iata: "CVG", icao: "KCVG", name: "Cincinnati/N. Kentucky Intl", city: "Hebron, KY", lat: 39.0488, lon: -84.6678, elev_ft: 896.0, tz: "America/New_York", default_gate: "Concourse B • Gate B12" },
    AirportEntry { iata: "CLE", icao: "KCLE", name: "Cleveland Hopkins Intl", city: "Cleveland, OH", lat: 41.4117, lon: -81.8498, elev_ft: 791.0, tz: "America/New_York", default_gate: "Concourse C • Gate C16" },
    AirportEntry { iata: "CMH", icao: "KCMH", name: "John Glenn Columbus Intl", city: "Columbus, OH", lat: 39.9980, lon: -82.8919, elev_ft: 815.0, tz: "America/New_York", default_gate: "Concourse B • Gate B24" },
    AirportEntry { iata: "IND", icao: "KIND", name: "Indianapolis Intl", city: "Indianapolis, IN", lat: 39.7173, lon: -86.2944, elev_ft: 797.0, tz: "America/Indiana/Indianapolis", default_gate: "Concourse B • Gate B9" },
    AirportEntry { iata: "PIT", icao: "KPIT", name: "Pittsburgh Intl", city: "Pittsburgh, PA", lat: 40.4915, lon: -80.2329, elev_ft: 1203.0, tz: "America/New_York", default_gate: "Concourse B • Gate B28" },
    AirportEntry { iata: "PHL", icao: "KPHL", name: "Philadelphia Intl", city: "Philadelphia, PA", lat: 39.8729, lon: -75.2437, elev_ft: 36.0, tz: "America/New_York", default_gate: "Terminal C • Gate C20" },
    AirportEntry { iata: "MSY", icao: "KMSY", name: "Louis Armstrong New Orleans", city: "New Orleans, LA", lat: 29.9934, lon: -90.2580, elev_ft: 4.0, tz: "America/Chicago", default_gate: "Concourse B • Gate B10" },
    // Regional & Secondary US Airports
    AirportEntry { iata: "ABQ", icao: "KABQ", name: "Albuquerque Intl Sunport", city: "Albuquerque, NM", lat: 35.0402, lon: -106.6090, elev_ft: 5355.0, tz: "America/Denver", default_gate: "Concourse A • Gate A4" },
    AirportEntry { iata: "TUS", icao: "KTUS", name: "Tucson Intl", city: "Tucson, AZ", lat: 32.1161, lon: -110.9410, elev_ft: 2643.0, tz: "America/Phoenix", default_gate: "Concourse B • Gate B3" },
    AirportEntry { iata: "OKC", icao: "KOKC", name: "Will Rogers World", city: "Oklahoma City, OK", lat: 35.3931, lon: -97.6007, elev_ft: 1295.0, tz: "America/Chicago", default_gate: "Gate 18" },
    AirportEntry { iata: "TUL", icao: "KTUL", name: "Tulsa Intl", city: "Tulsa, OK", lat: 36.1984, lon: -95.8881, elev_ft: 677.0, tz: "America/Chicago", default_gate: "Concourse B • Gate B22" },
    AirportEntry { iata: "OMA", icao: "KOMA", name: "Eppley Airfield", city: "Omaha, NE", lat: 41.3032, lon: -95.8941, elev_ft: 984.0, tz: "America/Chicago", default_gate: "Gate A4" },
    AirportEntry { iata: "DSM", icao: "KDSM", name: "Des Moines Intl", city: "Des Moines, IA", lat: 41.5340, lon: -93.6631, elev_ft: 958.0, tz: "America/Chicago", default_gate: "Gate A2" },
    AirportEntry { iata: "MKE", icao: "KMKE", name: "Milwaukee Mitchell Intl", city: "Milwaukee, WI", lat: 42.9472, lon: -87.8966, elev_ft: 723.0, tz: "America/Chicago", default_gate: "Concourse D • Gate D34" },
    AirportEntry { iata: "BUF", icao: "KBUF", name: "Buffalo Niagara Intl", city: "Buffalo, NY", lat: 42.9405, lon: -78.7322, elev_ft: 728.0, tz: "America/New_York", default_gate: "Gate 12" },
    AirportEntry { iata: "SYR", icao: "KSYR", name: "Syracuse Hancock Intl", city: "Syracuse, NY", lat: 43.1112, lon: -76.1063, elev_ft: 421.0, tz: "America/New_York", default_gate: "Gate 22" },
    AirportEntry { iata: "ROC", icao: "KROC", name: "Greater Rochester Intl", city: "Rochester, NY", lat: 43.1189, lon: -77.6724, elev_ft: 559.0, tz: "America/New_York", default_gate: "Gate B4" },
    AirportEntry { iata: "ALB", icao: "KALB", name: "Albany Intl", city: "Albany, NY", lat: 42.7483, lon: -73.8017, elev_ft: 285.0, tz: "America/New_York", default_gate: "Gate B7" },
    AirportEntry { iata: "PVD", icao: "KPVD", name: "Rhode Island T.F. Green", city: "Providence, RI", lat: 41.7240, lon: -71.4282, elev_ft: 55.0, tz: "America/New_York", default_gate: "Gate 14" },
    AirportEntry { iata: "BDL", icao: "KBDL", name: "Bradley Intl", city: "Hartford, CT", lat: 41.9389, lon: -72.6832, elev_ft: 173.0, tz: "America/New_York", default_gate: "Gate A5" },
    AirportEntry { iata: "ORF", icao: "KORF", name: "Norfolk Intl", city: "Norfolk, VA", lat: 36.8946, lon: -76.2012, elev_ft: 26.0, tz: "America/New_York", default_gate: "Gate B20" },
    AirportEntry { iata: "RIC", icao: "KRIC", name: "Richmond Intl", city: "Richmond, VA", lat: 37.5052, lon: -77.3197, elev_ft: 167.0, tz: "America/New_York", default_gate: "Gate B6" },
    AirportEntry { iata: "CHS", icao: "KCHS", name: "Charleston Intl", city: "Charleston, SC", lat: 32.8986, lon: -80.0405, elev_ft: 46.0, tz: "America/New_York", default_gate: "Gate B4" },
    AirportEntry { iata: "SAV", icao: "KSAV", name: "Savannah/Hilton Head Intl", city: "Savannah, GA", lat: 32.1276, lon: -81.2021, elev_ft: 50.0, tz: "America/New_York", default_gate: "Gate 8" },
    AirportEntry { iata: "JAX", icao: "KJAX", name: "Jacksonville Intl", city: "Jacksonville, FL", lat: 30.4941, lon: -81.6879, elev_ft: 30.0, tz: "America/New_York", default_gate: "Gate A6" },
    AirportEntry { iata: "RSW", icao: "KRSW", name: "Southwest Florida Intl", city: "Fort Myers, FL", lat: 26.5362, lon: -81.7552, elev_ft: 30.0, tz: "America/New_York", default_gate: "Gate D2" },
    AirportEntry { iata: "PBI", icao: "KPBI", name: "Palm Beach Intl", city: "West Palm Beach, FL", lat: 26.6832, lon: -80.0956, elev_ft: 19.0, tz: "America/New_York", default_gate: "Gate C8" },
    AirportEntry { iata: "SRQ", icao: "KSRQ", name: "Sarasota-Bradenton Intl", city: "Sarasota, FL", lat: 27.3954, lon: -82.5544, elev_ft: 30.0, tz: "America/New_York", default_gate: "Gate B5" },
    AirportEntry { iata: "EYW", icao: "KEYW", name: "Key West Intl", city: "Key West, FL", lat: 24.5561, lon: -81.7596, elev_ft: 3.0, tz: "America/New_York", default_gate: "Gate 2" },
    AirportEntry { iata: "MEM", icao: "KMEM", name: "Memphis Intl", city: "Memphis, TN", lat: 35.0424, lon: -89.9767, elev_ft: 341.0, tz: "America/Chicago", default_gate: "Gate B16" },
    AirportEntry { iata: "BHM", icao: "KBHM", name: "Birmingham-Shuttlesworth", city: "Birmingham, AL", lat: 33.5629, lon: -86.7535, elev_ft: 650.0, tz: "America/Chicago", default_gate: "Gate A4" },
    AirportEntry { iata: "SDF", icao: "KSDF", name: "Louisville Muhammad Ali", city: "Louisville, KY", lat: 38.1744, lon: -85.7360, elev_ft: 501.0, tz: "America/Kentucky/Louisville", default_gate: "Gate B10" },
    AirportEntry { iata: "LEX", icao: "KLEX", name: "Blue Grass Airport", city: "Lexington, KY", lat: 38.0365, lon: -84.6059, elev_ft: 979.0, tz: "America/New_York", default_gate: "Gate B3" },
    AirportEntry { iata: "CRW", icao: "KCRW", name: "West Virginia Intl Yeager", city: "Charleston, WV", lat: 38.3731, lon: -81.5932, elev_ft: 981.0, tz: "America/New_York", default_gate: "Gate A2" },
    AirportEntry { iata: "GSO", icao: "KGSO", name: "Piedmont Triad Intl", city: "Greensboro, NC", lat: 36.0978, lon: -79.9373, elev_ft: 925.0, tz: "America/New_York", default_gate: "Gate 44" },
    AirportEntry { iata: "TYS", icao: "KTYS", name: "McGhee Tyson Airport", city: "Knoxville, TN", lat: 35.8110, lon: -83.9940, elev_ft: 981.0, tz: "America/New_York", default_gate: "Gate 7" },
    AirportEntry { iata: "AVL", icao: "KAVL", name: "Asheville Regional", city: "Asheville, NC", lat: 35.4362, lon: -82.5418, elev_ft: 2165.0, tz: "America/New_York", default_gate: "Gate 5" },
    AirportEntry { iata: "MYR", icao: "KMYR", name: "Myrtle Beach Intl", city: "Myrtle Beach, SC", lat: 33.6797, lon: -78.9283, elev_ft: 25.0, tz: "America/New_York", default_gate: "Gate B2" },
    AirportEntry { iata: "GRR", icao: "KGRR", name: "Gerald R. Ford Intl", city: "Grand Rapids, MI", lat: 42.8808, lon: -85.5228, elev_ft: 794.0, tz: "America/Detroit", default_gate: "Gate B4" },
    AirportEntry { iata: "BOI", icao: "KBOI", name: "Boise Airport", city: "Boise, ID", lat: 43.5644, lon: -116.2228, elev_ft: 2871.0, tz: "America/Boise", default_gate: "Gate B14" },
    AirportEntry { iata: "GEG", icao: "KGEG", name: "Spokane Intl", city: "Spokane, WA", lat: 47.6199, lon: -117.5338, elev_ft: 2376.0, tz: "America/Los_Angeles", default_gate: "Gate B10" },
    AirportEntry { iata: "BZN", icao: "KBZN", name: "Bozeman Yellowstone Intl", city: "Bozeman, MT", lat: 45.7775, lon: -111.1530, elev_ft: 4473.0, tz: "America/Denver", default_gate: "Gate 6" },
    AirportEntry { iata: "JAC", icao: "KJAC", name: "Jackson Hole Airport", city: "Jackson, WY", lat: 43.6073, lon: -110.7377, elev_ft: 6451.0, tz: "America/Denver", default_gate: "Gate 3" },
    AirportEntry { iata: "SMF", icao: "KSMF", name: "Sacramento Intl", city: "Sacramento, CA", lat: 38.6954, lon: -121.5908, elev_ft: 27.0, tz: "America/Los_Angeles", default_gate: "Terminal A • Gate A9" },
    AirportEntry { iata: "SJC", icao: "KSJC", name: "San Jose Mineta Intl", city: "San Jose, CA", lat: 37.3626, lon: -121.9290, elev_ft: 62.0, tz: "America/Los_Angeles", default_gate: "Terminal A • Gate 11" },
    AirportEntry { iata: "OAK", icao: "KOAK", name: "Oakland Intl", city: "Oakland, CA", lat: 37.7213, lon: -122.2207, elev_ft: 9.0, tz: "America/Los_Angeles", default_gate: "Terminal 2 • Gate 25" },
    AirportEntry { iata: "BUR", icao: "KBUR", name: "Hollywood Burbank", city: "Burbank, CA", lat: 34.2007, lon: -118.3585, elev_ft: 778.0, tz: "America/Los_Angeles", default_gate: "Terminal A • Gate A4" },
    AirportEntry { iata: "SNA", icao: "KSNA", name: "John Wayne Airport", city: "Santa Ana, CA", lat: 33.6757, lon: -117.8682, elev_ft: 56.0, tz: "America/Los_Angeles", default_gate: "Terminal B • Gate 12" },
    AirportEntry { iata: "ONT", icao: "KONT", name: "Ontario Intl", city: "Ontario, CA", lat: 34.0560, lon: -117.6012, elev_ft: 944.0, tz: "America/Los_Angeles", default_gate: "Terminal 2 • Gate 205" },
    AirportEntry { iata: "PSP", icao: "KPSP", name: "Palm Springs Intl", city: "Palm Springs, CA", lat: 33.8297, lon: -116.5067, elev_ft: 477.0, tz: "America/Los_Angeles", default_gate: "Gate 8" },
    AirportEntry { iata: "FAT", icao: "KFAT", name: "Fresno Yosemite Intl", city: "Fresno, CA", lat: 36.7762, lon: -119.7181, elev_ft: 336.0, tz: "America/Los_Angeles", default_gate: "Gate 4" },
    AirportEntry { iata: "RNO", icao: "KRNO", name: "Reno-Tahoe Intl", city: "Reno, NV", lat: 39.4991, lon: -119.7681, elev_ft: 4415.0, tz: "America/Los_Angeles", default_gate: "Gate C5" },
    AirportEntry { iata: "COS", icao: "KCOS", name: "Colorado Springs Airport", city: "Colorado Springs, CO", lat: 38.8058, lon: -104.7008, elev_ft: 6187.0, tz: "America/Denver", default_gate: "Gate 7" },
    AirportEntry { iata: "ELP", icao: "KELP", name: "El Paso Intl", city: "El Paso, TX", lat: 31.8072, lon: -106.3776, elev_ft: 3958.0, tz: "America/Denver", default_gate: "Gate B3" },
    AirportEntry { iata: "ICT", icao: "KICT", name: "Wichita Dwight D. Eisenhower", city: "Wichita, KS", lat: 37.6499, lon: -97.4331, elev_ft: 1333.0, tz: "America/Chicago", default_gate: "Gate 6" },
    AirportEntry { iata: "LIT", icao: "KLIT", name: "Bill and Hillary Clinton Natl", city: "Little Rock, AR", lat: 34.7294, lon: -92.2243, elev_ft: 262.0, tz: "America/Chicago", default_gate: "Gate 5" },
    AirportEntry { iata: "ANC", icao: "PANC", name: "Ted Stevens Anchorage Intl", city: "Anchorage, AK", lat: 61.1743, lon: -149.9962, elev_ft: 152.0, tz: "America/Anchorage", default_gate: "Concourse C • Gate C4" },
    AirportEntry { iata: "HNL", icao: "PHNL", name: "Daniel K. Inouye Intl", city: "Honolulu, HI", lat: 21.3187, lon: -157.9225, elev_ft: 13.0, tz: "Pacific/Honolulu", default_gate: "Terminal 2 • Gate G6" },
    AirportEntry { iata: "OGG", icao: "PHOG", name: "Kahului Airport", city: "Maui, HI", lat: 20.8986, lon: -156.4305, elev_ft: 54.0, tz: "Pacific/Honolulu", default_gate: "Gate 21" },
    AirportEntry { iata: "KOA", icao: "PHKO", name: "Ellison Onizuka Kona Intl", city: "Kailua-Kona, HI", lat: 19.7388, lon: -156.0456, elev_ft: 47.0, tz: "Pacific/Honolulu", default_gate: "Gate 6" },
    AirportEntry { iata: "LIH", icao: "PHLI", name: "Lihue Airport", city: "Lihue, HI", lat: 21.9760, lon: -159.3390, elev_ft: 153.0, tz: "Pacific/Honolulu", default_gate: "Gate 4" },
    AirportEntry { iata: "SJU", icao: "TJSJ", name: "Luis Muñoz Marín Intl", city: "San Juan, PR", lat: 18.4394, lon: -66.0018, elev_ft: 9.0, tz: "America/Puerto_Rico", default_gate: "Terminal B • Gate B6" },
    // Key International Airports
    AirportEntry { iata: "YYZ", icao: "CYYZ", name: "Toronto Pearson Intl", city: "Toronto, ON", lat: 43.6777, lon: -79.6248, elev_ft: 569.0, tz: "America/Toronto", default_gate: "Terminal 1 • Gate F62" },
    AirportEntry { iata: "YVR", icao: "CYVR", name: "Vancouver Intl", city: "Vancouver, BC", lat: 49.1947, lon: -123.1839, elev_ft: 14.0, tz: "America/Vancouver", default_gate: "Gate E85" },
    AirportEntry { iata: "YUL", icao: "CYUL", name: "Montréal-Trudeau Intl", city: "Montreal, QC", lat: 45.4706, lon: -73.7408, elev_ft: 118.0, tz: "America/Toronto", default_gate: "Gate A52" },
    AirportEntry { iata: "YYC", icao: "CYYC", name: "Calgary Intl", city: "Calgary, AB", lat: 51.1139, lon: -114.0203, elev_ft: 3557.0, tz: "America/Edmonton", default_gate: "Gate E71" },
    AirportEntry { iata: "MEX", icao: "MMMX", name: "Benito Juárez Intl", city: "Mexico City, MX", lat: 19.4363, lon: -99.0721, elev_ft: 7316.0, tz: "America/Mexico_City", default_gate: "Terminal 1 • Gate 28" },
    AirportEntry { iata: "CUN", icao: "MMUN", name: "Cancún Intl", city: "Cancún, MX", lat: 21.0365, lon: -86.8771, elev_ft: 22.0, tz: "America/Cancun", default_gate: "Terminal 3 • Gate C14" },
    AirportEntry { iata: "LHR", icao: "EGLL", name: "London Heathrow", city: "London, UK", lat: 51.4700, lon: -0.4543, elev_ft: 83.0, tz: "Europe/London", default_gate: "Terminal 2 • Gate B36" },
    AirportEntry { iata: "CDG", icao: "LFPG", name: "Paris Charles de Gaulle", city: "Paris, FR", lat: 49.0097, lon: 2.5479, elev_ft: 392.0, tz: "Europe/Paris", default_gate: "Terminal 2E • Gate K34" },
    AirportEntry { iata: "AMS", icao: "EHAM", name: "Amsterdam Schiphol", city: "Amsterdam, NL", lat: 52.3105, lon: 4.7683, elev_ft: -11.0, tz: "Europe/Amsterdam", default_gate: "Pier E • Gate E18" },
    AirportEntry { iata: "FRA", icao: "EDDF", name: "Frankfurt Airport", city: "Frankfurt, DE", lat: 50.0379, lon: 8.5622, elev_ft: 364.0, tz: "Europe/Berlin", default_gate: "Terminal 1 • Gate Z19" },
    AirportEntry { iata: "MAD", icao: "LEMD", name: "Adolfo Suárez Madrid-Barajas", city: "Madrid, ES", lat: 40.4983, lon: -3.5676, elev_ft: 2000.0, tz: "Europe/Madrid", default_gate: "Terminal 4 • Gate S20" },
    AirportEntry { iata: "DUB", icao: "EIDW", name: "Dublin Airport", city: "Dublin, IE", lat: 53.4213, lon: -6.2701, elev_ft: 242.0, tz: "Europe/Dublin", default_gate: "Terminal 2 • Gate 408" },
    AirportEntry { iata: "KEF", icao: "BIKF", name: "Keflavík Intl", city: "Reykjavík, IS", lat: 63.9850, lon: -22.6056, elev_ft: 171.0, tz: "Atlantic/Reykjavik", default_gate: "Gate C28" },
    AirportEntry { iata: "NRT", icao: "RJAA", name: "Narita Intl", city: "Tokyo, JP", lat: 35.7720, lon: 140.3929, elev_ft: 141.0, tz: "Asia/Tokyo", default_gate: "Terminal 1 • Gate 34" },
    AirportEntry { iata: "HND", icao: "RJTT", name: "Tokyo Haneda", city: "Tokyo, JP", lat: 35.5494, lon: 139.7798, elev_ft: 35.0, tz: "Asia/Tokyo", default_gate: "Terminal 3 • Gate 112" },
    AirportEntry { iata: "ICN", icao: "RKSI", name: "Incheon Intl", city: "Seoul, KR", lat: 37.4602, lon: 126.4407, elev_ft: 23.0, tz: "Asia/Seoul", default_gate: "Terminal 2 • Gate 253" },
    AirportEntry { iata: "SYD", icao: "YSSY", name: "Sydney Kingsford Smith", city: "Sydney, AU", lat: -33.9399, lon: 151.1753, elev_ft: 21.0, tz: "Australia/Sydney", default_gate: "Terminal 1 • Gate 32" },
    AirportEntry { iata: "AKL", icao: "NZAA", name: "Auckland Airport", city: "Auckland, NZ", lat: -37.0082, lon: 174.7850, elev_ft: 23.0, tz: "Pacific/Auckland", default_gate: "Gate 8" },
    AirportEntry { iata: "DXB", icao: "OMDB", name: "Dubai Intl", city: "Dubai, AE", lat: 25.2532, lon: 55.3657, elev_ft: 62.0, tz: "Asia/Dubai", default_gate: "Concourse B • Gate B19" },
    AirportEntry { iata: "SIN", icao: "WSSS", name: "Singapore Changi", city: "Singapore, SG", lat: 1.3644, lon: 103.9915, elev_ft: 22.0, tz: "Asia/Singapore", default_gate: "Terminal 3 • Gate B4" },
];

pub fn lookup_airport(code: &str) -> Option<&'static AirportEntry> {
    let q = code.trim().to_uppercase();
    if q.is_empty() {
        return None;
    }
    AIRPORTS_CATALOG
        .iter()
        .find(|a| a.iata == q || a.icao == q)
}

pub fn search_airports(query: &str, limit: usize) -> Vec<&'static AirportEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return AIRPORTS_CATALOG.iter().take(limit).collect();
    }
    let mut exact = Vec::new();
    let mut partial = Vec::new();
    for ap in AIRPORTS_CATALOG {
        if ap.iata.to_lowercase() == q || ap.icao.to_lowercase() == q {
            exact.push(ap);
        } else if ap.iata.to_lowercase().contains(&q)
            || ap.icao.to_lowercase().contains(&q)
            || ap.name.to_lowercase().contains(&q)
            || ap.city.to_lowercase().contains(&q)
        {
            partial.push(ap);
        }
    }
    exact.extend(partial);
    exact.truncate(limit);
    exact
}
