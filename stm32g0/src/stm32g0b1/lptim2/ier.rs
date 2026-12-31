///Register `IER` reader
pub type R = crate::R<IERrs>;
///Register `IER` writer
pub type W = crate::W<IERrs>;
///Autoreload match Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::ARRMIE;
///Field `ARRMIE` reader - Autoreload match Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::ARRMIE_R;
///Field `ARRMIE` writer - Autoreload match Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::ARRMIE_W;
///Autoreload register update OK Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::ARROKIE;
///Field `ARROKIE` reader - Autoreload register update OK Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::ARROKIE_R;
///Field `ARROKIE` writer - Autoreload register update OK Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::ARROKIE_W;
///Compare match Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::CMPMIE;
///Field `CMPMIE` reader - Compare match Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::CMPMIE_R;
///Field `CMPMIE` writer - Compare match Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::CMPMIE_W;
///Compare register update OK Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::CMPOKIE;
///Field `CMPOKIE` reader - Compare register update OK Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::CMPOKIE_R;
///Field `CMPOKIE` writer - Compare register update OK Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::CMPOKIE_W;
///External trigger valid edge Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::EXTTRIGIE;
///Field `EXTTRIGIE` reader - External trigger valid edge Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::EXTTRIGIE_R;
///Field `EXTTRIGIE` writer - External trigger valid edge Interrupt Enable
pub use crate::stm32g0b1::lptim1::ier::EXTTRIGIE_W;
impl R {
    ///Bit 0 - Compare match Interrupt Enable
    #[inline(always)]
    pub fn cmpmie(&self) -> CMPMIE_R {
        CMPMIE_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Autoreload match Interrupt Enable
    #[inline(always)]
    pub fn arrmie(&self) -> ARRMIE_R {
        ARRMIE_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - External trigger valid edge Interrupt Enable
    #[inline(always)]
    pub fn exttrigie(&self) -> EXTTRIGIE_R {
        EXTTRIGIE_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Compare register update OK Interrupt Enable
    #[inline(always)]
    pub fn cmpokie(&self) -> CMPOKIE_R {
        CMPOKIE_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Autoreload register update OK Interrupt Enable
    #[inline(always)]
    pub fn arrokie(&self) -> ARROKIE_R {
        ARROKIE_R::new(((self.bits >> 4) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IER")
            .field("cmpmie", &self.cmpmie())
            .field("arrmie", &self.arrmie())
            .field("exttrigie", &self.exttrigie())
            .field("cmpokie", &self.cmpokie())
            .field("arrokie", &self.arrokie())
            .finish()
    }
}
impl W {
    ///Bit 0 - Compare match Interrupt Enable
    #[inline(always)]
    pub fn cmpmie(&mut self) -> CMPMIE_W<'_, IERrs> {
        CMPMIE_W::new(self, 0)
    }
    ///Bit 1 - Autoreload match Interrupt Enable
    #[inline(always)]
    pub fn arrmie(&mut self) -> ARRMIE_W<'_, IERrs> {
        ARRMIE_W::new(self, 1)
    }
    ///Bit 2 - External trigger valid edge Interrupt Enable
    #[inline(always)]
    pub fn exttrigie(&mut self) -> EXTTRIGIE_W<'_, IERrs> {
        EXTTRIGIE_W::new(self, 2)
    }
    ///Bit 3 - Compare register update OK Interrupt Enable
    #[inline(always)]
    pub fn cmpokie(&mut self) -> CMPOKIE_W<'_, IERrs> {
        CMPOKIE_W::new(self, 3)
    }
    ///Bit 4 - Autoreload register update OK Interrupt Enable
    #[inline(always)]
    pub fn arrokie(&mut self) -> ARROKIE_W<'_, IERrs> {
        ARROKIE_W::new(self, 4)
    }
}
/**Interrupt Enable Register

You can [`read`](crate::Reg::read) this register and get [`ier::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ier::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0B1.html#LPTIM2:IER)*/
pub struct IERrs;
impl crate::RegisterSpec for IERrs {
    type Ux = u32;
}
///`read()` method returns [`ier::R`](R) reader structure
impl crate::Readable for IERrs {}
///`write(|w| ..)` method takes [`ier::W`](W) writer structure
impl crate::Writable for IERrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets IER to value 0
impl crate::Resettable for IERrs {}
