//! Peripheral access API for STM32C5 microcontrollers
//! (generated using [svd2rust](https://github.com/rust-embedded/svd2rust)
//! 0.37.1)
//!
//! You can find an overview of the API here:
//! [svd2rust/#peripheral-api](https://docs.rs/svd2rust/0.37.1/svd2rust/#peripheral-api)
//!
//! For more details see the README here:
//! [stm32-rs](https://github.com/stm32-rs/stm32-rs)
//!
//! This crate supports all STM32C5 devices; for the complete list please
//! see:
//! [stm32c5](https://crates.io/crates/stm32c5)
//!
//! Due to doc build limitations, not all devices may be shown on docs.rs;
//! a representative few have been selected instead. For a complete list of
//! available registers and fields see: [stm32-rs Device Coverage](https://stm32-rs.github.io/stm32-rs/)

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![no_std]

mod generic;
pub use self::generic::*;

#[cfg(feature = "stm32c531")]
pub mod stm32c531;

#[cfg(feature = "stm32c532")]
pub mod stm32c532;

#[cfg(feature = "stm32c542")]
pub mod stm32c542;

#[cfg(feature = "stm32c551")]
pub mod stm32c551;

#[cfg(feature = "stm32c552")]
pub mod stm32c552;

#[cfg(feature = "stm32c562")]
pub mod stm32c562;

#[cfg(feature = "stm32c591")]
pub mod stm32c591;

#[cfg(feature = "stm32c593")]
pub mod stm32c593;

#[cfg(feature = "stm32c5a3")]
pub mod stm32c5a3;

