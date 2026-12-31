///Register `COMP2_CSR` reader
pub type R = crate::R<COMP2_CSRrs>;
///Register `COMP2_CSR` writer
pub type W = crate::W<COMP2_CSRrs>;
///Field `EN` reader - Comparator 2 enable bit
pub type EN_R = crate::BitReader;
///Field `EN` writer - Comparator 2 enable bit
pub type EN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PWRMODE` reader - Power Mode of the comparator 2
pub type PWRMODE_R = crate::FieldReader;
///Field `PWRMODE` writer - Power Mode of the comparator 2
pub type PWRMODE_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `INMSEL` reader - Comparator 2 Input Minus connection configuration bit
pub type INMSEL_R = crate::FieldReader;
///Field `INMSEL` writer - Comparator 2 Input Minus connection configuration bit
pub type INMSEL_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `INPSEL` reader - Comparator 2 Input Plus connection configuration bit
pub type INPSEL_R = crate::BitReader;
///Field `INPSEL` writer - Comparator 2 Input Plus connection configuration bit
pub type INPSEL_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WINMODE` reader - Windows mode selection bit
pub type WINMODE_R = crate::BitReader;
///Field `WINMODE` writer - Windows mode selection bit
pub type WINMODE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `POLARITY` reader - Comparator 2 polarity selection bit
pub type POLARITY_R = crate::BitReader;
///Field `POLARITY` writer - Comparator 2 polarity selection bit
pub type POLARITY_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HYST` reader - Comparator 2 hysteresis selection bits
pub type HYST_R = crate::FieldReader;
///Field `HYST` writer - Comparator 2 hysteresis selection bits
pub type HYST_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `BLANKING` reader - Comparator 2 blanking source selection bits
pub type BLANKING_R = crate::FieldReader;
///Field `BLANKING` writer - Comparator 2 blanking source selection bits
pub type BLANKING_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `BRGEN` reader - Scaler bridge enable
pub type BRGEN_R = crate::BitReader;
///Field `BRGEN` writer - Scaler bridge enable
pub type BRGEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SCALEN` reader - Voltage scaler enable bit
pub type SCALEN_R = crate::BitReader;
///Field `SCALEN` writer - Voltage scaler enable bit
pub type SCALEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `VALUE` reader - Comparator 2 output status bit
pub type VALUE_R = crate::BitReader;
///Field `LOCK` writer - COMP2_CSR register lock bit
pub type LOCK_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - Comparator 2 enable bit
    #[inline(always)]
    pub fn en(&self) -> EN_R {
        EN_R::new((self.bits & 1) != 0)
    }
    ///Bits 2:3 - Power Mode of the comparator 2
    #[inline(always)]
    pub fn pwrmode(&self) -> PWRMODE_R {
        PWRMODE_R::new(((self.bits >> 2) & 3) as u8)
    }
    ///Bits 4:6 - Comparator 2 Input Minus connection configuration bit
    #[inline(always)]
    pub fn inmsel(&self) -> INMSEL_R {
        INMSEL_R::new(((self.bits >> 4) & 7) as u8)
    }
    ///Bit 7 - Comparator 2 Input Plus connection configuration bit
    #[inline(always)]
    pub fn inpsel(&self) -> INPSEL_R {
        INPSEL_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 9 - Windows mode selection bit
    #[inline(always)]
    pub fn winmode(&self) -> WINMODE_R {
        WINMODE_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 15 - Comparator 2 polarity selection bit
    #[inline(always)]
    pub fn polarity(&self) -> POLARITY_R {
        POLARITY_R::new(((self.bits >> 15) & 1) != 0)
    }
    ///Bits 16:17 - Comparator 2 hysteresis selection bits
    #[inline(always)]
    pub fn hyst(&self) -> HYST_R {
        HYST_R::new(((self.bits >> 16) & 3) as u8)
    }
    ///Bits 18:20 - Comparator 2 blanking source selection bits
    #[inline(always)]
    pub fn blanking(&self) -> BLANKING_R {
        BLANKING_R::new(((self.bits >> 18) & 7) as u8)
    }
    ///Bit 22 - Scaler bridge enable
    #[inline(always)]
    pub fn brgen(&self) -> BRGEN_R {
        BRGEN_R::new(((self.bits >> 22) & 1) != 0)
    }
    ///Bit 23 - Voltage scaler enable bit
    #[inline(always)]
    pub fn scalen(&self) -> SCALEN_R {
        SCALEN_R::new(((self.bits >> 23) & 1) != 0)
    }
    ///Bit 30 - Comparator 2 output status bit
    #[inline(always)]
    pub fn value(&self) -> VALUE_R {
        VALUE_R::new(((self.bits >> 30) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("COMP2_CSR")
            .field("en", &self.en())
            .field("pwrmode", &self.pwrmode())
            .field("inmsel", &self.inmsel())
            .field("inpsel", &self.inpsel())
            .field("winmode", &self.winmode())
            .field("polarity", &self.polarity())
            .field("hyst", &self.hyst())
            .field("blanking", &self.blanking())
            .field("brgen", &self.brgen())
            .field("scalen", &self.scalen())
            .field("value", &self.value())
            .finish()
    }
}
impl W {
    ///Bit 0 - Comparator 2 enable bit
    #[inline(always)]
    pub fn en(&mut self) -> EN_W<'_, COMP2_CSRrs> {
        EN_W::new(self, 0)
    }
    ///Bits 2:3 - Power Mode of the comparator 2
    #[inline(always)]
    pub fn pwrmode(&mut self) -> PWRMODE_W<'_, COMP2_CSRrs> {
        PWRMODE_W::new(self, 2)
    }
    ///Bits 4:6 - Comparator 2 Input Minus connection configuration bit
    #[inline(always)]
    pub fn inmsel(&mut self) -> INMSEL_W<'_, COMP2_CSRrs> {
        INMSEL_W::new(self, 4)
    }
    ///Bit 7 - Comparator 2 Input Plus connection configuration bit
    #[inline(always)]
    pub fn inpsel(&mut self) -> INPSEL_W<'_, COMP2_CSRrs> {
        INPSEL_W::new(self, 7)
    }
    ///Bit 9 - Windows mode selection bit
    #[inline(always)]
    pub fn winmode(&mut self) -> WINMODE_W<'_, COMP2_CSRrs> {
        WINMODE_W::new(self, 9)
    }
    ///Bit 15 - Comparator 2 polarity selection bit
    #[inline(always)]
    pub fn polarity(&mut self) -> POLARITY_W<'_, COMP2_CSRrs> {
        POLARITY_W::new(self, 15)
    }
    ///Bits 16:17 - Comparator 2 hysteresis selection bits
    #[inline(always)]
    pub fn hyst(&mut self) -> HYST_W<'_, COMP2_CSRrs> {
        HYST_W::new(self, 16)
    }
    ///Bits 18:20 - Comparator 2 blanking source selection bits
    #[inline(always)]
    pub fn blanking(&mut self) -> BLANKING_W<'_, COMP2_CSRrs> {
        BLANKING_W::new(self, 18)
    }
    ///Bit 22 - Scaler bridge enable
    #[inline(always)]
    pub fn brgen(&mut self) -> BRGEN_W<'_, COMP2_CSRrs> {
        BRGEN_W::new(self, 22)
    }
    ///Bit 23 - Voltage scaler enable bit
    #[inline(always)]
    pub fn scalen(&mut self) -> SCALEN_W<'_, COMP2_CSRrs> {
        SCALEN_W::new(self, 23)
    }
    ///Bit 31 - COMP2_CSR register lock bit
    #[inline(always)]
    pub fn lock(&mut self) -> LOCK_W<'_, COMP2_CSRrs> {
        LOCK_W::new(self, 31)
    }
}
/**Comparator 2 control and status register

You can [`read`](crate::Reg::read) this register and get [`comp2_csr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comp2_csr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L422.html#COMP:COMP2_CSR)*/
pub struct COMP2_CSRrs;
impl crate::RegisterSpec for COMP2_CSRrs {
    type Ux = u32;
}
///`read()` method returns [`comp2_csr::R`](R) reader structure
impl crate::Readable for COMP2_CSRrs {}
///`write(|w| ..)` method takes [`comp2_csr::W`](W) writer structure
impl crate::Writable for COMP2_CSRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets COMP2_CSR to value 0
impl crate::Resettable for COMP2_CSRrs {}
