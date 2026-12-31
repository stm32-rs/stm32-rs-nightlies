///Register `PMSR` reader
pub type R = crate::R<PMSRrs>;
///Field `STOPF` reader - Stop flag
pub type STOPF_R = crate::BitReader;
///Field `SBF` reader - System standby flag
pub type SBF_R = crate::BitReader;
impl R {
    ///Bit 5 - Stop flag
    #[inline(always)]
    pub fn stopf(&self) -> STOPF_R {
        STOPF_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - System standby flag
    #[inline(always)]
    pub fn sbf(&self) -> SBF_R {
        SBF_R::new(((self.bits >> 6) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PMSR")
            .field("stopf", &self.stopf())
            .field("sbf", &self.sbf())
            .finish()
    }
}
/**PWR status register

You can [`read`](crate::Reg::read) this register and get [`pmsr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#PWR:PMSR)*/
pub struct PMSRrs;
impl crate::RegisterSpec for PMSRrs {
    type Ux = u32;
}
///`read()` method returns [`pmsr::R`](R) reader structure
impl crate::Readable for PMSRrs {}
///`reset()` method sets PMSR to value 0
impl crate::Resettable for PMSRrs {}
