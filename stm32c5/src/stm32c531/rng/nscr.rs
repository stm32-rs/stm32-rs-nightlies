///Register `NSCR` reader
pub type R = crate::R<NSCRrs>;
///Register `NSCR` writer
pub type W = crate::W<NSCRrs>;
///Field `EN_OSC1` reader - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 1.
pub type EN_OSC1_R = crate::FieldReader;
///Field `EN_OSC1` writer - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 1.
pub type EN_OSC1_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `EN_OSC2` reader - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 2.
pub type EN_OSC2_R = crate::FieldReader;
///Field `EN_OSC2` writer - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 2.
pub type EN_OSC2_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `EN_OSC3` reader - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 3.
pub type EN_OSC3_R = crate::FieldReader;
///Field `EN_OSC3` writer - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 3.
pub type EN_OSC3_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    ///Bits 0:2 - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 1.
    #[inline(always)]
    pub fn en_osc1(&self) -> EN_OSC1_R {
        EN_OSC1_R::new((self.bits & 7) as u8)
    }
    ///Bits 3:5 - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 2.
    #[inline(always)]
    pub fn en_osc2(&self) -> EN_OSC2_R {
        EN_OSC2_R::new(((self.bits >> 3) & 7) as u8)
    }
    ///Bits 6:8 - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 3.
    #[inline(always)]
    pub fn en_osc3(&self) -> EN_OSC3_R {
        EN_OSC3_R::new(((self.bits >> 6) & 7) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NSCR")
            .field("en_osc1", &self.en_osc1())
            .field("en_osc2", &self.en_osc2())
            .field("en_osc3", &self.en_osc3())
            .finish()
    }
}
impl W {
    ///Bits 0:2 - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 1.
    #[inline(always)]
    pub fn en_osc1(&mut self) -> EN_OSC1_W<'_, NSCRrs> {
        EN_OSC1_W::new(self, 0)
    }
    ///Bits 3:5 - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 2.
    #[inline(always)]
    pub fn en_osc2(&mut self) -> EN_OSC2_W<'_, NSCRrs> {
        EN_OSC2_W::new(self, 3)
    }
    ///Bits 6:8 - When the RNG is enabled (RNGEN bit set), each bit of this bitfield enables one of the three inputs from the oscillator instance number 3.
    #[inline(always)]
    pub fn en_osc3(&mut self) -> EN_OSC3_W<'_, NSCRrs> {
        EN_OSC3_W::new(self, 6)
    }
}
/**RNG noise source control register

You can [`read`](crate::Reg::read) this register and get [`nscr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nscr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#RNG:NSCR)*/
pub struct NSCRrs;
impl crate::RegisterSpec for NSCRrs {
    type Ux = u32;
}
///`read()` method returns [`nscr::R`](R) reader structure
impl crate::Readable for NSCRrs {}
///`write(|w| ..)` method takes [`nscr::W`](W) writer structure
impl crate::Writable for NSCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets NSCR to value 0x01ff
impl crate::Resettable for NSCRrs {
    const RESET_VALUE: u32 = 0x01ff;
}
