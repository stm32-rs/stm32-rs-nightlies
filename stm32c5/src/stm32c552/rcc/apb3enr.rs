///Register `APB3ENR` reader
pub type R = crate::R<APB3ENRrs>;
///Register `APB3ENR` writer
pub type W = crate::W<APB3ENRrs>;
///Field `SBSEN` reader - SBS clock enable
pub type SBSEN_R = crate::BitReader;
///Field `SBSEN` writer - SBS clock enable
pub type SBSEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LPUART1EN` reader - LPUART1 clock enable
pub type LPUART1EN_R = crate::BitReader;
///Field `LPUART1EN` writer - LPUART1 clock enable
pub type LPUART1EN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LPTIM1EN` reader - LPTIM1 clock enable
pub type LPTIM1EN_R = crate::BitReader;
///Field `LPTIM1EN` writer - LPTIM1 clock enable
pub type LPTIM1EN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RTCAPBEN` reader - RTC APB interface clock enable
pub type RTCAPBEN_R = crate::BitReader;
///Field `RTCAPBEN` writer - RTC APB interface clock enable
pub type RTCAPBEN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 1 - SBS clock enable
    #[inline(always)]
    pub fn sbsen(&self) -> SBSEN_R {
        SBSEN_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 6 - LPUART1 clock enable
    #[inline(always)]
    pub fn lpuart1en(&self) -> LPUART1EN_R {
        LPUART1EN_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 11 - LPTIM1 clock enable
    #[inline(always)]
    pub fn lptim1en(&self) -> LPTIM1EN_R {
        LPTIM1EN_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 21 - RTC APB interface clock enable
    #[inline(always)]
    pub fn rtcapben(&self) -> RTCAPBEN_R {
        RTCAPBEN_R::new(((self.bits >> 21) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("APB3ENR")
            .field("sbsen", &self.sbsen())
            .field("lpuart1en", &self.lpuart1en())
            .field("lptim1en", &self.lptim1en())
            .field("rtcapben", &self.rtcapben())
            .finish()
    }
}
impl W {
    ///Bit 1 - SBS clock enable
    #[inline(always)]
    pub fn sbsen(&mut self) -> SBSEN_W<'_, APB3ENRrs> {
        SBSEN_W::new(self, 1)
    }
    ///Bit 6 - LPUART1 clock enable
    #[inline(always)]
    pub fn lpuart1en(&mut self) -> LPUART1EN_W<'_, APB3ENRrs> {
        LPUART1EN_W::new(self, 6)
    }
    ///Bit 11 - LPTIM1 clock enable
    #[inline(always)]
    pub fn lptim1en(&mut self) -> LPTIM1EN_W<'_, APB3ENRrs> {
        LPTIM1EN_W::new(self, 11)
    }
    ///Bit 21 - RTC APB interface clock enable
    #[inline(always)]
    pub fn rtcapben(&mut self) -> RTCAPBEN_W<'_, APB3ENRrs> {
        RTCAPBEN_W::new(self, 21)
    }
}
/**RCC APB3 peripheral clock register

You can [`read`](crate::Reg::read) this register and get [`apb3enr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb3enr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C552.html#RCC:APB3ENR)*/
pub struct APB3ENRrs;
impl crate::RegisterSpec for APB3ENRrs {
    type Ux = u32;
}
///`read()` method returns [`apb3enr::R`](R) reader structure
impl crate::Readable for APB3ENRrs {}
///`write(|w| ..)` method takes [`apb3enr::W`](W) writer structure
impl crate::Writable for APB3ENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets APB3ENR to value 0
impl crate::Resettable for APB3ENRrs {}
