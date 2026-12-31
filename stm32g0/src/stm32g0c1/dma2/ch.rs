#[repr(C)]
#[derive(Debug)]
///Channel cluster: CCR?, CNDTR?, CPAR?, and CMAR? registers
pub struct CH {
    cr: CR,
    ndtr: NDTR,
    par: PAR,
    mar: MAR,
    _reserved_end: [u8; 0x04],
}
impl CH {
    ///0x00 - DMA channel 1 configuration register
    #[inline(always)]
    pub const fn cr(&self) -> &CR {
        &self.cr
    }
    ///0x04 - DMA channel 1 number of data to transfer register
    #[inline(always)]
    pub const fn ndtr(&self) -> &NDTR {
        &self.ndtr
    }
    ///0x08 - DMA channel 1 peripheral address register
    #[inline(always)]
    pub const fn par(&self) -> &PAR {
        &self.par
    }
    ///0x0c - DMA channel 1 memory address register
    #[inline(always)]
    pub const fn mar(&self) -> &MAR {
        &self.mar
    }
}
pub use crate::stm32g0c1::dma1::ch::cr;
pub use crate::stm32g0c1::dma1::ch::mar;
pub use crate::stm32g0c1::dma1::ch::ndtr;
pub use crate::stm32g0c1::dma1::ch::par;
pub use crate::stm32g0c1::dma1::ch::CR;
pub use crate::stm32g0c1::dma1::ch::MAR;
pub use crate::stm32g0c1::dma1::ch::NDTR;
pub use crate::stm32g0c1::dma1::ch::PAR;
