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

Add these dependencies to `Cargo.toml`.

```toml
[dependencies]
rsemu-core = "0.2"
rsemu-dev-usb = { version = "0.2", features = ["dev-usb-hid"] }
```

Put this in `src/main.rs` and run `cargo run` to check the registered classes.

```rust
use rsemu_core::machine::Catalog;

fn main() -> rsemu_core::Result<()> {
    let mut catalog = Catalog::new();
    rsemu_dev_usb::register(&mut catalog)?;
    assert!(catalog.registry().get("usb.mouse").is_some());
    Ok(())
}
```

Component features include `dev-usb-cdc-host`, `dev-usb-chipidea`,
`dev-usb-dwc2`, `dev-usb-ehci`, `dev-usb-hid`, `dev-usb-hub`, `dev-usb-msd`,
`dev-usb-xhci`, `dev-usb-xhci-pci`, `machine-hub-mini`, `machine-usb-mini`,
`machine-xhci-mini`.
The only default feature is `std`. See [Cargo.toml](Cargo.toml) for the full
feature list. For a `no_std` build with `alloc`, set `default-features = false`
on both dependencies and keep the component features you need.

The rsemu dependencies declared by this crate are `rsemu-core`, `rsemu-bus`,
`rsemu-cpu-riscv` and `rsemu-dev-platform`.

USB mass storage uses the `Medium` interface from `rsemu-core`. If your
board also needs an ATA controller, enable `dev-ata-disk` on
`rsemu-dev-storage` directly. The legacy `rsemu-dev-storage` feature in
this crate is retained for compatibility and no longer selects ATA.

## Developing

Clone [rsemu-dev](https://github.com/rsemu/rsemu-dev) and run these commands
from its root.

```sh
./clone-all.sh
cd crates/rsemu-dev-usb
cargo test --all-features
```

The script checks out the crates side by side and writes
`crates/.cargo/config.toml`. Run Cargo inside the crate directory to use
the local dependencies. Each checkout has its own Git history.

See [the project guidelines](https://github.com/rsemu/rsemu/blob/master/CLAUDE.md)
for design rules, source provenance and commit conventions.

## License

MIT. See [LICENSE](LICENSE).
