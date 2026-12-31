///Register `MCR` reader
pub type R = crate::R<MCRrs>;
///Register `MCR` writer
pub type W = crate::W<MCRrs>;
///Field `MODE1` reader - DAC channel1 mode
pub type MODE1_R = crate::FieldReader;
///Field `MODE1` writer - DAC channel1 mode
pub type MODE1_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `DMADOUBLE1` reader - DAC channel1 DMA double data mode
pub type DMADOUBLE1_R = crate::BitReader;
///Field `DMADOUBLE1` writer - DAC channel1 DMA double data mode
pub type DMADOUBLE1_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SINFORMAT1` reader - Enable signed format for DAC channel1
pub type SINFORMAT1_R = crate::BitReader;
///Field `SINFORMAT1` writer - Enable signed format for DAC channel1
pub type SINFORMAT1_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HFSEL` reader - High frequency interface mode selection
pub type HFSEL_R = crate::FieldReader;
///Field `HFSEL` writer - High frequency interface mode selection
pub type HFSEL_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    ///Bits 0:2 - DAC channel1 mode
    #[inline(always)]
    pub fn mode1(&self) -> MODE1_R {
        MODE1_R::new((self.bits & 7) as u8)
    }
    ///Bit 8 - DAC channel1 DMA double data mode
    #[inline(always)]
    pub fn dmadouble1(&self) -> DMADOUBLE1_R {
        DMADOUBLE1_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - Enable signed format for DAC channel1
    #[inline(always)]
    pub fn sinformat1(&self) -> SINFORMAT1_R {
        SINFORMAT1_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bits 13:15 - High frequency interface mode selection
    #[inline(always)]
    pub fn hfsel(&self) -> HFSEL_R {
        HFSEL_R::new(((self.bits >> 13) & 7) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MCR")
            .field("mode1", &self.mode1())
            .field("dmadouble1", &self.dmadouble1())
            .field("sinformat1", &self.sinformat1())
            .field("hfsel", &self.hfsel())
            .finish()
    }
}
impl W {
    ///Bits 0:2 - DAC channel1 mode
    #[inline(always)]
    pub fn mode1(&mut self) -> MODE1_W<'_, MCRrs> {
        MODE1_W::new(self, 0)
    }
    ///Bit 8 - DAC channel1 DMA double data mode
    #[inline(always)]
    pub fn dmadouble1(&mut self) -> DMADOUBLE1_W<'_, MCRrs> {
        DMADOUBLE1_W::new(self, 8)
    }
    ///Bit 9 - Enable signed format for DAC channel1
    #[inline(always)]
    pub fn sinformat1(&mut self) -> SINFORMAT1_W<'_, MCRrs> {
        SINFORMAT1_W::new(self, 9)
    }
    ///Bits 13:15 - High frequency interface mode selection
    #[inline(always)]
    pub fn hfsel(&mut self) -> HFSEL_W<'_, MCRrs> {
        HFSEL_W::new(self, 13)
    }
}
/**DAC mode control register

You can [`read`](crate::Reg::read) this register and get [`mcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C552.html#DAC1:MCR)*/
pub struct MCRrs;
impl crate::RegisterSpec for MCRrs {
    type Ux = u32;
}
///`read()` method returns [`mcr::R`](R) reader structure
impl crate::Readable for MCRrs {}
///`write(|w| ..)` method takes [`mcr::W`](W) writer structure
impl crate::Writable for MCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets MCR to value 0
impl crate::Resettable for MCRrs {}
