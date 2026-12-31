///Register `SR` reader
pub type R = crate::R<SRrs>;
///Field `INITOK` reader - PKA initialization OK
pub type INITOK_R = crate::BitReader;
///Field `LMF` reader - Limited mode flag
pub type LMF_R = crate::BitReader;
///Field `CCEN` reader - Coupling and chaining mode enable
pub type CCEN_R = crate::BitReader;
///Field `RNGOKF` reader - RNG OK flag
pub type RNGOKF_R = crate::BitReader;
///Field `DATAOKF` reader - Data OK flag
pub type DATAOKF_R = crate::BitReader;
///Field `INCRERRF` reader - Increment error flag
pub type INCRERRF_R = crate::BitReader;
///Field `DATAZF` reader - Data 0-ed error flag
pub type DATAZF_R = crate::BitReader;
///Field `TRZERRF` reader - Trailing 0s error flag
pub type TRZERRF_R = crate::BitReader;
///Field `MDERRF` reader - Mode error flag
pub type MDERRF_R = crate::BitReader;
///Field `RNGERRF` reader - RNG error flag
pub type RNGERRF_R = crate::BitReader;
///Field `BUSY` reader - Busy flag
pub type BUSY_R = crate::BitReader;
///Field `PROCENDF` reader - PKA end of operation flag
pub type PROCENDF_R = crate::BitReader;
///Field `RAMERRF` reader - PKA RAM error flag
pub type RAMERRF_R = crate::BitReader;
///Field `ADDRERRF` reader - Address error flag
pub type ADDRERRF_R = crate::BitReader;
///Field `OPERRF` reader - Operation error flag
pub type OPERRF_R = crate::BitReader;
///Field `CMF` reader - Chaining mode flags
pub type CMF_R = crate::BitReader;
impl R {
    ///Bit 0 - PKA initialization OK
    #[inline(always)]
    pub fn initok(&self) -> INITOK_R {
        INITOK_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Limited mode flag
    #[inline(always)]
    pub fn lmf(&self) -> LMF_R {
        LMF_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Coupling and chaining mode enable
    #[inline(always)]
    pub fn ccen(&self) -> CCEN_R {
        CCEN_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 8 - RNG OK flag
    #[inline(always)]
    pub fn rngokf(&self) -> RNGOKF_R {
        RNGOKF_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - Data OK flag
    #[inline(always)]
    pub fn dataokf(&self) -> DATAOKF_R {
        DATAOKF_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 10 - Increment error flag
    #[inline(always)]
    pub fn increrrf(&self) -> INCRERRF_R {
        INCRERRF_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 11 - Data 0-ed error flag
    #[inline(always)]
    pub fn datazf(&self) -> DATAZF_R {
        DATAZF_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 12 - Trailing 0s error flag
    #[inline(always)]
    pub fn trzerrf(&self) -> TRZERRF_R {
        TRZERRF_R::new(((self.bits >> 12) & 1) != 0)
    }
    ///Bit 13 - Mode error flag
    #[inline(always)]
    pub fn mderrf(&self) -> MDERRF_R {
        MDERRF_R::new(((self.bits >> 13) & 1) != 0)
    }
    ///Bit 14 - RNG error flag
    #[inline(always)]
    pub fn rngerrf(&self) -> RNGERRF_R {
        RNGERRF_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 16 - Busy flag
    #[inline(always)]
    pub fn busy(&self) -> BUSY_R {
        BUSY_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bit 17 - PKA end of operation flag
    #[inline(always)]
    pub fn procendf(&self) -> PROCENDF_R {
        PROCENDF_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 19 - PKA RAM error flag
    #[inline(always)]
    pub fn ramerrf(&self) -> RAMERRF_R {
        RAMERRF_R::new(((self.bits >> 19) & 1) != 0)
    }
    ///Bit 20 - Address error flag
    #[inline(always)]
    pub fn addrerrf(&self) -> ADDRERRF_R {
        ADDRERRF_R::new(((self.bits >> 20) & 1) != 0)
    }
    ///Bit 21 - Operation error flag
    #[inline(always)]
    pub fn operrf(&self) -> OPERRF_R {
        OPERRF_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 22 - Chaining mode flags
    #[inline(always)]
    pub fn cmf(&self) -> CMF_R {
        CMF_R::new(((self.bits >> 22) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SR")
            .field("initok", &self.initok())
            .field("lmf", &self.lmf())
            .field("ccen", &self.ccen())
            .field("rngokf", &self.rngokf())
            .field("dataokf", &self.dataokf())
            .field("increrrf", &self.increrrf())
            .field("datazf", &self.datazf())
            .field("trzerrf", &self.trzerrf())
            .field("mderrf", &self.mderrf())
            .field("rngerrf", &self.rngerrf())
            .field("busy", &self.busy())
            .field("procendf", &self.procendf())
            .field("ramerrf", &self.ramerrf())
            .field("addrerrf", &self.addrerrf())
            .field("operrf", &self.operrf())
            .field("cmf", &self.cmf())
            .finish()
    }
}
/**PKA status register

You can [`read`](crate::Reg::read) this register and get [`sr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#PKA:SR)*/
pub struct SRrs;
impl crate::RegisterSpec for SRrs {
    type Ux = u32;
}
///`read()` method returns [`sr::R`](R) reader structure
impl crate::Readable for SRrs {}
///`reset()` method sets SR to value 0
impl crate::Resettable for SRrs {}
