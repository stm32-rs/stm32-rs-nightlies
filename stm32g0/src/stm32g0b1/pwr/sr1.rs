///Register `SR1` reader
pub type R = crate::R<SR1rs>;
/**Wakeup flag 1

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WUF1 {
    ///0: No wakeup event detected on WKUPx
    Clear = 0,
    ///1: Wakeup event detected on WKUPx
    Wakeup = 1,
}
impl From<WUF1> for bool {
    #[inline(always)]
    fn from(variant: WUF1) -> Self {
        variant as u8 != 0
    }
}
///Field `WUF1` reader - Wakeup flag 1
pub type WUF1_R = crate::BitReader<WUF1>;
impl WUF1_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> WUF1 {
        match self.bits {
            false => WUF1::Clear,
            true => WUF1::Wakeup,
        }
    }
    ///No wakeup event detected on WKUPx
    #[inline(always)]
    pub fn is_clear(&self) -> bool {
        *self == WUF1::Clear
    }
    ///Wakeup event detected on WKUPx
    #[inline(always)]
    pub fn is_wakeup(&self) -> bool {
        *self == WUF1::Wakeup
    }
}
///Field `WUF2` reader - Wakeup flag 2
pub use WUF1_R as WUF2_R;
///Field `WUF3` reader - Wakeup flag 3
pub use WUF1_R as WUF3_R;
///Field `WUF4` reader - Wakeup flag 4
pub use WUF1_R as WUF4_R;
///Field `WUF5` reader - Wakeup flag 5
pub use WUF1_R as WUF5_R;
///Field `WUF6` reader - Wakeup flag 6
pub use WUF1_R as WUF6_R;
/**Standby flag

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SBF {
    ///0: The device did not enter Standby mode
    Clear = 0,
    ///1: The device entered Standby mode
    Standby = 1,
}
impl From<SBF> for bool {
    #[inline(always)]
    fn from(variant: SBF) -> Self {
        variant as u8 != 0
    }
}
///Field `SBF` reader - Standby flag
pub type SBF_R = crate::BitReader<SBF>;
impl SBF_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> SBF {
        match self.bits {
            false => SBF::Clear,
            true => SBF::Standby,
        }
    }
    ///The device did not enter Standby mode
    #[inline(always)]
    pub fn is_clear(&self) -> bool {
        *self == SBF::Clear
    }
    ///The device entered Standby mode
    #[inline(always)]
    pub fn is_standby(&self) -> bool {
        *self == SBF::Standby
    }
}
/**Wakeup flag internal

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WUFI {
    ///0: All internal wakeup sources are cleared
    Clear = 0,
    ///1: Wakeup detected on the internal wakeup line
    Wakeup = 1,
}
impl From<WUFI> for bool {
    #[inline(always)]
    fn from(variant: WUFI) -> Self {
        variant as u8 != 0
    }
}
///Field `WUFI` reader - Wakeup flag internal
pub type WUFI_R = crate::BitReader<WUFI>;
impl WUFI_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> WUFI {
        match self.bits {
            false => WUFI::Clear,
            true => WUFI::Wakeup,
        }
    }
    ///All internal wakeup sources are cleared
    #[inline(always)]
    pub fn is_clear(&self) -> bool {
        *self == WUFI::Clear
    }
    ///Wakeup detected on the internal wakeup line
    #[inline(always)]
    pub fn is_wakeup(&self) -> bool {
        *self == WUFI::Wakeup
    }
}
impl R {
    ///Bit 0 - Wakeup flag 1
    #[inline(always)]
    pub fn wuf1(&self) -> WUF1_R {
        WUF1_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Wakeup flag 2
    #[inline(always)]
    pub fn wuf2(&self) -> WUF2_R {
        WUF2_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Wakeup flag 3
    #[inline(always)]
    pub fn wuf3(&self) -> WUF3_R {
        WUF3_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Wakeup flag 4
    #[inline(always)]
    pub fn wuf4(&self) -> WUF4_R {
        WUF4_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Wakeup flag 5
    #[inline(always)]
    pub fn wuf5(&self) -> WUF5_R {
        WUF5_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - Wakeup flag 6
    #[inline(always)]
    pub fn wuf6(&self) -> WUF6_R {
        WUF6_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 8 - Standby flag
    #[inline(always)]
    pub fn sbf(&self) -> SBF_R {
        SBF_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 15 - Wakeup flag internal
    #[inline(always)]
    pub fn wufi(&self) -> WUFI_R {
        WUFI_R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SR1")
            .field("wuf1", &self.wuf1())
            .field("wuf2", &self.wuf2())
            .field("wuf3", &self.wuf3())
            .field("wuf4", &self.wuf4())
            .field("wuf5", &self.wuf5())
            .field("wuf6", &self.wuf6())
            .field("sbf", &self.sbf())
            .field("wufi", &self.wufi())
            .finish()
    }
}
/**Power status register 1

You can [`read`](crate::Reg::read) this register and get [`sr1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0B1.html#PWR:SR1)*/
pub struct SR1rs;
impl crate::RegisterSpec for SR1rs {
    type Ux = u32;
}
///`read()` method returns [`sr1::R`](R) reader structure
impl crate::Readable for SR1rs {}
///`reset()` method sets SR1 to value 0
impl crate::Resettable for SR1rs {}
