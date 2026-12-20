# rsemu-dev-display

[![CI](https://github.com/rsemu/rsemu-dev-display/actions/workflows/ci.yml/badge.svg)](https://github.com/rsemu/rsemu-dev-display/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/rsemu-dev-display.svg)](https://crates.io/crates/rsemu-dev-display)
[![docs.rs](https://img.shields.io/docsrs/rsemu-dev-display)](https://docs.rs/rsemu-dev-display)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Display controllers and panels for the rsemu emulator.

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
rsemu-dev-display = { version = "0.2", features = ["dev-lcdc"] }
```

Put this in `src/main.rs` and run `cargo run` to check the registered classes.

```rust
use rsemu_core::machine::Catalog;

fn main() -> rsemu_core::Result<()> {
    let mut catalog = Catalog::new();
    rsemu_dev_display::register(&mut catalog)?;
    assert!(catalog.registry().get("lcd.scanout").is_some());
    Ok(())
}
```

Component features include `dev-dsi-panel`, `dev-ili9341`, `dev-ili9488`,
`dev-lcdc`,
`dev-sharp-memlcd`, `dev-ssd1306`, `dev-ssd1322`, `dev-ssd16xx`, `dev-st7272a`,
`dev-st77xx`, `dev-uc81xx`, `machine-oled-spi`, `machine-spi-panel`.
The only default feature is `std`. See [Cargo.toml](Cargo.toml) for the full
feature list. For a `no_std` build with `alloc`, set `default-features = false`
on both dependencies and keep the component features you need.

The rsemu dependencies declared by this crate are `rsemu-core`, `rsemu-bus`,
`rsemu-cpu-riscv`.

## Developing

Clone [rsemu-dev](https://github.com/rsemu/rsemu-dev) and run these commands
from its root.

```sh
./clone-all.sh
cd crates/rsemu-dev-display
cargo test --all-features
```

The script checks out the crates side by side and writes
`crates/.cargo/config.toml`. Run Cargo inside the crate directory to use
the local dependencies. Each checkout has its own Git history.

See [the project guidelines](https://github.com/rsemu/rsemu/blob/master/CLAUDE.md)
for design rules, source provenance and commit conventions.

## License

MIT. See [LICENSE](LICENSE).
