///Register `HTCR2` reader
pub type R = crate::R<HTCR2rs>;
///Register `HTCR2` writer
pub type W = crate::W<HTCR2rs>;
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
        f.debug_struct("HTCR2")
            .field("htcfg", &self.htcfg())
            .finish()
    }
}
impl W {
    ///Bits 0:31 - health test configuration
    #[inline(always)]
    pub fn htcfg(&mut self) -> HTCFG_W<'_, HTCR2rs> {
        HTCFG_W::new(self, 0)
    }
}
/**RNG health test control register 2

You can [`read`](crate::Reg::read) this register and get [`htcr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`htcr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#RNG:HTCR2)*/
pub struct HTCR2rs;
impl crate::RegisterSpec for HTCR2rs {
    type Ux = u32;
}
///`read()` method returns [`htcr2::R`](R) reader structure
impl crate::Readable for HTCR2rs {}
///`write(|w| ..)` method takes [`htcr2::W`](W) writer structure
impl crate::Writable for HTCR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets HTCR2 to value 0x0003_ffff
impl crate::Resettable for HTCR2rs {
    const RESET_VALUE: u32 = 0x0003_ffff;
}
