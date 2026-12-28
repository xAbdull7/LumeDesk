use crate::models::{ScheduleMode, ThemeMode};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};

pub struct CityPreset {
    pub name: &'static str,
    pub lat: f64,
    pub lon: f64,
}

pub const CITY_PRESETS: &[CityPreset] = &[
    CityPreset { name: "Cairo", lat: 30.0444, lon: 31.2357 },
    CityPreset { name: "Alexandria", lat: 31.2001, lon: 29.9187 },
    CityPreset { name: "Riyadh", lat: 24.7136, lon: 46.6753 },
    CityPreset { name: "Jeddah", lat: 21.4858, lon: 39.1925 },
    CityPreset { name: "Dubai", lat: 25.2048, lon: 55.2708 },
    CityPreset { name: "Doha", lat: 25.2854, lon: 51.5310 },
    CityPreset { name: "Kuwait City", lat: 29.3759, lon: 47.9774 },
    CityPreset { name: "Amman", lat: 31.9539, lon: 35.9106 },
    CityPreset { name: "Casablanca", lat: 33.5731, lon: -7.5898 },
    CityPreset { name: "Istanbul", lat: 41.0082, lon: 28.9784 },
    CityPreset { name: "London", lat: 51.5072, lon: -0.1276 },
    CityPreset { name: "Paris", lat: 48.8566, lon: 2.3522 },
    CityPreset { name: "Berlin", lat: 52.5200, lon: 13.4050 },
    CityPreset { name: "Amsterdam", lat: 52.3676, lon: 4.9041 },
    CityPreset { name: "Madrid", lat: 40.4168, lon: -3.7038 },
    CityPreset { name: "New York", lat: 40.7128, lon: -74.0060 },
    CityPreset { name: "Chicago", lat: 41.8781, lon: -87.6298 },
    CityPreset { name: "Los Angeles", lat: 34.0522, lon: -118.2437 },
    CityPreset { name: "Toronto", lat: 43.6532, lon: -79.3832 },
    CityPreset { name: "Tokyo", lat: 35.6762, lon: 139.6503 },
    CityPreset { name: "Seoul", lat: 37.5665, lon: 126.9780 },
    CityPreset { name: "Singapore", lat: 1.3521, lon: 103.8198 },
    CityPreset { name: "Sydney", lat: -33.8688, lon: 151.2093 },
];

#[derive(Debug, Clone, Copy)]
pub struct LocalNow {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub minute_of_day: u16,
    pub tz_offset_hours: f64,
}

pub fn local_now() -> LocalNow {
    unsafe {
        let st = GetLocalTime();
        let mut tzi = TIME_ZONE_INFORMATION::default();
        let tz_id = GetTimeZoneInformation(&mut tzi);
        // TIME_ZONE_ID_DAYLIGHT == 2, TIME_ZONE_ID_STANDARD == 1
        let adj = match tz_id {
            2 => tzi.DaylightBias,
            1 => tzi.StandardBias,
            _ => 0,
        };
        let total_bias_min = tzi.Bias + adj;
        // Win32 defines UTC = local + bias, so local UTC offset = -bias
        let tz_offset_hours = -(total_bias_min as f64) / 60.0;
        let minute_of_day = (st.wHour as u16) * 60 + (st.wMinute as u16);
        LocalNow {
            year: st.wYear as i32,
            month: st.wMonth as u32,
            day: st.wDay as u32,
            minute_of_day,
            tz_offset_hours,
        }
    }
}

