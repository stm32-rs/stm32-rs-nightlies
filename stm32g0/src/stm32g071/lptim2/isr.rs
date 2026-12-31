///Register `ISR` reader
pub type R = crate::R<ISRrs>;
///Autoreload match
pub use crate::stm32g071::lptim1::isr::ARRMR;
///Field `ARRM` reader - Autoreload match
pub use crate::stm32g071::lptim1::isr::ARRM_R;
///Autoreload register update OK
pub use crate::stm32g071::lptim1::isr::ARROKR;
///Field `ARROK` reader - Autoreload register update OK
pub use crate::stm32g071::lptim1::isr::ARROK_R;
///Compare match
pub use crate::stm32g071::lptim1::isr::CMPMR;
///Field `CMPM` reader - Compare match
pub use crate::stm32g071::lptim1::isr::CMPM_R;
///Compare register update OK
pub use crate::stm32g071::lptim1::isr::CMPOKR;
///Field `CMPOK` reader - Compare register update OK
pub use crate::stm32g071::lptim1::isr::CMPOK_R;
///External trigger edge event
pub use crate::stm32g071::lptim1::isr::EXTTRIGR;
///Field `EXTTRIG` reader - External trigger edge event
pub use crate::stm32g071::lptim1::isr::EXTTRIG_R;
impl R {
    ///Bit 0 - Compare match
    #[inline(always)]
    pub fn cmpm(&self) -> CMPM_R {
        CMPM_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Autoreload match
    #[inline(always)]
    pub fn arrm(&self) -> ARRM_R {
        ARRM_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - External trigger edge event
    #[inline(always)]
    pub fn exttrig(&self) -> EXTTRIG_R {
        EXTTRIG_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Compare register update OK
    #[inline(always)]
    pub fn cmpok(&self) -> CMPOK_R {
        CMPOK_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Autoreload register update OK
    #[inline(always)]
    pub fn arrok(&self) -> ARROK_R {
        ARROK_R::new(((self.bits >> 4) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ISR")
            .field("arrok", &self.arrok())
            .field("cmpok", &self.cmpok())
            .field("exttrig", &self.exttrig())
            .field("arrm", &self.arrm())
            .field("cmpm", &self.cmpm())
            .finish()
    }
}
/**Interrupt and Status Register

You can [`read`](crate::Reg::read) this register and get [`isr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G071.html#LPTIM2:ISR)*/
pub struct ISRrs;
impl crate::RegisterSpec for ISRrs {
    type Ux = u32;
}
///`read()` method returns [`isr::R`](R) reader structure
impl crate::Readable for ISRrs {}
///`reset()` method sets ISR to value 0
impl crate::Resettable for ISRrs {}
