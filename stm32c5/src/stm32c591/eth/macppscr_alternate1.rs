///Register `MACPPSCR_ALTERNATE1` reader
pub type R = crate::R<MACPPSCR_ALTERNATE1rs>;
///Register `MACPPSCR_ALTERNATE1` writer
pub type W = crate::W<MACPPSCR_ALTERNATE1rs>;
///Field `PPSCMD` reader - Flexible PPS Output (eth_ptp_pps_out) Control
pub type PPSCMD_R = crate::FieldReader;
///Field `PPSCMD` writer - Flexible PPS Output (eth_ptp_pps_out) Control
pub type PPSCMD_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `PPSEN0` reader - Flexible PPS Output Mode Enable
pub type PPSEN0_R = crate::BitReader;
///Field `PPSEN0` writer - Flexible PPS Output Mode Enable
pub type PPSEN0_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TRGTMODSEL0` reader - Target Time Register Mode for PPS Output
pub type TRGTMODSEL0_R = crate::FieldReader;
///Field `TRGTMODSEL0` writer - Target Time Register Mode for PPS Output
pub type TRGTMODSEL0_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `MCGREN0` reader - MCGR Mode Enable for PPS Output
pub type MCGREN0_R = crate::BitReader;
///Field `MCGREN0` writer - MCGR Mode Enable for PPS Output
pub type MCGREN0_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIMESEL` reader - Time Select
pub type TIMESEL_R = crate::BitReader;
///Field `TIMESEL` writer - Time Select
pub type TIMESEL_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bits 0:3 - Flexible PPS Output (eth_ptp_pps_out) Control
    #[inline(always)]
    pub fn ppscmd(&self) -> PPSCMD_R {
        PPSCMD_R::new((self.bits & 0x0f) as u8)
    }
    ///Bit 4 - Flexible PPS Output Mode Enable
    #[inline(always)]
    pub fn ppsen0(&self) -> PPSEN0_R {
        PPSEN0_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bits 5:6 - Target Time Register Mode for PPS Output
    #[inline(always)]
    pub fn trgtmodsel0(&self) -> TRGTMODSEL0_R {
        TRGTMODSEL0_R::new(((self.bits >> 5) & 3) as u8)
    }
    ///Bit 7 - MCGR Mode Enable for PPS Output
    #[inline(always)]
    pub fn mcgren0(&self) -> MCGREN0_R {
        MCGREN0_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 28 - Time Select
    #[inline(always)]
    pub fn timesel(&self) -> TIMESEL_R {
        TIMESEL_R::new(((self.bits >> 28) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MACPPSCR_ALTERNATE1")
            .field("ppscmd", &self.ppscmd())
            .field("ppsen0", &self.ppsen0())
            .field("trgtmodsel0", &self.trgtmodsel0())
            .field("mcgren0", &self.mcgren0())
            .field("timesel", &self.timesel())
            .finish()
    }
}
impl W {
    ///Bits 0:3 - Flexible PPS Output (eth_ptp_pps_out) Control
    #[inline(always)]
    pub fn ppscmd(&mut self) -> PPSCMD_W<'_, MACPPSCR_ALTERNATE1rs> {
        PPSCMD_W::new(self, 0)
    }
    ///Bit 4 - Flexible PPS Output Mode Enable
    #[inline(always)]
    pub fn ppsen0(&mut self) -> PPSEN0_W<'_, MACPPSCR_ALTERNATE1rs> {
        PPSEN0_W::new(self, 4)
    }
    ///Bits 5:6 - Target Time Register Mode for PPS Output
    #[inline(always)]
    pub fn trgtmodsel0(&mut self) -> TRGTMODSEL0_W<'_, MACPPSCR_ALTERNATE1rs> {
        TRGTMODSEL0_W::new(self, 5)
    }
    ///Bit 7 - MCGR Mode Enable for PPS Output
    #[inline(always)]
    pub fn mcgren0(&mut self) -> MCGREN0_W<'_, MACPPSCR_ALTERNATE1rs> {
        MCGREN0_W::new(self, 7)
    }
    ///Bit 28 - Time Select
    #[inline(always)]
    pub fn timesel(&mut self) -> TIMESEL_W<'_, MACPPSCR_ALTERNATE1rs> {
        TIMESEL_W::new(self, 28)
    }
}
/**PPS control register

You can [`read`](crate::Reg::read) this register and get [`macppscr_alternate1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`macppscr_alternate1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#ETH:MACPPSCR_ALTERNATE1)*/
pub struct MACPPSCR_ALTERNATE1rs;
impl crate::RegisterSpec for MACPPSCR_ALTERNATE1rs {
    type Ux = u32;
}
///`read()` method returns [`macppscr_alternate1::R`](R) reader structure
impl crate::Readable for MACPPSCR_ALTERNATE1rs {}
///`write(|w| ..)` method takes [`macppscr_alternate1::W`](W) writer structure
impl crate::Writable for MACPPSCR_ALTERNATE1rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets MACPPSCR_ALTERNATE1 to value 0
impl crate::Resettable for MACPPSCR_ALTERNATE1rs {}
