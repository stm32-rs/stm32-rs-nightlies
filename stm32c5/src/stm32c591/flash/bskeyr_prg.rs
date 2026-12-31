///Register `BSKEYR_PRG` writer
pub type W = crate::W<BSKEYR_PRGrs>;
///Field `BSKEY` writer - Boundary Scan KEY
pub type BSKEY_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl core::fmt::Debug for crate::generic::Reg<BSKEYR_PRGrs> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    ///Bits 0:31 - Boundary Scan KEY
    #[inline(always)]
    pub fn bskey(&mut self) -> BSKEY_W<'_, BSKEYR_PRGrs> {
        BSKEY_W::new(self, 0)
    }
}
/**FLASH Boundary Scan key register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bskeyr_prg::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#FLASH:BSKEYR_PRG)*/
pub struct BSKEYR_PRGrs;
impl crate::RegisterSpec for BSKEYR_PRGrs {
    type Ux = u32;
}
///`write(|w| ..)` method takes [`bskeyr_prg::W`](W) writer structure
impl crate::Writable for BSKEYR_PRGrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets BSKEYR_PRG to value 0
impl crate::Resettable for BSKEYR_PRGrs {}
