//! Peripheral access API for STM32L4 microcontrollers
//! (generated using [svd2rust](https://github.com/rust-embedded/svd2rust)
//! 0.37.1)
//!
//! You can find an overview of the API here:
//! [svd2rust/#peripheral-api](https://docs.rs/svd2rust/0.37.1/svd2rust/#peripheral-api)
//!
//! For more details see the README here:
//! [stm32-rs](https://github.com/stm32-rs/stm32-rs)
//!
//! This crate supports all STM32L4 devices; for the complete list please
//! see:
//! [stm32l4](https://crates.io/crates/stm32l4)
//!
//! Due to doc build limitations, not all devices may be shown on docs.rs;
//! a representative few have been selected instead. For a complete list of
//! available registers and fields see: [stm32-rs Device Coverage](https://stm32-rs.github.io/stm32-rs/)

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![no_std]

mod generic;
pub use self::generic::*;

#[cfg(feature = "stm32l412")]
pub mod stm32l412;

#[cfg(feature = "stm32l422")]
pub mod stm32l422;

#[cfg(feature = "stm32l431")]
pub mod stm32l431;

#[cfg(feature = "stm32l432")]
pub mod stm32l432;

#[cfg(feature = "stm32l433")]
pub mod stm32l433;

#[cfg(feature = "stm32l442")]
pub mod stm32l442;

#[cfg(feature = "stm32l443")]
pub mod stm32l443;

#[cfg(feature = "stm32l451")]
pub mod stm32l451;

#[cfg(feature = "stm32l452")]
pub mod stm32l452;

#[cfg(feature = "stm32l462")]
pub mod stm32l462;

#[cfg(feature = "stm32l471")]
pub mod stm32l471;

#[cfg(feature = "stm32l475")]
pub mod stm32l475;

#[cfg(feature = "stm32l476")]
pub mod stm32l476;

#[cfg(feature = "stm32l486")]
pub mod stm32l486;

#[cfg(feature = "stm32l496")]
pub mod stm32l496;

#[cfg(feature = "stm32l4a6")]
pub mod stm32l4a6;

#[cfg(feature = "stm32l4p5")]
pub mod stm32l4p5;

#[cfg(feature = "stm32l4r5")]
pub mod stm32l4r5;

#[cfg(feature = "stm32l4r9")]
pub mod stm32l4r9;

