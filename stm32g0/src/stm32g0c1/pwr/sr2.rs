///Register `SR2` reader
pub type R = crate::R<SR2rs>;
/**Flash ready flag

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FLASH_RDY {
    ///0: Flash memory in power-down
    PowerDown = 0,
    ///1: Flash memory ready to be accessed
    Ready = 1,
}
impl From<FLASH_RDY> for bool {
    #[inline(always)]
    fn from(variant: FLASH_RDY) -> Self {
        variant as u8 != 0
    }
}
///Field `FLASH_RDY` reader - Flash ready flag
pub type FLASH_RDY_R = crate::BitReader<FLASH_RDY>;
impl FLASH_RDY_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> FLASH_RDY {
        match self.bits {
            false => FLASH_RDY::PowerDown,
            true => FLASH_RDY::Ready,
        }
    }
    ///Flash memory in power-down
    #[inline(always)]
    pub fn is_power_down(&self) -> bool {
        *self == FLASH_RDY::PowerDown
    }
    ///Flash memory ready to be accessed
    #[inline(always)]
    pub fn is_ready(&self) -> bool {
        *self == FLASH_RDY::Ready
    }
}
/**Low-power regulator started

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum REGLPS {
    ///0: Low-power regulator is not ready
    NotReady = 0,
    ///1: Low-power regulator is ready
    Ready = 1,
}
impl From<REGLPS> for bool {
    #[inline(always)]
    fn from(variant: REGLPS) -> Self {
        variant as u8 != 0
    }
}
///Field `REGLPS` reader - Low-power regulator started
pub type REGLPS_R = crate::BitReader<REGLPS>;
impl REGLPS_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> REGLPS {
        match self.bits {
            false => REGLPS::NotReady,
            true => REGLPS::Ready,
        }
    }
    ///Low-power regulator is not ready
    #[inline(always)]
    pub fn is_not_ready(&self) -> bool {
        *self == REGLPS::NotReady
    }
    ///Low-power regulator is ready
    #[inline(always)]
    pub fn is_ready(&self) -> bool {
        *self == REGLPS::Ready
    }
}
/**Low-power regulator flag

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum REGLPF {
    ///0: Core domain supplied from main regulator (MR)
    Main = 0,
    ///1: Core domain supplied from low-power regulator (LPR)
    LowPower = 1,
}
impl From<REGLPF> for bool {
    #[inline(always)]
    fn from(variant: REGLPF) -> Self {
        variant as u8 != 0
    }
}
///Field `REGLPF` reader - Low-power regulator flag
pub type REGLPF_R = crate::BitReader<REGLPF>;
impl REGLPF_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> REGLPF {
        match self.bits {
            false => REGLPF::Main,
            true => REGLPF::LowPower,
        }
    }
    ///Core domain supplied from main regulator (MR)
    #[inline(always)]
    pub fn is_main(&self) -> bool {
        *self == REGLPF::Main
    }
    ///Core domain supplied from low-power regulator (LPR)
    #[inline(always)]
    pub fn is_low_power(&self) -> bool {
        *self == REGLPF::LowPower
    }
}
/**Voltage scaling flag

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VOSF {
    ///0: Regulator is ready in the selected voltage range
    Ready = 0,
    ///1: Regulator output voltage is changing to the required voltage level
    Change = 1,
}
impl From<VOSF> for bool {
    #[inline(always)]
    fn from(variant: VOSF) -> Self {
        variant as u8 != 0
    }
}
///Field `VOSF` reader - Voltage scaling flag
pub type VOSF_R = crate::BitReader<VOSF>;
impl VOSF_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> VOSF {
        match self.bits {
            false => VOSF::Ready,
            true => VOSF::Change,
        }
    }
    ///Regulator is ready in the selected voltage range
    #[inline(always)]
    pub fn is_ready(&self) -> bool {
        *self == VOSF::Ready
    }
    ///Regulator output voltage is changing to the required voltage level
    #[inline(always)]
    pub fn is_change(&self) -> bool {
        *self == VOSF::Change
    }
}
/**Power voltage detector output

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PVDO {
    ///0: VDD is above the selected PVD threshold
    Above = 0,
    ///1: VDD is below the selected PVD threshold
    Below = 1,
}
impl From<PVDO> for bool {
    #[inline(always)]
    fn from(variant: PVDO) -> Self {
        variant as u8 != 0
    }
}
///Field `PVDO` reader - Power voltage detector output
pub type PVDO_R = crate::BitReader<PVDO>;
impl PVDO_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PVDO {
        match self.bits {
            false => PVDO::Above,
            true => PVDO::Below,
        }
    }
    ///VDD is above the selected PVD threshold
    #[inline(always)]
    pub fn is_above(&self) -> bool {
        *self == PVDO::Above
    }
    ///VDD is below the selected PVD threshold
    #[inline(always)]
    pub fn is_below(&self) -> bool {
        *self == PVDO::Below
    }
}
/**VDDIO2 supply voltage monitoring output flag

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PVMOVDDIO2 {
    ///0: VDDIO2 ready (above 1.2 V threshold)
    Ready = 0,
    ///1: VDDIO2 not ready (below 1.2 V threshold)
    NotReady = 1,
}
impl From<PVMOVDDIO2> for bool {
    #[inline(always)]
    fn from(variant: PVMOVDDIO2) -> Self {
        variant as u8 != 0
    }
}
///Field `PVMOVDDIO2` reader - VDDIO2 supply voltage monitoring output flag
pub type PVMOVDDIO2_R = crate::BitReader<PVMOVDDIO2>;
impl PVMOVDDIO2_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PVMOVDDIO2 {
        match self.bits {
            false => PVMOVDDIO2::Ready,
            true => PVMOVDDIO2::NotReady,
        }
    }
    ///VDDIO2 ready (above 1.2 V threshold)
    #[inline(always)]
    pub fn is_ready(&self) -> bool {
        *self == PVMOVDDIO2::Ready
    }
    ///VDDIO2 not ready (below 1.2 V threshold)
    #[inline(always)]
    pub fn is_not_ready(&self) -> bool {
        *self == PVMOVDDIO2::NotReady
    }
}
/**VDDA monitoring output flag

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PVMODAC {
    ///0: VDDA ready (above PVM threshold)
    Ready = 0,
    ///1: VDDA not ready (below PVM threshold)
    NotReady = 1,
}
impl From<PVMODAC> for bool {
    #[inline(always)]
    fn from(variant: PVMODAC) -> Self {
        variant as u8 != 0
    }
}
///Field `PVMODAC` reader - VDDA monitoring output flag
pub type PVMODAC_R = crate::BitReader<PVMODAC>;
impl PVMODAC_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PVMODAC {
        match self.bits {
            false => PVMODAC::Ready,
            true => PVMODAC::NotReady,
        }
    }
    ///VDDA ready (above PVM threshold)
    #[inline(always)]
    pub fn is_ready(&self) -> bool {
        *self == PVMODAC::Ready
    }
    ///VDDA not ready (below PVM threshold)
    #[inline(always)]
    pub fn is_not_ready(&self) -> bool {
        *self == PVMODAC::NotReady
    }
}
impl R {
    ///Bit 7 - Flash ready flag
    #[inline(always)]
    pub fn flash_rdy(&self) -> FLASH_RDY_R {
        FLASH_RDY_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - Low-power regulator started
    #[inline(always)]
    pub fn reglps(&self) -> REGLPS_R {
        REGLPS_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - Low-power regulator flag
    #[inline(always)]
    pub fn reglpf(&self) -> REGLPF_R {
        REGLPF_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 10 - Voltage scaling flag
    #[inline(always)]
    pub fn vosf(&self) -> VOSF_R {
        VOSF_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 11 - Power voltage detector output
    #[inline(always)]
    pub fn pvdo(&self) -> PVDO_R {
        PVDO_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 13 - VDDIO2 supply voltage monitoring output flag
    #[inline(always)]
    pub fn pvmovddio2(&self) -> PVMOVDDIO2_R {
        PVMOVDDIO2_R::new(((self.bits >> 13) & 1) != 0)
    }
    ///Bit 15 - VDDA monitoring output flag
    #[inline(always)]
    pub fn pvmodac(&self) -> PVMODAC_R {
        PVMODAC_R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SR2")
            .field("pvmodac", &self.pvmodac())
            .field("pvmovddio2", &self.pvmovddio2())
            .field("pvdo", &self.pvdo())
            .field("vosf", &self.vosf())
            .field("reglpf", &self.reglpf())
            .field("reglps", &self.reglps())
            .field("flash_rdy", &self.flash_rdy())
            .finish()
    }
}
/**Power status register 2

You can [`read`](crate::Reg::read) this register and get [`sr2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0C1.html#PWR:SR2)*/
pub struct SR2rs;
impl crate::RegisterSpec for SR2rs {
    type Ux = u32;
}
///`read()` method returns [`sr2::R`](R) reader structure
impl crate::Readable for SR2rs {}
///`reset()` method sets SR2 to value 0
impl crate::Resettable for SR2rs {}
