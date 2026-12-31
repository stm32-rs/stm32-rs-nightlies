///Register `AHB4LPENR` reader
pub type R = crate::R<AHB4LPENRrs>;
///Register `AHB4LPENR` writer
pub type W = crate::W<AHB4LPENRrs>;
///Field `XSPI1LPEN` reader - XSPI1 clock enable during sleep mode
pub type XSPI1LPEN_R = crate::BitReader;
///Field `XSPI1LPEN` writer - XSPI1 clock enable during sleep mode
pub type XSPI1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 20 - XSPI1 clock enable during sleep mode
    #[inline(always)]
    pub fn xspi1lpen(&self) -> XSPI1LPEN_R {
        XSPI1LPEN_R::new(((self.bits >> 20) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("AHB4LPENR")
            .field("xspi1lpen", &self.xspi1lpen())
            .finish()
    }
}
impl W {
    ///Bit 20 - XSPI1 clock enable during sleep mode
    #[inline(always)]
    pub fn xspi1lpen(&mut self) -> XSPI1LPEN_W<'_, AHB4LPENRrs> {
        XSPI1LPEN_W::new(self, 20)
    }
}
/**RCC AHB4 peripheral sleep clock register

You can [`read`](crate::Reg::read) this register and get [`ahb4lpenr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb4lpenr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#RCC:AHB4LPENR)*/
pub struct AHB4LPENRrs;
impl crate::RegisterSpec for AHB4LPENRrs {
    type Ux = u32;
}
///`read()` method returns [`ahb4lpenr::R`](R) reader structure
impl crate::Readable for AHB4LPENRrs {}
///`write(|w| ..)` method takes [`ahb4lpenr::W`](W) writer structure
impl crate::Writable for AHB4LPENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets AHB4LPENR to value 0x0010_0000
impl crate::Resettable for AHB4LPENRrs {
    const RESET_VALUE: u32 = 0x0010_0000;
}
