///Register `CR1` reader
pub type R = crate::R<CR1rs>;
///Register `CR1` writer
pub type W = crate::W<CR1rs>;
/**Low-power mode selection

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LPMS {
    ///0: Stop 0 mode
    Stop0 = 0,
    ///1: Stop 1 mode
    Stop1 = 1,
    ///3: Standby mode
    Standby = 3,
    ///4: Shutdown mode
    Shutdown = 4,
}
impl From<LPMS> for u8 {
    #[inline(always)]
    fn from(variant: LPMS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LPMS {
    type Ux = u8;
}
impl crate::IsEnum for LPMS {}
///Field `LPMS` reader - Low-power mode selection
pub type LPMS_R = crate::FieldReader<LPMS>;
impl LPMS_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<LPMS> {
        match self.bits {
            0 => Some(LPMS::Stop0),
            1 => Some(LPMS::Stop1),
            3 => Some(LPMS::Standby),
            4 => Some(LPMS::Shutdown),
            _ => None,
        }
    }
    ///Stop 0 mode
    #[inline(always)]
    pub fn is_stop0(&self) -> bool {
        *self == LPMS::Stop0
    }
    ///Stop 1 mode
    #[inline(always)]
    pub fn is_stop1(&self) -> bool {
        *self == LPMS::Stop1
    }
    ///Standby mode
    #[inline(always)]
    pub fn is_standby(&self) -> bool {
        *self == LPMS::Standby
    }
    ///Shutdown mode
    #[inline(always)]
    pub fn is_shutdown(&self) -> bool {
        *self == LPMS::Shutdown
    }
}
///Field `LPMS` writer - Low-power mode selection
pub type LPMS_W<'a, REG> = crate::FieldWriter<'a, REG, 3, LPMS>;
impl<'a, REG> LPMS_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///Stop 0 mode
    #[inline(always)]
    pub fn stop0(self) -> &'a mut crate::W<REG> {
        self.variant(LPMS::Stop0)
    }
    ///Stop 1 mode
    #[inline(always)]
    pub fn stop1(self) -> &'a mut crate::W<REG> {
        self.variant(LPMS::Stop1)
    }
    ///Standby mode
    #[inline(always)]
    pub fn standby(self) -> &'a mut crate::W<REG> {
        self.variant(LPMS::Standby)
    }
    ///Shutdown mode
    #[inline(always)]
    pub fn shutdown(self) -> &'a mut crate::W<REG> {
        self.variant(LPMS::Shutdown)
    }
}
/**Flash memory powered down during Stop mode

Value on reset: 1*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FPD_STOP {
    ///0: Flash memory idle during Stop mode
    Idle = 0,
    ///1: Flash memory powered down during Stop mode
    PowerDown = 1,
}
impl From<FPD_STOP> for bool {
    #[inline(always)]
    fn from(variant: FPD_STOP) -> Self {
        variant as u8 != 0
    }
}
///Field `FPD_STOP` reader - Flash memory powered down during Stop mode
pub type FPD_STOP_R = crate::BitReader<FPD_STOP>;
impl FPD_STOP_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> FPD_STOP {
        match self.bits {
            false => FPD_STOP::Idle,
            true => FPD_STOP::PowerDown,
        }
    }
    ///Flash memory idle during Stop mode
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == FPD_STOP::Idle
    }
    ///Flash memory powered down during Stop mode
    #[inline(always)]
    pub fn is_power_down(&self) -> bool {
        *self == FPD_STOP::PowerDown
    }
}
///Field `FPD_STOP` writer - Flash memory powered down during Stop mode
pub type FPD_STOP_W<'a, REG> = crate::BitWriter<'a, REG, FPD_STOP>;
impl<'a, REG> FPD_STOP_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Flash memory idle during Stop mode
    #[inline(always)]
    pub fn idle(self) -> &'a mut crate::W<REG> {
        self.variant(FPD_STOP::Idle)
    }
    ///Flash memory powered down during Stop mode
    #[inline(always)]
    pub fn power_down(self) -> &'a mut crate::W<REG> {
        self.variant(FPD_STOP::PowerDown)
    }
}
/**Flash memory powered down during Low-power run mode

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FPD_LPRUN {
    ///0: Flash memory idle during Low-power run mode
    Idle = 0,
    ///1: Flash memory powered down during Low-power run mode
    PowerDown = 1,
}
impl From<FPD_LPRUN> for bool {
    #[inline(always)]
    fn from(variant: FPD_LPRUN) -> Self {
        variant as u8 != 0
    }
}
///Field `FPD_LPRUN` reader - Flash memory powered down during Low-power run mode
pub type FPD_LPRUN_R = crate::BitReader<FPD_LPRUN>;
impl FPD_LPRUN_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> FPD_LPRUN {
        match self.bits {
            false => FPD_LPRUN::Idle,
            true => FPD_LPRUN::PowerDown,
        }
    }
    ///Flash memory idle during Low-power run mode
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == FPD_LPRUN::Idle
    }
    ///Flash memory powered down during Low-power run mode
    #[inline(always)]
    pub fn is_power_down(&self) -> bool {
        *self == FPD_LPRUN::PowerDown
    }
}
///Field `FPD_LPRUN` writer - Flash memory powered down during Low-power run mode
pub type FPD_LPRUN_W<'a, REG> = crate::BitWriter<'a, REG, FPD_LPRUN>;
impl<'a, REG> FPD_LPRUN_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Flash memory idle during Low-power run mode
    #[inline(always)]
    pub fn idle(self) -> &'a mut crate::W<REG> {
        self.variant(FPD_LPRUN::Idle)
    }
    ///Flash memory powered down during Low-power run mode
    #[inline(always)]
    pub fn power_down(self) -> &'a mut crate::W<REG> {
        self.variant(FPD_LPRUN::PowerDown)
    }
}
/**Flash memory powered down during Low-power sleep mode

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FPD_LPSLP {
    ///0: Flash memory idle during Low-power sleep mode
    Idle = 0,
    ///1: Flash memory powered down during Low-power sleep mode
    PowerDown = 1,
}
impl From<FPD_LPSLP> for bool {
    #[inline(always)]
    fn from(variant: FPD_LPSLP) -> Self {
        variant as u8 != 0
    }
}
///Field `FPD_LPSLP` reader - Flash memory powered down during Low-power sleep mode
pub type FPD_LPSLP_R = crate::BitReader<FPD_LPSLP>;
impl FPD_LPSLP_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> FPD_LPSLP {
        match self.bits {
            false => FPD_LPSLP::Idle,
            true => FPD_LPSLP::PowerDown,
        }
    }
    ///Flash memory idle during Low-power sleep mode
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == FPD_LPSLP::Idle
    }
    ///Flash memory powered down during Low-power sleep mode
    #[inline(always)]
    pub fn is_power_down(&self) -> bool {
        *self == FPD_LPSLP::PowerDown
    }
}
///Field `FPD_LPSLP` writer - Flash memory powered down during Low-power sleep mode
pub type FPD_LPSLP_W<'a, REG> = crate::BitWriter<'a, REG, FPD_LPSLP>;
impl<'a, REG> FPD_LPSLP_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Flash memory idle during Low-power sleep mode
    #[inline(always)]
    pub fn idle(self) -> &'a mut crate::W<REG> {
        self.variant(FPD_LPSLP::Idle)
    }
    ///Flash memory powered down during Low-power sleep mode
    #[inline(always)]
    pub fn power_down(self) -> &'a mut crate::W<REG> {
        self.variant(FPD_LPSLP::PowerDown)
    }
}
/**Disable backup domain write protection

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DBP {
    ///0: Access to RTC and backup registers disabled
    Disabled = 0,
    ///1: Access to RTC and backup registers enabled
    Enabled = 1,
}
impl From<DBP> for bool {
    #[inline(always)]
    fn from(variant: DBP) -> Self {
        variant as u8 != 0
    }
}
///Field `DBP` reader - Disable backup domain write protection
pub type DBP_R = crate::BitReader<DBP>;
impl DBP_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> DBP {
        match self.bits {
            false => DBP::Disabled,
            true => DBP::Enabled,
        }
    }
    ///Access to RTC and backup registers disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == DBP::Disabled
    }
    ///Access to RTC and backup registers enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == DBP::Enabled
    }
}
///Field `DBP` writer - Disable backup domain write protection
pub type DBP_W<'a, REG> = crate::BitWriter<'a, REG, DBP>;
impl<'a, REG> DBP_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Access to RTC and backup registers disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(DBP::Disabled)
    }
    ///Access to RTC and backup registers enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(DBP::Enabled)
    }
}
/**Voltage scaling range selection

Value on reset: 1*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum VOS {
    ///1: Range 1 (1.2 V)
    Range1 = 1,
    ///2: Range 2 (1.0 V)
    Range2 = 2,
}
impl From<VOS> for u8 {
    #[inline(always)]
    fn from(variant: VOS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for VOS {
    type Ux = u8;
}
impl crate::IsEnum for VOS {}
///Field `VOS` reader - Voltage scaling range selection
pub type VOS_R = crate::FieldReader<VOS>;
impl VOS_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<VOS> {
        match self.bits {
            1 => Some(VOS::Range1),
            2 => Some(VOS::Range2),
            _ => None,
        }
    }
    ///Range 1 (1.2 V)
    #[inline(always)]
    pub fn is_range1(&self) -> bool {
        *self == VOS::Range1
    }
    ///Range 2 (1.0 V)
    #[inline(always)]
    pub fn is_range2(&self) -> bool {
        *self == VOS::Range2
    }
}
///Field `VOS` writer - Voltage scaling range selection
pub type VOS_W<'a, REG> = crate::FieldWriter<'a, REG, 2, VOS>;
impl<'a, REG> VOS_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///Range 1 (1.2 V)
    #[inline(always)]
    pub fn range1(self) -> &'a mut crate::W<REG> {
        self.variant(VOS::Range1)
    }
    ///Range 2 (1.0 V)
    #[inline(always)]
    pub fn range2(self) -> &'a mut crate::W<REG> {
        self.variant(VOS::Range2)
    }
}
/**Low-power run

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LPR {
    ///0: Voltage regulator in Main mode
    MainMode = 0,
    ///1: Voltage regulator in low-power mode
    LowPowerMode = 1,
}
impl From<LPR> for bool {
    #[inline(always)]
    fn from(variant: LPR) -> Self {
        variant as u8 != 0
    }
}
///Field `LPR` reader - Low-power run
pub type LPR_R = crate::BitReader<LPR>;
impl LPR_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> LPR {
        match self.bits {
            false => LPR::MainMode,
            true => LPR::LowPowerMode,
        }
    }
    ///Voltage regulator in Main mode
    #[inline(always)]
    pub fn is_main_mode(&self) -> bool {
        *self == LPR::MainMode
    }
    ///Voltage regulator in low-power mode
    #[inline(always)]
    pub fn is_low_power_mode(&self) -> bool {
        *self == LPR::LowPowerMode
    }
}
///Field `LPR` writer - Low-power run
pub type LPR_W<'a, REG> = crate::BitWriter<'a, REG, LPR>;
impl<'a, REG> LPR_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Voltage regulator in Main mode
    #[inline(always)]
    pub fn main_mode(self) -> &'a mut crate::W<REG> {
        self.variant(LPR::MainMode)
    }
    ///Voltage regulator in low-power mode
    #[inline(always)]
    pub fn low_power_mode(self) -> &'a mut crate::W<REG> {
        self.variant(LPR::LowPowerMode)
    }
}
impl R {
    ///Bits 0:2 - Low-power mode selection
    #[inline(always)]
    pub fn lpms(&self) -> LPMS_R {
        LPMS_R::new((self.bits & 7) as u8)
    }
    ///Bit 3 - Flash memory powered down during Stop mode
    #[inline(always)]
    pub fn fpd_stop(&self) -> FPD_STOP_R {
        FPD_STOP_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Flash memory powered down during Low-power run mode
    #[inline(always)]
    pub fn fpd_lprun(&self) -> FPD_LPRUN_R {
        FPD_LPRUN_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - Flash memory powered down during Low-power sleep mode
    #[inline(always)]
    pub fn fpd_lpslp(&self) -> FPD_LPSLP_R {
        FPD_LPSLP_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 8 - Disable backup domain write protection
    #[inline(always)]
    pub fn dbp(&self) -> DBP_R {
        DBP_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bits 9:10 - Voltage scaling range selection
    #[inline(always)]
    pub fn vos(&self) -> VOS_R {
        VOS_R::new(((self.bits >> 9) & 3) as u8)
    }
    ///Bit 14 - Low-power run
    #[inline(always)]
    pub fn lpr(&self) -> LPR_R {
        LPR_R::new(((self.bits >> 14) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CR1")
            .field("lpr", &self.lpr())
            .field("vos", &self.vos())
            .field("dbp", &self.dbp())
            .field("fpd_lpslp", &self.fpd_lpslp())
            .field("fpd_lprun", &self.fpd_lprun())
            .field("fpd_stop", &self.fpd_stop())
            .field("lpms", &self.lpms())
            .finish()
    }
}
impl W {
    ///Bits 0:2 - Low-power mode selection
    #[inline(always)]
    pub fn lpms(&mut self) -> LPMS_W<'_, CR1rs> {
        LPMS_W::new(self, 0)
    }
    ///Bit 3 - Flash memory powered down during Stop mode
    #[inline(always)]
    pub fn fpd_stop(&mut self) -> FPD_STOP_W<'_, CR1rs> {
        FPD_STOP_W::new(self, 3)
    }
    ///Bit 4 - Flash memory powered down during Low-power run mode
    #[inline(always)]
    pub fn fpd_lprun(&mut self) -> FPD_LPRUN_W<'_, CR1rs> {
        FPD_LPRUN_W::new(self, 4)
    }
    ///Bit 5 - Flash memory powered down during Low-power sleep mode
    #[inline(always)]
    pub fn fpd_lpslp(&mut self) -> FPD_LPSLP_W<'_, CR1rs> {
        FPD_LPSLP_W::new(self, 5)
    }
    ///Bit 8 - Disable backup domain write protection
    #[inline(always)]
    pub fn dbp(&mut self) -> DBP_W<'_, CR1rs> {
        DBP_W::new(self, 8)
    }
    ///Bits 9:10 - Voltage scaling range selection
    #[inline(always)]
    pub fn vos(&mut self) -> VOS_W<'_, CR1rs> {
        VOS_W::new(self, 9)
    }
    ///Bit 14 - Low-power run
    #[inline(always)]
    pub fn lpr(&mut self) -> LPR_W<'_, CR1rs> {
        LPR_W::new(self, 14)
    }
}
/**Power control register 1

You can [`read`](crate::Reg::read) this register and get [`cr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0C1.html#PWR:CR1)*/
pub struct CR1rs;
impl crate::RegisterSpec for CR1rs {
    type Ux = u32;
}
///`read()` method returns [`cr1::R`](R) reader structure
impl crate::Readable for CR1rs {}
///`write(|w| ..)` method takes [`cr1::W`](W) writer structure
impl crate::Writable for CR1rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CR1 to value 0x0208
impl crate::Resettable for CR1rs {
    const RESET_VALUE: u32 = 0x0208;
}
