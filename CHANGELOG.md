# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

`rsemu-dev-display` was split out of [`rsemu`](https://github.com/rsemu/rsemu) after
rsemu 0.0.29. For the history of this code before 0.1.0, see
[rsemu's changelog](https://github.com/rsemu/rsemu/blob/master/CHANGELOG.md).

## [Unreleased]
## [0.2.6](https://github.com/rsemu/rsemu-dev-display/compare/v0.2.5...v0.2.6) - 2026-12-20

### Other

- *(dev-st77xx)* allow frame delivery on untimed four-wire SPI
## [0.2.5](https://github.com/rsemu/rsemu-dev-display/compare/v0.2.4...v0.2.5) - 2026-12-20

### Added

- *(dev-ili9341)* add the 240x320 four-wire SPI display
- *(dev-st77xx)* model the ST7796S on four-wire SPI

### Fixed

- *(dev-ili9488)* retain the original public controller struct
## [0.2.4](https://github.com/rsemu/rsemu-dev-display/compare/v0.2.3...v0.2.4) - 2026-12-20

### Added

- *(st77xx)* accept octal 8080 writes and BGR glass
## [0.2.3](https://github.com/rsemu/rsemu-dev-display/compare/v0.2.2...v0.2.3) - 2026-12-13

### Other

- build device dependencies only for the components that need them
- publish releases using crates.io trusted publishing
- import device dependencies directly
- align contributor guidance with the split repositories
- show a runnable catalog example and the local checkout layout
## [0.2.2](https://github.com/rsemu/rsemu-dev-display/compare/v0.2.1...v0.2.2) - 2026-12-13

### Added

- *(machine)* register the family version with the catalog
- expose the crate version for snapshot metadata
- *(dev-dsi-panel)* model the Sitronix ST7701S video panel

### Other

- require rsemu-core 0.2.3 for versioned registration
## [0.2.1](https://github.com/rsemu/rsemu-dev-display/compare/v0.2.0...v0.2.1) - 2026-12-12

### Other

- take video-audio from rsemu
- move the panel board tests and the ST77xx TE test from rsemu
- point the usage snippet at the 0.2 series
## [0.2.0](https://github.com/rsemu/rsemu-dev-display/compare/v0.1.0...v0.2.0) - 2026-12-11

### Other

- start the 0.2 series with rsemu-core 0.2
- ask for every rsemu crate at 0.2
- *(dev-stm32-ltdc)* let a round's close pass by the LTDC, counting its frames to the present
## [0.1.0](https://github.com/rsemu/rsemu-dev-display/releases/tag/v0.1.0) - 2026-12-09

### Added

- First release as a crate of its own, split out of [rsemu](https://github.com/rsemu/rsemu) (`docs/split/design.md`, Phase B). The code's history is rsemu's: see its changelog.
