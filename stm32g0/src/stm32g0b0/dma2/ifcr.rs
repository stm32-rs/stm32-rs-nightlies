///Register `IFCR` writer
pub type W = crate::W<IFCRrs>;
///Channel %s Global interrupt clear
pub use crate::stm32g0b0::dma1::ifcr::CGIF1;
///Field `CGIF(1-5)` writer - Channel %s Global interrupt clear
pub use crate::stm32g0b0::dma1::ifcr::CGIF_W;
///Channel %s Half Transfer clear
pub use crate::stm32g0b0::dma1::ifcr::CHTIF1;
///Field `CHTIF(1-5)` writer - Channel %s Half Transfer clear
pub use crate::stm32g0b0::dma1::ifcr::CHTIF_W;
///Channel %s Transfer Complete clear
pub use crate::stm32g0b0::dma1::ifcr::CTCIF1;
///Field `CTCIF(1-5)` writer - Channel %s Transfer Complete clear
pub use crate::stm32g0b0::dma1::ifcr::CTCIF_W;
///Channel %s Transfer Error clear
pub use crate::stm32g0b0::dma1::ifcr::CTEIF1;
///Field `CTEIF(1-5)` writer - Channel %s Transfer Error clear
pub use crate::stm32g0b0::dma1::ifcr::CTEIF_W;
impl core::fmt::Debug for crate::generic::Reg<IFCRrs> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    ///Channel (1-5) Global interrupt clear
    ///
    ///<div class="warning">`n` is number of field in register. `n == 0` corresponds to `CGIF1` field.</div>
    #[inline(always)]
    pub fn cgif(&mut self, n: u8) -> CGIF_W<'_, IFCRrs> {
        #[allow(clippy::no_effect)]
        [(); 5][n as usize];
        CGIF_W::new(self, n * 4)
    }
    ///Bit 0 - Channel 1 Global interrupt clear
    #[inline(always)]
    pub fn cgif1(&mut self) -> CGIF_W<'_, IFCRrs> {
        CGIF_W::new(self, 0)
    }
    ///Bit 4 - Channel 2 Global interrupt clear
    #[inline(always)]
    pub fn cgif2(&mut self) -> CGIF_W<'_, IFCRrs> {
        CGIF_W::new(self, 4)
    }
    ///Bit 8 - Channel 3 Global interrupt clear
    #[inline(always)]
    pub fn cgif3(&mut self) -> CGIF_W<'_, IFCRrs> {
        CGIF_W::new(self, 8)
    }
    ///Bit 12 - Channel 4 Global interrupt clear
    #[inline(always)]
    pub fn cgif4(&mut self) -> CGIF_W<'_, IFCRrs> {
        CGIF_W::new(self, 12)
    }
    ///Bit 16 - Channel 5 Global interrupt clear
    #[inline(always)]
    pub fn cgif5(&mut self) -> CGIF_W<'_, IFCRrs> {
        CGIF_W::new(self, 16)
    }
    ///Channel (1-5) Transfer Complete clear
    ///
    ///<div class="warning">`n` is number of field in register. `n == 0` corresponds to `CTCIF1` field.</div>
    #[inline(always)]
    pub fn ctcif(&mut self, n: u8) -> CTCIF_W<'_, IFCRrs> {
        #[allow(clippy::no_effect)]
        [(); 5][n as usize];
        CTCIF_W::new(self, n * 4 + 1)
    }
    ///Bit 1 - Channel 1 Transfer Complete clear
    #[inline(always)]
    pub fn ctcif1(&mut self) -> CTCIF_W<'_, IFCRrs> {
        CTCIF_W::new(self, 1)
    }
    ///Bit 5 - Channel 2 Transfer Complete clear
    #[inline(always)]
    pub fn ctcif2(&mut self) -> CTCIF_W<'_, IFCRrs> {
        CTCIF_W::new(self, 5)
    }
    ///Bit 9 - Channel 3 Transfer Complete clear
    #[inline(always)]
    pub fn ctcif3(&mut self) -> CTCIF_W<'_, IFCRrs> {
        CTCIF_W::new(self, 9)
    }
    ///Bit 13 - Channel 4 Transfer Complete clear
    #[inline(always)]
    pub fn ctcif4(&mut self) -> CTCIF_W<'_, IFCRrs> {
        CTCIF_W::new(self, 13)
    }
    ///Bit 17 - Channel 5 Transfer Complete clear
    #[inline(always)]
    pub fn ctcif5(&mut self) -> CTCIF_W<'_, IFCRrs> {
        CTCIF_W::new(self, 17)
    }
    ///Channel (1-5) Half Transfer clear
    ///
    ///<div class="warning">`n` is number of field in register. `n == 0` corresponds to `CHTIF1` field.</div>
    #[inline(always)]
    pub fn chtif(&mut self, n: u8) -> CHTIF_W<'_, IFCRrs> {
        #[allow(clippy::no_effect)]
        [(); 5][n as usize];
        CHTIF_W::new(self, n * 4 + 2)
    }
    ///Bit 2 - Channel 1 Half Transfer clear
    #[inline(always)]
    pub fn chtif1(&mut self) -> CHTIF_W<'_, IFCRrs> {
        CHTIF_W::new(self, 2)
    }
    ///Bit 6 - Channel 2 Half Transfer clear
    #[inline(always)]
    pub fn chtif2(&mut self) -> CHTIF_W<'_, IFCRrs> {
        CHTIF_W::new(self, 6)
    }
    ///Bit 10 - Channel 3 Half Transfer clear
    #[inline(always)]
    pub fn chtif3(&mut self) -> CHTIF_W<'_, IFCRrs> {
        CHTIF_W::new(self, 10)
    }
    ///Bit 14 - Channel 4 Half Transfer clear
    #[inline(always)]
    pub fn chtif4(&mut self) -> CHTIF_W<'_, IFCRrs> {
        CHTIF_W::new(self, 14)
    }
    ///Bit 18 - Channel 5 Half Transfer clear
    #[inline(always)]
    pub fn chtif5(&mut self) -> CHTIF_W<'_, IFCRrs> {
        CHTIF_W::new(self, 18)
    }
    ///Channel (1-5) Transfer Error clear
    ///
    ///<div class="warning">`n` is number of field in register. `n == 0` corresponds to `CTEIF1` field.</div>
    #[inline(always)]
    pub fn cteif(&mut self, n: u8) -> CTEIF_W<'_, IFCRrs> {
        #[allow(clippy::no_effect)]
        [(); 5][n as usize];
        CTEIF_W::new(self, n * 4 + 3)
    }
    ///Bit 3 - Channel 1 Transfer Error clear
    #[inline(always)]
    pub fn cteif1(&mut self) -> CTEIF_W<'_, IFCRrs> {
        CTEIF_W::new(self, 3)
    }
    ///Bit 7 - Channel 2 Transfer Error clear
    #[inline(always)]
    pub fn cteif2(&mut self) -> CTEIF_W<'_, IFCRrs> {
        CTEIF_W::new(self, 7)
    }
    ///Bit 11 - Channel 3 Transfer Error clear
    #[inline(always)]
    pub fn cteif3(&mut self) -> CTEIF_W<'_, IFCRrs> {
        CTEIF_W::new(self, 11)
    }
    ///Bit 15 - Channel 4 Transfer Error clear
    #[inline(always)]
    pub fn cteif4(&mut self) -> CTEIF_W<'_, IFCRrs> {
        CTEIF_W::new(self, 15)
    }
    ///Bit 19 - Channel 5 Transfer Error clear
    #[inline(always)]
    pub fn cteif5(&mut self) -> CTEIF_W<'_, IFCRrs> {
        CTEIF_W::new(self, 19)
    }
}
/**DMA interrupt flag clear register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ifcr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0B0.html#DMA2:IFCR)*/
pub struct IFCRrs;
impl crate::RegisterSpec for IFCRrs {
    type Ux = u32;
}
///`write(|w| ..)` method takes [`ifcr::W`](W) writer structure
impl crate::Writable for IFCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets IFCR to value 0
impl crate::Resettable for IFCRrs {}
