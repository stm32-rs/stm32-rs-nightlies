///Register `OPAMP_TCMR` reader
pub type R = crate::R<OPAMP_TCMRrs>;
///Register `OPAMP_TCMR` writer
pub type W = crate::W<OPAMP_TCMRrs>;
///Field `VMS_SEL` reader - OPAMP inverting input secondary selection
pub type VMS_SEL_R = crate::BitReader;
///Field `VMS_SEL` writer - OPAMP inverting input secondary selection
pub type VMS_SEL_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `VPS_SEL` reader - OPAMP noninverting input secondary selection.
pub type VPS_SEL_R = crate::FieldReader;
///Field `VPS_SEL` writer - OPAMP noninverting input secondary selection.
pub type VPS_SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `TIMCM_SEL` reader - Timer toggle signal selection for operational amplifier input control
pub type TIMCM_SEL_R = crate::FieldReader;
///Field `TIMCM_SEL` writer - Timer toggle signal selection for operational amplifier input control
pub type TIMCM_SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `PGAS_GAIN` reader - Operational amplifier programmable gain and PGA flavor secondary control
pub type PGAS_GAIN_R = crate::FieldReader;
///Field `PGAS_GAIN` writer - Operational amplifier programmable gain and PGA flavor secondary control
pub type PGAS_GAIN_W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
///Field `TIMPGA_SEL` reader - Timer toggle signal selection for programmable gain control
pub type TIMPGA_SEL_R = crate::FieldReader;
///Field `TIMPGA_SEL` writer - Timer toggle signal selection for programmable gain control
pub type TIMPGA_SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `LOCK` reader - OPAMP_TCMR register lock
pub type LOCK_R = crate::BitReader;
///Field `LOCK` writer - OPAMP_TCMR register lock
pub type LOCK_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - OPAMP inverting input secondary selection
    #[inline(always)]
    pub fn vms_sel(&self) -> VMS_SEL_R {
        VMS_SEL_R::new((self.bits & 1) != 0)
    }
    ///Bits 1:2 - OPAMP noninverting input secondary selection.
    #[inline(always)]
    pub fn vps_sel(&self) -> VPS_SEL_R {
        VPS_SEL_R::new(((self.bits >> 1) & 3) as u8)
    }
    ///Bits 3:5 - Timer toggle signal selection for operational amplifier input control
    #[inline(always)]
    pub fn timcm_sel(&self) -> TIMCM_SEL_R {
        TIMCM_SEL_R::new(((self.bits >> 3) & 7) as u8)
    }
    ///Bits 8:12 - Operational amplifier programmable gain and PGA flavor secondary control
    #[inline(always)]
    pub fn pgas_gain(&self) -> PGAS_GAIN_R {
        PGAS_GAIN_R::new(((self.bits >> 8) & 0x1f) as u8)
    }
    ///Bits 13:15 - Timer toggle signal selection for programmable gain control
    #[inline(always)]
    pub fn timpga_sel(&self) -> TIMPGA_SEL_R {
        TIMPGA_SEL_R::new(((self.bits >> 13) & 7) as u8)
    }
    ///Bit 31 - OPAMP_TCMR register lock
    #[inline(always)]
    pub fn lock(&self) -> LOCK_R {
        LOCK_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OPAMP_TCMR")
            .field("vms_sel", &self.vms_sel())
            .field("vps_sel", &self.vps_sel())
            .field("timcm_sel", &self.timcm_sel())
            .field("pgas_gain", &self.pgas_gain())
            .field("timpga_sel", &self.timpga_sel())
            .field("lock", &self.lock())
            .finish()
    }
}
impl W {
    ///Bit 0 - OPAMP inverting input secondary selection
    #[inline(always)]
    pub fn vms_sel(&mut self) -> VMS_SEL_W<'_, OPAMP_TCMRrs> {
        VMS_SEL_W::new(self, 0)
    }
    ///Bits 1:2 - OPAMP noninverting input secondary selection.
    #[inline(always)]
    pub fn vps_sel(&mut self) -> VPS_SEL_W<'_, OPAMP_TCMRrs> {
        VPS_SEL_W::new(self, 1)
    }
    ///Bits 3:5 - Timer toggle signal selection for operational amplifier input control
    #[inline(always)]
    pub fn timcm_sel(&mut self) -> TIMCM_SEL_W<'_, OPAMP_TCMRrs> {
        TIMCM_SEL_W::new(self, 3)
    }
    ///Bits 8:12 - Operational amplifier programmable gain and PGA flavor secondary control
    #[inline(always)]
    pub fn pgas_gain(&mut self) -> PGAS_GAIN_W<'_, OPAMP_TCMRrs> {
        PGAS_GAIN_W::new(self, 8)
    }
    ///Bits 13:15 - Timer toggle signal selection for programmable gain control
    #[inline(always)]
    pub fn timpga_sel(&mut self) -> TIMPGA_SEL_W<'_, OPAMP_TCMRrs> {
        TIMPGA_SEL_W::new(self, 13)
    }
    ///Bit 31 - OPAMP_TCMR register lock
    #[inline(always)]
    pub fn lock(&mut self) -> LOCK_W<'_, OPAMP_TCMRrs> {
        LOCK_W::new(self, 31)
    }
}
/**OPAMP timer-controlled mode register

You can [`read`](crate::Reg::read) this register and get [`opamp_tcmr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`opamp_tcmr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#OPAMP1:OPAMP_TCMR)*/
pub struct OPAMP_TCMRrs;
impl crate::RegisterSpec for OPAMP_TCMRrs {
    type Ux = u32;
}
///`read()` method returns [`opamp_tcmr::R`](R) reader structure
impl crate::Readable for OPAMP_TCMRrs {}
///`write(|w| ..)` method takes [`opamp_tcmr::W`](W) writer structure
impl crate::Writable for OPAMP_TCMRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets OPAMP_TCMR to value 0
impl crate::Resettable for OPAMP_TCMRrs {}
