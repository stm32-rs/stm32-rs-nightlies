///Register `APB1HLPENR` reader
pub type R = crate::R<APB1HLPENRrs>;
///Register `APB1HLPENR` writer
pub type W = crate::W<APB1HLPENRrs>;
///Field `COMPLPEN` reader - COMP clock enable during Sleep mode
pub type COMPLPEN_R = crate::BitReader;
///Field `COMPLPEN` writer - COMP clock enable during Sleep mode
pub type COMPLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `FDCANLPEN` reader - FDCAN1 and FDCAN2 clock enable during Sleep mode
pub type FDCANLPEN_R = crate::BitReader;
///Field `FDCANLPEN` writer - FDCAN1 and FDCAN2 clock enable during Sleep mode
pub type FDCANLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 3 - COMP clock enable during Sleep mode
    #[inline(always)]
    pub fn complpen(&self) -> COMPLPEN_R {
        COMPLPEN_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 9 - FDCAN1 and FDCAN2 clock enable during Sleep mode
    #[inline(always)]
    pub fn fdcanlpen(&self) -> FDCANLPEN_R {
        FDCANLPEN_R::new(((self.bits >> 9) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("APB1HLPENR")
            .field("complpen", &self.complpen())
            .field("fdcanlpen", &self.fdcanlpen())
            .finish()
    }
}
impl W {
    ///Bit 3 - COMP clock enable during Sleep mode
    #[inline(always)]
    pub fn complpen(&mut self) -> COMPLPEN_W<'_, APB1HLPENRrs> {
        COMPLPEN_W::new(self, 3)
    }
    ///Bit 9 - FDCAN1 and FDCAN2 clock enable during Sleep mode
    #[inline(always)]
    pub fn fdcanlpen(&mut self) -> FDCANLPEN_W<'_, APB1HLPENRrs> {
        FDCANLPEN_W::new(self, 9)
    }
}
/**RCC APB1 sleep clock register

You can [`read`](crate::Reg::read) this register and get [`apb1hlpenr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb1hlpenr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#RCC:APB1HLPENR)*/
pub struct APB1HLPENRrs;
impl crate::RegisterSpec for APB1HLPENRrs {
    type Ux = u32;
}
///`read()` method returns [`apb1hlpenr::R`](R) reader structure
impl crate::Readable for APB1HLPENRrs {}
///`write(|w| ..)` method takes [`apb1hlpenr::W`](W) writer structure
impl crate::Writable for APB1HLPENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets APB1HLPENR to value 0x4000_0208
impl crate::Resettable for APB1HLPENRrs {
    const RESET_VALUE: u32 = 0x4000_0208;
}
