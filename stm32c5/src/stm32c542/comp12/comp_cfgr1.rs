///Register `COMP_CFGR1` reader
pub type R = crate::R<COMP_CFGR1rs>;
///Register `COMP_CFGR1` writer
pub type W = crate::W<COMP_CFGR1rs>;
///Field `EN` reader - COMP channel enable
pub type EN_R = crate::BitReader;
///Field `EN` writer - COMP channel enable
pub type EN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `BRGEN` reader - Scaler bridge enable
pub type BRGEN_R = crate::BitReader;
///Field `BRGEN` writer - Scaler bridge enable
pub type BRGEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SCALEN` reader - Voltage scaler enable
pub type SCALEN_R = crate::BitReader;
///Field `SCALEN` writer - Voltage scaler enable
pub type SCALEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `POLARITY` reader - COMP channel polarity selection
pub type POLARITY_R = crate::BitReader;
///Field `POLARITY` writer - COMP channel polarity selection
pub type POLARITY_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WINMODE` reader - COMP1 non-inverting input selector for window mode
pub type WINMODE_R = crate::BitReader;
///Field `WINMODE` writer - COMP1 non-inverting input selector for window mode
pub type WINMODE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ITEN` reader - COMP channel interrupt enable
pub type ITEN_R = crate::BitReader;
///Field `ITEN` writer - COMP channel interrupt enable
pub type ITEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HYST` reader - COMP channel hysteresis selection
pub type HYST_R = crate::FieldReader;
///Field `HYST` writer - COMP channel hysteresis selection
pub type HYST_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `PWRMODE` reader - Power mode of the COMP1 channel
pub type PWRMODE_R = crate::FieldReader;
///Field `PWRMODE` writer - Power mode of the COMP1 channel
pub type PWRMODE_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `WINOUT` reader - COMP1 output selector
pub type WINOUT_R = crate::BitReader;
///Field `WINOUT` writer - COMP1 output selector
pub type WINOUT_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `INMSEL` reader - COMP1 channel inverting input selection
pub type INMSEL_R = crate::FieldReader;
///Field `INMSEL` writer - COMP1 channel inverting input selection
pub type INMSEL_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `INPSEL` reader - COMP1 non-inverting input selection
pub type INPSEL_R = crate::FieldReader;
///Field `INPSEL` writer - COMP1 non-inverting input selection
pub type INPSEL_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `BLANKING` reader - COMP1 channel blanking source selection
pub type BLANKING_R = crate::FieldReader;
///Field `BLANKING` writer - COMP1 channel blanking source selection
pub type BLANKING_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `LOCK` reader - Lock
pub type LOCK_R = crate::BitReader;
///Field `LOCK` writer - Lock
pub type LOCK_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - COMP channel enable
    #[inline(always)]
    pub fn en(&self) -> EN_R {
        EN_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Scaler bridge enable
    #[inline(always)]
    pub fn brgen(&self) -> BRGEN_R {
        BRGEN_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Voltage scaler enable
    #[inline(always)]
    pub fn scalen(&self) -> SCALEN_R {
        SCALEN_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - COMP channel polarity selection
    #[inline(always)]
    pub fn polarity(&self) -> POLARITY_R {
        POLARITY_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - COMP1 non-inverting input selector for window mode
    #[inline(always)]
    pub fn winmode(&self) -> WINMODE_R {
        WINMODE_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 6 - COMP channel interrupt enable
    #[inline(always)]
    pub fn iten(&self) -> ITEN_R {
        ITEN_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bits 8:9 - COMP channel hysteresis selection
    #[inline(always)]
    pub fn hyst(&self) -> HYST_R {
        HYST_R::new(((self.bits >> 8) & 3) as u8)
    }
    ///Bits 12:13 - Power mode of the COMP1 channel
    #[inline(always)]
    pub fn pwrmode(&self) -> PWRMODE_R {
        PWRMODE_R::new(((self.bits >> 12) & 3) as u8)
    }
    ///Bit 14 - COMP1 output selector
    #[inline(always)]
    pub fn winout(&self) -> WINOUT_R {
        WINOUT_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bits 16:19 - COMP1 channel inverting input selection
    #[inline(always)]
    pub fn inmsel(&self) -> INMSEL_R {
        INMSEL_R::new(((self.bits >> 16) & 0x0f) as u8)
    }
    ///Bits 20:22 - COMP1 non-inverting input selection
    #[inline(always)]
    pub fn inpsel(&self) -> INPSEL_R {
        INPSEL_R::new(((self.bits >> 20) & 7) as u8)
    }
    ///Bits 24:27 - COMP1 channel blanking source selection
    #[inline(always)]
    pub fn blanking(&self) -> BLANKING_R {
        BLANKING_R::new(((self.bits >> 24) & 0x0f) as u8)
    }
    ///Bit 31 - Lock
    #[inline(always)]
    pub fn lock(&self) -> LOCK_R {
        LOCK_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("COMP_CFGR1")
            .field("en", &self.en())
            .field("brgen", &self.brgen())
            .field("scalen", &self.scalen())
            .field("polarity", &self.polarity())
            .field("winmode", &self.winmode())
            .field("iten", &self.iten())
            .field("hyst", &self.hyst())
            .field("pwrmode", &self.pwrmode())
            .field("winout", &self.winout())
            .field("inmsel", &self.inmsel())
            .field("inpsel", &self.inpsel())
            .field("blanking", &self.blanking())
            .field("lock", &self.lock())
            .finish()
    }
}
impl W {
    ///Bit 0 - COMP channel enable
    #[inline(always)]
    pub fn en(&mut self) -> EN_W<'_, COMP_CFGR1rs> {
        EN_W::new(self, 0)
    }
    ///Bit 1 - Scaler bridge enable
    #[inline(always)]
    pub fn brgen(&mut self) -> BRGEN_W<'_, COMP_CFGR1rs> {
        BRGEN_W::new(self, 1)
    }
    ///Bit 2 - Voltage scaler enable
    #[inline(always)]
    pub fn scalen(&mut self) -> SCALEN_W<'_, COMP_CFGR1rs> {
        SCALEN_W::new(self, 2)
    }
    ///Bit 3 - COMP channel polarity selection
    #[inline(always)]
    pub fn polarity(&mut self) -> POLARITY_W<'_, COMP_CFGR1rs> {
        POLARITY_W::new(self, 3)
    }
    ///Bit 4 - COMP1 non-inverting input selector for window mode
    #[inline(always)]
    pub fn winmode(&mut self) -> WINMODE_W<'_, COMP_CFGR1rs> {
        WINMODE_W::new(self, 4)
    }
    ///Bit 6 - COMP channel interrupt enable
    #[inline(always)]
    pub fn iten(&mut self) -> ITEN_W<'_, COMP_CFGR1rs> {
        ITEN_W::new(self, 6)
    }
    ///Bits 8:9 - COMP channel hysteresis selection
    #[inline(always)]
    pub fn hyst(&mut self) -> HYST_W<'_, COMP_CFGR1rs> {
        HYST_W::new(self, 8)
    }
    ///Bits 12:13 - Power mode of the COMP1 channel
    #[inline(always)]
    pub fn pwrmode(&mut self) -> PWRMODE_W<'_, COMP_CFGR1rs> {
        PWRMODE_W::new(self, 12)
    }
    ///Bit 14 - COMP1 output selector
    #[inline(always)]
    pub fn winout(&mut self) -> WINOUT_W<'_, COMP_CFGR1rs> {
        WINOUT_W::new(self, 14)
    }
    ///Bits 16:19 - COMP1 channel inverting input selection
    #[inline(always)]
    pub fn inmsel(&mut self) -> INMSEL_W<'_, COMP_CFGR1rs> {
        INMSEL_W::new(self, 16)
    }
    ///Bits 20:22 - COMP1 non-inverting input selection
    #[inline(always)]
    pub fn inpsel(&mut self) -> INPSEL_W<'_, COMP_CFGR1rs> {
        INPSEL_W::new(self, 20)
    }
    ///Bits 24:27 - COMP1 channel blanking source selection
    #[inline(always)]
    pub fn blanking(&mut self) -> BLANKING_W<'_, COMP_CFGR1rs> {
        BLANKING_W::new(self, 24)
    }
    ///Bit 31 - Lock
    #[inline(always)]
    pub fn lock(&mut self) -> LOCK_W<'_, COMP_CFGR1rs> {
        LOCK_W::new(self, 31)
    }
}
/**Comparator configuration register 1

You can [`read`](crate::Reg::read) this register and get [`comp_cfgr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comp_cfgr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#COMP12:COMP_CFGR1)*/
pub struct COMP_CFGR1rs;
impl crate::RegisterSpec for COMP_CFGR1rs {
    type Ux = u32;
}
///`read()` method returns [`comp_cfgr1::R`](R) reader structure
impl crate::Readable for COMP_CFGR1rs {}
///`write(|w| ..)` method takes [`comp_cfgr1::W`](W) writer structure
impl crate::Writable for COMP_CFGR1rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets COMP_CFGR1 to value 0
impl crate::Resettable for COMP_CFGR1rs {}
