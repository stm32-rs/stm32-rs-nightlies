///Register `RTSR2` reader
pub type R = crate::R<RTSR2rs>;
///Register `RTSR2` writer
pub type W = crate::W<RTSR2rs>;
///Field `RT34` reader - Rising trigger event configuration bit of configurable event input 34less thansup>(1)less than/sup>
pub type RT34_R = crate::BitReader;
///Field `RT34` writer - Rising trigger event configuration bit of configurable event input 34less thansup>(1)less than/sup>
pub type RT34_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RT36` reader - Rising trigger event configuration bit of configurable event input 36less thansup>(1)less than/sup>
pub type RT36_R = crate::BitReader;
///Field `RT36` writer - Rising trigger event configuration bit of configurable event input 36less thansup>(1)less than/sup>
pub type RT36_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 2 - Rising trigger event configuration bit of configurable event input 34less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn rt34(&self) -> RT34_R {
        RT34_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 4 - Rising trigger event configuration bit of configurable event input 36less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn rt36(&self) -> RT36_R {
        RT36_R::new(((self.bits >> 4) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RTSR2")
            .field("rt34", &self.rt34())
            .field("rt36", &self.rt36())
            .finish()
    }
}
impl W {
    ///Bit 2 - Rising trigger event configuration bit of configurable event input 34less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn rt34(&mut self) -> RT34_W<'_, RTSR2rs> {
        RT34_W::new(self, 2)
    }
    ///Bit 4 - Rising trigger event configuration bit of configurable event input 36less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn rt36(&mut self) -> RT36_W<'_, RTSR2rs> {
        RT36_W::new(self, 4)
    }
}
/**EXTI rising trigger selection register 2

You can [`read`](crate::Reg::read) this register and get [`rtsr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtsr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#EXTI:RTSR2)*/
pub struct RTSR2rs;
impl crate::RegisterSpec for RTSR2rs {
    type Ux = u32;
}
///`read()` method returns [`rtsr2::R`](R) reader structure
impl crate::Readable for RTSR2rs {}
///`write(|w| ..)` method takes [`rtsr2::W`](W) writer structure
impl crate::Writable for RTSR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets RTSR2 to value 0
impl crate::Resettable for RTSR2rs {}
