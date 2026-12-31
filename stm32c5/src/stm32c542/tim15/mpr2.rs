///Register `MPR2` reader
pub type R = crate::R<MPR2rs>;
///Register `MPR2` writer
pub type W = crate::W<MPR2rs>;
///Field `DBK1` reader - Delayed 1 Break duration
pub type DBK1_R = crate::FieldReader;
///Field `DBK1` writer - Delayed 1 Break duration
pub type DBK1_W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
///Field `DBK2` reader - Delayed 2 Break duration
pub type DBK2_R = crate::FieldReader;
///Field `DBK2` writer - Delayed 2 Break duration
pub type DBK2_W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    ///Bits 0:7 - Delayed 1 Break duration
    #[inline(always)]
    pub fn dbk1(&self) -> DBK1_R {
        DBK1_R::new((self.bits & 0xff) as u8)
    }
    ///Bits 16:23 - Delayed 2 Break duration
    #[inline(always)]
    pub fn dbk2(&self) -> DBK2_R {
        DBK2_R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MPR2")
            .field("dbk1", &self.dbk1())
            .field("dbk2", &self.dbk2())
            .finish()
    }
}
impl W {
    ///Bits 0:7 - Delayed 1 Break duration
    #[inline(always)]
    pub fn dbk1(&mut self) -> DBK1_W<'_, MPR2rs> {
        DBK1_W::new(self, 0)
    }
    ///Bits 16:23 - Delayed 2 Break duration
    #[inline(always)]
    pub fn dbk2(&mut self) -> DBK2_W<'_, MPR2rs> {
        DBK2_W::new(self, 16)
    }
}
/**TIM multilevel protection register 2

You can [`read`](crate::Reg::read) this register and get [`mpr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mpr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#TIM15:MPR2)*/
pub struct MPR2rs;
impl crate::RegisterSpec for MPR2rs {
    type Ux = u32;
}
///`read()` method returns [`mpr2::R`](R) reader structure
impl crate::Readable for MPR2rs {}
///`write(|w| ..)` method takes [`mpr2::W`](W) writer structure
impl crate::Writable for MPR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets MPR2 to value 0
impl crate::Resettable for MPR2rs {}
