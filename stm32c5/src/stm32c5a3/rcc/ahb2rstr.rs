///Register `AHB2RSTR` reader
pub type R = crate::R<AHB2RSTRrs>;
///Register `AHB2RSTR` writer
pub type W = crate::W<AHB2RSTRrs>;
///Field `GPIOARST` reader - GPIOA reset
pub type GPIOARST_R = crate::BitReader;
///Field `GPIOARST` writer - GPIOA reset
pub type GPIOARST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOBRST` reader - GPIOB reset
pub type GPIOBRST_R = crate::BitReader;
///Field `GPIOBRST` writer - GPIOB reset
pub type GPIOBRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOCRST` reader - GPIOC reset
pub type GPIOCRST_R = crate::BitReader;
///Field `GPIOCRST` writer - GPIOC reset
pub type GPIOCRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIODRST` reader - GPIOD reset
pub type GPIODRST_R = crate::BitReader;
///Field `GPIODRST` writer - GPIOD reset
pub type GPIODRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOERST` reader - GPIOE reset
pub type GPIOERST_R = crate::BitReader;
///Field `GPIOERST` writer - GPIOE reset
pub type GPIOERST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOFRST` reader - GPIOF reset
pub type GPIOFRST_R = crate::BitReader;
///Field `GPIOFRST` writer - GPIOF reset
pub type GPIOFRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOGRST` reader - GPIOG reset
pub type GPIOGRST_R = crate::BitReader;
///Field `GPIOGRST` writer - GPIOG reset
pub type GPIOGRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOHRST` reader - GPIOH reset
pub type GPIOHRST_R = crate::BitReader;
///Field `GPIOHRST` writer - GPIOH reset
pub type GPIOHRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ADCRST` reader - ADC1 and ADC2 reset
pub type ADCRST_R = crate::BitReader;
///Field `ADCRST` writer - ADC1 and ADC2 reset
pub type ADCRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `DAC1RST` reader - DAC reset
pub type DAC1RST_R = crate::BitReader;
///Field `DAC1RST` writer - DAC reset
pub type DAC1RST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `AESRST` reader - AES reset
pub type AESRST_R = crate::BitReader;
///Field `AESRST` writer - AES reset
pub type AESRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HASHRST` reader - HASH reset
pub type HASHRST_R = crate::BitReader;
///Field `HASHRST` writer - HASH reset
pub type HASHRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RNGRST` reader - RNG reset
pub type RNGRST_R = crate::BitReader;
///Field `RNGRST` writer - RNG reset
pub type RNGRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PKARST` reader - PKA reset
pub type PKARST_R = crate::BitReader;
///Field `PKARST` writer - PKA reset
pub type PKARST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SAESRST` reader - SAES reset
pub type SAESRST_R = crate::BitReader;
///Field `SAESRST` writer - SAES reset
pub type SAESRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CCBRST` reader - CCB reset
pub type CCBRST_R = crate::BitReader;
///Field `CCBRST` writer - CCB reset
pub type CCBRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ADC3RST` reader - ADC3 reset
pub type ADC3RST_R = crate::BitReader;
///Field `ADC3RST` writer - ADC3 reset
pub type ADC3RST_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - GPIOA reset
    #[inline(always)]
    pub fn gpioarst(&self) -> GPIOARST_R {
        GPIOARST_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - GPIOB reset
    #[inline(always)]
    pub fn gpiobrst(&self) -> GPIOBRST_R {
        GPIOBRST_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - GPIOC reset
    #[inline(always)]
    pub fn gpiocrst(&self) -> GPIOCRST_R {
        GPIOCRST_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - GPIOD reset
    #[inline(always)]
    pub fn gpiodrst(&self) -> GPIODRST_R {
        GPIODRST_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - GPIOE reset
    #[inline(always)]
    pub fn gpioerst(&self) -> GPIOERST_R {
        GPIOERST_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - GPIOF reset
    #[inline(always)]
    pub fn gpiofrst(&self) -> GPIOFRST_R {
        GPIOFRST_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - GPIOG reset
    #[inline(always)]
    pub fn gpiogrst(&self) -> GPIOGRST_R {
        GPIOGRST_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - GPIOH reset
    #[inline(always)]
    pub fn gpiohrst(&self) -> GPIOHRST_R {
        GPIOHRST_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 10 - ADC1 and ADC2 reset
    #[inline(always)]
    pub fn adcrst(&self) -> ADCRST_R {
        ADCRST_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 11 - DAC reset
    #[inline(always)]
    pub fn dac1rst(&self) -> DAC1RST_R {
        DAC1RST_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 16 - AES reset
    #[inline(always)]
    pub fn aesrst(&self) -> AESRST_R {
        AESRST_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bit 17 - HASH reset
    #[inline(always)]
    pub fn hashrst(&self) -> HASHRST_R {
        HASHRST_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 18 - RNG reset
    #[inline(always)]
    pub fn rngrst(&self) -> RNGRST_R {
        RNGRST_R::new(((self.bits >> 18) & 1) != 0)
    }
    ///Bit 19 - PKA reset
    #[inline(always)]
    pub fn pkarst(&self) -> PKARST_R {
        PKARST_R::new(((self.bits >> 19) & 1) != 0)
    }
    ///Bit 20 - SAES reset
    #[inline(always)]
    pub fn saesrst(&self) -> SAESRST_R {
        SAESRST_R::new(((self.bits >> 20) & 1) != 0)
    }
    ///Bit 21 - CCB reset
    #[inline(always)]
    pub fn ccbrst(&self) -> CCBRST_R {
        CCBRST_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 24 - ADC3 reset
    #[inline(always)]
    pub fn adc3rst(&self) -> ADC3RST_R {
        ADC3RST_R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("AHB2RSTR")
            .field("gpioarst", &self.gpioarst())
            .field("gpiobrst", &self.gpiobrst())
            .field("gpiocrst", &self.gpiocrst())
            .field("gpiodrst", &self.gpiodrst())
            .field("gpioerst", &self.gpioerst())
            .field("gpiofrst", &self.gpiofrst())
            .field("gpiogrst", &self.gpiogrst())
            .field("gpiohrst", &self.gpiohrst())
            .field("adcrst", &self.adcrst())
            .field("dac1rst", &self.dac1rst())
            .field("aesrst", &self.aesrst())
            .field("hashrst", &self.hashrst())
            .field("rngrst", &self.rngrst())
            .field("pkarst", &self.pkarst())
            .field("saesrst", &self.saesrst())
            .field("ccbrst", &self.ccbrst())
            .field("adc3rst", &self.adc3rst())
            .finish()
    }
}
impl W {
    ///Bit 0 - GPIOA reset
    #[inline(always)]
    pub fn gpioarst(&mut self) -> GPIOARST_W<'_, AHB2RSTRrs> {
        GPIOARST_W::new(self, 0)
    }
    ///Bit 1 - GPIOB reset
    #[inline(always)]
    pub fn gpiobrst(&mut self) -> GPIOBRST_W<'_, AHB2RSTRrs> {
        GPIOBRST_W::new(self, 1)
    }
    ///Bit 2 - GPIOC reset
    #[inline(always)]
    pub fn gpiocrst(&mut self) -> GPIOCRST_W<'_, AHB2RSTRrs> {
        GPIOCRST_W::new(self, 2)
    }
    ///Bit 3 - GPIOD reset
    #[inline(always)]
    pub fn gpiodrst(&mut self) -> GPIODRST_W<'_, AHB2RSTRrs> {
        GPIODRST_W::new(self, 3)
    }
    ///Bit 4 - GPIOE reset
    #[inline(always)]
    pub fn gpioerst(&mut self) -> GPIOERST_W<'_, AHB2RSTRrs> {
        GPIOERST_W::new(self, 4)
    }
    ///Bit 5 - GPIOF reset
    #[inline(always)]
    pub fn gpiofrst(&mut self) -> GPIOFRST_W<'_, AHB2RSTRrs> {
        GPIOFRST_W::new(self, 5)
    }
    ///Bit 6 - GPIOG reset
    #[inline(always)]
    pub fn gpiogrst(&mut self) -> GPIOGRST_W<'_, AHB2RSTRrs> {
        GPIOGRST_W::new(self, 6)
    }
    ///Bit 7 - GPIOH reset
    #[inline(always)]
    pub fn gpiohrst(&mut self) -> GPIOHRST_W<'_, AHB2RSTRrs> {
        GPIOHRST_W::new(self, 7)
    }
    ///Bit 10 - ADC1 and ADC2 reset
    #[inline(always)]
    pub fn adcrst(&mut self) -> ADCRST_W<'_, AHB2RSTRrs> {
        ADCRST_W::new(self, 10)
    }
    ///Bit 11 - DAC reset
    #[inline(always)]
    pub fn dac1rst(&mut self) -> DAC1RST_W<'_, AHB2RSTRrs> {
        DAC1RST_W::new(self, 11)
    }
    ///Bit 16 - AES reset
    #[inline(always)]
    pub fn aesrst(&mut self) -> AESRST_W<'_, AHB2RSTRrs> {
        AESRST_W::new(self, 16)
    }
    ///Bit 17 - HASH reset
    #[inline(always)]
    pub fn hashrst(&mut self) -> HASHRST_W<'_, AHB2RSTRrs> {
        HASHRST_W::new(self, 17)
    }
    ///Bit 18 - RNG reset
    #[inline(always)]
    pub fn rngrst(&mut self) -> RNGRST_W<'_, AHB2RSTRrs> {
        RNGRST_W::new(self, 18)
    }
    ///Bit 19 - PKA reset
    #[inline(always)]
    pub fn pkarst(&mut self) -> PKARST_W<'_, AHB2RSTRrs> {
        PKARST_W::new(self, 19)
    }
    ///Bit 20 - SAES reset
    #[inline(always)]
    pub fn saesrst(&mut self) -> SAESRST_W<'_, AHB2RSTRrs> {
        SAESRST_W::new(self, 20)
    }
    ///Bit 21 - CCB reset
    #[inline(always)]
    pub fn ccbrst(&mut self) -> CCBRST_W<'_, AHB2RSTRrs> {
        CCBRST_W::new(self, 21)
    }
    ///Bit 24 - ADC3 reset
    #[inline(always)]
    pub fn adc3rst(&mut self) -> ADC3RST_W<'_, AHB2RSTRrs> {
        ADC3RST_W::new(self, 24)
    }
}
/**RCC AHB2 peripheral reset register

You can [`read`](crate::Reg::read) this register and get [`ahb2rstr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb2rstr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#RCC:AHB2RSTR)*/
pub struct AHB2RSTRrs;
impl crate::RegisterSpec for AHB2RSTRrs {
    type Ux = u32;
}
///`read()` method returns [`ahb2rstr::R`](R) reader structure
impl crate::Readable for AHB2RSTRrs {}
///`write(|w| ..)` method takes [`ahb2rstr::W`](W) writer structure
impl crate::Writable for AHB2RSTRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets AHB2RSTR to value 0
impl crate::Resettable for AHB2RSTRrs {}
