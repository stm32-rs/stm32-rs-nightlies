///Register `RTCCR` reader
pub type R = crate::R<RTCCRrs>;
///Register `RTCCR` writer
pub type W = crate::W<RTCCRrs>;
///Field `DRTCP` reader - Disable RTC domain write protection
pub type DRTCP_R = crate::BitReader;
///Field `DRTCP` writer - Disable RTC domain write protection
pub type DRTCP_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - Disable RTC domain write protection
    #[inline(always)]
    pub fn drtcp(&self) -> DRTCP_R {
        DRTCP_R::new((self.bits & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RTCCR")
            .field("drtcp", &self.drtcp())
            .finish()
    }
}
impl W {
    ///Bit 0 - Disable RTC domain write protection
    #[inline(always)]
    pub fn drtcp(&mut self) -> DRTCP_W<'_, RTCCRrs> {
        DRTCP_W::new(self, 0)
    }
}
/**PWR RTC domain control register

You can [`read`](crate::Reg::read) this register and get [`rtccr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtccr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C552.html#PWR:RTCCR)*/
pub struct RTCCRrs;
impl crate::RegisterSpec for RTCCRrs {
    type Ux = u32;
}
///`read()` method returns [`rtccr::R`](R) reader structure
impl crate::Readable for RTCCRrs {}
///`write(|w| ..)` method takes [`rtccr::W`](W) writer structure
impl crate::Writable for RTCCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets RTCCR to value 0
impl crate::Resettable for RTCCRrs {}
