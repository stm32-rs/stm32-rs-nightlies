///Register `FPR2` reader
pub type R = crate::R<FPR2rs>;
///Register `FPR2` writer
pub type W = crate::W<FPR2rs>;
///Field `FPIF34` reader - configurable event inputs x falling edge pending bit
pub type FPIF34_R = crate::BitReader;
///Field `FPIF34` writer - configurable event inputs x falling edge pending bit
pub type FPIF34_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `FPIF36` reader - configurable event inputs x falling edge pending bit
pub type FPIF36_R = crate::BitReader;
///Field `FPIF36` writer - configurable event inputs x falling edge pending bit
pub type FPIF36_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 2 - configurable event inputs x falling edge pending bit
    #[inline(always)]
    pub fn fpif34(&self) -> FPIF34_R {
        FPIF34_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 4 - configurable event inputs x falling edge pending bit
    #[inline(always)]
    pub fn fpif36(&self) -> FPIF36_R {
        FPIF36_R::new(((self.bits >> 4) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FPR2")
            .field("fpif34", &self.fpif34())
            .field("fpif36", &self.fpif36())
            .finish()
    }
}
impl W {
    ///Bit 2 - configurable event inputs x falling edge pending bit
    #[inline(always)]
    pub fn fpif34(&mut self) -> FPIF34_W<'_, FPR2rs> {
        FPIF34_W::new(self, 2)
    }
    ///Bit 4 - configurable event inputs x falling edge pending bit
    #[inline(always)]
    pub fn fpif36(&mut self) -> FPIF36_W<'_, FPR2rs> {
        FPIF36_W::new(self, 4)
    }
}
/**EXTI falling edge pending register 2

You can [`read`](crate::Reg::read) this register and get [`fpr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fpr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#EXTI:FPR2)*/
pub struct FPR2rs;
impl crate::RegisterSpec for FPR2rs {
    type Ux = u32;
}
///`read()` method returns [`fpr2::R`](R) reader structure
impl crate::Readable for FPR2rs {}
///`write(|w| ..)` method takes [`fpr2::W`](W) writer structure
impl crate::Writable for FPR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets FPR2 to value 0
impl crate::Resettable for FPR2rs {}
