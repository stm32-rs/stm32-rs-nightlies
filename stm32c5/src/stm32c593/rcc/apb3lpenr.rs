///Register `APB3LPENR` reader
pub type R = crate::R<APB3LPENRrs>;
///Register `APB3LPENR` writer
pub type W = crate::W<APB3LPENRrs>;
///Field `SBSLPEN` reader - SBS clock enable during Sleep mode
pub type SBSLPEN_R = crate::BitReader;
///Field `SBSLPEN` writer - SBS clock enable during Sleep mode
pub type SBSLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LPUART1LPEN` reader - LPUART1 clock enable during Sleep mode
pub type LPUART1LPEN_R = crate::BitReader;
///Field `LPUART1LPEN` writer - LPUART1 clock enable during Sleep mode
pub type LPUART1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LPTIM1LPEN` reader - LPTIM1 clock enable during Sleep mode
pub type LPTIM1LPEN_R = crate::BitReader;
///Field `LPTIM1LPEN` writer - LPTIM1 clock enable during Sleep mode
pub type LPTIM1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RTCAPBLPEN` reader - RTC APB interface clock enable during Sleep mode
pub type RTCAPBLPEN_R = crate::BitReader;
///Field `RTCAPBLPEN` writer - RTC APB interface clock enable during Sleep mode
pub type RTCAPBLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 1 - SBS clock enable during Sleep mode
    #[inline(always)]
    pub fn sbslpen(&self) -> SBSLPEN_R {
        SBSLPEN_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 6 - LPUART1 clock enable during Sleep mode
    #[inline(always)]
    pub fn lpuart1lpen(&self) -> LPUART1LPEN_R {
        LPUART1LPEN_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 11 - LPTIM1 clock enable during Sleep mode
    #[inline(always)]
    pub fn lptim1lpen(&self) -> LPTIM1LPEN_R {
        LPTIM1LPEN_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 21 - RTC APB interface clock enable during Sleep mode
    #[inline(always)]
    pub fn rtcapblpen(&self) -> RTCAPBLPEN_R {
        RTCAPBLPEN_R::new(((self.bits >> 21) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("APB3LPENR")
            .field("sbslpen", &self.sbslpen())
            .field("lpuart1lpen", &self.lpuart1lpen())
            .field("lptim1lpen", &self.lptim1lpen())
            .field("rtcapblpen", &self.rtcapblpen())
            .finish()
    }
}
impl W {
    ///Bit 1 - SBS clock enable during Sleep mode
    #[inline(always)]
    pub fn sbslpen(&mut self) -> SBSLPEN_W<'_, APB3LPENRrs> {
        SBSLPEN_W::new(self, 1)
    }
    ///Bit 6 - LPUART1 clock enable during Sleep mode
    #[inline(always)]
    pub fn lpuart1lpen(&mut self) -> LPUART1LPEN_W<'_, APB3LPENRrs> {
        LPUART1LPEN_W::new(self, 6)
    }
    ///Bit 11 - LPTIM1 clock enable during Sleep mode
    #[inline(always)]
    pub fn lptim1lpen(&mut self) -> LPTIM1LPEN_W<'_, APB3LPENRrs> {
        LPTIM1LPEN_W::new(self, 11)
    }
    ///Bit 21 - RTC APB interface clock enable during Sleep mode
    #[inline(always)]
    pub fn rtcapblpen(&mut self) -> RTCAPBLPEN_W<'_, APB3LPENRrs> {
        RTCAPBLPEN_W::new(self, 21)
    }
}
/**RCC APB3 sleep clock register

You can [`read`](crate::Reg::read) this register and get [`apb3lpenr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb3lpenr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#RCC:APB3LPENR)*/
pub struct APB3LPENRrs;
impl crate::RegisterSpec for APB3LPENRrs {
    type Ux = u32;
}
///`read()` method returns [`apb3lpenr::R`](R) reader structure
impl crate::Readable for APB3LPENRrs {}
///`write(|w| ..)` method takes [`apb3lpenr::W`](W) writer structure
impl crate::Writable for APB3LPENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets APB3LPENR to value 0x0020_0842
impl crate::Resettable for APB3LPENRrs {
    const RESET_VALUE: u32 = 0x0020_0842;
}
