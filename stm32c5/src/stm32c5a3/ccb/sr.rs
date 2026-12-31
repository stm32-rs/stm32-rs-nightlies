///Register `SR` reader
pub type R = crate::R<SRrs>;
///Field `OPSTEP` reader - Operation step
pub type OPSTEP_R = crate::FieldReader;
///Field `OPERR` reader - Operation error
pub type OPERR_R = crate::FieldReader;
///Field `CCB_BUSY` reader - CCB busy
pub type CCB_BUSY_R = crate::BitReader;
///Field `TAMP_EVT0` reader - Tamper i flag
pub type TAMP_EVT0_R = crate::BitReader;
///Field `TAMP_EVT1` reader - Tamper i flag
pub type TAMP_EVT1_R = crate::BitReader;
///Field `TAMP_EVT2` reader - Tamper i flag
pub type TAMP_EVT2_R = crate::BitReader;
///Field `TAMP_EVT3` reader - Tamper i flag
pub type TAMP_EVT3_R = crate::BitReader;
///Field `TAMP_EVT4` reader - Tamper i flag
pub type TAMP_EVT4_R = crate::BitReader;
///Field `TAMP_EVT5` reader - Tamper i flag
pub type TAMP_EVT5_R = crate::BitReader;
impl R {
    ///Bits 0:4 - Operation step
    #[inline(always)]
    pub fn opstep(&self) -> OPSTEP_R {
        OPSTEP_R::new((self.bits & 0x1f) as u8)
    }
    ///Bits 8:13 - Operation error
    #[inline(always)]
    pub fn operr(&self) -> OPERR_R {
        OPERR_R::new(((self.bits >> 8) & 0x3f) as u8)
    }
    ///Bit 16 - CCB busy
    #[inline(always)]
    pub fn ccb_busy(&self) -> CCB_BUSY_R {
        CCB_BUSY_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bit 24 - Tamper i flag
    #[inline(always)]
    pub fn tamp_evt0(&self) -> TAMP_EVT0_R {
        TAMP_EVT0_R::new(((self.bits >> 24) & 1) != 0)
    }
    ///Bit 25 - Tamper i flag
    #[inline(always)]
    pub fn tamp_evt1(&self) -> TAMP_EVT1_R {
        TAMP_EVT1_R::new(((self.bits >> 25) & 1) != 0)
    }
    ///Bit 26 - Tamper i flag
    #[inline(always)]
    pub fn tamp_evt2(&self) -> TAMP_EVT2_R {
        TAMP_EVT2_R::new(((self.bits >> 26) & 1) != 0)
    }
    ///Bit 27 - Tamper i flag
    #[inline(always)]
    pub fn tamp_evt3(&self) -> TAMP_EVT3_R {
        TAMP_EVT3_R::new(((self.bits >> 27) & 1) != 0)
    }
    ///Bit 28 - Tamper i flag
    #[inline(always)]
    pub fn tamp_evt4(&self) -> TAMP_EVT4_R {
        TAMP_EVT4_R::new(((self.bits >> 28) & 1) != 0)
    }
    ///Bit 29 - Tamper i flag
    #[inline(always)]
    pub fn tamp_evt5(&self) -> TAMP_EVT5_R {
        TAMP_EVT5_R::new(((self.bits >> 29) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SR")
            .field("opstep", &self.opstep())
            .field("operr", &self.operr())
            .field("ccb_busy", &self.ccb_busy())
            .field("tamp_evt0", &self.tamp_evt0())
            .field("tamp_evt1", &self.tamp_evt1())
            .field("tamp_evt2", &self.tamp_evt2())
            .field("tamp_evt3", &self.tamp_evt3())
            .field("tamp_evt4", &self.tamp_evt4())
            .field("tamp_evt5", &self.tamp_evt5())
            .finish()
    }
}
/**CCB status register

You can [`read`](crate::Reg::read) this register and get [`sr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#CCB:SR)*/
pub struct SRrs;
impl crate::RegisterSpec for SRrs {
    type Ux = u32;
}
///`read()` method returns [`sr::R`](R) reader structure
impl crate::Readable for SRrs {}
///`reset()` method sets SR to value 0
impl crate::Resettable for SRrs {}
