///Register `PMCR` reader
pub type R = crate::R<PMCRrs>;
///Register `PMCR` writer
pub type W = crate::W<PMCRrs>;
///Field `PB6_FMPLUS` reader - Fast-mode Plus command on PB(6)
pub type PB6_FMPLUS_R = crate::BitReader;
///Field `PB6_FMPLUS` writer - Fast-mode Plus command on PB(6)
pub type PB6_FMPLUS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PB7_FMPLUS` reader - Fast-mode Plus command on PB(7)
pub type PB7_FMPLUS_R = crate::BitReader;
///Field `PB7_FMPLUS` writer - Fast-mode Plus command on PB(7)
pub type PB7_FMPLUS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PB8_FMPLUS` reader - Fast-mode Plus command on PB(8)
pub type PB8_FMPLUS_R = crate::BitReader;
///Field `PB8_FMPLUS` writer - Fast-mode Plus command on PB(8)
pub type PB8_FMPLUS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PB9_FMPLUS` reader - Fast-mode Plus command on PB(9)
pub type PB9_FMPLUS_R = crate::BitReader;
///Field `PB9_FMPLUS` writer - Fast-mode Plus command on PB(9)
pub type PB9_FMPLUS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PA11_FMPLUS` reader - Fast-mode Plus command on PA(11)
pub type PA11_FMPLUS_R = crate::BitReader;
///Field `PA11_FMPLUS` writer - Fast-mode Plus command on PA(11)
pub type PA11_FMPLUS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PA12_FMPLUS` reader - Fast-mode Plus command on PA(12)
pub type PA12_FMPLUS_R = crate::BitReader;
///Field `PA12_FMPLUS` writer - Fast-mode Plus command on PA(12)
pub type PA12_FMPLUS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PB3_FMPLUS` reader - Fast-mode Plus command on PB(3)
pub type PB3_FMPLUS_R = crate::BitReader;
///Field `PB3_FMPLUS` writer - Fast-mode Plus command on PB(3)
pub type PB3_FMPLUS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PB4_FMPLUS` reader - Fast-mode Plus command on PB(4)
pub type PB4_FMPLUS_R = crate::BitReader;
///Field `PB4_FMPLUS` writer - Fast-mode Plus command on PB(4)
pub type PB4_FMPLUS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETH_SEL_PHY` reader - Ethernet PHY interface selection
pub type ETH_SEL_PHY_R = crate::FieldReader;
///Field `ETH_SEL_PHY` writer - Ethernet PHY interface selection
pub type ETH_SEL_PHY_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `ETHINTPOL` reader - Ethernet external PHY interrupt polarity configuration
pub type ETHINTPOL_R = crate::BitReader;
///Field `ETHINTPOL` writer - Ethernet external PHY interrupt polarity configuration
pub type ETHINTPOL_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHPDACK` reader - Ethernet power-down acknowledge
pub type ETHPDACK_R = crate::BitReader;
///Field `ETHTXLPI` reader - Ethernet TxLPI status
pub type ETHTXLPI_R = crate::BitReader;
impl R {
    ///Bit 16 - Fast-mode Plus command on PB(6)
    #[inline(always)]
    pub fn pb6_fmplus(&self) -> PB6_FMPLUS_R {
        PB6_FMPLUS_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bit 17 - Fast-mode Plus command on PB(7)
    #[inline(always)]
    pub fn pb7_fmplus(&self) -> PB7_FMPLUS_R {
        PB7_FMPLUS_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 18 - Fast-mode Plus command on PB(8)
    #[inline(always)]
    pub fn pb8_fmplus(&self) -> PB8_FMPLUS_R {
        PB8_FMPLUS_R::new(((self.bits >> 18) & 1) != 0)
    }
    ///Bit 19 - Fast-mode Plus command on PB(9)
    #[inline(always)]
    pub fn pb9_fmplus(&self) -> PB9_FMPLUS_R {
        PB9_FMPLUS_R::new(((self.bits >> 19) & 1) != 0)
    }
    ///Bit 20 - Fast-mode Plus command on PA(11)
    #[inline(always)]
    pub fn pa11_fmplus(&self) -> PA11_FMPLUS_R {
        PA11_FMPLUS_R::new(((self.bits >> 20) & 1) != 0)
    }
    ///Bit 21 - Fast-mode Plus command on PA(12)
    #[inline(always)]
    pub fn pa12_fmplus(&self) -> PA12_FMPLUS_R {
        PA12_FMPLUS_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 22 - Fast-mode Plus command on PB(3)
    #[inline(always)]
    pub fn pb3_fmplus(&self) -> PB3_FMPLUS_R {
        PB3_FMPLUS_R::new(((self.bits >> 22) & 1) != 0)
    }
    ///Bit 23 - Fast-mode Plus command on PB(4)
    #[inline(always)]
    pub fn pb4_fmplus(&self) -> PB4_FMPLUS_R {
        PB4_FMPLUS_R::new(((self.bits >> 23) & 1) != 0)
    }
    ///Bits 24:27 - Ethernet PHY interface selection
    #[inline(always)]
    pub fn eth_sel_phy(&self) -> ETH_SEL_PHY_R {
        ETH_SEL_PHY_R::new(((self.bits >> 24) & 0x0f) as u8)
    }
    ///Bit 28 - Ethernet external PHY interrupt polarity configuration
    #[inline(always)]
    pub fn ethintpol(&self) -> ETHINTPOL_R {
        ETHINTPOL_R::new(((self.bits >> 28) & 1) != 0)
    }
    ///Bit 29 - Ethernet power-down acknowledge
    #[inline(always)]
    pub fn ethpdack(&self) -> ETHPDACK_R {
        ETHPDACK_R::new(((self.bits >> 29) & 1) != 0)
    }
    ///Bit 30 - Ethernet TxLPI status
    #[inline(always)]
    pub fn ethtxlpi(&self) -> ETHTXLPI_R {
        ETHTXLPI_R::new(((self.bits >> 30) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PMCR")
            .field("pb6_fmplus", &self.pb6_fmplus())
            .field("pb7_fmplus", &self.pb7_fmplus())
            .field("pb8_fmplus", &self.pb8_fmplus())
            .field("pb9_fmplus", &self.pb9_fmplus())
            .field("pa11_fmplus", &self.pa11_fmplus())
            .field("pa12_fmplus", &self.pa12_fmplus())
            .field("pb3_fmplus", &self.pb3_fmplus())
            .field("pb4_fmplus", &self.pb4_fmplus())
            .field("eth_sel_phy", &self.eth_sel_phy())
            .field("ethintpol", &self.ethintpol())
            .field("ethpdack", &self.ethpdack())
            .field("ethtxlpi", &self.ethtxlpi())
            .finish()
    }
}
impl W {
    ///Bit 16 - Fast-mode Plus command on PB(6)
    #[inline(always)]
    pub fn pb6_fmplus(&mut self) -> PB6_FMPLUS_W<'_, PMCRrs> {
        PB6_FMPLUS_W::new(self, 16)
    }
    ///Bit 17 - Fast-mode Plus command on PB(7)
    #[inline(always)]
    pub fn pb7_fmplus(&mut self) -> PB7_FMPLUS_W<'_, PMCRrs> {
        PB7_FMPLUS_W::new(self, 17)
    }
    ///Bit 18 - Fast-mode Plus command on PB(8)
    #[inline(always)]
    pub fn pb8_fmplus(&mut self) -> PB8_FMPLUS_W<'_, PMCRrs> {
        PB8_FMPLUS_W::new(self, 18)
    }
    ///Bit 19 - Fast-mode Plus command on PB(9)
    #[inline(always)]
    pub fn pb9_fmplus(&mut self) -> PB9_FMPLUS_W<'_, PMCRrs> {
        PB9_FMPLUS_W::new(self, 19)
    }
    ///Bit 20 - Fast-mode Plus command on PA(11)
    #[inline(always)]
    pub fn pa11_fmplus(&mut self) -> PA11_FMPLUS_W<'_, PMCRrs> {
        PA11_FMPLUS_W::new(self, 20)
    }
    ///Bit 21 - Fast-mode Plus command on PA(12)
    #[inline(always)]
    pub fn pa12_fmplus(&mut self) -> PA12_FMPLUS_W<'_, PMCRrs> {
        PA12_FMPLUS_W::new(self, 21)
    }
    ///Bit 22 - Fast-mode Plus command on PB(3)
    #[inline(always)]
    pub fn pb3_fmplus(&mut self) -> PB3_FMPLUS_W<'_, PMCRrs> {
        PB3_FMPLUS_W::new(self, 22)
    }
    ///Bit 23 - Fast-mode Plus command on PB(4)
    #[inline(always)]
    pub fn pb4_fmplus(&mut self) -> PB4_FMPLUS_W<'_, PMCRrs> {
        PB4_FMPLUS_W::new(self, 23)
    }
    ///Bits 24:27 - Ethernet PHY interface selection
    #[inline(always)]
    pub fn eth_sel_phy(&mut self) -> ETH_SEL_PHY_W<'_, PMCRrs> {
        ETH_SEL_PHY_W::new(self, 24)
    }
    ///Bit 28 - Ethernet external PHY interrupt polarity configuration
    #[inline(always)]
    pub fn ethintpol(&mut self) -> ETHINTPOL_W<'_, PMCRrs> {
        ETHINTPOL_W::new(self, 28)
    }
}
/**SBS product mode and configuration register

You can [`read`](crate::Reg::read) this register and get [`pmcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pmcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#SBS:PMCR)*/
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
///`reset()` method sets PMCR to value 0x8000_0000
impl crate::Resettable for PMCRrs {
    const RESET_VALUE: u32 = 0x8000_0000;
}
