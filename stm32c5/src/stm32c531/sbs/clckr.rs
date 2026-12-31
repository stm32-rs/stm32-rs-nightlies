///Register `CLCKR` reader
pub type R = crate::R<CLCKRrs>;
///Register `CLCKR` writer
pub type W = crate::W<CLCKRrs>;
///Field `LOCKVTOR` reader - VTOR register lock
pub type LOCKVTOR_R = crate::BitReader;
///Field `LOCKVTOR` writer - VTOR register lock
pub type LOCKVTOR_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LOCKMPU` reader - MPU register lock
pub type LOCKMPU_R = crate::BitReader;
///Field `LOCKMPU` writer - MPU register lock
pub type LOCKMPU_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - VTOR register lock
    #[inline(always)]
    pub fn lockvtor(&self) -> LOCKVTOR_R {
        LOCKVTOR_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - MPU register lock
    #[inline(always)]
    pub fn lockmpu(&self) -> LOCKMPU_R {
        LOCKMPU_R::new(((self.bits >> 1) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CLCKR")
            .field("lockvtor", &self.lockvtor())
            .field("lockmpu", &self.lockmpu())
            .finish()
    }
}
impl W {
    ///Bit 0 - VTOR register lock
    #[inline(always)]
    pub fn lockvtor(&mut self) -> LOCKVTOR_W<'_, CLCKRrs> {
        LOCKVTOR_W::new(self, 0)
    }
    ///Bit 1 - MPU register lock
    #[inline(always)]
    pub fn lockmpu(&mut self) -> LOCKMPU_W<'_, CLCKRrs> {
        LOCKMPU_W::new(self, 1)
    }
}
/**SBS CPU lock register

You can [`read`](crate::Reg::read) this register and get [`clckr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clckr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#SBS:CLCKR)*/
pub struct CLCKRrs;
impl crate::RegisterSpec for CLCKRrs {
    type Ux = u32;
}
///`read()` method returns [`clckr::R`](R) reader structure
impl crate::Readable for CLCKRrs {}
///`write(|w| ..)` method takes [`clckr::W`](W) writer structure
impl crate::Writable for CLCKRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CLCKR to value 0
impl crate::Resettable for CLCKRrs {}
