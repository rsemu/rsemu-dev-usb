# rsemu-dev-usb

[![CI](https://github.com/rsemu/rsemu-dev-usb/actions/workflows/ci.yml/badge.svg)](https://github.com/rsemu/rsemu-dev-usb/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/rsemu-dev-usb.svg)](https://crates.io/crates/rsemu-dev-usb)
[![docs.rs](https://img.shields.io/docsrs/rsemu-dev-usb)](https://docs.rs/rsemu-dev-usb)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

USB host and device controllers and USB devices for the rsemu emulator.

Part of [rsemu](https://github.com/rsemu/rsemu), a multiplatform emulator in
pure Rust built bottom-up on a generic framework. rsemu is split into one
crate per family (CPU cores, device families, buses, host frontends), each in
its own repository under [github.com/rsemu](https://github.com/rsemu), so a
program can depend on exactly the parts it runs. `rsemu` itself is the CLI and
browser frontend over all of them.

## Using it

```toml
[dependencies]
rsemu-core = { version = "0.1", features = ["std"] }
rsemu-dev-usb = { version = "0.1", features = ["std"] }
```

A device family is used through `rsemu_core::machine::Catalog`:

```rust,ignore
let mut catalog = rsemu_core::machine::Catalog::new();
rsemu_dev_usb::register(&mut catalog)?;
```

Every component is a Cargo feature, with the same name as in `rsemu`. This
crate's own: `dev-usb-cdc-host`, `dev-usb-chipidea`, `dev-usb-dwc2`, `dev-usb-ehci`, `dev-usb-hid`, `dev-usb-hub`, `dev-usb-msd`, `dev-usb-xhci`, `dev-usb-xhci-pci`, `machine-hub-mini`, `machine-usb-mini`, `machine-xhci-mini`. A feature that names a component of another rsemu
crate turns that crate on with it. `std` is a default feature;
`--no-default-features` is the `no_std + alloc` build.

Depends on: `rsemu-core`, `rsemu-bus`, `rsemu-cpu-riscv`, `rsemu-dev-platform`, `rsemu-dev-storage`.

## Developing

The rsemu crates are developed side by side, without a Cargo workspace. Clone
[rsemu-dev](https://github.com/rsemu/rsemu-dev) and run its `clone-all.sh` and
`gen-patch.py`: they check out every crate next to each other and write a
`.cargo/config.toml` in the parent directory whose `[patch.crates-io]` points
each `rsemu-*` dependency at its local checkout.

Design rules, provenance rules and commit conventions are rsemu's:
[CLAUDE.md](https://github.com/rsemu/rsemu/blob/master/CLAUDE.md).

## License

MIT. See [LICENSE](LICENSE).