fn is_leap_year(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

fn day_of_year(year: i32, month: u32, day: u32) -> f64 {
    const CUM: [u32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let idx = month.clamp(1, 12) as usize - 1;
    let leap = if month > 2 && is_leap_year(year) { 1 } else { 0 };
    (CUM[idx] + leap + day) as f64
}

/// Offline NOAA solar equation — returns (sunrise_min, sunset_min) in local minutes [0, 1439].
/// Accurate to within ~2 minutes worldwide with zero network calls or location permissions.
pub fn compute_sun_times(
    year: i32,
    month: u32,
    day: u32,
    lat_deg: f64,
    lon_deg: f64,
    tz_offset_hours: f64,
) -> Option<(u16, u16)> {
    let doy = day_of_year(year, month, day);
    let days_in_year = if is_leap_year(year) { 366.0 } else { 365.0 };
    let gamma = (2.0 * std::f64::consts::PI / days_in_year) * (doy - 1.0);

    let eqtime = 229.18
        * (0.000075
            + 0.001868 * gamma.cos()
            - 0.032077 * gamma.sin()
            - 0.014615 * (2.0 * gamma).cos()
            - 0.040849 * (2.0 * gamma).sin());

    let decl = 0.006918
        - 0.399912 * gamma.cos()
        + 0.070257 * gamma.sin()
        - 0.006758 * (2.0 * gamma).cos()
        + 0.000907 * (2.0 * gamma).sin()
        - 0.002697 * (3.0 * gamma).cos()
        + 0.00148 * (3.0 * gamma).sin();

    let lat = lat_deg.clamp(-89.9, 89.9).to_radians();
    let zenith = 90.833_f64.to_radians();
    let cos_ha = zenith.cos() / (lat.cos() * decl.cos()) - lat.tan() * decl.tan();
    if !(-1.0..=1.0).contains(&cos_ha) {
        return None;
    }

    let ha_deg = cos_ha.acos().to_degrees();
    let sunrise_utc = 720.0 - 4.0 * (lon_deg + ha_deg) - eqtime;
    let sunset_utc = 720.0 - 4.0 * (lon_deg - ha_deg) - eqtime;

    let offset_min = tz_offset_hours * 60.0;
    let sunrise = (sunrise_utc + offset_min).rem_euclid(1440.0).round() as u16;
    let sunset = (sunset_utc + offset_min).rem_euclid(1440.0).round() as u16;
    Some((sunrise.min(1439), sunset.min(1439)))
}

pub fn fmt_minutes(m: u16) -> String {
    let m = m % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

pub fn theme_for_window(now_min: u16, light_min: u16, dark_min: u16) -> ThemeMode {
    if light_min == dark_min {
        ThemeMode::Dark
    } else if light_min < dark_min {
        if now_min >= light_min && now_min < dark_min {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        }
    } else {
        // Overnight Light window (rare edge case)
        if now_min >= light_min || now_min < dark_min {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        }
    }
}

pub struct ScheduleEval {
    pub target: ThemeMode,
    pub summary: String,
    pub next_label: String,
}

pub fn evaluate_schedule(
    mode: ScheduleMode,
    light_hour: u8,
    dark_hour: u8,
    lat: f64,
    lon: f64,
    now: LocalNow,
) -> Option<ScheduleEval> {
    match mode {
        ScheduleMode::Manual => None,
        ScheduleMode::FixedTime => {
            let lm = (light_hour.min(23) as u16) * 60;
            let dm = (dark_hour.min(23) as u16) * 60;
            let target = theme_for_window(now.minute_of_day, lm, dm);
            let next_label = match target {
                ThemeMode::Light => format!("Dark at {}", fmt_minutes(dm)),
                ThemeMode::Dark => format!("Light at {}", fmt_minutes(lm)),
            };
            Some(ScheduleEval {
                target,
                summary: format!("Light {} · Dark {}", fmt_minutes(lm), fmt_minutes(dm)),
                next_label,
            })
        }
        ScheduleMode::SunTimes => {
            let (lm, dm) = compute_sun_times(
                now.year,
                now.month,
                now.day,
                lat,
                lon,
                now.tz_offset_hours,
            )
            .unwrap_or(((light_hour.min(23) as u16) * 60, (dark_hour.min(23) as u16) * 60));
            let target = theme_for_window(now.minute_of_day, lm, dm);
            let next_label = match target {
                ThemeMode::Light => format!("Sunset at {}", fmt_minutes(dm)),
                ThemeMode::Dark => format!("Sunrise at {}", fmt_minutes(lm)),
            };
            Some(ScheduleEval {
                target,
                summary: format!("Sunrise {} · Sunset {}", fmt_minutes(lm), fmt_minutes(dm)),
                next_label,
            })
        }
    }
}
