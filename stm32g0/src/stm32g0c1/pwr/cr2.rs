///Register `CR2` reader
pub type R = crate::R<CR2rs>;
///Register `CR2` writer
pub type W = crate::W<CR2rs>;
/**Power voltage detector enable

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PVDE {
    ///0: Programmable voltage detector disabled
    Disabled = 0,
    ///1: Programmable voltage detector enabled
    Enabled = 1,
}
impl From<PVDE> for bool {
    #[inline(always)]
    fn from(variant: PVDE) -> Self {
        variant as u8 != 0
    }
}
///Field `PVDE` reader - Power voltage detector enable
pub type PVDE_R = crate::BitReader<PVDE>;
impl PVDE_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PVDE {
        match self.bits {
            false => PVDE::Disabled,
            true => PVDE::Enabled,
        }
    }
    ///Programmable voltage detector disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == PVDE::Disabled
    }
    ///Programmable voltage detector enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == PVDE::Enabled
    }
}
///Field `PVDE` writer - Power voltage detector enable
pub type PVDE_W<'a, REG> = crate::BitWriter<'a, REG, PVDE>;
impl<'a, REG> PVDE_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Programmable voltage detector disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(PVDE::Disabled)
    }
    ///Programmable voltage detector enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(PVDE::Enabled)
    }
}
/**Power voltage detector falling threshold selection

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PVDFT {
    ///0: VPVDF0 (around 2.0 V)
    V2_0 = 0,
    ///1: VPVDF1 (around 2.2 V)
    V2_2 = 1,
    ///2: VPVDF2 (around 2.4 V)
    V2_4 = 2,
    ///3: VPVDF3 (around 2.5 V)
    V2_5 = 3,
    ///4: VPVDF4 (around 2.6 V)
    V2_6 = 4,
    ///5: VPVDF5 (around 2.8 V)
    V2_8 = 5,
    ///6: VPVDF6 (around 2.9 V)
    V2_9 = 6,
}
impl From<PVDFT> for u8 {
    #[inline(always)]
    fn from(variant: PVDFT) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PVDFT {
    type Ux = u8;
}
impl crate::IsEnum for PVDFT {}
///Field `PVDFT` reader - Power voltage detector falling threshold selection
pub type PVDFT_R = crate::FieldReader<PVDFT>;
impl PVDFT_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<PVDFT> {
        match self.bits {
            0 => Some(PVDFT::V2_0),
            1 => Some(PVDFT::V2_2),
            2 => Some(PVDFT::V2_4),
            3 => Some(PVDFT::V2_5),
            4 => Some(PVDFT::V2_6),
            5 => Some(PVDFT::V2_8),
            6 => Some(PVDFT::V2_9),
            _ => None,
        }
    }
    ///VPVDF0 (around 2.0 V)
    #[inline(always)]
    pub fn is_v2_0(&self) -> bool {
        *self == PVDFT::V2_0
    }
    ///VPVDF1 (around 2.2 V)
    #[inline(always)]
    pub fn is_v2_2(&self) -> bool {
        *self == PVDFT::V2_2
    }
    ///VPVDF2 (around 2.4 V)
    #[inline(always)]
    pub fn is_v2_4(&self) -> bool {
        *self == PVDFT::V2_4
    }
    ///VPVDF3 (around 2.5 V)
    #[inline(always)]
    pub fn is_v2_5(&self) -> bool {
        *self == PVDFT::V2_5
    }
    ///VPVDF4 (around 2.6 V)
    #[inline(always)]
    pub fn is_v2_6(&self) -> bool {
        *self == PVDFT::V2_6
    }
    ///VPVDF5 (around 2.8 V)
    #[inline(always)]
    pub fn is_v2_8(&self) -> bool {
        *self == PVDFT::V2_8
    }
    ///VPVDF6 (around 2.9 V)
    #[inline(always)]
    pub fn is_v2_9(&self) -> bool {
        *self == PVDFT::V2_9
    }
}
///Field `PVDFT` writer - Power voltage detector falling threshold selection
pub type PVDFT_W<'a, REG> = crate::FieldWriter<'a, REG, 3, PVDFT>;
impl<'a, REG> PVDFT_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///VPVDF0 (around 2.0 V)
    #[inline(always)]
    pub fn v2_0(self) -> &'a mut crate::W<REG> {
        self.variant(PVDFT::V2_0)
    }
    ///VPVDF1 (around 2.2 V)
    #[inline(always)]
    pub fn v2_2(self) -> &'a mut crate::W<REG> {
        self.variant(PVDFT::V2_2)
    }
    ///VPVDF2 (around 2.4 V)
    #[inline(always)]
    pub fn v2_4(self) -> &'a mut crate::W<REG> {
        self.variant(PVDFT::V2_4)
    }
    ///VPVDF3 (around 2.5 V)
    #[inline(always)]
    pub fn v2_5(self) -> &'a mut crate::W<REG> {
        self.variant(PVDFT::V2_5)
    }
    ///VPVDF4 (around 2.6 V)
    #[inline(always)]
    pub fn v2_6(self) -> &'a mut crate::W<REG> {
        self.variant(PVDFT::V2_6)
    }
    ///VPVDF5 (around 2.8 V)
    #[inline(always)]
    pub fn v2_8(self) -> &'a mut crate::W<REG> {
        self.variant(PVDFT::V2_8)
    }
    ///VPVDF6 (around 2.9 V)
    #[inline(always)]
    pub fn v2_9(self) -> &'a mut crate::W<REG> {
        self.variant(PVDFT::V2_9)
    }
}
/**Power voltage detector rising threshold selection

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PVDRT {
    ///0: VPVDR0 (around 2.1 V)
    V2_1 = 0,
    ///1: VPVDR1 (around 2.2 V)
    V2_2 = 1,
    ///2: VPVDR2 (around 2.5 V)
    V2_5 = 2,
    ///3: VPVDR3 (around 2.6 V)
    V2_6 = 3,
    ///4: VPVDR4 (around 2.7 V)
    V2_7 = 4,
    ///5: VPVDR5 (around 2.9 V)
    V2_9 = 5,
    ///6: VPVDR6 (around 3.0 V)
    V3_0 = 6,
    ///7: External input analog voltage PVD_IN (compared internally to VREFINT)
    PvdIn = 7,
}
impl From<PVDRT> for u8 {
    #[inline(always)]
    fn from(variant: PVDRT) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PVDRT {
    type Ux = u8;
}
impl crate::IsEnum for PVDRT {}
///Field `PVDRT` reader - Power voltage detector rising threshold selection
pub type PVDRT_R = crate::FieldReader<PVDRT>;
impl PVDRT_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PVDRT {
        match self.bits {
            0 => PVDRT::V2_1,
            1 => PVDRT::V2_2,
            2 => PVDRT::V2_5,
            3 => PVDRT::V2_6,
            4 => PVDRT::V2_7,
            5 => PVDRT::V2_9,
            6 => PVDRT::V3_0,
            7 => PVDRT::PvdIn,
            _ => unreachable!(),
        }
    }
    ///VPVDR0 (around 2.1 V)
    #[inline(always)]
    pub fn is_v2_1(&self) -> bool {
        *self == PVDRT::V2_1
    }
    ///VPVDR1 (around 2.2 V)
    #[inline(always)]
    pub fn is_v2_2(&self) -> bool {
        *self == PVDRT::V2_2
    }
    ///VPVDR2 (around 2.5 V)
    #[inline(always)]
    pub fn is_v2_5(&self) -> bool {
        *self == PVDRT::V2_5
    }
    ///VPVDR3 (around 2.6 V)
    #[inline(always)]
    pub fn is_v2_6(&self) -> bool {
        *self == PVDRT::V2_6
    }
    ///VPVDR4 (around 2.7 V)
    #[inline(always)]
    pub fn is_v2_7(&self) -> bool {
        *self == PVDRT::V2_7
    }
    ///VPVDR5 (around 2.9 V)
    #[inline(always)]
    pub fn is_v2_9(&self) -> bool {
        *self == PVDRT::V2_9
    }
    ///VPVDR6 (around 3.0 V)
    #[inline(always)]
    pub fn is_v3_0(&self) -> bool {
        *self == PVDRT::V3_0
    }
    ///External input analog voltage PVD_IN (compared internally to VREFINT)
    #[inline(always)]
    pub fn is_pvd_in(&self) -> bool {
        *self == PVDRT::PvdIn
    }
}
///Field `PVDRT` writer - Power voltage detector rising threshold selection
pub type PVDRT_W<'a, REG> = crate::FieldWriter<'a, REG, 3, PVDRT, crate::Safe>;
impl<'a, REG> PVDRT_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///VPVDR0 (around 2.1 V)
    #[inline(always)]
    pub fn v2_1(self) -> &'a mut crate::W<REG> {
        self.variant(PVDRT::V2_1)
    }
    ///VPVDR1 (around 2.2 V)
    #[inline(always)]
    pub fn v2_2(self) -> &'a mut crate::W<REG> {
        self.variant(PVDRT::V2_2)
    }
    ///VPVDR2 (around 2.5 V)
    #[inline(always)]
    pub fn v2_5(self) -> &'a mut crate::W<REG> {
        self.variant(PVDRT::V2_5)
    }
    ///VPVDR3 (around 2.6 V)
    #[inline(always)]
    pub fn v2_6(self) -> &'a mut crate::W<REG> {
        self.variant(PVDRT::V2_6)
    }
    ///VPVDR4 (around 2.7 V)
    #[inline(always)]
    pub fn v2_7(self) -> &'a mut crate::W<REG> {
        self.variant(PVDRT::V2_7)
    }
    ///VPVDR5 (around 2.9 V)
    #[inline(always)]
    pub fn v2_9(self) -> &'a mut crate::W<REG> {
        self.variant(PVDRT::V2_9)
    }
    ///VPVDR6 (around 3.0 V)
    #[inline(always)]
    pub fn v3_0(self) -> &'a mut crate::W<REG> {
        self.variant(PVDRT::V3_0)
    }
    ///External input analog voltage PVD_IN (compared internally to VREFINT)
    #[inline(always)]
    pub fn pvd_in(self) -> &'a mut crate::W<REG> {
        self.variant(PVDRT::PvdIn)
    }
}
/**DAC supply voltage monitoring enable

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PVMENDAC {
    ///0: DAC supply voltage monitoring disabled
    Disabled = 0,
    ///1: DAC supply voltage monitoring enabled
    Enabled = 1,
}
impl From<PVMENDAC> for bool {
    #[inline(always)]
    fn from(variant: PVMENDAC) -> Self {
        variant as u8 != 0
    }
}
///Field `PVMENDAC` reader - DAC supply voltage monitoring enable
pub type PVMENDAC_R = crate::BitReader<PVMENDAC>;
impl PVMENDAC_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PVMENDAC {
        match self.bits {
            false => PVMENDAC::Disabled,
            true => PVMENDAC::Enabled,
        }
    }
    ///DAC supply voltage monitoring disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == PVMENDAC::Disabled
    }
    ///DAC supply voltage monitoring enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == PVMENDAC::Enabled
    }
}
///Field `PVMENDAC` writer - DAC supply voltage monitoring enable
pub type PVMENDAC_W<'a, REG> = crate::BitWriter<'a, REG, PVMENDAC>;
impl<'a, REG> PVMENDAC_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///DAC supply voltage monitoring disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(PVMENDAC::Disabled)
    }
    ///DAC supply voltage monitoring enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(PVMENDAC::Enabled)
    }
}
/**VDDIO2 supply voltage monitoring

Value on reset: 1*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PVM_VDDIO2 {
    ///0: Monitoring disabled; I/Os in isolation mode
    Disabled = 0,
    ///1: Monitoring enabled; I/Os enabled or in isolation mode according to VDDIO2 level
    Enabled = 1,
    ///6: Monitoring bypassed; I/Os enabled
    Bypassed = 6,
}
impl From<PVM_VDDIO2> for u8 {
    #[inline(always)]
    fn from(variant: PVM_VDDIO2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PVM_VDDIO2 {
    type Ux = u8;
}
impl crate::IsEnum for PVM_VDDIO2 {}
///Field `PVM_VDDIO2` reader - VDDIO2 supply voltage monitoring
pub type PVM_VDDIO2_R = crate::FieldReader<PVM_VDDIO2>;
impl PVM_VDDIO2_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<PVM_VDDIO2> {
        match self.bits {
            0 => Some(PVM_VDDIO2::Disabled),
            1 => Some(PVM_VDDIO2::Enabled),
            6 => Some(PVM_VDDIO2::Bypassed),
            _ => None,
        }
    }
    ///Monitoring disabled; I/Os in isolation mode
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == PVM_VDDIO2::Disabled
    }
    ///Monitoring enabled; I/Os enabled or in isolation mode according to VDDIO2 level
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == PVM_VDDIO2::Enabled
    }
    ///Monitoring bypassed; I/Os enabled
    #[inline(always)]
    pub fn is_bypassed(&self) -> bool {
        *self == PVM_VDDIO2::Bypassed
    }
}
///Field `PVM_VDDIO2` writer - VDDIO2 supply voltage monitoring
pub type PVM_VDDIO2_W<'a, REG> = crate::FieldWriter<'a, REG, 3, PVM_VDDIO2>;
impl<'a, REG> PVM_VDDIO2_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///Monitoring disabled; I/Os in isolation mode
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(PVM_VDDIO2::Disabled)
    }
    ///Monitoring enabled; I/Os enabled or in isolation mode according to VDDIO2 level
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(PVM_VDDIO2::Enabled)
    }
    ///Monitoring bypassed; I/Os enabled
    #[inline(always)]
    pub fn bypassed(self) -> &'a mut crate::W<REG> {
        self.variant(PVM_VDDIO2::Bypassed)
    }
}
impl R {
    ///Bit 0 - Power voltage detector enable
    #[inline(always)]
    pub fn pvde(&self) -> PVDE_R {
        PVDE_R::new((self.bits & 1) != 0)
    }
    ///Bits 1:3 - Power voltage detector falling threshold selection
    #[inline(always)]
    pub fn pvdft(&self) -> PVDFT_R {
        PVDFT_R::new(((self.bits >> 1) & 7) as u8)
    }
    ///Bits 4:6 - Power voltage detector rising threshold selection
    #[inline(always)]
    pub fn pvdrt(&self) -> PVDRT_R {
        PVDRT_R::new(((self.bits >> 4) & 7) as u8)
    }
    ///Bit 7 - DAC supply voltage monitoring enable
    #[inline(always)]
    pub fn pvmendac(&self) -> PVMENDAC_R {
        PVMENDAC_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bits 8:10 - VDDIO2 supply voltage monitoring
    #[inline(always)]
    pub fn pvm_vddio2(&self) -> PVM_VDDIO2_R {
        PVM_VDDIO2_R::new(((self.bits >> 8) & 7) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CR2")
            .field("pvde", &self.pvde())
            .field("pvdft", &self.pvdft())
            .field("pvdrt", &self.pvdrt())
            .field("pvmendac", &self.pvmendac())
            .field("pvm_vddio2", &self.pvm_vddio2())
            .finish()
    }
}
impl W {
    ///Bit 0 - Power voltage detector enable
    #[inline(always)]
    pub fn pvde(&mut self) -> PVDE_W<'_, CR2rs> {
        PVDE_W::new(self, 0)
    }
    ///Bits 1:3 - Power voltage detector falling threshold selection
    #[inline(always)]
    pub fn pvdft(&mut self) -> PVDFT_W<'_, CR2rs> {
        PVDFT_W::new(self, 1)
    }
    ///Bits 4:6 - Power voltage detector rising threshold selection
    #[inline(always)]
    pub fn pvdrt(&mut self) -> PVDRT_W<'_, CR2rs> {
        PVDRT_W::new(self, 4)
    }
    ///Bit 7 - DAC supply voltage monitoring enable
    #[inline(always)]
    pub fn pvmendac(&mut self) -> PVMENDAC_W<'_, CR2rs> {
        PVMENDAC_W::new(self, 7)
    }
    ///Bits 8:10 - VDDIO2 supply voltage monitoring
    #[inline(always)]
    pub fn pvm_vddio2(&mut self) -> PVM_VDDIO2_W<'_, CR2rs> {
        PVM_VDDIO2_W::new(self, 8)
    }
}
/**Power control register 2

You can [`read`](crate::Reg::read) this register and get [`cr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0C1.html#PWR:CR2)*/
pub struct CR2rs;
impl crate::RegisterSpec for CR2rs {
    type Ux = u32;
}
///`read()` method returns [`cr2::R`](R) reader structure
impl crate::Readable for CR2rs {}
///`write(|w| ..)` method takes [`cr2::W`](W) writer structure
impl crate::Writable for CR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CR2 to value 0x0100
impl crate::Resettable for CR2rs {
    const RESET_VALUE: u32 = 0x0100;
}
