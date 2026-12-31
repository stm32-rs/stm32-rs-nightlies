///Register `OPAMP_CSR` reader
pub type R = crate::R<OPAMP_CSRrs>;
///Register `OPAMP_CSR` writer
pub type W = crate::W<OPAMP_CSRrs>;
///Field `OPAEN` reader - Operational amplifier enable
pub type OPAEN_R = crate::BitReader;
///Field `OPAEN` writer - Operational amplifier enable
pub type OPAEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `FORCE_VP` reader - Force internal reference on noninverting input
pub type FORCE_VP_R = crate::BitReader;
///Field `FORCE_VP` writer - Force internal reference on noninverting input
pub type FORCE_VP_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `VP_SEL` reader - Noninverting input primary selection
pub type VP_SEL_R = crate::FieldReader;
///Field `VP_SEL` writer - Noninverting input primary selection
pub type VP_SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `USERTRIM` reader - User trimming enable
pub type USERTRIM_R = crate::BitReader;
///Field `USERTRIM` writer - User trimming enable
pub type USERTRIM_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `VM_SEL` reader - Inverting input primary selection
pub type VM_SEL_R = crate::FieldReader;
///Field `VM_SEL` writer - Inverting input primary selection
pub type VM_SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `OPAHSM` reader - Operational amplifier high-speed mode
pub type OPAHSM_R = crate::BitReader;
///Field `OPAHSM` writer - Operational amplifier high-speed mode
pub type OPAHSM_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OPAINTOEN` reader - Operational amplifier internal output enable
pub type OPAINTOEN_R = crate::BitReader;
///Field `OPAINTOEN` writer - Operational amplifier internal output enable
pub type OPAINTOEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CALON` reader - Calibration mode enable
pub type CALON_R = crate::BitReader;
///Field `CALON` writer - Calibration mode enable
pub type CALON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CALSEL` reader - Calibration selection
pub type CALSEL_R = crate::FieldReader;
///Field `CALSEL` writer - Calibration selection
pub type CALSEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `PGA_GAIN` reader - Operational amplifier programmable gain and PGA flavor primary control
pub type PGA_GAIN_R = crate::FieldReader;
///Field `PGA_GAIN` writer - Operational amplifier programmable gain and PGA flavor primary control
pub type PGA_GAIN_W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
///Field `TRIMOFFSETP` reader - Trim for PMOS differential pairs
pub type TRIMOFFSETP_R = crate::FieldReader;
///Field `TRIMOFFSETP` writer - Trim for PMOS differential pairs
pub type TRIMOFFSETP_W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
///Field `TRIMOFFSETN` reader - Trim for NMOS differential pairs
pub type TRIMOFFSETN_R = crate::FieldReader;
///Field `TRIMOFFSETN` writer - Trim for NMOS differential pairs
pub type TRIMOFFSETN_W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
///Field `TSTREF` reader - OPAMP calibration reference voltage output control
pub type TSTREF_R = crate::BitReader;
///Field `TSTREF` writer - OPAMP calibration reference voltage output control
pub type TSTREF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CALOUT` reader - Operational amplifier calibration output
pub type CALOUT_R = crate::BitReader;
///Field `LOCK` reader - OPAMP_CSR register lock
pub type LOCK_R = crate::BitReader;
///Field `LOCK` writer - OPAMP_CSR register lock
pub type LOCK_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - Operational amplifier enable
    #[inline(always)]
    pub fn opaen(&self) -> OPAEN_R {
        OPAEN_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Force internal reference on noninverting input
    #[inline(always)]
    pub fn force_vp(&self) -> FORCE_VP_R {
        FORCE_VP_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bits 2:3 - Noninverting input primary selection
    #[inline(always)]
    pub fn vp_sel(&self) -> VP_SEL_R {
        VP_SEL_R::new(((self.bits >> 2) & 3) as u8)
    }
    ///Bit 4 - User trimming enable
    #[inline(always)]
    pub fn usertrim(&self) -> USERTRIM_R {
        USERTRIM_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bits 5:6 - Inverting input primary selection
    #[inline(always)]
    pub fn vm_sel(&self) -> VM_SEL_R {
        VM_SEL_R::new(((self.bits >> 5) & 3) as u8)
    }
    ///Bit 7 - Operational amplifier high-speed mode
    #[inline(always)]
    pub fn opahsm(&self) -> OPAHSM_R {
        OPAHSM_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - Operational amplifier internal output enable
    #[inline(always)]
    pub fn opaintoen(&self) -> OPAINTOEN_R {
        OPAINTOEN_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 11 - Calibration mode enable
    #[inline(always)]
    pub fn calon(&self) -> CALON_R {
        CALON_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bits 12:13 - Calibration selection
    #[inline(always)]
    pub fn calsel(&self) -> CALSEL_R {
        CALSEL_R::new(((self.bits >> 12) & 3) as u8)
    }
    ///Bits 14:18 - Operational amplifier programmable gain and PGA flavor primary control
    #[inline(always)]
    pub fn pga_gain(&self) -> PGA_GAIN_R {
        PGA_GAIN_R::new(((self.bits >> 14) & 0x1f) as u8)
    }
    ///Bits 19:23 - Trim for PMOS differential pairs
    #[inline(always)]
    pub fn trimoffsetp(&self) -> TRIMOFFSETP_R {
        TRIMOFFSETP_R::new(((self.bits >> 19) & 0x1f) as u8)
    }
    ///Bits 24:28 - Trim for NMOS differential pairs
    #[inline(always)]
    pub fn trimoffsetn(&self) -> TRIMOFFSETN_R {
        TRIMOFFSETN_R::new(((self.bits >> 24) & 0x1f) as u8)
    }
    ///Bit 29 - OPAMP calibration reference voltage output control
    #[inline(always)]
    pub fn tstref(&self) -> TSTREF_R {
        TSTREF_R::new(((self.bits >> 29) & 1) != 0)
    }
    ///Bit 30 - Operational amplifier calibration output
    #[inline(always)]
    pub fn calout(&self) -> CALOUT_R {
        CALOUT_R::new(((self.bits >> 30) & 1) != 0)
    }
    ///Bit 31 - OPAMP_CSR register lock
    #[inline(always)]
    pub fn lock(&self) -> LOCK_R {
        LOCK_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OPAMP_CSR")
            .field("opaen", &self.opaen())
            .field("force_vp", &self.force_vp())
            .field("vp_sel", &self.vp_sel())
            .field("usertrim", &self.usertrim())
            .field("vm_sel", &self.vm_sel())
            .field("opahsm", &self.opahsm())
            .field("opaintoen", &self.opaintoen())
            .field("calon", &self.calon())
            .field("calsel", &self.calsel())
            .field("pga_gain", &self.pga_gain())
            .field("trimoffsetp", &self.trimoffsetp())
            .field("trimoffsetn", &self.trimoffsetn())
            .field("tstref", &self.tstref())
            .field("calout", &self.calout())
            .field("lock", &self.lock())
            .finish()
    }
}
impl W {
    ///Bit 0 - Operational amplifier enable
    #[inline(always)]
    pub fn opaen(&mut self) -> OPAEN_W<'_, OPAMP_CSRrs> {
        OPAEN_W::new(self, 0)
    }
    ///Bit 1 - Force internal reference on noninverting input
    #[inline(always)]
    pub fn force_vp(&mut self) -> FORCE_VP_W<'_, OPAMP_CSRrs> {
        FORCE_VP_W::new(self, 1)
    }
    ///Bits 2:3 - Noninverting input primary selection
    #[inline(always)]
    pub fn vp_sel(&mut self) -> VP_SEL_W<'_, OPAMP_CSRrs> {
        VP_SEL_W::new(self, 2)
    }
    ///Bit 4 - User trimming enable
    #[inline(always)]
    pub fn usertrim(&mut self) -> USERTRIM_W<'_, OPAMP_CSRrs> {
        USERTRIM_W::new(self, 4)
    }
    ///Bits 5:6 - Inverting input primary selection
    #[inline(always)]
    pub fn vm_sel(&mut self) -> VM_SEL_W<'_, OPAMP_CSRrs> {
        VM_SEL_W::new(self, 5)
    }
    ///Bit 7 - Operational amplifier high-speed mode
    #[inline(always)]
    pub fn opahsm(&mut self) -> OPAHSM_W<'_, OPAMP_CSRrs> {
        OPAHSM_W::new(self, 7)
    }
    ///Bit 8 - Operational amplifier internal output enable
    #[inline(always)]
    pub fn opaintoen(&mut self) -> OPAINTOEN_W<'_, OPAMP_CSRrs> {
        OPAINTOEN_W::new(self, 8)
    }
    ///Bit 11 - Calibration mode enable
    #[inline(always)]
    pub fn calon(&mut self) -> CALON_W<'_, OPAMP_CSRrs> {
        CALON_W::new(self, 11)
    }
    ///Bits 12:13 - Calibration selection
    #[inline(always)]
    pub fn calsel(&mut self) -> CALSEL_W<'_, OPAMP_CSRrs> {
        CALSEL_W::new(self, 12)
    }
    ///Bits 14:18 - Operational amplifier programmable gain and PGA flavor primary control
    #[inline(always)]
    pub fn pga_gain(&mut self) -> PGA_GAIN_W<'_, OPAMP_CSRrs> {
        PGA_GAIN_W::new(self, 14)
    }
    ///Bits 19:23 - Trim for PMOS differential pairs
    #[inline(always)]
    pub fn trimoffsetp(&mut self) -> TRIMOFFSETP_W<'_, OPAMP_CSRrs> {
        TRIMOFFSETP_W::new(self, 19)
    }
    ///Bits 24:28 - Trim for NMOS differential pairs
    #[inline(always)]
    pub fn trimoffsetn(&mut self) -> TRIMOFFSETN_W<'_, OPAMP_CSRrs> {
        TRIMOFFSETN_W::new(self, 24)
    }
    ///Bit 29 - OPAMP calibration reference voltage output control
    #[inline(always)]
    pub fn tstref(&mut self) -> TSTREF_W<'_, OPAMP_CSRrs> {
        TSTREF_W::new(self, 29)
    }
    ///Bit 31 - OPAMP_CSR register lock
    #[inline(always)]
    pub fn lock(&mut self) -> LOCK_W<'_, OPAMP_CSRrs> {
        LOCK_W::new(self, 31)
    }
}
/**OPAMP control/status register

You can [`read`](crate::Reg::read) this register and get [`opamp_csr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`opamp_csr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#OPAMP1:OPAMP_CSR)*/
pub struct OPAMP_CSRrs;
impl crate::RegisterSpec for OPAMP_CSRrs {
    type Ux = u32;
}
///`read()` method returns [`opamp_csr::R`](R) reader structure
impl crate::Readable for OPAMP_CSRrs {}
///`write(|w| ..)` method takes [`opamp_csr::W`](W) writer structure
impl crate::Writable for OPAMP_CSRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets OPAMP_CSR to value 0
impl crate::Resettable for OPAMP_CSRrs {}
