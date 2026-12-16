//! Finds connected Razer devices and picks one HID interface per device.

use crate::device_map;
use crate::model::{DeviceKey, non_empty};
use hidapi::HidApi;
use std::collections::BTreeMap;
use std::ffi::CString;

/// Razer's USB vendor ID.
const RAZER_VID: u16 = 0x1532;
/// HID usage page "Generic Desktop".
const USAGE_PAGE_GENERIC_DESKTOP: u16 = 0x01;
/// HID usage "Mouse" on the Generic Desktop page.
const USAGE_MOUSE: u16 = 0x02;

/// One Razer device with the HID collections that can answer battery requests.
#[derive(Clone, Debug)]
pub(crate) struct DiscoveredDevice {
    pub(crate) key: DeviceKey,
    pub(crate) pid: u16,
    /// Never empty. Best collection first, see [`collection_rank`].
    pub(crate) paths: Vec<CString>,
    pub(crate) product_name: String,
}

/// One HID collection of a device, before grouping.
struct Collection {
    path: CString,
    product_name: String,
    /// Lower is better. See [`collection_rank`].
    rank: u8,
}

/// Lists Razer devices with one entry per [`DeviceKey`].
pub(crate) fn scan_devices(api: &HidApi) -> Vec<DiscoveredDevice> {
    let mut by_key: BTreeMap<DeviceKey, (u16, Vec<Collection>)> = BTreeMap::new();

    for dev in api.device_list().filter(|d| d.vendor_id() == RAZER_VID) {
        let pid = dev.product_id();
        let preferred =
            device_map::known_device_support(pid).map_or(0, |support| support.interface_number);
        let collection = Collection {
            path: dev.path().to_owned(),
            product_name: non_empty(dev.product_string())
                .map_or_else(|| format!("Razer Device {pid:04X}"), str::to_owned),
            rank: collection_rank(
                dev.interface_number(),
                dev.usage_page(),
                dev.usage(),
                preferred,
            ),
        };
        by_key
            .entry(DeviceKey::new(pid, dev.serial_number()))
            .or_insert_with(|| (pid, Vec::new()))
            .1
            .push(collection);
    }

    let mut ranked: Vec<(u8, DiscoveredDevice)> = by_key
        .into_iter()
        .map(|(key, (pid, mut collections))| {
            collections.sort_by_key(|c| c.rank);
            let best = &collections[0];
            let rank = best.rank;
            let product_name = best.product_name.clone();
            let paths = collections.into_iter().map(|c| c.path).collect();
            let device = DiscoveredDevice {
                key,
                pid,
                paths,
                product_name,
            };
            (rank, device)
        })
        .collect();
    ranked.sort_by(|(ra, a), (rb, b)| (ra, a.pid, &a.key).cmp(&(rb, b.pid, &b.key)));
    ranked.into_iter().map(|(_, device)| device).collect()
}

/// Ranks a HID collection. OpenRazer sends commands to one USB interface per
/// device (`preferred`, interface 0 for most mice). On that interface the
/// mouse collection comes first, because it answers on Windows.
fn collection_rank(interface_number: i32, usage_page: u16, usage: u16, preferred: u8) -> u8 {
    let is_mouse = usage_page == USAGE_PAGE_GENERIC_DESKTOP && usage == USAGE_MOUSE;
    let on_preferred = interface_number == i32::from(preferred);
    match (on_preferred, is_mouse) {
        (true, true) => 0,
        (true, false) => 1,
        (false, true) => 2,
        (false, false) => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::{USAGE_MOUSE, USAGE_PAGE_GENERIC_DESKTOP, collection_rank};

    const MOUSE: (u16, u16) = (USAGE_PAGE_GENERIC_DESKTOP, USAGE_MOUSE);
    const VENDOR: (u16, u16) = (0xFF00, 0x01);

    fn rank(interface_number: i32, (page, usage): (u16, u16), preferred: u8) -> u8 {
        collection_rank(interface_number, page, usage, preferred)
    }

    #[test]
    fn mouse_collection_of_interface_zero_ranks_first_by_default() {
        assert!(rank(0, MOUSE, 0) < rank(0, VENDOR, 0));
        assert!(rank(0, VENDOR, 0) < rank(1, MOUSE, 0));
        assert!(rank(1, MOUSE, 0) < rank(1, VENDOR, 0));
    }

    #[test]
    fn preferred_interface_ranks_before_the_mouse_interface() {
        assert!(rank(3, MOUSE, 3) < rank(3, VENDOR, 3));
        assert!(rank(3, VENDOR, 3) < rank(0, MOUSE, 3));
    }
}
