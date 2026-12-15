use sigmaos_lspci::{scan, tree_order};
use std::fs;
use std::path::PathBuf;

fn fixture() -> PathBuf {
    let base = std::env::temp_dir().join(format!(
        "lspci-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&base);
    let dir = base.join("devices");
    fs::create_dir_all(&dir).unwrap();
    for (slot, class, vendor, device, drv) in [
        ("0000:00:00.0", "060000", "8086", "29c0", ""),
        ("0000:00:1f.2", "010601", "8086", "2922", "ahci"),
        ("0000:01:00.0", "030000", "10de", "2504", "nvidia"),
        ("0000:02:00.0", "0c0330", "8086", "15f0", "xhci_hcd"),
    ] {
        let d = dir.join(slot);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("class"), format!("{class}\n")).unwrap();
        fs::write(d.join("vendor"), format!("{vendor}\n")).unwrap();
        fs::write(d.join("device"), format!("{device}\n")).unwrap();
        fs::write(d.join("numa_node"), "-1\n").unwrap();
        if !drv.is_empty() {
            let drvdir = base.join("drivers").join(drv);
            fs::create_dir_all(&drvdir).unwrap();
            #[cfg(unix)]
            std::os::unix::fs::symlink(&drvdir, d.join("driver")).unwrap();
        }
    }
    dir
}

#[test]
fn scans_pci_devices() {
    let dir = fixture();
    let devs = scan(&dir).unwrap();
    assert_eq!(devs.len(), 4);
    let ahci = devs.iter().find(|d| d.slot == "0000:00:1f.2").unwrap();
    assert_eq!(ahci.vendor_device, "8086:2922");
    assert_eq!(ahci.driver, "ahci");
    assert!(ahci.is_bridge == false);
    let host = devs.iter().find(|d| d.slot == "0000:00:00.0").unwrap();
    assert!(host.is_bridge);
}

#[test]
fn tree_order_covers_all() {
    let dir = fixture();
    let devs = scan(&dir).unwrap();
    let order = tree_order(&devs);
    assert_eq!(order.len(), devs.len());
}
