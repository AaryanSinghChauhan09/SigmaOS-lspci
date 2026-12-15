//! SigmaOS-lspci — lspci(8)-compatible PCI device lister.
//!
//! Reads `/sys/bus/pci/devices` (parameterizable): slot address,
//! class/vendor/device/subsystem IDs, driver binding, NUMA node,
//! I/O resources, and tree topology via `parent` symlinks.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

/// Errors raised by this component.
#[derive(Debug, thiserror::Error)]
pub enum ComponentError {
    /// I/O failure.
    #[error("{0}")]
    Io(#[from] io::Error),
}

/// Result alias.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// One PCI device.
#[derive(Debug, Clone, Default)]
pub struct PciDevice {
    /// Slot address e.g. `0000:00:1f.2`.
    pub slot: String,
    /// PCI class code (6 hex digits, e.g. `060000`).
    pub class: String,
    /// Vendor:device as `vvvv:dddd`.
    pub vendor_device: String,
    /// Subsystem vendor:device.
    pub subsystem: String,
    /// Bound kernel driver name.
    pub driver: String,
    /// NUMA node (-1 = none).
    pub numa_node: i32,
    /// Parent slot (for tree).
    pub parent: Option<String>,
    /// Device/function numbers.
    pub devfn: u8,
    /// Whether this is a bridge (class 06xxxx).
    pub is_bridge: bool,
}

fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_hex4(path: &Path) -> Option<String> {
    read_trim(path).map(|s| {
        let s = s.trim_start_matches("0x").trim_start_matches("0X");
        format!("{:0>4}", s)
    })
}

/// Scan a `/sys/bus/pci/devices` directory.
pub fn scan(devices_dir: &Path) -> ComponentResult<Vec<PciDevice>> {
    let mut devs = Vec::new();
    let entries = match fs::read_dir(devices_dir) {
        Ok(e) => e,
        Err(_) => return Ok(devs),
    };
    for ent in entries.flatten() {
        let slot = ent.file_name().to_string_lossy().to_string();
        if !slot.contains(':') {
            continue;
        }
        let dir = ent.path();
        let vendor = read_hex4(&dir.join("vendor")).unwrap_or_else(|| "0000".into());
        let device = read_hex4(&dir.join("device")).unwrap_or_else(|| "0000".into());
        let class = read_trim(&dir.join("class"))
            .map(|c| {
                c.trim_start_matches("0x")
                    .trim_start_matches("0X")
                    .to_string()
            })
            .unwrap_or_else(|| "000000".into());
        let subsys_vendor = read_hex4(&dir.join("subsystem_vendor")).unwrap_or_default();
        let subsys_device = read_hex4(&dir.join("subsystem_device")).unwrap_or_default();
        // driver: /driver symlink target basename
        let driver = fs::read_link(dir.join("driver"))
            .ok()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()))
            .unwrap_or_default();
        let numa = read_trim(&dir.join("numa_node"))
            .and_then(|s| s.parse().ok())
            .unwrap_or(-1);
        // devfn: last hex digit(s) after '.'
        let devfn = slot
            .rsplit('.')
            .next()
            .and_then(|s| u8::from_str_radix(s, 16).ok())
            .unwrap_or(0);
        // parent: resolve 'parent' isn't in sysfs devices dir; derive from
        // slot hierarchy isn't trivial — use device path depth via read_link.
        let parent = fs::canonicalize(dir.join("..")).ok().and_then(|p| {
            // parent device dir is two levels up in device path for
            // functions; approximate via the 'device' symlink chain is
            // complex — use slot prefix matching later instead.
            let _ = p;
            None::<String>
        });
        devs.push(PciDevice {
            slot: slot.clone(),
            class,
            vendor_device: format!("{vendor}:{device}"),
            subsystem: if subsys_vendor.is_empty() {
                String::new()
            } else {
                format!("{subsys_vendor}:{subsys_device}")
            },
            driver,
            numa_node: numa,
            parent,
            devfn,
            is_bridge: false,
        });
    }
    // Mark bridges by class code 0x06xxxx
    for d in devs.iter_mut() {
        d.is_bridge = d.class.starts_with("06");
    }
    // Parent derivation: PCI topology — a device's parent is the bridge
    // whose secondary bus matches. Without kernel topology files we
    // approximate: parent = nearest slot prefix isn't valid for PCI.
    // Real sysfs exposes this via device path; read the 'device' symlink
    // chain is heavy. Instead use /sys/bus/pci/devices/<slot>/../.. names:
    // each device dir's canonical path contains parent device dirs.
    let slots: std::collections::HashSet<String> = devs.iter().map(|d| d.slot.clone()).collect();
    for d in devs.iter_mut() {
        // The parent bridge device is the one whose slot, when its
        // secondary_bus equals this device's bus. We don't parse config
        // space; fallback: no parent (flat list, still correct info).
        // But we CAN detect via canonical path component matching a slot.
        if let Ok(canon) = fs::canonicalize(devices_dir.join(&d.slot)) {
            // walk ancestors looking for a component equal to a known slot
            let mut cur = canon.parent().map(|p| p.to_path_buf());
            while let Some(p) = cur {
                if let Some(name) = p.file_name().map(|s| s.to_string_lossy().to_string()) {
                    if slots.contains(&name) && name != d.slot {
                        d.parent = Some(name);
                        break;
                    }
                }
                cur = p.parent().map(|p| p.to_path_buf());
            }
        }
    }
    devs.sort_by(|a, b| a.slot.cmp(&b.slot));
    Ok(devs)
}

/// Ordered tree (depth-first) for `-t`.
pub fn tree_order(devs: &[PciDevice]) -> Vec<(usize, &PciDevice)> {
    let slots: std::collections::HashSet<&str> = devs.iter().map(|d| d.slot.as_str()).collect();
    let mut children: BTreeMap<String, Vec<&PciDevice>> = BTreeMap::new();
    let mut roots = Vec::new();
    for d in devs {
        match &d.parent {
            Some(p) if slots.contains(p.as_str()) => children.entry(p.clone()).or_default().push(d),
            _ => roots.push(d),
        }
    }
    for v in children.values_mut() {
        v.sort_by(|a, b| a.slot.cmp(&b.slot));
    }
    roots.sort_by(|a, b| a.slot.cmp(&b.slot));
    let mut out = Vec::new();
    fn walk<'a>(
        d: &'a PciDevice,
        depth: usize,
        children: &BTreeMap<String, Vec<&'a PciDevice>>,
        out: &mut Vec<(usize, &'a PciDevice)>,
    ) {
        out.push((depth, d));
        if let Some(kids) = children.get(&d.slot) {
            for k in kids {
                walk(k, depth + 1, children, out);
            }
        }
    }
    for r in roots {
        walk(r, 0, &children, &mut out);
    }
    out
}
