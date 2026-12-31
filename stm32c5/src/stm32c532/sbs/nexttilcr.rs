///Register `NEXTTILCR` reader
pub type R = crate::R<NEXTTILCRrs>;
///Register `NEXTTILCR` writer
pub type W = crate::W<NEXTTILCRrs>;
///Field `NEXTTIL` reader - Next TIL control register
pub type NEXTTIL_R = crate::FieldReader;
///Field `NEXTTIL` writer - Next TIL control register
pub type NEXTTIL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    ///Bits 0:1 - Next TIL control register
    #[inline(always)]
    pub fn nexttil(&self) -> NEXTTIL_R {
        NEXTTIL_R::new((self.bits & 3) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NEXTTILCR")
            .field("nexttil", &self.nexttil())
            .finish()
    }
}
impl W {
    ///Bits 0:1 - Next TIL control register
    #[inline(always)]
    pub fn nexttil(&mut self) -> NEXTTIL_W<'_, NEXTTILCRrs> {
        NEXTTIL_W::new(self, 0)
    }
}
/**SBS next TIL control register

You can [`read`](crate::Reg::read) this register and get [`nexttilcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nexttilcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#SBS:NEXTTILCR)*/
pub struct NEXTTILCRrs;
impl crate::RegisterSpec for NEXTTILCRrs {
    type Ux = u32;
}
///`read()` method returns [`nexttilcr::R`](R) reader structure
impl crate::Readable for NEXTTILCRrs {}
///`write(|w| ..)` method takes [`nexttilcr::W`](W) writer structure
impl crate::Writable for NEXTTILCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets NEXTTILCR to value 0
impl crate::Resettable for NEXTTILCRrs {}
