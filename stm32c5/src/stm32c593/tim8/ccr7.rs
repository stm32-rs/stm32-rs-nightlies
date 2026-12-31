///Register `CCR7` reader
pub type R = crate::R<CCR7rs>;
///Register `CCR7` writer
pub type W = crate::W<CCR7rs>;
///Field `CCR7` reader - Capture/compare 7 value
pub type CCR7_R = crate::FieldReader<u32>;
///Field `CCR7` writer - Capture/compare 7 value
pub type CCR7_W<'a, REG> = crate::FieldWriter<'a, REG, 20, u32>;
impl R {
    ///Bits 0:19 - Capture/compare 7 value
    #[inline(always)]
    pub fn ccr7(&self) -> CCR7_R {
        CCR7_R::new(self.bits & 0x000f_ffff)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCR7").field("ccr7", &self.ccr7()).finish()
    }
}
impl W {
    ///Bits 0:19 - Capture/compare 7 value
    #[inline(always)]
    pub fn ccr7(&mut self) -> CCR7_W<'_, CCR7rs> {
        CCR7_W::new(self, 0)
    }
}
/**TIM capture/compare register 7

You can [`read`](crate::Reg::read) this register and get [`ccr7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccr7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#TIM8:CCR7)*/
pub struct CCR7rs;
impl crate::RegisterSpec for CCR7rs {
    type Ux = u32;
}
///`read()` method returns [`ccr7::R`](R) reader structure
impl crate::Readable for CCR7rs {}
///`write(|w| ..)` method takes [`ccr7::W`](W) writer structure
impl crate::Writable for CCR7rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CCR7 to value 0
impl crate::Resettable for CCR7rs {}
