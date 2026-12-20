//! ILITEK ILI9341, 240×320 TFT with frame memory on four-wire SPI.
//!
//! See the ILITEK **ILI9341** data sheet V1.11, §§7.1.8–10 (serial transfers),
//! 7.6.2 (four-wire colour formats), 8.2 (DCS) and 8.3.23 (IC code).
//! The panel uses the ILITEK family's window, GRAM, scanout, pin, bus and
//! snapshot code. Its `dc` pin selects commands or data, sampled with the
//! byte on the rising edges of SCL. Read data shifts out on falling edges.
//!
//! # Reads
//!
//! The diagrams on pp. 38–39 put one dummy **bit** in front of the 24-bit
//! `RDDID` and 32-bit `RDDST` answers. Single-register reads have none.
//! `CSX` rising ends a read. The module's programmable ID defaults to the
//! pre-MTP value `00 80 00` (§§8.2.46–48). With EXTC assumed high, `RDID4`
//! answers a dummy byte, IC version zero and model `93 41` (§8.3.23).
//!
//! # Pixel format and reset
//!
//! `COLMOD` selects RGB565 or RGB666 by its low three bits. The read
//! register's default (§8.2.7) is `06h`, with the unused RGB interface
//! clear, although the write table (§8.2.33) says `66h`. Software reset
//! retains `MADCTL` and `COLMOD` (§§8.2.29, 8.2.33). Both kinds of reset
//! keep GRAM, enter sleep and turn the display off. The glass polarity and
//! BGR filter apply on output, so inversion leaves `RAMRD` unchanged.
//! Panel tuning parameters are stored. Analogue voltages, the RGB link,
//! scrolling, partial display and the tearing-effect signal are outside
//! this model.

use alloc::boxed::Box;
use alloc::sync::Arc;

use super::ili9488::Ili9488;
use crate::lcd::panel::{Built, PanelClass};
use rsemu_core::device::{Device, DeviceClass, PropertySpec, RealizeCtx, ResetKind, SinkPin};
use rsemu_core::error::Result;
use rsemu_core::machine::realize::Instance;
use rsemu_core::props::{Props, ValueKind};
use rsemu_core::state::{ChunkReader, ChunkWriter};
use rsemu_core::wire::{WireId, WireSource};

pub use super::ili9488::{
    AddressOrder, CASET, COLMOD, COLMOD_16BIT, COLMOD_18BIT, DISPOFF, DISPON, Filter, Glass,
    INVOFF, INVON, Interface, MADCTL, MADCTL_BGR, MADCTL_MV, MADCTL_MX, MADCTL_MY, PASET, RAMRD,
    RAMRDC, RAMWR, RAMWRC, RDDCOLMOD, RDDID, RDDIM, RDDMADCTL, RDDPM, RDDPM_DISPLAY_ON,
    RDDPM_NORMAL, RDDPM_SLEEP_OUT, RDDSM, RDDST, RDID1, RDID2, RDID3, Registers, SLPIN, SLPOUT,
    SWRESET, Variant, pin,
};

/// The number of columns in portrait mode.
pub const WIDTH: u32 = Variant::Ili9341.geometry().0;
/// The number of pages in portrait mode.
pub const HEIGHT: u32 = Variant::Ili9341.geometry().1;
/// Read the IC device code (§8.3.23).
pub const RDID4: u8 = 0xd3;
/// Interface control, including RGB565 expansion (§8.3.28).
pub const IFCTL: u8 = super::ili9488::IFCTL_9341;

const CLASS_NAME: &str = "ilitek.ili9341";

/// The four-wire ILI9341 as a device.
#[derive(Debug)]
pub struct Ili9341(Ili9488);

impl Ili9341 {
    /// Build a panel from the properties of [`ILI9341_CLASS`].
    ///
    /// # Errors
    ///
    /// Returns a configuration or property error for an unknown setting,
    /// invalid chip select or ID, or an interface other than `spi4`.
    pub fn new(props: &Props) -> Result<Self> {
        Ili9488::build::<true>(props, &ILI9341_CLASS).map(Self)
    }
}

