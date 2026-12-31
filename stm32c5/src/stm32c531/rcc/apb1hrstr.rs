///Register `APB1HRSTR` reader
pub type R = crate::R<APB1HRSTRrs>;
///Register `APB1HRSTR` writer
pub type W = crate::W<APB1HRSTRrs>;
///Field `COMPRST` reader - COMP reset
pub type COMPRST_R = crate::BitReader;
///Field `COMPRST` writer - COMP reset
pub type COMPRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `FDCANRST` reader - FDCAN1 and FDCAN2 reset
pub type FDCANRST_R = crate::BitReader;
///Field `FDCANRST` writer - FDCAN1 and FDCAN2 reset
pub type FDCANRST_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 3 - COMP reset
    #[inline(always)]
    pub fn comprst(&self) -> COMPRST_R {
        COMPRST_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 9 - FDCAN1 and FDCAN2 reset
    #[inline(always)]
    pub fn fdcanrst(&self) -> FDCANRST_R {
        FDCANRST_R::new(((self.bits >> 9) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("APB1HRSTR")
            .field("comprst", &self.comprst())
            .field("fdcanrst", &self.fdcanrst())
            .finish()
    }
}
impl W {
    ///Bit 3 - COMP reset
    #[inline(always)]
    pub fn comprst(&mut self) -> COMPRST_W<'_, APB1HRSTRrs> {
        COMPRST_W::new(self, 3)
    }
    ///Bit 9 - FDCAN1 and FDCAN2 reset
    #[inline(always)]
    pub fn fdcanrst(&mut self) -> FDCANRST_W<'_, APB1HRSTRrs> {
        FDCANRST_W::new(self, 9)
    }
}
/**RCC APB1 peripheral high reset register

You can [`read`](crate::Reg::read) this register and get [`apb1hrstr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb1hrstr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#RCC:APB1HRSTR)*/
pub struct APB1HRSTRrs;
impl crate::RegisterSpec for APB1HRSTRrs {
    type Ux = u32;
}
///`read()` method returns [`apb1hrstr::R`](R) reader structure
impl crate::Readable for APB1HRSTRrs {}
///`write(|w| ..)` method takes [`apb1hrstr::W`](W) writer structure
impl crate::Writable for APB1HRSTRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets APB1HRSTR to value 0
impl crate::Resettable for APB1HRSTRrs {}
