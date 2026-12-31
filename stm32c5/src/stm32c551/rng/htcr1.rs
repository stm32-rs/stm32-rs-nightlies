///Register `HTCR1` reader
pub type R = crate::R<HTCR1rs>;
///Register `HTCR1` writer
pub type W = crate::W<HTCR1rs>;
///Field `HTCFG` reader - health test configuration
pub type HTCFG_R = crate::FieldReader<u32>;
///Field `HTCFG` writer - health test configuration
pub type HTCFG_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    ///Bits 0:31 - health test configuration
    #[inline(always)]
    pub fn htcfg(&self) -> HTCFG_R {
        HTCFG_R::new(self.bits)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("HTCR1")
            .field("htcfg", &self.htcfg())
            .finish()
    }
}
impl W {
    ///Bits 0:31 - health test configuration
    #[inline(always)]
    pub fn htcfg(&mut self) -> HTCFG_W<'_, HTCR1rs> {
        HTCFG_W::new(self, 0)
    }
}
/**RNG health test control register 1

You can [`read`](crate::Reg::read) this register and get [`htcr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`htcr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C551.html#RNG:HTCR1)*/
pub struct HTCR1rs;
impl crate::RegisterSpec for HTCR1rs {
    type Ux = u32;
}
///`read()` method returns [`htcr1::R`](R) reader structure
impl crate::Readable for HTCR1rs {}
///`write(|w| ..)` method takes [`htcr1::W`](W) writer structure
impl crate::Writable for HTCR1rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets HTCR1 to value 0x0003_ffff
impl crate::Resettable for HTCR1rs {
    const RESET_VALUE: u32 = 0x0003_ffff;
}
