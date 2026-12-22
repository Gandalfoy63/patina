//! Performance people share through the Depot (section 8.14): the summary
//! of a play session, grouped on the game page by kind of computer, GPU and
//! the emulator settings variant in use ("Steam Deck, Deck settings: 40 FPS
//! average").

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::emulator_data::{HardwarePreset, is_valid_emulator_id};
use crate::saves::is_valid_game_key;

pub const MAX_HARDWARE_NAME_CHARS: usize = 100;
/// Above any display's refresh rate; a higher value is a broken log.
pub const MAX_FPS: f32 = 1000.0;
/// Shorter sessions say little about how a game runs.
pub const MIN_REPORT_SECONDS: u32 = 60;
const MAX_REPORT_SECONDS: u32 = 7 * 24 * 60 * 60;

/// Body of `POST /api/v1/social/performance`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewPerformanceReport {
    pub game_key: String,
    pub device: HardwarePreset,
    pub cpu: String,
    pub gpu: String,
    pub emulator_id: Option<String>,
    /// The variant of shared emulator settings in use, if any.
    pub settings_preset: Option<HardwarePreset>,
    pub average_fps: f32,
    /// The frame rate of the slowest 1 % of frames.
    pub low_fps: f32,
    pub stutter_count: u32,
    pub duration_seconds: u32,
}

/// Reports with the same hardware and settings, with their medians.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PerformanceGroup {
    pub device: HardwarePreset,
    pub gpu: String,
    pub emulator_id: Option<String>,
    pub settings_preset: Option<HardwarePreset>,
    pub report_count: u32,
    pub average_fps: f32,
    pub low_fps: f32,
    #[ts(type = "number")]
    pub updated_at: i64,
}

/// Answer of `GET /api/v1/social/performance?game_key=`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GamePerformance {
    /// Most reports first.
    pub groups: Vec<PerformanceGroup>,
    pub my_report_count: u32,
}

fn is_valid_hardware_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.chars().count() <= MAX_HARDWARE_NAME_CHARS
        && !name.chars().any(char::is_control)
}

fn is_valid_fps(fps: f32) -> bool {
    fps.is_finite() && fps > 0.0 && fps <= MAX_FPS
}

pub fn is_valid_report(report: &NewPerformanceReport) -> bool {
    is_valid_game_key(&report.game_key)
        && is_valid_hardware_name(&report.cpu)
        && is_valid_hardware_name(&report.gpu)
        && report
            .emulator_id
            .as_deref()
            .is_none_or(is_valid_emulator_id)
        && is_valid_fps(report.average_fps)
        && is_valid_fps(report.low_fps)
        && report.low_fps <= report.average_fps
        && (MIN_REPORT_SECONDS..=MAX_REPORT_SECONDS).contains(&report.duration_seconds)
}

/// The middle value; `None` for no values.
pub fn median(values: &mut [f32]) -> Option<f32> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f32::total_cmp);
    let middle = values.len() / 2;
    Some(if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report() -> NewPerformanceReport {
        NewPerformanceReport {
            game_key: "switch:celeste".to_owned(),
            device: HardwarePreset::SteamDeck,
            cpu: "AMD Custom APU 0405".to_owned(),
            gpu: "AMD Custom GPU 0405".to_owned(),
            emulator_id: Some("eden".to_owned()),
            settings_preset: Some(HardwarePreset::SteamDeck),
            average_fps: 40.0,
            low_fps: 28.5,
            stutter_count: 3,
            duration_seconds: 1800,
        }
    }

    #[test]
    fn reports_are_checked() {
        assert!(is_valid_report(&report()));
        let broken = [
            NewPerformanceReport {
                average_fps: f32::NAN,
                ..report()
            },
            NewPerformanceReport {
                low_fps: 50.0,
                ..report()
            },
            NewPerformanceReport {
                average_fps: 5000.0,
                ..report()
            },
            NewPerformanceReport {
                duration_seconds: 10,
                ..report()
            },
            NewPerformanceReport {
                gpu: "x\n".to_owned(),
                ..report()
            },
            NewPerformanceReport {
                emulator_id: Some("Eden!".to_owned()),
                ..report()
            },
        ];
        for report in broken {
            assert!(!is_valid_report(&report), "{report:?}");
        }
    }

    #[test]
    fn medians_take_the_middle() {
        assert_eq!(median(&mut []), None);
        assert_eq!(median(&mut [30.0, 10.0, 20.0]), Some(20.0));
        assert_eq!(median(&mut [40.0, 10.0, 20.0, 30.0]), Some(25.0));
    }
}
