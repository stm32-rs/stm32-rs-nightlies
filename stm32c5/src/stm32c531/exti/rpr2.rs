///Register `RPR2` reader
pub type R = crate::R<RPR2rs>;
///Register `RPR2` writer
pub type W = crate::W<RPR2rs>;
///Field `RPIF34` reader - configurable event inputs 34 rising edge pending bit
pub type RPIF34_R = crate::BitReader;
///Field `RPIF34` writer - configurable event inputs 34 rising edge pending bit
pub type RPIF34_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RPIF36` reader - configurable event inputs 36 rising edge pending bit
pub type RPIF36_R = crate::BitReader;
///Field `RPIF36` writer - configurable event inputs 36 rising edge pending bit
pub type RPIF36_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 2 - configurable event inputs 34 rising edge pending bit
    #[inline(always)]
    pub fn rpif34(&self) -> RPIF34_R {
        RPIF34_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 4 - configurable event inputs 36 rising edge pending bit
    #[inline(always)]
    pub fn rpif36(&self) -> RPIF36_R {
        RPIF36_R::new(((self.bits >> 4) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RPR2")
            .field("rpif34", &self.rpif34())
            .field("rpif36", &self.rpif36())
            .finish()
    }
}
impl W {
    ///Bit 2 - configurable event inputs 34 rising edge pending bit
    #[inline(always)]
    pub fn rpif34(&mut self) -> RPIF34_W<'_, RPR2rs> {
        RPIF34_W::new(self, 2)
    }
    ///Bit 4 - configurable event inputs 36 rising edge pending bit
    #[inline(always)]
    pub fn rpif36(&mut self) -> RPIF36_W<'_, RPR2rs> {
        RPIF36_W::new(self, 4)
    }
}
/**EXTI rising edge pending register 2

You can [`read`](crate::Reg::read) this register and get [`rpr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rpr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#EXTI:RPR2)*/
pub struct RPR2rs;
impl crate::RegisterSpec for RPR2rs {
    type Ux = u32;
}
///`read()` method returns [`rpr2::R`](R) reader structure
impl crate::Readable for RPR2rs {}
///`write(|w| ..)` method takes [`rpr2::W`](W) writer structure
impl crate::Writable for RPR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets RPR2 to value 0
impl crate::Resettable for RPR2rs {}
