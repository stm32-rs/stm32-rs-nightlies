///Register `SMPR2` reader
pub type R = crate::R<SMPR2rs>;
///Register `SMPR2` writer
pub type W = crate::W<SMPR2rs>;
///Field `SMP10` reader - Channel x sampling time selection (x=13 to 10)
pub type SMP10_R = crate::FieldReader;
///Field `SMP10` writer - Channel x sampling time selection (x=13 to 10)
pub type SMP10_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `SMP11` reader - Channel x sampling time selection (x=13 to 10)
pub type SMP11_R = crate::FieldReader;
///Field `SMP11` writer - Channel x sampling time selection (x=13 to 10)
pub type SMP11_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `SMP12` reader - Channel x sampling time selection (x=13 to 10)
pub type SMP12_R = crate::FieldReader;
///Field `SMP12` writer - Channel x sampling time selection (x=13 to 10)
pub type SMP12_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `SMP13` reader - Channel x sampling time selection (x=13 to 10)
pub type SMP13_R = crate::FieldReader;
///Field `SMP13` writer - Channel x sampling time selection (x=13 to 10)
pub type SMP13_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    ///Bits 0:2 - Channel x sampling time selection (x=13 to 10)
    #[inline(always)]
    pub fn smp10(&self) -> SMP10_R {
        SMP10_R::new((self.bits & 7) as u8)
    }
    ///Bits 3:5 - Channel x sampling time selection (x=13 to 10)
    #[inline(always)]
    pub fn smp11(&self) -> SMP11_R {
        SMP11_R::new(((self.bits >> 3) & 7) as u8)
    }
    ///Bits 6:8 - Channel x sampling time selection (x=13 to 10)
    #[inline(always)]
    pub fn smp12(&self) -> SMP12_R {
        SMP12_R::new(((self.bits >> 6) & 7) as u8)
    }
    ///Bits 9:11 - Channel x sampling time selection (x=13 to 10)
    #[inline(always)]
    pub fn smp13(&self) -> SMP13_R {
        SMP13_R::new(((self.bits >> 9) & 7) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SMPR2")
            .field("smp10", &self.smp10())
            .field("smp11", &self.smp11())
            .field("smp12", &self.smp12())
            .field("smp13", &self.smp13())
            .finish()
    }
}
impl W {
    ///Bits 0:2 - Channel x sampling time selection (x=13 to 10)
    #[inline(always)]
    pub fn smp10(&mut self) -> SMP10_W<'_, SMPR2rs> {
        SMP10_W::new(self, 0)
    }
    ///Bits 3:5 - Channel x sampling time selection (x=13 to 10)
    #[inline(always)]
    pub fn smp11(&mut self) -> SMP11_W<'_, SMPR2rs> {
        SMP11_W::new(self, 3)
    }
    ///Bits 6:8 - Channel x sampling time selection (x=13 to 10)
    #[inline(always)]
    pub fn smp12(&mut self) -> SMP12_W<'_, SMPR2rs> {
        SMP12_W::new(self, 6)
    }
    ///Bits 9:11 - Channel x sampling time selection (x=13 to 10)
    #[inline(always)]
    pub fn smp13(&mut self) -> SMP13_W<'_, SMPR2rs> {
        SMP13_W::new(self, 9)
    }
}
/**ADC sample time register 2

You can [`read`](crate::Reg::read) this register and get [`smpr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`smpr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#ADC1:SMPR2)*/
pub struct SMPR2rs;
impl crate::RegisterSpec for SMPR2rs {
    type Ux = u32;
}
///`read()` method returns [`smpr2::R`](R) reader structure
impl crate::Readable for SMPR2rs {}
///`write(|w| ..)` method takes [`smpr2::W`](W) writer structure
impl crate::Writable for SMPR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets SMPR2 to value 0
impl crate::Resettable for SMPR2rs {}
