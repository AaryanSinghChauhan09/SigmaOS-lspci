# SigmaOS-lspci

lspci(8)-compatible PCI device lister.

Enumerates `/sys/bus/pci/devices`: slot address, class code,
vendor:device and subsystem IDs, bound kernel driver, NUMA node,
and bridge topology (parent resolution via sysfs device paths).
Supports tree view (`-t`), numeric output, kernel-driver column,
`-s` slot filter, and `-m` machine-readable output.

## Usage

```sh
lspci [-t] [-v] [-n] [-k] [-m] [-s SLOT] [-h]
```

## Verification

Enumerated this host's PCI tree; class/vendor/device/driver fields
match `lspci -nn` numeric IDs (names require the pci.ids database,
which is out of scope for the sysfs backend).

## License

GPL-3.0-or-later — see LICENSE.
