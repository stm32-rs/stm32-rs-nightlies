///Register `APB1HENR` reader
pub type R = crate::R<APB1HENRrs>;
///Register `APB1HENR` writer
pub type W = crate::W<APB1HENRrs>;
///Field `COMPEN` reader - COMP clock enable
pub type COMPEN_R = crate::BitReader;
///Field `COMPEN` writer - COMP clock enable
pub type COMPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `FDCANEN` reader - FDCAN1 and FDCAN2 clock enable
pub type FDCANEN_R = crate::BitReader;
///Field `FDCANEN` writer - FDCAN1 and FDCAN2 clock enable
pub type FDCANEN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 3 - COMP clock enable
    #[inline(always)]
    pub fn compen(&self) -> COMPEN_R {
        COMPEN_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 9 - FDCAN1 and FDCAN2 clock enable
    #[inline(always)]
    pub fn fdcanen(&self) -> FDCANEN_R {
        FDCANEN_R::new(((self.bits >> 9) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("APB1HENR")
            .field("compen", &self.compen())
            .field("fdcanen", &self.fdcanen())
            .finish()
    }
}
impl W {
    ///Bit 3 - COMP clock enable
    #[inline(always)]
    pub fn compen(&mut self) -> COMPEN_W<'_, APB1HENRrs> {
        COMPEN_W::new(self, 3)
    }
    ///Bit 9 - FDCAN1 and FDCAN2 clock enable
    #[inline(always)]
    pub fn fdcanen(&mut self) -> FDCANEN_W<'_, APB1HENRrs> {
        FDCANEN_W::new(self, 9)
    }
}
/**RCC APB1 peripheral clock register

You can [`read`](crate::Reg::read) this register and get [`apb1henr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb1henr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#RCC:APB1HENR)*/
pub struct APB1HENRrs;
impl crate::RegisterSpec for APB1HENRrs {
    type Ux = u32;
}
///`read()` method returns [`apb1henr::R`](R) reader structure
impl crate::Readable for APB1HENRrs {}
///`write(|w| ..)` method takes [`apb1henr::W`](W) writer structure
impl crate::Writable for APB1HENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets APB1HENR to value 0
impl crate::Resettable for APB1HENRrs {}