// Keep the module, register, pin and GRAM accessors common to both parts.
// Each class still constructs its own concrete device for the machine.
impl core::ops::Deref for Ili9341 {
    type Target = Ili9488;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Device for Ili9341 {
    fn class(&self) -> &'static DeviceClass {
        &ILI9341_CLASS
    }

    fn realize(&self, ctx: &mut RealizeCtx<'_>) -> Result<()> {
        self.0.realize(ctx)
    }

    fn reset(&self, kind: ResetKind) {
        self.0.reset(kind);
    }

    fn save(&self, w: &mut ChunkWriter<'_>) -> Result<()> {
        self.0.save(w)
    }

    fn load(&self, r: &mut ChunkReader<'_>) -> Result<()> {
        self.0.load(r)
    }

    fn sink(&self, port: &str, sources: &[WireId]) -> Option<SinkPin> {
        self.0.sink(port, sources)
    }

    fn connect(&self, port: &str, source: WireSource) -> Result<()> {
        self.0.connect(port, source)
    }

    fn announce(&self, port: &str) {
        self.0.announce(port);
    }
}

impl Instance for Ili9341 {}

/// The `ilitek.ili9341` device class.
pub static ILI9341_CLASS: DeviceClass = DeviceClass {
    name: CLASS_NAME,
    version: 1,
    summary: "ILITEK ILI9341 240x320 TFT with four-wire SPI, windowed RGB565/RGB666 writes, inversion and register and memory reads",
    properties: &[
        PropertySpec {
            name: "interface",
            kind: ValueKind::Str,
            required: false,
            summary: "spi4 (eight bits and a separate dc pin)",
        },
        PropertySpec {
            name: "id",
            kind: ValueKind::Uint,
            required: false,
            summary: "module ID1, ID2, ID3 in order, default 0x008000",
        },
        PropertySpec {
            name: "filter",
            kind: ValueKind::Str,
            required: false,
            summary: "module colour filter order, rgb (default) or bgr",
        },
        PropertySpec {
            name: "glass",
            kind: ValueKind::Str,
            required: false,
            summary: "normally-white (default) or normally-black",
        },
        PropertySpec {
            name: "mirror",
            kind: ValueKind::Bool,
            required: false,
            summary: "the module shows GRAM columns right to left",
        },
        PropertySpec {
            name: "address-order",
            kind: ValueKind::Str,
            required: false,
            summary: "reflect the address across the frame (default) or window",
        },
        PropertySpec {
            name: "bus",
            kind: ValueKind::Str,
            required: false,
            summary: "named SPI bus",
        },
        PropertySpec {
            name: "cs",
            kind: ValueKind::Uint,
            required: false,
            summary: "chip select on that bus (default 0)",
        },
    ],
    construct: |props| Ok(Box::new(Ili9341::new(props)?)),
};

/// The same device with its display attached for host capture.
pub static ILI9341_PANEL: PanelClass = PanelClass {
    name: CLASS_NAME,
    construct: |props| {
        let device = Arc::new(Ili9341::new(props)?);
        let panel = device.panel();
        Ok(Built {
            instance: device as Arc<dyn Instance>,
            panel,
        })
    },
};

/// Register the ILI9341 device class.
///
/// # Errors
///
/// Returns a configuration error if its class name is already in use.
pub fn register(registry: &mut rsemu_core::Registry) -> Result<()> {
    registry.add(&ILI9341_CLASS)
}

/// Bind this class into the machine graph.
///
/// # Errors
///
/// Returns a configuration error for a duplicate binding.
pub fn bind(bindings: &mut rsemu_core::machine::Bindings) -> Result<()> {
    bindings.bind(CLASS_NAME, |props| Ok(Arc::new(Ili9341::new(props)?)))
}

/// What the machine validator should know about the panel.
#[must_use]
pub fn schema() -> rsemu_core::machine::validate::ClassSchema {
    use rsemu_core::machine::validate::{ClassSchema, PropSchema};
    super::ili9488::common_schema(
        ClassSchema::new(CLASS_NAME)
            .prop(PropSchema::new("interface", ValueKind::Str).values(&["spi4"]))
            .prop(PropSchema::new("id", ValueKind::Uint).range(0, 0xffffff)),
    )
}

#[cfg(test)]
mod tests;
