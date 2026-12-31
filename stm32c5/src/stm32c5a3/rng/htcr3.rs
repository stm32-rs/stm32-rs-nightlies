///Register `HTCR3` reader
pub type R = crate::R<HTCR3rs>;
///Register `HTCR3` writer
pub type W = crate::W<HTCR3rs>;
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
        f.debug_struct("HTCR3")
            .field("htcfg", &self.htcfg())
            .finish()
    }
}
impl W {
    ///Bits 0:31 - health test configuration
    #[inline(always)]
    pub fn htcfg(&mut self) -> HTCFG_W<'_, HTCR3rs> {
        HTCFG_W::new(self, 0)
    }
}
/**RNG health test control register 3

You can [`read`](crate::Reg::read) this register and get [`htcr3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`htcr3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#RNG:HTCR3)*/
pub struct HTCR3rs;
impl crate::RegisterSpec for HTCR3rs {
    type Ux = u32;
}
///`read()` method returns [`htcr3::R`](R) reader structure
impl crate::Readable for HTCR3rs {}
///`write(|w| ..)` method takes [`htcr3::W`](W) writer structure
impl crate::Writable for HTCR3rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets HTCR3 to value 0x0003_ffff
impl crate::Resettable for HTCR3rs {
    const RESET_VALUE: u32 = 0x0003_ffff;
}
