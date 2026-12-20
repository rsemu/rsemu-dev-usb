# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

`rsemu-dev-usb` was split out of [`rsemu`](https://github.com/rsemu/rsemu) after
rsemu 0.0.29. For the history of this code before 0.1.0, see
[rsemu's changelog](https://github.com/rsemu/rsemu/blob/master/CHANGELOG.md).

## [Unreleased]
## [0.2.5](https://github.com/rsemu/rsemu-dev-usb/compare/v0.2.4...v0.2.5) - 2026-12-20

### Fixed

- *(dev-usb)* NAK both control directions on a dwc2 setup packet
- *(dev-usb)* count slave IN bytes as packets enter the dwc2 FIFO

### Other

- *(dev-usb)* enumerate a slave-mode ESP32-S3 on the CDC host
## [0.2.4](https://github.com/rsemu/rsemu-dev-usb/compare/v0.2.3...v0.2.4) - 2026-12-14

### Fixed

- *(dev-usb)* model the STM32U5 OTG_HS embedded PHY and session controls
## [0.2.3](https://github.com/rsemu/rsemu-dev-usb/compare/v0.2.2...v0.2.3) - 2026-12-13

### Other

- use the core medium interface without pulling in ATA
- publish releases using crates.io trusted publishing
- import device dependencies directly
- align contributor guidance with the split repositories
- show a runnable catalog example and the local checkout layout
## [0.2.2](https://github.com/rsemu/rsemu-dev-usb/compare/v0.2.1...v0.2.2) - 2026-12-13

### Added

- *(machine)* register the family version with the catalog
- expose the crate version for snapshot metadata

### Other

- require rsemu-core 0.2.3 for versioned registration
## [0.2.1](https://github.com/rsemu/rsemu-dev-usb/compare/v0.2.0...v0.2.1) - 2026-12-12

### Other

- move the USB controller and board tests from rsemu
- point the usage snippet at the 0.2 series
- move the `usb_dwc2`, `usb_ehci`, `usb_hub`, `usb_msd`, `usb_xhci`, `xhci_pci` fuzz targets here from rsemu
## [0.2.0](https://github.com/rsemu/rsemu-dev-usb/compare/v0.1.0...v0.2.0) - 2026-12-11

### Fixed

- *(dev-usb-dwc2)* record a clock-gate edge driven ahead of the block in a dispatched round
- *(dev-usb-dwc2)* read DIEPTSIZ0.PKTCNT as two bits, keep DOEPTSIZ0's one
- *(dev-usb-dwc2)* stop and restart the frames at the instruction that moves the clock gate

### Other

- start the 0.2 series with rsemu-core 0.2
- ask for every rsemu crate at 0.2
- unlink private items from public documentation again
- *(dev-stm32)* let a round's close pass by the STM32 devices that are quiet between events
- stop linking two private items from public documentation
## [0.1.0](https://github.com/rsemu/rsemu-dev-usb/releases/tag/v0.1.0) - 2026-12-09

### Added

- First release as a crate of its own, split out of [rsemu](https://github.com/rsemu/rsemu) (`docs/split/design.md`, Phase B). The code's history is rsemu's: see its changelog.
