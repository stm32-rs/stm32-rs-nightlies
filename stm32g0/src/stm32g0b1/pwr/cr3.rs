///Register `CR3` reader
pub type R = crate::R<CR3rs>;
///Register `CR3` writer
pub type W = crate::W<CR3rs>;
/**Enable Wakeup pin WKUP1

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EWUP1 {
    ///0: External wakeup pin WKUPx disabled
    Disabled = 0,
    ///1: External wakeup pin WKUPx enabled
    Enabled = 1,
}
impl From<EWUP1> for bool {
    #[inline(always)]
    fn from(variant: EWUP1) -> Self {
        variant as u8 != 0
    }
}
///Field `EWUP1` reader - Enable Wakeup pin WKUP1
pub type EWUP1_R = crate::BitReader<EWUP1>;
impl EWUP1_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> EWUP1 {
        match self.bits {
            false => EWUP1::Disabled,
            true => EWUP1::Enabled,
        }
    }
    ///External wakeup pin WKUPx disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == EWUP1::Disabled
    }
    ///External wakeup pin WKUPx enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == EWUP1::Enabled
    }
}
///Field `EWUP1` writer - Enable Wakeup pin WKUP1
pub type EWUP1_W<'a, REG> = crate::BitWriter<'a, REG, EWUP1>;
impl<'a, REG> EWUP1_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///External wakeup pin WKUPx disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(EWUP1::Disabled)
    }
    ///External wakeup pin WKUPx enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(EWUP1::Enabled)
    }
}
///Field `EWUP2` reader - Enable Wakeup pin WKUP2
pub use EWUP1_R as EWUP2_R;
///Field `EWUP3` reader - Enable Wakeup pin WKUP3
pub use EWUP1_R as EWUP3_R;
///Field `EWUP4` reader - Enable Wakeup pin WKUP4
pub use EWUP1_R as EWUP4_R;
///Field `EWUP5` reader - Enable WKUP5 wakeup pin
pub use EWUP1_R as EWUP5_R;
///Field `EWUP6` reader - Enable WKUP6 wakeup pin
pub use EWUP1_R as EWUP6_R;
///Field `EWUP2` writer - Enable Wakeup pin WKUP2
pub use EWUP1_W as EWUP2_W;
///Field `EWUP3` writer - Enable Wakeup pin WKUP3
pub use EWUP1_W as EWUP3_W;
///Field `EWUP4` writer - Enable Wakeup pin WKUP4
pub use EWUP1_W as EWUP4_W;
///Field `EWUP5` writer - Enable WKUP5 wakeup pin
pub use EWUP1_W as EWUP5_W;
///Field `EWUP6` writer - Enable WKUP6 wakeup pin
pub use EWUP1_W as EWUP6_W;
/**SRAM retention in Standby mode

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RRS {
    ///0: SRAM unpowered in Standby mode (contents lost)
    PowerOff = 0,
    ///1: SRAM powered by low-power regulator in Standby mode (contents retained)
    PowerOn = 1,
}
impl From<RRS> for bool {
    #[inline(always)]
    fn from(variant: RRS) -> Self {
        variant as u8 != 0
    }
}
///Field `RRS` reader - SRAM retention in Standby mode
pub type RRS_R = crate::BitReader<RRS>;
impl RRS_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> RRS {
        match self.bits {
            false => RRS::PowerOff,
            true => RRS::PowerOn,
        }
    }
    ///SRAM unpowered in Standby mode (contents lost)
    #[inline(always)]
    pub fn is_power_off(&self) -> bool {
        *self == RRS::PowerOff
    }
    ///SRAM powered by low-power regulator in Standby mode (contents retained)
    #[inline(always)]
    pub fn is_power_on(&self) -> bool {
        *self == RRS::PowerOn
    }
}
///Field `RRS` writer - SRAM retention in Standby mode
pub type RRS_W<'a, REG> = crate::BitWriter<'a, REG, RRS>;
impl<'a, REG> RRS_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///SRAM unpowered in Standby mode (contents lost)
    #[inline(always)]
    pub fn power_off(self) -> &'a mut crate::W<REG> {
        self.variant(RRS::PowerOff)
    }
    ///SRAM powered by low-power regulator in Standby mode (contents retained)
    #[inline(always)]
    pub fn power_on(self) -> &'a mut crate::W<REG> {
        self.variant(RRS::PowerOn)
    }
}
/**Ultra-low-power enable

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ENB_ULP {
    ///0: Supply voltage monitored continuously in Stop and Standby modes
    Disabled = 0,
    ///1: Supply voltage sampled periodically in Stop and Standby modes
    Enabled = 1,
}
impl From<ENB_ULP> for bool {
    #[inline(always)]
    fn from(variant: ENB_ULP) -> Self {
        variant as u8 != 0
    }
}
///Field `ENB_ULP` reader - Ultra-low-power enable
pub type ENB_ULP_R = crate::BitReader<ENB_ULP>;
impl ENB_ULP_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> ENB_ULP {
        match self.bits {
            false => ENB_ULP::Disabled,
            true => ENB_ULP::Enabled,
        }
    }
    ///Supply voltage monitored continuously in Stop and Standby modes
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == ENB_ULP::Disabled
    }
    ///Supply voltage sampled periodically in Stop and Standby modes
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == ENB_ULP::Enabled
    }
}
///Field `ENB_ULP` writer - Ultra-low-power enable
pub type ENB_ULP_W<'a, REG> = crate::BitWriter<'a, REG, ENB_ULP>;
impl<'a, REG> ENB_ULP_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Supply voltage monitored continuously in Stop and Standby modes
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(ENB_ULP::Disabled)
    }
    ///Supply voltage sampled periodically in Stop and Standby modes
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(ENB_ULP::Enabled)
    }
}
/**Apply pull-up and pull-down configuration

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum APC {
    ///0: PWR_PUCRx and PWR_PDCRx configurations are not applied to the I/Os
    Disabled = 0,
    ///1: PWR_PUCRx and PWR_PDCRx configurations are applied to the I/Os
    Enabled = 1,
}
impl From<APC> for bool {
    #[inline(always)]
    fn from(variant: APC) -> Self {
        variant as u8 != 0
    }
}
///Field `APC` reader - Apply pull-up and pull-down configuration
pub type APC_R = crate::BitReader<APC>;
impl APC_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> APC {
        match self.bits {
            false => APC::Disabled,
            true => APC::Enabled,
        }
    }
    ///PWR_PUCRx and PWR_PDCRx configurations are not applied to the I/Os
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == APC::Disabled
    }
    ///PWR_PUCRx and PWR_PDCRx configurations are applied to the I/Os
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == APC::Enabled
    }
}
///Field `APC` writer - Apply pull-up and pull-down configuration
pub type APC_W<'a, REG> = crate::BitWriter<'a, REG, APC>;
impl<'a, REG> APC_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///PWR_PUCRx and PWR_PDCRx configurations are not applied to the I/Os
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(APC::Disabled)
    }
    ///PWR_PUCRx and PWR_PDCRx configurations are applied to the I/Os
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(APC::Enabled)
    }
}
/**Enable internal wakeup line

Value on reset: 1*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EIWUL {
    ///0: Internal wakeup line disabled
    Disabled = 0,
    ///1: Internal wakeup line enabled
    Enabled = 1,
}
impl From<EIWUL> for bool {
    #[inline(always)]
    fn from(variant: EIWUL) -> Self {
        variant as u8 != 0
    }
}
///Field `EIWUL` reader - Enable internal wakeup line
pub type EIWUL_R = crate::BitReader<EIWUL>;
impl EIWUL_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> EIWUL {
        match self.bits {
            false => EIWUL::Disabled,
            true => EIWUL::Enabled,
        }
    }
    ///Internal wakeup line disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == EIWUL::Disabled
    }
    ///Internal wakeup line enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == EIWUL::Enabled
    }
}
///Field `EIWUL` writer - Enable internal wakeup line
pub type EIWUL_W<'a, REG> = crate::BitWriter<'a, REG, EIWUL>;
impl<'a, REG> EIWUL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Internal wakeup line disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(EIWUL::Disabled)
    }
    ///Internal wakeup line enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(EIWUL::Enabled)
    }
}
impl R {
    ///Bit 0 - Enable Wakeup pin WKUP1
    #[inline(always)]
    pub fn ewup1(&self) -> EWUP1_R {
        EWUP1_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Enable Wakeup pin WKUP2
    #[inline(always)]
    pub fn ewup2(&self) -> EWUP2_R {
        EWUP2_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Enable Wakeup pin WKUP3
    #[inline(always)]
    pub fn ewup3(&self) -> EWUP3_R {
        EWUP3_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Enable Wakeup pin WKUP4
    #[inline(always)]
    pub fn ewup4(&self) -> EWUP4_R {
        EWUP4_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Enable WKUP5 wakeup pin
    #[inline(always)]
    pub fn ewup5(&self) -> EWUP5_R {
        EWUP5_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - Enable WKUP6 wakeup pin
    #[inline(always)]
    pub fn ewup6(&self) -> EWUP6_R {
        EWUP6_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 8 - SRAM retention in Standby mode
    #[inline(always)]
    pub fn rrs(&self) -> RRS_R {
        RRS_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - Ultra-low-power enable
    #[inline(always)]
    pub fn enb_ulp(&self) -> ENB_ULP_R {
        ENB_ULP_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 10 - Apply pull-up and pull-down configuration
    #[inline(always)]
    pub fn apc(&self) -> APC_R {
        APC_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 15 - Enable internal wakeup line
    #[inline(always)]
    pub fn eiwul(&self) -> EIWUL_R {
        EIWUL_R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CR3")
            .field("ewup1", &self.ewup1())
            .field("ewup2", &self.ewup2())
            .field("ewup3", &self.ewup3())
            .field("ewup4", &self.ewup4())
            .field("ewup5", &self.ewup5())
            .field("ewup6", &self.ewup6())
            .field("rrs", &self.rrs())
            .field("enb_ulp", &self.enb_ulp())
            .field("apc", &self.apc())
            .field("eiwul", &self.eiwul())
            .finish()
    }
}
impl W {
    ///Bit 0 - Enable Wakeup pin WKUP1
    #[inline(always)]
    pub fn ewup1(&mut self) -> EWUP1_W<'_, CR3rs> {
        EWUP1_W::new(self, 0)
    }
    ///Bit 1 - Enable Wakeup pin WKUP2
    #[inline(always)]
    pub fn ewup2(&mut self) -> EWUP2_W<'_, CR3rs> {
        EWUP2_W::new(self, 1)
    }
    ///Bit 2 - Enable Wakeup pin WKUP3
    #[inline(always)]
    pub fn ewup3(&mut self) -> EWUP3_W<'_, CR3rs> {
        EWUP3_W::new(self, 2)
    }
    ///Bit 3 - Enable Wakeup pin WKUP4
    #[inline(always)]
    pub fn ewup4(&mut self) -> EWUP4_W<'_, CR3rs> {
        EWUP4_W::new(self, 3)
    }
    ///Bit 4 - Enable WKUP5 wakeup pin
    #[inline(always)]
    pub fn ewup5(&mut self) -> EWUP5_W<'_, CR3rs> {
        EWUP5_W::new(self, 4)
    }
    ///Bit 5 - Enable WKUP6 wakeup pin
    #[inline(always)]
    pub fn ewup6(&mut self) -> EWUP6_W<'_, CR3rs> {
        EWUP6_W::new(self, 5)
    }
    ///Bit 8 - SRAM retention in Standby mode
    #[inline(always)]
    pub fn rrs(&mut self) -> RRS_W<'_, CR3rs> {
        RRS_W::new(self, 8)
    }
    ///Bit 9 - Ultra-low-power enable
    #[inline(always)]
    pub fn enb_ulp(&mut self) -> ENB_ULP_W<'_, CR3rs> {
        ENB_ULP_W::new(self, 9)
    }
    ///Bit 10 - Apply pull-up and pull-down configuration
    #[inline(always)]
    pub fn apc(&mut self) -> APC_W<'_, CR3rs> {
        APC_W::new(self, 10)
    }
    ///Bit 15 - Enable internal wakeup line
    #[inline(always)]
    pub fn eiwul(&mut self) -> EIWUL_W<'_, CR3rs> {
        EIWUL_W::new(self, 15)
    }
}
/**Power control register 3

You can [`read`](crate::Reg::read) this register and get [`cr3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0B1.html#PWR:CR3)*/
pub struct CR3rs;
impl crate::RegisterSpec for CR3rs {
    type Ux = u32;
}
///`read()` method returns [`cr3::R`](R) reader structure
impl crate::Readable for CR3rs {}
///`write(|w| ..)` method takes [`cr3::W`](W) writer structure
impl crate::Writable for CR3rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CR3 to value 0x8000
impl crate::Resettable for CR3rs {
    const RESET_VALUE: u32 = 0x8000;
}
