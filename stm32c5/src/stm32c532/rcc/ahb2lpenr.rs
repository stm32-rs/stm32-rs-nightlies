///Register `AHB2LPENR` reader
pub type R = crate::R<AHB2LPENRrs>;
///Register `AHB2LPENR` writer
pub type W = crate::W<AHB2LPENRrs>;
///Field `GPIOALPEN` reader - GPIOA clock enable during Sleep mode
pub type GPIOALPEN_R = crate::BitReader;
///Field `GPIOALPEN` writer - GPIOA clock enable during Sleep mode
pub type GPIOALPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOBLPEN` reader - GPIOB clock enable during Sleep mode
pub type GPIOBLPEN_R = crate::BitReader;
///Field `GPIOBLPEN` writer - GPIOB clock enable during Sleep mode
pub type GPIOBLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOCLPEN` reader - GPIOC clock enable during Sleep mode
pub type GPIOCLPEN_R = crate::BitReader;
///Field `GPIOCLPEN` writer - GPIOC clock enable during Sleep mode
pub type GPIOCLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIODLPEN` reader - GPIOD clock enable during Sleep mode
pub type GPIODLPEN_R = crate::BitReader;
///Field `GPIODLPEN` writer - GPIOD clock enable during Sleep mode
pub type GPIODLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOELPEN` reader - GPIOE clock enable during Sleep mode
pub type GPIOELPEN_R = crate::BitReader;
///Field `GPIOELPEN` writer - GPIOE clock enable during Sleep mode
pub type GPIOELPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOHLPEN` reader - GPIOH clock enable during Sleep mode
pub type GPIOHLPEN_R = crate::BitReader;
///Field `GPIOHLPEN` writer - GPIOH clock enable during Sleep mode
pub type GPIOHLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ADCLPEN` reader - ADC1 and ADC2 clock enable during Sleep mode
pub type ADCLPEN_R = crate::BitReader;
///Field `ADCLPEN` writer - ADC1 and ADC2 clock enable during Sleep mode
pub type ADCLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `DAC1LPEN` reader - DAC clock enable during Sleep mode
pub type DAC1LPEN_R = crate::BitReader;
///Field `DAC1LPEN` writer - DAC clock enable during Sleep mode
pub type DAC1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `AESLPEN` reader - AES clock enable during Sleep mode
pub type AESLPEN_R = crate::BitReader;
///Field `AESLPEN` writer - AES clock enable during Sleep mode
pub type AESLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HASHLPEN` reader - HASH clock enable during Sleep mode
pub type HASHLPEN_R = crate::BitReader;
///Field `HASHLPEN` writer - HASH clock enable during Sleep mode
pub type HASHLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RNGLPEN` reader - RNG clock enable during Sleep mode
pub type RNGLPEN_R = crate::BitReader;
///Field `RNGLPEN` writer - RNG clock enable during Sleep mode
pub type RNGLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - GPIOA clock enable during Sleep mode
    #[inline(always)]
    pub fn gpioalpen(&self) -> GPIOALPEN_R {
        GPIOALPEN_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - GPIOB clock enable during Sleep mode
    #[inline(always)]
    pub fn gpioblpen(&self) -> GPIOBLPEN_R {
        GPIOBLPEN_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - GPIOC clock enable during Sleep mode
    #[inline(always)]
    pub fn gpioclpen(&self) -> GPIOCLPEN_R {
        GPIOCLPEN_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - GPIOD clock enable during Sleep mode
    #[inline(always)]
    pub fn gpiodlpen(&self) -> GPIODLPEN_R {
        GPIODLPEN_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - GPIOE clock enable during Sleep mode
    #[inline(always)]
    pub fn gpioelpen(&self) -> GPIOELPEN_R {
        GPIOELPEN_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 7 - GPIOH clock enable during Sleep mode
    #[inline(always)]
    pub fn gpiohlpen(&self) -> GPIOHLPEN_R {
        GPIOHLPEN_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 10 - ADC1 and ADC2 clock enable during Sleep mode
    #[inline(always)]
    pub fn adclpen(&self) -> ADCLPEN_R {
        ADCLPEN_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 11 - DAC clock enable during Sleep mode
    #[inline(always)]
    pub fn dac1lpen(&self) -> DAC1LPEN_R {
        DAC1LPEN_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 16 - AES clock enable during Sleep mode
    #[inline(always)]
    pub fn aeslpen(&self) -> AESLPEN_R {
        AESLPEN_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bit 17 - HASH clock enable during Sleep mode
    #[inline(always)]
    pub fn hashlpen(&self) -> HASHLPEN_R {
        HASHLPEN_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 18 - RNG clock enable during Sleep mode
    #[inline(always)]
    pub fn rnglpen(&self) -> RNGLPEN_R {
        RNGLPEN_R::new(((self.bits >> 18) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("AHB2LPENR")
            .field("gpioalpen", &self.gpioalpen())
            .field("gpioblpen", &self.gpioblpen())
            .field("gpioclpen", &self.gpioclpen())
            .field("gpiodlpen", &self.gpiodlpen())
            .field("gpioelpen", &self.gpioelpen())
            .field("gpiohlpen", &self.gpiohlpen())
            .field("adclpen", &self.adclpen())
            .field("dac1lpen", &self.dac1lpen())
            .field("aeslpen", &self.aeslpen())
            .field("hashlpen", &self.hashlpen())
            .field("rnglpen", &self.rnglpen())
            .finish()
    }
}
impl W {
    ///Bit 0 - GPIOA clock enable during Sleep mode
    #[inline(always)]
    pub fn gpioalpen(&mut self) -> GPIOALPEN_W<'_, AHB2LPENRrs> {
        GPIOALPEN_W::new(self, 0)
    }
    ///Bit 1 - GPIOB clock enable during Sleep mode
    #[inline(always)]
    pub fn gpioblpen(&mut self) -> GPIOBLPEN_W<'_, AHB2LPENRrs> {
        GPIOBLPEN_W::new(self, 1)
    }
    ///Bit 2 - GPIOC clock enable during Sleep mode
    #[inline(always)]
    pub fn gpioclpen(&mut self) -> GPIOCLPEN_W<'_, AHB2LPENRrs> {
        GPIOCLPEN_W::new(self, 2)
    }
    ///Bit 3 - GPIOD clock enable during Sleep mode
    #[inline(always)]
    pub fn gpiodlpen(&mut self) -> GPIODLPEN_W<'_, AHB2LPENRrs> {
        GPIODLPEN_W::new(self, 3)
    }
    ///Bit 4 - GPIOE clock enable during Sleep mode
    #[inline(always)]
    pub fn gpioelpen(&mut self) -> GPIOELPEN_W<'_, AHB2LPENRrs> {
        GPIOELPEN_W::new(self, 4)
    }
    ///Bit 7 - GPIOH clock enable during Sleep mode
    #[inline(always)]
    pub fn gpiohlpen(&mut self) -> GPIOHLPEN_W<'_, AHB2LPENRrs> {
        GPIOHLPEN_W::new(self, 7)
    }
    ///Bit 10 - ADC1 and ADC2 clock enable during Sleep mode
    #[inline(always)]
    pub fn adclpen(&mut self) -> ADCLPEN_W<'_, AHB2LPENRrs> {
        ADCLPEN_W::new(self, 10)
    }
    ///Bit 11 - DAC clock enable during Sleep mode
    #[inline(always)]
    pub fn dac1lpen(&mut self) -> DAC1LPEN_W<'_, AHB2LPENRrs> {
        DAC1LPEN_W::new(self, 11)
    }
    ///Bit 16 - AES clock enable during Sleep mode
    #[inline(always)]
    pub fn aeslpen(&mut self) -> AESLPEN_W<'_, AHB2LPENRrs> {
        AESLPEN_W::new(self, 16)
    }
    ///Bit 17 - HASH clock enable during Sleep mode
    #[inline(always)]
    pub fn hashlpen(&mut self) -> HASHLPEN_W<'_, AHB2LPENRrs> {
        HASHLPEN_W::new(self, 17)
    }
    ///Bit 18 - RNG clock enable during Sleep mode
    #[inline(always)]
    pub fn rnglpen(&mut self) -> RNGLPEN_W<'_, AHB2LPENRrs> {
        RNGLPEN_W::new(self, 18)
    }
}
/**RCC AHB2 sleep clock register

You can [`read`](crate::Reg::read) this register and get [`ahb2lpenr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb2lpenr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#RCC:AHB2LPENR)*/
pub struct AHB2LPENRrs;
impl crate::RegisterSpec for AHB2LPENRrs {
    type Ux = u32;
}
///`read()` method returns [`ahb2lpenr::R`](R) reader structure
impl crate::Readable for AHB2LPENRrs {}
///`write(|w| ..)` method takes [`ahb2lpenr::W`](W) writer structure
impl crate::Writable for AHB2LPENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets AHB2LPENR to value 0x0007_0c9f
impl crate::Resettable for AHB2LPENRrs {
    const RESET_VALUE: u32 = 0x0007_0c9f;
}
