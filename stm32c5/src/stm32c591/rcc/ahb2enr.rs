///Register `AHB2ENR` reader
pub type R = crate::R<AHB2ENRrs>;
///Register `AHB2ENR` writer
pub type W = crate::W<AHB2ENRrs>;
///Field `GPIOAEN` reader - GPIOA clock enable
pub type GPIOAEN_R = crate::BitReader;
///Field `GPIOAEN` writer - GPIOA clock enable
pub type GPIOAEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOBEN` reader - GPIOB clock enable
pub type GPIOBEN_R = crate::BitReader;
///Field `GPIOBEN` writer - GPIOB clock enable
pub type GPIOBEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOCEN` reader - GPIOC clock enable
pub type GPIOCEN_R = crate::BitReader;
///Field `GPIOCEN` writer - GPIOC clock enable
pub type GPIOCEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIODEN` reader - GPIOD clock enable
pub type GPIODEN_R = crate::BitReader;
///Field `GPIODEN` writer - GPIOD clock enable
pub type GPIODEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOEEN` reader - GPIOE clock enable
pub type GPIOEEN_R = crate::BitReader;
///Field `GPIOEEN` writer - GPIOE clock enable
pub type GPIOEEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOFEN` reader - GPIOF clock enable
pub type GPIOFEN_R = crate::BitReader;
///Field `GPIOFEN` writer - GPIOF clock enable
pub type GPIOFEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOGEN` reader - GPIOG clock enable
pub type GPIOGEN_R = crate::BitReader;
///Field `GPIOGEN` writer - GPIOG clock enable
pub type GPIOGEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GPIOHEN` reader - GPIOH clock enable
pub type GPIOHEN_R = crate::BitReader;
///Field `GPIOHEN` writer - GPIOH clock enable
pub type GPIOHEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ADCEN` reader - ADC1 and ADC2 clock enable
pub type ADCEN_R = crate::BitReader;
///Field `ADCEN` writer - ADC1 and ADC2 clock enable
pub type ADCEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `DAC1EN` reader - DAC clock enable
pub type DAC1EN_R = crate::BitReader;
///Field `DAC1EN` writer - DAC clock enable
pub type DAC1EN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `AESEN` reader - AES clock enable
pub type AESEN_R = crate::BitReader;
///Field `AESEN` writer - AES clock enable
pub type AESEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HASHEN` reader - HASH clock enable
pub type HASHEN_R = crate::BitReader;
///Field `HASHEN` writer - HASH clock enable
pub type HASHEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RNGEN` reader - RNG clock enable
pub type RNGEN_R = crate::BitReader;
///Field `RNGEN` writer - RNG clock enable
pub type RNGEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PKAEN` reader - PKA clock enable
pub type PKAEN_R = crate::BitReader;
///Field `PKAEN` writer - PKA clock enable
pub type PKAEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SAESEN` reader - SAES clock enable
pub type SAESEN_R = crate::BitReader;
///Field `SAESEN` writer - SAES clock enable
pub type SAESEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CCBEN` reader - CCB clock enable
pub type CCBEN_R = crate::BitReader;
///Field `CCBEN` writer - CCB clock enable
pub type CCBEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ADC3EN` reader - ADC3 clock enable
pub type ADC3EN_R = crate::BitReader;
///Field `ADC3EN` writer - ADC3 clock enable
pub type ADC3EN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - GPIOA clock enable
    #[inline(always)]
    pub fn gpioaen(&self) -> GPIOAEN_R {
        GPIOAEN_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - GPIOB clock enable
    #[inline(always)]
    pub fn gpioben(&self) -> GPIOBEN_R {
        GPIOBEN_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - GPIOC clock enable
    #[inline(always)]
    pub fn gpiocen(&self) -> GPIOCEN_R {
        GPIOCEN_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - GPIOD clock enable
    #[inline(always)]
    pub fn gpioden(&self) -> GPIODEN_R {
        GPIODEN_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - GPIOE clock enable
    #[inline(always)]
    pub fn gpioeen(&self) -> GPIOEEN_R {
        GPIOEEN_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - GPIOF clock enable
    #[inline(always)]
    pub fn gpiofen(&self) -> GPIOFEN_R {
        GPIOFEN_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - GPIOG clock enable
    #[inline(always)]
    pub fn gpiogen(&self) -> GPIOGEN_R {
        GPIOGEN_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - GPIOH clock enable
    #[inline(always)]
    pub fn gpiohen(&self) -> GPIOHEN_R {
        GPIOHEN_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 10 - ADC1 and ADC2 clock enable
    #[inline(always)]
    pub fn adcen(&self) -> ADCEN_R {
        ADCEN_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 11 - DAC clock enable
    #[inline(always)]
    pub fn dac1en(&self) -> DAC1EN_R {
        DAC1EN_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 16 - AES clock enable
    #[inline(always)]
    pub fn aesen(&self) -> AESEN_R {
        AESEN_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bit 17 - HASH clock enable
    #[inline(always)]
    pub fn hashen(&self) -> HASHEN_R {
        HASHEN_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 18 - RNG clock enable
    #[inline(always)]
    pub fn rngen(&self) -> RNGEN_R {
        RNGEN_R::new(((self.bits >> 18) & 1) != 0)
    }
    ///Bit 19 - PKA clock enable
    #[inline(always)]
    pub fn pkaen(&self) -> PKAEN_R {
        PKAEN_R::new(((self.bits >> 19) & 1) != 0)
    }
    ///Bit 20 - SAES clock enable
    #[inline(always)]
    pub fn saesen(&self) -> SAESEN_R {
        SAESEN_R::new(((self.bits >> 20) & 1) != 0)
    }
    ///Bit 21 - CCB clock enable
    #[inline(always)]
    pub fn ccben(&self) -> CCBEN_R {
        CCBEN_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 24 - ADC3 clock enable
    #[inline(always)]
    pub fn adc3en(&self) -> ADC3EN_R {
        ADC3EN_R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("AHB2ENR")
            .field("gpioaen", &self.gpioaen())
            .field("gpioben", &self.gpioben())
            .field("gpiocen", &self.gpiocen())
            .field("gpioden", &self.gpioden())
            .field("gpioeen", &self.gpioeen())
            .field("gpiofen", &self.gpiofen())
            .field("gpiogen", &self.gpiogen())
            .field("gpiohen", &self.gpiohen())
            .field("adcen", &self.adcen())
            .field("dac1en", &self.dac1en())
            .field("aesen", &self.aesen())
            .field("hashen", &self.hashen())
            .field("rngen", &self.rngen())
            .field("pkaen", &self.pkaen())
            .field("saesen", &self.saesen())
            .field("ccben", &self.ccben())
            .field("adc3en", &self.adc3en())
            .finish()
    }
}
impl W {
    ///Bit 0 - GPIOA clock enable
    #[inline(always)]
    pub fn gpioaen(&mut self) -> GPIOAEN_W<'_, AHB2ENRrs> {
        GPIOAEN_W::new(self, 0)
    }
    ///Bit 1 - GPIOB clock enable
    #[inline(always)]
    pub fn gpioben(&mut self) -> GPIOBEN_W<'_, AHB2ENRrs> {
        GPIOBEN_W::new(self, 1)
    }
    ///Bit 2 - GPIOC clock enable
    #[inline(always)]
    pub fn gpiocen(&mut self) -> GPIOCEN_W<'_, AHB2ENRrs> {
        GPIOCEN_W::new(self, 2)
    }
    ///Bit 3 - GPIOD clock enable
    #[inline(always)]
    pub fn gpioden(&mut self) -> GPIODEN_W<'_, AHB2ENRrs> {
        GPIODEN_W::new(self, 3)
    }
    ///Bit 4 - GPIOE clock enable
    #[inline(always)]
    pub fn gpioeen(&mut self) -> GPIOEEN_W<'_, AHB2ENRrs> {
        GPIOEEN_W::new(self, 4)
    }
    ///Bit 5 - GPIOF clock enable
    #[inline(always)]
    pub fn gpiofen(&mut self) -> GPIOFEN_W<'_, AHB2ENRrs> {
        GPIOFEN_W::new(self, 5)
    }
    ///Bit 6 - GPIOG clock enable
    #[inline(always)]
    pub fn gpiogen(&mut self) -> GPIOGEN_W<'_, AHB2ENRrs> {
        GPIOGEN_W::new(self, 6)
    }
    ///Bit 7 - GPIOH clock enable
    #[inline(always)]
    pub fn gpiohen(&mut self) -> GPIOHEN_W<'_, AHB2ENRrs> {
        GPIOHEN_W::new(self, 7)
    }
    ///Bit 10 - ADC1 and ADC2 clock enable
    #[inline(always)]
    pub fn adcen(&mut self) -> ADCEN_W<'_, AHB2ENRrs> {
        ADCEN_W::new(self, 10)
    }
    ///Bit 11 - DAC clock enable
    #[inline(always)]
    pub fn dac1en(&mut self) -> DAC1EN_W<'_, AHB2ENRrs> {
        DAC1EN_W::new(self, 11)
    }
    ///Bit 16 - AES clock enable
    #[inline(always)]
    pub fn aesen(&mut self) -> AESEN_W<'_, AHB2ENRrs> {
        AESEN_W::new(self, 16)
    }
    ///Bit 17 - HASH clock enable
    #[inline(always)]
    pub fn hashen(&mut self) -> HASHEN_W<'_, AHB2ENRrs> {
        HASHEN_W::new(self, 17)
    }
    ///Bit 18 - RNG clock enable
    #[inline(always)]
    pub fn rngen(&mut self) -> RNGEN_W<'_, AHB2ENRrs> {
        RNGEN_W::new(self, 18)
    }
    ///Bit 19 - PKA clock enable
    #[inline(always)]
    pub fn pkaen(&mut self) -> PKAEN_W<'_, AHB2ENRrs> {
        PKAEN_W::new(self, 19)
    }
    ///Bit 20 - SAES clock enable
    #[inline(always)]
    pub fn saesen(&mut self) -> SAESEN_W<'_, AHB2ENRrs> {
        SAESEN_W::new(self, 20)
    }
    ///Bit 21 - CCB clock enable
    #[inline(always)]
    pub fn ccben(&mut self) -> CCBEN_W<'_, AHB2ENRrs> {
        CCBEN_W::new(self, 21)
    }
    ///Bit 24 - ADC3 clock enable
    #[inline(always)]
    pub fn adc3en(&mut self) -> ADC3EN_W<'_, AHB2ENRrs> {
        ADC3EN_W::new(self, 24)
    }
}
/**RCC AHB2 peripheral clock register

You can [`read`](crate::Reg::read) this register and get [`ahb2enr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb2enr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RCC:AHB2ENR)*/
pub struct AHB2ENRrs;
impl crate::RegisterSpec for AHB2ENRrs {
    type Ux = u32;
}
///`read()` method returns [`ahb2enr::R`](R) reader structure
impl crate::Readable for AHB2ENRrs {}
///`write(|w| ..)` method takes [`ahb2enr::W`](W) writer structure
impl crate::Writable for AHB2ENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets AHB2ENR to value 0
impl crate::Resettable for AHB2ENRrs {}
