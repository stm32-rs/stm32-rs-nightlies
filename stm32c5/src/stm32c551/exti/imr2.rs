///Register `IMR2` reader
pub type R = crate::R<IMR2rs>;
///Register `IMR2` writer
pub type W = crate::W<IMR2rs>;
///Field `IM32` reader - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
pub type IM32_R = crate::BitReader;
///Field `IM32` writer - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
pub type IM32_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `IM33` reader - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
pub type IM33_R = crate::BitReader;
///Field `IM33` writer - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
pub type IM33_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `IM34` reader - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
pub type IM34_R = crate::BitReader;
///Field `IM34` writer - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
pub type IM34_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn im32(&self) -> IM32_R {
        IM32_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn im33(&self) -> IM33_R {
        IM33_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn im34(&self) -> IM34_R {
        IM34_R::new(((self.bits >> 2) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IMR2")
            .field("im32", &self.im32())
            .field("im33", &self.im33())
            .field("im34", &self.im34())
            .finish()
    }
}
impl W {
    ///Bit 0 - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn im32(&mut self) -> IM32_W<'_, IMR2rs> {
        IM32_W::new(self, 0)
    }
    ///Bit 1 - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn im33(&mut self) -> IM33_W<'_, IMR2rs> {
        IM33_W::new(self, 1)
    }
    ///Bit 2 - CPU wakeup with interrupt mask on event input x less thansup>(1)less than/sup>
    #[inline(always)]
    pub fn im34(&mut self) -> IM34_W<'_, IMR2rs> {
        IM34_W::new(self, 2)
    }
}
/**EXTI CPU wakeup with interrupt mask register 2

You can [`read`](crate::Reg::read) this register and get [`imr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`imr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C551.html#EXTI:IMR2)*/
pub struct IMR2rs;
impl crate::RegisterSpec for IMR2rs {
    type Ux = u32;
}
///`read()` method returns [`imr2::R`](R) reader structure
impl crate::Readable for IMR2rs {}
///`write(|w| ..)` method takes [`imr2::W`](W) writer structure
impl crate::Writable for IMR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets IMR2 to value 0x07
impl crate::Resettable for IMR2rs {
    const RESET_VALUE: u32 = 0x07;
}
