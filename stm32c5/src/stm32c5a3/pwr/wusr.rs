///Register `WUSR` reader
pub type R = crate::R<WUSRrs>;
///Field `WUF1` reader - wake-up pin WUFx flag
pub type WUF1_R = crate::BitReader;
///Field `WUF2` reader - wake-up pin WUFx flag
pub type WUF2_R = crate::BitReader;
///Field `WUF3` reader - wake-up pin WUFx flag
pub type WUF3_R = crate::BitReader;
///Field `WUF4` reader - wake-up pin WUFx flag
pub type WUF4_R = crate::BitReader;
///Field `WUF5` reader - wake-up pin WUFx flag
pub type WUF5_R = crate::BitReader;
///Field `WUF6` reader - wake-up pin WUFx flag
pub type WUF6_R = crate::BitReader;
///Field `WUF7` reader - wake-up pin WUFx flag
pub type WUF7_R = crate::BitReader;
impl R {
    ///Bit 0 - wake-up pin WUFx flag
    #[inline(always)]
    pub fn wuf1(&self) -> WUF1_R {
        WUF1_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - wake-up pin WUFx flag
    #[inline(always)]
    pub fn wuf2(&self) -> WUF2_R {
        WUF2_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - wake-up pin WUFx flag
    #[inline(always)]
    pub fn wuf3(&self) -> WUF3_R {
        WUF3_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - wake-up pin WUFx flag
    #[inline(always)]
    pub fn wuf4(&self) -> WUF4_R {
        WUF4_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - wake-up pin WUFx flag
    #[inline(always)]
    pub fn wuf5(&self) -> WUF5_R {
        WUF5_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - wake-up pin WUFx flag
    #[inline(always)]
    pub fn wuf6(&self) -> WUF6_R {
        WUF6_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - wake-up pin WUFx flag
    #[inline(always)]
    pub fn wuf7(&self) -> WUF7_R {
        WUF7_R::new(((self.bits >> 6) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WUSR")
            .field("wuf1", &self.wuf1())
            .field("wuf2", &self.wuf2())
            .field("wuf3", &self.wuf3())
            .field("wuf4", &self.wuf4())
            .field("wuf5", &self.wuf5())
            .field("wuf6", &self.wuf6())
            .field("wuf7", &self.wuf7())
            .finish()
    }
}
/**PWR wake-up status register

You can [`read`](crate::Reg::read) this register and get [`wusr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#PWR:WUSR)*/
pub struct WUSRrs;
impl crate::RegisterSpec for WUSRrs {
    type Ux = u32;
}
///`read()` method returns [`wusr::R`](R) reader structure
impl crate::Readable for WUSRrs {}
///`reset()` method sets WUSR to value 0
impl crate::Resettable for WUSRrs {}
