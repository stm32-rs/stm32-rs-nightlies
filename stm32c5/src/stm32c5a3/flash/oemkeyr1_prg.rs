///Register `OEMKEYR1_PRG` writer
pub type W = crate::W<OEMKEYR1_PRGrs>;
///Field `OEMKEY` writer - Least significants bytes of OEMKEY
pub type OEMKEY_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl core::fmt::Debug for crate::generic::Reg<OEMKEYR1_PRGrs> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    ///Bits 0:31 - Least significants bytes of OEMKEY
    #[inline(always)]
    pub fn oemkey(&mut self) -> OEMKEY_W<'_, OEMKEYR1_PRGrs> {
        OEMKEY_W::new(self, 0)
    }
}
/**FLASH OEM Key register 1

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`oemkeyr1_prg::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#FLASH:OEMKEYR1_PRG)*/
pub struct OEMKEYR1_PRGrs;
impl crate::RegisterSpec for OEMKEYR1_PRGrs {
    type Ux = u32;
}
///`write(|w| ..)` method takes [`oemkeyr1_prg::W`](W) writer structure
impl crate::Writable for OEMKEYR1_PRGrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets OEMKEYR1_PRG to value 0
impl crate::Resettable for OEMKEYR1_PRGrs {}
