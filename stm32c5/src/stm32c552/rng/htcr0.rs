///Register `HTCR0` reader
pub type R = crate::R<HTCR0rs>;
///Register `HTCR0` writer
pub type W = crate::W<HTCR0rs>;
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
        f.debug_struct("HTCR0")
            .field("htcfg", &self.htcfg())
            .finish()
    }
}
impl W {
    ///Bits 0:31 - health test configuration
    #[inline(always)]
    pub fn htcfg(&mut self) -> HTCFG_W<'_, HTCR0rs> {
        HTCFG_W::new(self, 0)
    }
}
/**RNG health test control register 0

You can [`read`](crate::Reg::read) this register and get [`htcr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`htcr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C552.html#RNG:HTCR0)*/
pub struct HTCR0rs;
impl crate::RegisterSpec for HTCR0rs {
    type Ux = u32;
}
///`read()` method returns [`htcr0::R`](R) reader structure
impl crate::Readable for HTCR0rs {}
///`write(|w| ..)` method takes [`htcr0::W`](W) writer structure
impl crate::Writable for HTCR0rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets HTCR0 to value 0x72ac
impl crate::Resettable for HTCR0rs {
    const RESET_VALUE: u32 = 0x72ac;
}
