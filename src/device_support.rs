//! Looks up what razertray knows about a device: the generated OpenRazer map,
//! then the devices that OpenRazer does not support yet.

use crate::device_map::{self, DeviceSupport};

/// Devices that are not in OpenRazer yet. A generated row with the same PID
/// takes priority, so remove the entry here when OpenRazer adds the device.
const EXTRA_DEVICE_SUPPORT: &[DeviceSupport] = &[
    // Values from xzeldon/razer-battery-report, tested there with the cable and
    // the dongle. OpenRazer PR: openrazer/openrazer#2975.
    DeviceSupport {
        pid: 0x00E2,
        transaction_id: 0x1F,
        supports_charging_status: true,
        interface_number: 3,
        response_wait_us: 59_900,
        symbol: "USB_DEVICE_ID_RAZER_BASILISK_V4_PRO_WIRED",
        name: "Razer Basilisk V4 Pro Wired",
    },
    DeviceSupport {
        pid: 0x00E3,
        transaction_id: 0x1F,
        supports_charging_status: true,
        interface_number: 3,
        response_wait_us: 59_900,
        symbol: "USB_DEVICE_ID_RAZER_BASILISK_V4_PRO_WIRELESS",
        name: "Razer Basilisk V4 Pro Wireless",
    },
    // Values from xzeldon/razer-battery-report, tested there by the reporter of
    // razertray issue #28. OpenRazer PR: openrazer/openrazer#2904.
    DeviceSupport {
        pid: 0x00E7,
        transaction_id: 0x1F,
        supports_charging_status: true,
        interface_number: 0,
        response_wait_us: 31_000,
        symbol: "USB_DEVICE_ID_RAZER_NAGA_V3_PRO_WIRED",
        name: "Razer Naga V3 Pro Wired",
    },
    DeviceSupport {
        pid: 0x00E8,
        transaction_id: 0x1F,
        supports_charging_status: true,
        interface_number: 3,
        response_wait_us: 99_900,
        symbol: "USB_DEVICE_ID_RAZER_NAGA_V3_PRO_WIRELESS",
        name: "Razer Naga V3 Pro Wireless",
    },
];

/// Returns the known settings for `pid`, or `None` for an unknown device.
pub(crate) fn lookup(pid: u16) -> Option<&'static DeviceSupport> {
    device_map::known_device_support(pid)
        .or_else(|| EXTRA_DEVICE_SUPPORT.iter().find(|entry| entry.pid == pid))
}

#[cfg(test)]
mod tests {
    use super::{EXTRA_DEVICE_SUPPORT, lookup};
    use crate::device_map::KNOWN_DEVICE_SUPPORT;

    #[test]
    fn extra_devices_are_found() {
        for entry in EXTRA_DEVICE_SUPPORT {
            assert_eq!(lookup(entry.pid).map(|found| found.pid), Some(entry.pid));
        }
    }

    #[test]
    fn generated_rows_take_priority() {
        for entry in KNOWN_DEVICE_SUPPORT {
            assert_eq!(lookup(entry.pid), Some(entry));
        }
    }

    #[test]
    fn unknown_pid_returns_none() {
        assert_eq!(lookup(0xFFFF), None);
    }
}
