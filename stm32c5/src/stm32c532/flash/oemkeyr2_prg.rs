///Register `OEMKEYR2_PRG` writer
pub type W = crate::W<OEMKEYR2_PRGrs>;
///Field `OEMKEY` writer - Mid-least significants bytes of OEMKEY
pub type OEMKEY_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl core::fmt::Debug for crate::generic::Reg<OEMKEYR2_PRGrs> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    ///Bits 0:31 - Mid-least significants bytes of OEMKEY
    #[inline(always)]
    pub fn oemkey(&mut self) -> OEMKEY_W<'_, OEMKEYR2_PRGrs> {
        OEMKEY_W::new(self, 0)
    }
}
/**FLASH OEM Key register 2

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`oemkeyr2_prg::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#FLASH:OEMKEYR2_PRG)*/
pub struct OEMKEYR2_PRGrs;
impl crate::RegisterSpec for OEMKEYR2_PRGrs {
    type Ux = u32;
}
///`write(|w| ..)` method takes [`oemkeyr2_prg::W`](W) writer structure
impl crate::Writable for OEMKEYR2_PRGrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets OEMKEYR2_PRG to value 0
impl crate::Resettable for OEMKEYR2_PRGrs {}
