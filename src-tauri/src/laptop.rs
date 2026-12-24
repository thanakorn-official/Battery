//! The battery of this PC.

use crate::device::{Device, Kind, Link};
use windows::Devices::Power::Battery;
use windows::System::Power::BatteryStatus;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

fn percent(part: i32, whole: i32) -> Option<u8> {
    (whole > 0)
        .then(|| (f64::from(part) * 100.0 / f64::from(whole)).round())
        .map(|percent| percent.clamp(0.0, 100.0) as u8)
}

/// What the capacities say about the battery's age. Some makers fill in the same number twice, or none.
fn health(full: i32, new: i32) -> Option<u8> {
    percent(full, new).filter(|percent| (1..100).contains(percent))
}

/// None on a PC without a battery.
pub fn read() -> Option<Device> {
    let mut power = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut power) }.ok()?;
    let report = Battery::AggregateBattery().ok()?.GetReport().ok()?;
    let status = report.Status().ok()?;
    // 255 is "unknown".
    if status == BatteryStatus::NotPresent || power.BatteryLifePercent > 100 {
        return None;
    }
    let number = |value: windows::core::Result<windows::Foundation::IReference<i32>>| {
        value.and_then(|value| value.Value()).unwrap_or_default()
    };
    let full = number(report.FullChargeCapacityInMilliwattHours());
    let new = number(report.DesignCapacityInMilliwattHours());
    let plugged = power.ACLineStatus == 1;
    Some(Device {
        id: "laptop".into(),
        name: String::new(),
        kind: Kind::Laptop,
        link: Link::Own,
        level: power.BatteryLifePercent,
        charging: plugged,
        rough: false,
        away: false,
        told: None,
        minutes: (!plugged && power.BatteryLifeTime != u32::MAX)
            .then_some(power.BatteryLifeTime / 60),
        health: health(full, new),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_is_only_told_when_it_is_known() {
        assert_eq!(health(41_000, 52_500), Some(78));
        assert_eq!(health(52_500, 52_500), None);
        assert_eq!(health(0, 0), None);
        assert_eq!(health(0, 52_500), None);
    }

    #[test]
    fn this_pc_can_be_read() {
        if let Some(device) = read() {
            assert!(device.level <= 100 && !device.away);
        }
    }
}
