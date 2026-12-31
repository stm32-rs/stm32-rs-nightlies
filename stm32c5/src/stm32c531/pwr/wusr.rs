///Register `WUSR` reader
pub type R = crate::R<WUSRrs>;
///Field `WUF1` reader - wake-up pin WUFx flag
pub type WUF1_R = crate::BitReader;
///Field `WUF2` reader - wake-up pin WUFx flag
pub type WUF2_R = crate::BitReader;
///Field `WUF4` reader - wake-up pin WUFx flag
pub type WUF4_R = crate::BitReader;
///Field `WUF5` reader - wake-up pin WUFx flag
pub type WUF5_R = crate::BitReader;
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
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WUSR")
            .field("wuf1", &self.wuf1())
            .field("wuf2", &self.wuf2())
            .field("wuf4", &self.wuf4())
            .field("wuf5", &self.wuf5())
            .finish()
    }
}
/**PWR wake-up status register

You can [`read`](crate::Reg::read) this register and get [`wusr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#PWR:WUSR)*/
pub struct WUSRrs;
impl crate::RegisterSpec for WUSRrs {
    type Ux = u32;
}
///`read()` method returns [`wusr::R`](R) reader structure
impl crate::Readable for WUSRrs {}
///`reset()` method sets WUSR to value 0
impl crate::Resettable for WUSRrs {}
