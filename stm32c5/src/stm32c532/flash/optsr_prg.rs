///Register `OPTSR_PRG` reader
pub type R = crate::R<OPTSR_PRGrs>;
///Register `OPTSR_PRG` writer
pub type W = crate::W<OPTSR_PRGrs>;
///Field `IWDG_SW` reader - IWDG control mode option configuration bit
pub type IWDG_SW_R = crate::BitReader;
///Field `IWDG_SW` writer - IWDG control mode option configuration bit
pub type IWDG_SW_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WWDG_SW` reader - WWDG control mode option configuration bit
pub type WWDG_SW_R = crate::BitReader;
///Field `WWDG_SW` writer - WWDG control mode option configuration bit
pub type WWDG_SW_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `NRST_STOP` reader - Core domain Stop entry reset option configuration bit
pub type NRST_STOP_R = crate::BitReader;
///Field `NRST_STOP` writer - Core domain Stop entry reset option configuration bit
pub type NRST_STOP_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `NRST_STDBY` reader - Core domain Standby entry reset option configuration bit
pub type NRST_STDBY_R = crate::BitReader;
///Field `NRST_STDBY` writer - Core domain Standby entry reset option configuration bit
pub type NRST_STDBY_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RDP_LEVEL` reader - RDP level code (based on Hamming 8,4). See Section7.5.8.
pub type RDP_LEVEL_R = crate::FieldReader;
///Field `RDP_LEVEL` writer - RDP level code (based on Hamming 8,4). See Section7.5.8.
pub type RDP_LEVEL_W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
///Field `IWDG_STOP` reader - IWDG Stop mode freeze option configuration bit
pub type IWDG_STOP_R = crate::BitReader;
///Field `IWDG_STOP` writer - IWDG Stop mode freeze option configuration bit
pub type IWDG_STOP_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `IWDG_STDBY` reader - IWDG Standby mode freeze option configuration bit
pub type IWDG_STDBY_R = crate::BitReader;
///Field `IWDG_STDBY` writer - IWDG Standby mode freeze option configuration bit
pub type IWDG_STDBY_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `BOOT_SEL` reader - Boot 0 source configuration
pub type BOOT_SEL_R = crate::BitReader;
///Field `BOOT_SEL` writer - Boot 0 source configuration
pub type BOOT_SEL_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `BOOT0` reader - Boot 0 option bit
pub type BOOT0_R = crate::BitReader;
///Field `BOOT0` writer - Boot 0 option bit
pub type BOOT0_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `EDATA_EN` reader - Flash data area enable
pub type EDATA_EN_R = crate::BitReader;
///Field `EDATA_EN` writer - Flash data area enable
pub type EDATA_EN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SINGLE_BANK` reader - Dual bank option configuration bit
pub type SINGLE_BANK_R = crate::BitReader;
///Field `SINGLE_BANK` writer - Dual bank option configuration bit
pub type SINGLE_BANK_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SWAP_BANK` reader - Bank swapping option configuration bit
pub type SWAP_BANK_R = crate::BitReader;
///Field `SWAP_BANK` writer - Bank swapping option configuration bit
pub type SWAP_BANK_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 3 - IWDG control mode option configuration bit
    #[inline(always)]
    pub fn iwdg_sw(&self) -> IWDG_SW_R {
        IWDG_SW_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - WWDG control mode option configuration bit
    #[inline(always)]
    pub fn wwdg_sw(&self) -> WWDG_SW_R {
        WWDG_SW_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 6 - Core domain Stop entry reset option configuration bit
    #[inline(always)]
    pub fn nrst_stop(&self) -> NRST_STOP_R {
        NRST_STOP_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - Core domain Standby entry reset option configuration bit
    #[inline(always)]
    pub fn nrst_stdby(&self) -> NRST_STDBY_R {
        NRST_STDBY_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bits 8:15 - RDP level code (based on Hamming 8,4). See Section7.5.8.
    #[inline(always)]
    pub fn rdp_level(&self) -> RDP_LEVEL_R {
        RDP_LEVEL_R::new(((self.bits >> 8) & 0xff) as u8)
    }
    ///Bit 20 - IWDG Stop mode freeze option configuration bit
    #[inline(always)]
    pub fn iwdg_stop(&self) -> IWDG_STOP_R {
        IWDG_STOP_R::new(((self.bits >> 20) & 1) != 0)
    }
    ///Bit 21 - IWDG Standby mode freeze option configuration bit
    #[inline(always)]
    pub fn iwdg_stdby(&self) -> IWDG_STDBY_R {
        IWDG_STDBY_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 22 - Boot 0 source configuration
    #[inline(always)]
    pub fn boot_sel(&self) -> BOOT_SEL_R {
        BOOT_SEL_R::new(((self.bits >> 22) & 1) != 0)
    }
    ///Bit 23 - Boot 0 option bit
    #[inline(always)]
    pub fn boot0(&self) -> BOOT0_R {
        BOOT0_R::new(((self.bits >> 23) & 1) != 0)
    }
    ///Bit 29 - Flash data area enable
    #[inline(always)]
    pub fn edata_en(&self) -> EDATA_EN_R {
        EDATA_EN_R::new(((self.bits >> 29) & 1) != 0)
    }
    ///Bit 30 - Dual bank option configuration bit
    #[inline(always)]
    pub fn single_bank(&self) -> SINGLE_BANK_R {
        SINGLE_BANK_R::new(((self.bits >> 30) & 1) != 0)
    }
    ///Bit 31 - Bank swapping option configuration bit
    #[inline(always)]
    pub fn swap_bank(&self) -> SWAP_BANK_R {
        SWAP_BANK_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OPTSR_PRG")
            .field("iwdg_sw", &self.iwdg_sw())
            .field("wwdg_sw", &self.wwdg_sw())
            .field("nrst_stop", &self.nrst_stop())
            .field("nrst_stdby", &self.nrst_stdby())
            .field("rdp_level", &self.rdp_level())
            .field("iwdg_stop", &self.iwdg_stop())
            .field("iwdg_stdby", &self.iwdg_stdby())
            .field("boot_sel", &self.boot_sel())
            .field("boot0", &self.boot0())
            .field("edata_en", &self.edata_en())
            .field("single_bank", &self.single_bank())
            .field("swap_bank", &self.swap_bank())
            .finish()
    }
}
impl W {
    ///Bit 3 - IWDG control mode option configuration bit
    #[inline(always)]
    pub fn iwdg_sw(&mut self) -> IWDG_SW_W<'_, OPTSR_PRGrs> {
        IWDG_SW_W::new(self, 3)
    }
    ///Bit 4 - WWDG control mode option configuration bit
    #[inline(always)]
    pub fn wwdg_sw(&mut self) -> WWDG_SW_W<'_, OPTSR_PRGrs> {
        WWDG_SW_W::new(self, 4)
    }
    ///Bit 6 - Core domain Stop entry reset option configuration bit
    #[inline(always)]
    pub fn nrst_stop(&mut self) -> NRST_STOP_W<'_, OPTSR_PRGrs> {
        NRST_STOP_W::new(self, 6)
    }
    ///Bit 7 - Core domain Standby entry reset option configuration bit
    #[inline(always)]
    pub fn nrst_stdby(&mut self) -> NRST_STDBY_W<'_, OPTSR_PRGrs> {
        NRST_STDBY_W::new(self, 7)
    }
    ///Bits 8:15 - RDP level code (based on Hamming 8,4). See Section7.5.8.
    #[inline(always)]
    pub fn rdp_level(&mut self) -> RDP_LEVEL_W<'_, OPTSR_PRGrs> {
        RDP_LEVEL_W::new(self, 8)
    }
    ///Bit 20 - IWDG Stop mode freeze option configuration bit
    #[inline(always)]
    pub fn iwdg_stop(&mut self) -> IWDG_STOP_W<'_, OPTSR_PRGrs> {
        IWDG_STOP_W::new(self, 20)
    }
    ///Bit 21 - IWDG Standby mode freeze option configuration bit
    #[inline(always)]
    pub fn iwdg_stdby(&mut self) -> IWDG_STDBY_W<'_, OPTSR_PRGrs> {
        IWDG_STDBY_W::new(self, 21)
    }
    ///Bit 22 - Boot 0 source configuration
    #[inline(always)]
    pub fn boot_sel(&mut self) -> BOOT_SEL_W<'_, OPTSR_PRGrs> {
        BOOT_SEL_W::new(self, 22)
    }
    ///Bit 23 - Boot 0 option bit
    #[inline(always)]
    pub fn boot0(&mut self) -> BOOT0_W<'_, OPTSR_PRGrs> {
        BOOT0_W::new(self, 23)
    }
    ///Bit 29 - Flash data area enable
    #[inline(always)]
    pub fn edata_en(&mut self) -> EDATA_EN_W<'_, OPTSR_PRGrs> {
        EDATA_EN_W::new(self, 29)
    }
    ///Bit 30 - Dual bank option configuration bit
    #[inline(always)]
    pub fn single_bank(&mut self) -> SINGLE_BANK_W<'_, OPTSR_PRGrs> {
        SINGLE_BANK_W::new(self, 30)
    }
    ///Bit 31 - Bank swapping option configuration bit
    #[inline(always)]
    pub fn swap_bank(&mut self) -> SWAP_BANK_W<'_, OPTSR_PRGrs> {
        SWAP_BANK_W::new(self, 31)
    }
}
/**FLASH option status register

You can [`read`](crate::Reg::read) this register and get [`optsr_prg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`optsr_prg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#FLASH:OPTSR_PRG)*/
pub struct OPTSR_PRGrs;
impl crate::RegisterSpec for OPTSR_PRGrs {
    type Ux = u32;
}
///`read()` method returns [`optsr_prg::R`](R) reader structure
impl crate::Readable for OPTSR_PRGrs {}
///`write(|w| ..)` method takes [`optsr_prg::W`](W) writer structure
impl crate::Writable for OPTSR_PRGrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets OPTSR_PRG to value 0
impl crate::Resettable for OPTSR_PRGrs {}
