///Register `CCIPR2` reader
pub type R = crate::R<CCIPR2rs>;
///Register `CCIPR2` writer
pub type W = crate::W<CCIPR2rs>;
///Field `I2C1SEL` reader - I2C1 kernel clock source selection
pub type I2C1SEL_R = crate::FieldReader;
///Field `I2C1SEL` writer - I2C1 kernel clock source selection
pub type I2C1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `I2C2SEL` reader - I2C2 kernel clock source selection
pub type I2C2SEL_R = crate::FieldReader;
///Field `I2C2SEL` writer - I2C2 kernel clock source selection
pub type I2C2SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `I3C1SEL` reader - I3C1 kernel clock source selection
pub type I3C1SEL_R = crate::FieldReader;
///Field `I3C1SEL` writer - I3C1 kernel clock source selection
pub type I3C1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `ADCDACSEL` reader - ADC and DAC kernel clock source selection
pub type ADCDACSEL_R = crate::FieldReader;
///Field `ADCDACSEL` writer - ADC and DAC kernel clock source selection
pub type ADCDACSEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `ADCDACPRE` reader - ADC and DAC prescaler for kernel clock source selection
pub type ADCDACPRE_R = crate::FieldReader;
///Field `ADCDACPRE` writer - ADC and DAC prescaler for kernel clock source selection
pub type ADCDACPRE_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `DACSEL` reader - DAC sample and hold clock
pub type DACSEL_R = crate::BitReader;
///Field `DACSEL` writer - DAC sample and hold clock
pub type DACSEL_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LPTIM1SEL` reader - LPTIM1 kernel clock source selection
pub type LPTIM1SEL_R = crate::FieldReader;
///Field `LPTIM1SEL` writer - LPTIM1 kernel clock source selection
pub type LPTIM1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `CK48SEL` reader - CK48 clock source selection
pub type CK48SEL_R = crate::FieldReader;
///Field `CK48SEL` writer - CK48 clock source selection
pub type CK48SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `SYSTICKSEL` reader - SYSTICK clock source selection
pub type SYSTICKSEL_R = crate::FieldReader;
///Field `SYSTICKSEL` writer - SYSTICK clock source selection
pub type SYSTICKSEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    ///Bits 0:1 - I2C1 kernel clock source selection
    #[inline(always)]
    pub fn i2c1sel(&self) -> I2C1SEL_R {
        I2C1SEL_R::new((self.bits & 3) as u8)
    }
    ///Bits 2:3 - I2C2 kernel clock source selection
    #[inline(always)]
    pub fn i2c2sel(&self) -> I2C2SEL_R {
        I2C2SEL_R::new(((self.bits >> 2) & 3) as u8)
    }
    ///Bits 6:7 - I3C1 kernel clock source selection
    #[inline(always)]
    pub fn i3c1sel(&self) -> I3C1SEL_R {
        I3C1SEL_R::new(((self.bits >> 6) & 3) as u8)
    }
    ///Bits 10:11 - ADC and DAC kernel clock source selection
    #[inline(always)]
    pub fn adcdacsel(&self) -> ADCDACSEL_R {
        ADCDACSEL_R::new(((self.bits >> 10) & 3) as u8)
    }
    ///Bits 12:14 - ADC and DAC prescaler for kernel clock source selection
    #[inline(always)]
    pub fn adcdacpre(&self) -> ADCDACPRE_R {
        ADCDACPRE_R::new(((self.bits >> 12) & 7) as u8)
    }
    ///Bit 15 - DAC sample and hold clock
    #[inline(always)]
    pub fn dacsel(&self) -> DACSEL_R {
        DACSEL_R::new(((self.bits >> 15) & 1) != 0)
    }
    ///Bits 16:17 - LPTIM1 kernel clock source selection
    #[inline(always)]
    pub fn lptim1sel(&self) -> LPTIM1SEL_R {
        LPTIM1SEL_R::new(((self.bits >> 16) & 3) as u8)
    }
    ///Bits 24:25 - CK48 clock source selection
    #[inline(always)]
    pub fn ck48sel(&self) -> CK48SEL_R {
        CK48SEL_R::new(((self.bits >> 24) & 3) as u8)
    }
    ///Bits 30:31 - SYSTICK clock source selection
    #[inline(always)]
    pub fn systicksel(&self) -> SYSTICKSEL_R {
        SYSTICKSEL_R::new(((self.bits >> 30) & 3) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCIPR2")
            .field("i2c1sel", &self.i2c1sel())
            .field("i2c2sel", &self.i2c2sel())
            .field("i3c1sel", &self.i3c1sel())
            .field("adcdacsel", &self.adcdacsel())
            .field("adcdacpre", &self.adcdacpre())
            .field("dacsel", &self.dacsel())
            .field("lptim1sel", &self.lptim1sel())
            .field("ck48sel", &self.ck48sel())
            .field("systicksel", &self.systicksel())
            .finish()
    }
}
impl W {
    ///Bits 0:1 - I2C1 kernel clock source selection
    #[inline(always)]
    pub fn i2c1sel(&mut self) -> I2C1SEL_W<'_, CCIPR2rs> {
        I2C1SEL_W::new(self, 0)
    }
    ///Bits 2:3 - I2C2 kernel clock source selection
    #[inline(always)]
    pub fn i2c2sel(&mut self) -> I2C2SEL_W<'_, CCIPR2rs> {
        I2C2SEL_W::new(self, 2)
    }
    ///Bits 6:7 - I3C1 kernel clock source selection
    #[inline(always)]
    pub fn i3c1sel(&mut self) -> I3C1SEL_W<'_, CCIPR2rs> {
        I3C1SEL_W::new(self, 6)
    }
    ///Bits 10:11 - ADC and DAC kernel clock source selection
    #[inline(always)]
    pub fn adcdacsel(&mut self) -> ADCDACSEL_W<'_, CCIPR2rs> {
        ADCDACSEL_W::new(self, 10)
    }
    ///Bits 12:14 - ADC and DAC prescaler for kernel clock source selection
    #[inline(always)]
    pub fn adcdacpre(&mut self) -> ADCDACPRE_W<'_, CCIPR2rs> {
        ADCDACPRE_W::new(self, 12)
    }
    ///Bit 15 - DAC sample and hold clock
    #[inline(always)]
    pub fn dacsel(&mut self) -> DACSEL_W<'_, CCIPR2rs> {
        DACSEL_W::new(self, 15)
    }
    ///Bits 16:17 - LPTIM1 kernel clock source selection
    #[inline(always)]
    pub fn lptim1sel(&mut self) -> LPTIM1SEL_W<'_, CCIPR2rs> {
        LPTIM1SEL_W::new(self, 16)
    }
    ///Bits 24:25 - CK48 clock source selection
    #[inline(always)]
    pub fn ck48sel(&mut self) -> CK48SEL_W<'_, CCIPR2rs> {
        CK48SEL_W::new(self, 24)
    }
    ///Bits 30:31 - SYSTICK clock source selection
    #[inline(always)]
    pub fn systicksel(&mut self) -> SYSTICKSEL_W<'_, CCIPR2rs> {
        SYSTICKSEL_W::new(self, 30)
    }
}
/**RCC kernel clock configuration register

You can [`read`](crate::Reg::read) this register and get [`ccipr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccipr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C552.html#RCC:CCIPR2)*/
pub struct CCIPR2rs;
impl crate::RegisterSpec for CCIPR2rs {
    type Ux = u32;
}
///`read()` method returns [`ccipr2::R`](R) reader structure
impl crate::Readable for CCIPR2rs {}
///`write(|w| ..)` method takes [`ccipr2::W`](W) writer structure
impl crate::Writable for CCIPR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CCIPR2 to value 0
impl crate::Resettable for CCIPR2rs {}
