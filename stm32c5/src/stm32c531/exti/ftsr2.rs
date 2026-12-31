///Register `FTSR2` reader
pub type R = crate::R<FTSR2rs>;
///Register `FTSR2` writer
pub type W = crate::W<FTSR2rs>;
///Field `FT34` reader - Falling trigger event configuration bit of configurable event input 34less thansup>(1)less than/sup>
pub type FT34_R = crate::BitReader;
///Field `FT34` writer - Falling trigger event configuration bit of configurable event input 34less thansup>(1)less than/sup>
pub type FT34_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `FT36` reader - Falling trigger event configuration bit of configurable event input 36less thansup>(1)less than/sup>
pub type FT36_R = crate::BitReader;
///Field `FT36` writer - Falling trigger event configuration bit of configurable event input 36less thansup>(1)less than/sup>
pub type FT36_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 2 - Falling trigger event configuration bit of configurable event input 34less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn ft34(&self) -> FT34_R {
        FT34_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 4 - Falling trigger event configuration bit of configurable event input 36less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn ft36(&self) -> FT36_R {
        FT36_R::new(((self.bits >> 4) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FTSR2")
            .field("ft34", &self.ft34())
            .field("ft36", &self.ft36())
            .finish()
    }
}
impl W {
    ///Bit 2 - Falling trigger event configuration bit of configurable event input 34less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn ft34(&mut self) -> FT34_W<'_, FTSR2rs> {
        FT34_W::new(self, 2)
    }
    ///Bit 4 - Falling trigger event configuration bit of configurable event input 36less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn ft36(&mut self) -> FT36_W<'_, FTSR2rs> {
        FT36_W::new(self, 4)
    }
}
/**EXTI falling trigger selection register 2

You can [`read`](crate::Reg::read) this register and get [`ftsr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ftsr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#EXTI:FTSR2)*/
pub struct FTSR2rs;
impl crate::RegisterSpec for FTSR2rs {
    type Ux = u32;
}
///`read()` method returns [`ftsr2::R`](R) reader structure
impl crate::Readable for FTSR2rs {}
///`write(|w| ..)` method takes [`ftsr2::W`](W) writer structure
impl crate::Writable for FTSR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets FTSR2 to value 0
impl crate::Resettable for FTSR2rs {}
