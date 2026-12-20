//! ILITEK display controllers.
//!
//! | Module | Feature | Covers |
//! | --- | --- | --- |
//! | `ili9341` | `dev-ili9341` | the ILI9341, a 240×320 TFT controller on four-wire SPI |
//! | `ili9488` | `dev-ili9488` | the ILI9488 and ILI9486: 320×480 TFT controllers with their own frame memory, on the 3-line or 4-line serial interface or the 8-bit 8080 bus |
//!
//! A **smart panel**: the picture lives in the controller's frame memory, not
//! in guest memory, which is what [`crate::lcd::panel`] is for.
//!
//! `no_std + alloc`, no dependencies, and nothing here names a colour space or
//! a host facility.

#[cfg(feature = "dev-ili9341")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-ili9341")))]
pub mod ili9341;

// The two classes share a GRAM and serial engine, compiled once. A build
// selecting just the ILI9341 keeps that engine private.
#[cfg(not(feature = "dev-ili9488"))]
mod ili9488;
#[cfg(feature = "dev-ili9488")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-ili9488")))]
pub mod ili9488;

use rsemu_core::error::Result;

/// Add every class in this module to a registry.
///
/// # Errors
///
/// [`rsemu_core::Error::Config`] if something already claimed a name.
pub fn register(registry: &mut rsemu_core::Registry) -> Result<()> {
    #[cfg(feature = "dev-ili9341")]
    ili9341::register(registry)?;
    #[cfg(feature = "dev-ili9488")]
    ili9488::register(registry)?;
    let _ = registry;
    Ok(())
}

/// Bind every class in this module into the machine graph.
///
/// # Errors
///
/// [`rsemu_core::Error::Config`] if a class is already bound.
pub fn bind(bindings: &mut rsemu_core::machine::Bindings) -> Result<()> {
    #[cfg(feature = "dev-ili9341")]
    ili9341::bind(bindings)?;
    #[cfg(feature = "dev-ili9488")]
    ili9488::bind(bindings)?;
    let _ = bindings;
    Ok(())
}

/// What the validator should know about this module's classes.
#[must_use]
pub fn schemas() -> alloc::vec::Vec<rsemu_core::machine::validate::ClassSchema> {
    alloc::vec![
        #[cfg(feature = "dev-ili9341")]
        ili9341::schema(),
        #[cfg(feature = "dev-ili9488")]
        ili9488::schema(),
    ]
}
