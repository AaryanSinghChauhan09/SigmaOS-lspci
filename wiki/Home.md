# SigmaOS-lspci

lspci(8)-compatible PCI device lister

**Status:** Implemented · stability `stable` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `lspci`, `sigmaos-lspci`
- **Depends on:** none declared
- **Test evidence:** `cargo test: sysfs fixture scan, IDs, drivers, tree order`
- **Next milestone:** Hardware and runtime integration

## Overview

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

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-lspci)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
