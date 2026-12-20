//! The `dev-display` family's registration (`docs/split/design.md` §1.2,
//! row 24): display controllers and panels — the generic LCD controller,
//! Sitronix, Solomon, Ilitek and UltraChip panel drivers, the Sharp memory
//! LCD and the DSI panels.
//!
//! Each device has its own feature gate. [`register`] adds the enabled
//! components to a catalog.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// Package version of this crate, for recording the build alongside a snapshot.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(any(
    feature = "dev-lcdc",
    feature = "dev-ssd1306",
    feature = "dev-ssd16xx",
    feature = "dev-ssd1322",
    feature = "dev-st77xx",
    feature = "dev-uc81xx",
    feature = "dev-ili9341",
    feature = "dev-ili9488",
    feature = "dev-sharp-memlcd",
    feature = "dev-stm32-ltdc",
    feature = "dev-dsi-panel"
))]
#[cfg_attr(
    docsrs,
    doc(cfg(any(
        feature = "dev-lcdc",
        feature = "dev-ssd1306",
        feature = "dev-ssd16xx",
        feature = "dev-ssd1322",
        feature = "dev-st77xx",
        feature = "dev-uc81xx",
        feature = "dev-ili9341",
        feature = "dev-ili9488",
        feature = "dev-sharp-memlcd",
        feature = "dev-stm32-ltdc",
        feature = "dev-dsi-panel"
    )))
)]
pub mod lcd;

#[cfg(any(feature = "dev-st7272a", feature = "dev-st77xx"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "dev-st7272a", feature = "dev-st77xx"))))]
pub mod sitronix;

#[cfg(any(
    feature = "dev-ssd1306",
    feature = "dev-ssd1322",
    feature = "dev-ssd16xx"
))]
#[cfg_attr(
    docsrs,
    doc(cfg(any(
        feature = "dev-ssd1306",
        feature = "dev-ssd1322",
        feature = "dev-ssd16xx"
    )))
)]
pub mod solomon;

#[cfg(any(feature = "dev-ili9488", feature = "dev-ili9341"))]
#[cfg_attr(
    docsrs,
    doc(cfg(any(feature = "dev-ili9488", feature = "dev-ili9341")))
)]
pub mod ilitek;

#[cfg(feature = "dev-uc81xx")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-uc81xx")))]
pub mod ultrachip;

#[cfg(feature = "dev-sharp-memlcd")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-sharp-memlcd")))]
pub mod sharp_memlcd;

#[cfg(feature = "dev-dsi-panel")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-dsi-panel")))]
pub mod dsipanel;

pub mod machines;

/// Register the `dev-display` components this build has with a
/// [`Catalog`](rsemu_core::machine::Catalog), under the family key `dev-display`: its
/// classes, bindings, schemas and snapshot migrations (`docs/split/design.md`
/// §2.1). A second call is a no-op.
///
/// # Errors
///
/// If another family already claimed one of the classes or migration steps.
// Every component is optional, and a build with none still compiles this
// module.
#[allow(unused_variables)]
pub fn register(c: &mut rsemu_core::machine::Catalog) -> rsemu_core::Result<()> {
    c.versioned_family("dev-display", crate::VERSION, |c| {
        #[cfg(feature = "dev-dsi-panel")]
        c.add_classes(
            crate::dsipanel::register,
            crate::dsipanel::bind,
            crate::dsipanel::schemas(),
        )?;
        #[cfg(feature = "dev-sharp-memlcd")]
        c.add_classes(
            crate::sharp_memlcd::register,
            crate::sharp_memlcd::bind,
            [crate::sharp_memlcd::schema()],
        )?;
        #[cfg(any(feature = "dev-st7272a", feature = "dev-st77xx"))]
        c.add_classes(
            crate::sitronix::register,
            crate::sitronix::bind,
            crate::sitronix::schemas(),
        )?;
        #[cfg(any(feature = "dev-ili9488", feature = "dev-ili9341"))]
        c.add_classes(
            crate::ilitek::register,
            crate::ilitek::bind,
            crate::ilitek::schemas(),
        )?;
        #[cfg(any(
            feature = "dev-ssd1306",
            feature = "dev-ssd1322",
            feature = "dev-ssd16xx"
        ))]
        c.add_classes(
            crate::solomon::register,
            crate::solomon::bind,
            crate::solomon::schemas(),
        )?;
        #[cfg(feature = "dev-uc81xx")]
        c.add_classes(
            crate::ultrachip::register,
            crate::ultrachip::bind,
            crate::ultrachip::schemas(),
        )?;
        #[cfg(feature = "dev-lcdc")]
        c.add_classes(
            crate::lcd::register,
            crate::lcd::bind,
            crate::lcd::schemas(),
        )?;
        #[cfg(feature = "dev-st77xx")]
        crate::sitronix::st77xx::migrations(c.migrations_mut())?;
        #[cfg(feature = "dev-ili9488")]
        crate::ilitek::ili9488::migrations(c.migrations_mut())?;
        #[cfg(feature = "dev-ssd1306")]
        crate::solomon::ssd1306::migrations(c.migrations_mut())?;
        #[cfg(feature = "dev-lcdc")]
        c.add_display_hook(crate::lcd::display::HOOK);
        #[cfg(any(
            feature = "dev-ssd1306",
            feature = "dev-ssd16xx",
            feature = "dev-ssd1322",
            feature = "dev-st77xx",
            feature = "dev-uc81xx",
            feature = "dev-ili9341",
            feature = "dev-ili9488",
            feature = "dev-sharp-memlcd",
            feature = "dev-stm32-ltdc",
            feature = "dev-dsi-panel"
        ))]
        c.add_display_hook(crate::lcd::panel_display::HOOK);
        machines::register(c)?;
        Ok(())
    })
}
