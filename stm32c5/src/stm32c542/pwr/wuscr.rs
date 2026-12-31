///Register `WUSCR` writer
pub type W = crate::W<WUSCRrs>;
///Field `CWUF1` writer - clear wake-up pin flag for WUFx (x=5 to 1)
pub type CWUF1_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CWUF2` writer - clear wake-up pin flag for WUFx (x=5 to 1)
pub type CWUF2_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CWUF4` writer - clear wake-up pin flag for WUFx (x=5 to 1)
pub type CWUF4_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CWUF5` writer - clear wake-up pin flag for WUFx (x=5 to 1)
pub type CWUF5_W<'a, REG> = crate::BitWriter<'a, REG>;
impl core::fmt::Debug for crate::generic::Reg<WUSCRrs> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    ///Bit 0 - clear wake-up pin flag for WUFx (x=5 to 1)
    #[inline(always)]
    pub fn cwuf1(&mut self) -> CWUF1_W<'_, WUSCRrs> {
        CWUF1_W::new(self, 0)
    }
    ///Bit 1 - clear wake-up pin flag for WUFx (x=5 to 1)
    #[inline(always)]
    pub fn cwuf2(&mut self) -> CWUF2_W<'_, WUSCRrs> {
        CWUF2_W::new(self, 1)
    }
    ///Bit 3 - clear wake-up pin flag for WUFx (x=5 to 1)
    #[inline(always)]
    pub fn cwuf4(&mut self) -> CWUF4_W<'_, WUSCRrs> {
        CWUF4_W::new(self, 3)
    }
    ///Bit 4 - clear wake-up pin flag for WUFx (x=5 to 1)
    #[inline(always)]
    pub fn cwuf5(&mut self) -> CWUF5_W<'_, WUSCRrs> {
        CWUF5_W::new(self, 4)
    }
}
/**PWR wake-up status clear register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wuscr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:WUSCR)*/
pub struct WUSCRrs;
impl crate::RegisterSpec for WUSCRrs {
    type Ux = u32;
}
///`write(|w| ..)` method takes [`wuscr::W`](W) writer structure
impl crate::Writable for WUSCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets WUSCR to value 0
impl crate::Resettable for WUSCRrs {}
