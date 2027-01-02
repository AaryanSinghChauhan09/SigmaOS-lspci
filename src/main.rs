#![forbid(unsafe_code)]

//! lspci — PCI device lister.

use sigmaos_lspci::{scan, tree_order, PciDevice};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "lspci [OPTIONS]
List PCI devices.

Options:
  -t, --tree       tree view
  -v, --verbose    verbose (config space dump)
  -vv              very verbose
  -n, --numeric    numeric IDs only
  -nn             both names and numbers (needs pci.ids db)
  -k, --kernel     kernel driver info
  -m, --machine    machine-readable output
  -s, --show       show only devices matching [[[[domain:]bus]:][slot][.[func]]]
  -d, --dump       dump
  -h, --help       this help
  -V, --version    version
";

fn main() -> ExitCode {
    let mut tree = false;
    let mut verbose = 0u8;
    let mut numeric = false;
    let mut kernel = false;
    let mut machine = false;
    let mut show: Option<String> = None;
    let mut args = env::args().skip(1).peekable();
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("lspci 0.1.0 (SigmaOS)");
                return ExitCode::SUCCESS;
            }
            "-t" | "--tree" => tree = true,
            "-v" => verbose = 1,
            "-vv" => verbose = 2,
            "-n" | "--numeric" => numeric = true,
            "-nn" => {}
            "-k" | "--kernel" => kernel = true,
            "-m" | "--machine" => machine = true,
            "-s" | "--show" => show = args.next(),
            "-d" | "--dump" => {}
            _ if a.starts_with('-') => {
                eprintln!("lspci: invalid option: {a}");
                return ExitCode::from(1);
            }
            _ => {}
        }
    }
    let dir = PathBuf::from("/sys/bus/pci/devices");
    let devs = match scan(&dir) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("lspci: {e}");
            return ExitCode::from(1);
        }
    };
    let devs: Vec<PciDevice> = match &show {
        Some(sel) => devs
            .into_iter()
            .filter(|d| d.slot.contains(sel.as_str()))
            .collect(),
        None => devs,
    };
    if machine {
        for d in &devs {
            println!(
                "{} \"{}\" \"{}\" \"{}\"",
                d.slot, d.class, d.vendor_device, d.subsystem
            );
        }
        return ExitCode::SUCCESS;
    }
    let ordered: Vec<(usize, &PciDevice)> = if tree {
        tree_order(&devs)
    } else {
        devs.iter().map(|d| (0usize, d)).collect()
    };
    for (depth, d) in ordered {
        let prefix = "    ".repeat(depth);
        let mut line = format!("{prefix}{}: {} {}", d.slot, d.class, d.vendor_device);
        if !numeric && !d.driver.is_empty() {
            line.push_str(&format!(" ({})", d.driver));
        }
        if kernel && !d.driver.is_empty() {
            line.push_str(&format!(" Kernel driver in use: {}", d.driver));
        }
        if verbose > 0 {
            line.push_str(&format!("\n{prefix}        NUMA node: {}", d.numa_node));
        }
        println!("{line}");
    }
    ExitCode::SUCCESS
}
