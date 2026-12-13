//! The `dev-display` family's registration (`docs/split/design.md` §1.2,
//! row 24): display controllers and panels — the generic LCD controller,
//! Sitronix, Solomon, Ilitek and UltraChip panel drivers, the Sharp memory
//! LCD and the DSI panels.
//!
//! The family spans several modules of [`crate::dev`], none of which is
//! compiled for every member, so its `register` lives here, always compiled,
//! with one `#[cfg]` arm per component.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// Package version of this crate, for recording the build alongside a snapshot.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// Path-preserving imports (rsemu docs/split/design.md §1.1). The code here
// moved out of the rsemu monolith and still names `crate::core::…`,
// `crate::dev::…` and so on; these resolve those paths to the crates that
// hold them now. Transitional: the paths can be rewritten to the direct form
// at leisure.
#[allow(unused_imports)]
use rsemu_bus as bus;
#[allow(unused_imports)]
use rsemu_core as core;
#[allow(unused_imports)]
use rsemu_core::host;
#[allow(unused_imports)]
use rsemu_core::machine;
#[allow(unused_imports)]
pub(crate) mod cpu {
    #[cfg(feature = "rsemu-cpu-riscv")]
    pub(crate) use rsemu_cpu_riscv as riscv;
}
#[allow(unused_imports)]
pub(crate) mod dev {
    pub(crate) use crate as display;
    #[cfg(feature = "dev-dsi-panel")]
    pub(crate) use crate::dsipanel;
    #[cfg(feature = "dev-ili9488")]
    pub(crate) use crate::ilitek;
    #[cfg(any(
        feature = "dev-lcdc",
        feature = "dev-ssd1306",
        feature = "dev-ssd16xx",
        feature = "dev-ssd1322",
        feature = "dev-st77xx",
        feature = "dev-uc81xx",
        feature = "dev-ili9488",
        feature = "dev-sharp-memlcd",
        feature = "dev-stm32-ltdc",
        feature = "dev-dsi-panel"
    ))]
    pub(crate) use crate::lcd;
    #[cfg(feature = "dev-sharp-memlcd")]
    pub(crate) use crate::sharp_memlcd;
    #[cfg(any(feature = "dev-st7272a", feature = "dev-st77xx"))]
    pub(crate) use crate::sitronix;
    #[cfg(any(
        feature = "dev-ssd1306",
        feature = "dev-ssd1322",
        feature = "dev-ssd16xx"
    ))]
    pub(crate) use crate::solomon;
    #[cfg(feature = "dev-uc81xx")]
    pub(crate) use crate::ultrachip;
    pub(crate) use rsemu_core::dev::*;
    pub(crate) use rsemu_core::dt::fdt;
}

#[cfg(any(
    feature = "dev-lcdc",
    feature = "dev-ssd1306",
    feature = "dev-ssd16xx",
    feature = "dev-ssd1322",
    feature = "dev-st77xx",
    feature = "dev-uc81xx",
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

#[cfg(feature = "dev-ili9488")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-ili9488")))]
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
/// [`Catalog`](crate::machine::Catalog), under the family key `dev-display`: its
/// classes, bindings, schemas and snapshot migrations (`docs/split/design.md`
/// §2.1). A second call is a no-op.
///
/// # Errors
///
/// If another family already claimed one of the classes or migration steps.
// Every component is optional, and a build with none still compiles this
// module.
#[allow(unused_variables)]
pub fn register(c: &mut crate::machine::Catalog) -> crate::core::Result<()> {
    c.versioned_family("dev-display", crate::VERSION, |c| {
        #[cfg(feature = "dev-dsi-panel")]
        c.add_classes(
            crate::dev::dsipanel::register,
            crate::dev::dsipanel::bind,
            crate::dev::dsipanel::schemas(),
        )?;
        #[cfg(feature = "dev-sharp-memlcd")]
        c.add_classes(
            crate::dev::sharp_memlcd::register,
            crate::dev::sharp_memlcd::bind,
            [crate::dev::sharp_memlcd::schema()],
        )?;
        #[cfg(any(feature = "dev-st7272a", feature = "dev-st77xx"))]
        c.add_classes(
            crate::dev::sitronix::register,
            crate::dev::sitronix::bind,
            crate::dev::sitronix::schemas(),
        )?;
        #[cfg(feature = "dev-ili9488")]
        c.add_classes(
            crate::dev::ilitek::register,
            crate::dev::ilitek::bind,
            crate::dev::ilitek::schemas(),
        )?;
        #[cfg(any(
            feature = "dev-ssd1306",
            feature = "dev-ssd1322",
            feature = "dev-ssd16xx"
        ))]
        c.add_classes(
            crate::dev::solomon::register,
            crate::dev::solomon::bind,
            crate::dev::solomon::schemas(),
        )?;
        #[cfg(feature = "dev-uc81xx")]
        c.add_classes(
            crate::dev::ultrachip::register,
            crate::dev::ultrachip::bind,
            crate::dev::ultrachip::schemas(),
        )?;
        #[cfg(feature = "dev-lcdc")]
        c.add_classes(
            crate::dev::lcd::register,
            crate::dev::lcd::bind,
            crate::dev::lcd::schemas(),
        )?;
        #[cfg(feature = "dev-st77xx")]
        crate::dev::sitronix::st77xx::migrations(c.migrations_mut())?;
        #[cfg(feature = "dev-ili9488")]
        crate::dev::ilitek::ili9488::migrations(c.migrations_mut())?;
        #[cfg(feature = "dev-ssd1306")]
        crate::dev::solomon::ssd1306::migrations(c.migrations_mut())?;
        #[cfg(feature = "dev-lcdc")]
        c.add_display_hook(crate::dev::lcd::display::HOOK);
        #[cfg(any(
            feature = "dev-ssd1306",
            feature = "dev-ssd16xx",
            feature = "dev-ssd1322",
            feature = "dev-st77xx",
            feature = "dev-uc81xx",
            feature = "dev-ili9488",
            feature = "dev-sharp-memlcd",
            feature = "dev-stm32-ltdc",
            feature = "dev-dsi-panel"
        ))]
        c.add_display_hook(crate::dev::lcd::panel_display::HOOK);
        machines::register(c)?;
        Ok(())
    })
}
