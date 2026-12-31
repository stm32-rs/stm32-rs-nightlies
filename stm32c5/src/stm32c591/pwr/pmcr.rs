///Register `PMCR` reader
pub type R = crate::R<PMCRrs>;
///Register `PMCR` writer
pub type W = crate::W<PMCRrs>;
///Field `LPMS` reader - low-power mode selection
pub type LPMS_R = crate::FieldReader;
///Field `LPMS` writer - low-power mode selection
pub type LPMS_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `CSSF` reader - Clear Standby and Stop flags (always read as 0)
pub type CSSF_R = crate::BitReader;
///Field `CSSF` writer - Clear Standby and Stop flags (always read as 0)
pub type CSSF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `FLPS` reader - Flash memory low-power mode in Stop mode
pub type FLPS_R = crate::BitReader;
///Field `FLPS` writer - Flash memory low-power mode in Stop mode
pub type FLPS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SRAM2_3_SO` reader - AHB SRAM2 block 3 shut-off in Stop mode
pub type SRAM2_3_SO_R = crate::BitReader;
///Field `SRAM2_3_SO` writer - AHB SRAM2 block 3 shut-off in Stop mode
pub type SRAM2_3_SO_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SRAM2_1_SO` reader - AHB SRAM2 block 1shut-off in Stop mode
pub type SRAM2_1_SO_R = crate::BitReader;
///Field `SRAM2_1_SO` writer - AHB SRAM2 block 1shut-off in Stop mode
pub type SRAM2_1_SO_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SRAM2_2_SO` reader - AHB SRAM2 block 2 shut-off in Stop mode
pub type SRAM2_2_SO_R = crate::BitReader;
///Field `SRAM2_2_SO` writer - AHB SRAM2 block 2 shut-off in Stop mode
pub type SRAM2_2_SO_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SRAM1SO` reader - AHB SRAM1 block shut-off in Stop mode
pub type SRAM1SO_R = crate::BitReader;
///Field `SRAM1SO` writer - AHB SRAM1 block shut-off in Stop mode
pub type SRAM1SO_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bits 0:1 - low-power mode selection
    #[inline(always)]
    pub fn lpms(&self) -> LPMS_R {
        LPMS_R::new((self.bits & 3) as u8)
    }
    ///Bit 7 - Clear Standby and Stop flags (always read as 0)
    #[inline(always)]
    pub fn cssf(&self) -> CSSF_R {
        CSSF_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 9 - Flash memory low-power mode in Stop mode
    #[inline(always)]
    pub fn flps(&self) -> FLPS_R {
        FLPS_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 23 - AHB SRAM2 block 3 shut-off in Stop mode
    #[inline(always)]
    pub fn sram2_3_so(&self) -> SRAM2_3_SO_R {
        SRAM2_3_SO_R::new(((self.bits >> 23) & 1) != 0)
    }
    ///Bit 24 - AHB SRAM2 block 1shut-off in Stop mode
    #[inline(always)]
    pub fn sram2_1_so(&self) -> SRAM2_1_SO_R {
        SRAM2_1_SO_R::new(((self.bits >> 24) & 1) != 0)
    }
    ///Bit 25 - AHB SRAM2 block 2 shut-off in Stop mode
    #[inline(always)]
    pub fn sram2_2_so(&self) -> SRAM2_2_SO_R {
        SRAM2_2_SO_R::new(((self.bits >> 25) & 1) != 0)
    }
    ///Bit 26 - AHB SRAM1 block shut-off in Stop mode
    #[inline(always)]
    pub fn sram1so(&self) -> SRAM1SO_R {
        SRAM1SO_R::new(((self.bits >> 26) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PMCR")
            .field("lpms", &self.lpms())
            .field("cssf", &self.cssf())
            .field("flps", &self.flps())
            .field("sram2_3_so", &self.sram2_3_so())
            .field("sram2_1_so", &self.sram2_1_so())
            .field("sram2_2_so", &self.sram2_2_so())
            .field("sram1so", &self.sram1so())
            .finish()
    }
}
impl W {
    ///Bits 0:1 - low-power mode selection
    #[inline(always)]
    pub fn lpms(&mut self) -> LPMS_W<'_, PMCRrs> {
        LPMS_W::new(self, 0)
    }
    ///Bit 7 - Clear Standby and Stop flags (always read as 0)
    #[inline(always)]
    pub fn cssf(&mut self) -> CSSF_W<'_, PMCRrs> {
        CSSF_W::new(self, 7)
    }
    ///Bit 9 - Flash memory low-power mode in Stop mode
    #[inline(always)]
    pub fn flps(&mut self) -> FLPS_W<'_, PMCRrs> {
        FLPS_W::new(self, 9)
    }
    ///Bit 23 - AHB SRAM2 block 3 shut-off in Stop mode
    #[inline(always)]
    pub fn sram2_3_so(&mut self) -> SRAM2_3_SO_W<'_, PMCRrs> {
        SRAM2_3_SO_W::new(self, 23)
    }
    ///Bit 24 - AHB SRAM2 block 1shut-off in Stop mode
    #[inline(always)]
    pub fn sram2_1_so(&mut self) -> SRAM2_1_SO_W<'_, PMCRrs> {
        SRAM2_1_SO_W::new(self, 24)
    }
    ///Bit 25 - AHB SRAM2 block 2 shut-off in Stop mode
    #[inline(always)]
    pub fn sram2_2_so(&mut self) -> SRAM2_2_SO_W<'_, PMCRrs> {
        SRAM2_2_SO_W::new(self, 25)
    }
    ///Bit 26 - AHB SRAM1 block shut-off in Stop mode
    #[inline(always)]
    pub fn sram1so(&mut self) -> SRAM1SO_W<'_, PMCRrs> {
        SRAM1SO_W::new(self, 26)
    }
}
/**PWR power mode control register

You can [`read`](crate::Reg::read) this register and get [`pmcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pmcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#PWR:PMCR)*/
pub struct PMCRrs;
impl crate::RegisterSpec for PMCRrs {
    type Ux = u32;
}
///`read()` method returns [`pmcr::R`](R) reader structure
impl crate::Readable for PMCRrs {}
///`write(|w| ..)` method takes [`pmcr::W`](W) writer structure
impl crate::Writable for PMCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets PMCR to value 0
impl crate::Resettable for PMCRrs {}
