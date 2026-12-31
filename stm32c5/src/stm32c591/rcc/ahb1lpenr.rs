///Register `AHB1LPENR` reader
pub type R = crate::R<AHB1LPENRrs>;
///Register `AHB1LPENR` writer
pub type W = crate::W<AHB1LPENRrs>;
///Field `LPDMA1LPEN` reader - LPDMA1 clock enable during Sleep mode
pub type LPDMA1LPEN_R = crate::BitReader;
///Field `LPDMA1LPEN` writer - LPDMA1 clock enable during Sleep mode
pub type LPDMA1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LPDMA2LPEN` reader - LPDMA2 clock enable during Sleep mode
pub type LPDMA2LPEN_R = crate::BitReader;
///Field `LPDMA2LPEN` writer - LPDMA2 clock enable during Sleep mode
pub type LPDMA2LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `FLITFLPEN` reader - Flash interface clock enable during Sleep mode
pub type FLITFLPEN_R = crate::BitReader;
///Field `FLITFLPEN` writer - Flash interface clock enable during Sleep mode
pub type FLITFLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CRCLPEN` reader - CRC clock enable during Sleep mode
pub type CRCLPEN_R = crate::BitReader;
///Field `CRCLPEN` writer - CRC clock enable during Sleep mode
pub type CRCLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CORDICLPEN` reader - CORDIC clock enable during Sleep mode
pub type CORDICLPEN_R = crate::BitReader;
///Field `CORDICLPEN` writer - CORDIC clock enable during Sleep mode
pub type CORDICLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RAMCFGLPEN` reader - RAMCFG clock enable during Sleep mode
pub type RAMCFGLPEN_R = crate::BitReader;
///Field `RAMCFGLPEN` writer - RAMCFG clock enable during Sleep mode
pub type RAMCFGLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHCKLPEN` reader - ETH internal clock enable during Sleep mode
pub type ETHCKLPEN_R = crate::BitReader;
///Field `ETHCKLPEN` writer - ETH internal clock enable during Sleep mode
pub type ETHCKLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHLPEN` reader - ETH clock enable during Sleep mode
pub type ETHLPEN_R = crate::BitReader;
///Field `ETHLPEN` writer - ETH clock enable during Sleep mode
pub type ETHLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHTXLPEN` reader - ETHTX clock enable during Sleep mode
pub type ETHTXLPEN_R = crate::BitReader;
///Field `ETHTXLPEN` writer - ETHTX clock enable during Sleep mode
pub type ETHTXLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHRXLPEN` reader - ETHRX clock enable during Sleep mode
pub type ETHRXLPEN_R = crate::BitReader;
///Field `ETHRXLPEN` writer - ETHRX clock enable during Sleep mode
pub type ETHRXLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ICACHELPEN` reader - ICACHE clock enable during Sleep mode
pub type ICACHELPEN_R = crate::BitReader;
///Field `ICACHELPEN` writer - ICACHE clock enable during Sleep mode
pub type ICACHELPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SRAM2LPEN` reader - SRAM2 clock enable during Sleep mode
pub type SRAM2LPEN_R = crate::BitReader;
///Field `SRAM2LPEN` writer - SRAM2 clock enable during Sleep mode
pub type SRAM2LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SRAM1LPEN` reader - SRAM1 clock enable during Sleep mode
pub type SRAM1LPEN_R = crate::BitReader;
///Field `SRAM1LPEN` writer - SRAM1 clock enable during Sleep mode
pub type SRAM1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - LPDMA1 clock enable during Sleep mode
    #[inline(always)]
    pub fn lpdma1lpen(&self) -> LPDMA1LPEN_R {
        LPDMA1LPEN_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - LPDMA2 clock enable during Sleep mode
    #[inline(always)]
    pub fn lpdma2lpen(&self) -> LPDMA2LPEN_R {
        LPDMA2LPEN_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 8 - Flash interface clock enable during Sleep mode
    #[inline(always)]
    pub fn flitflpen(&self) -> FLITFLPEN_R {
        FLITFLPEN_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 12 - CRC clock enable during Sleep mode
    #[inline(always)]
    pub fn crclpen(&self) -> CRCLPEN_R {
        CRCLPEN_R::new(((self.bits >> 12) & 1) != 0)
    }
    ///Bit 14 - CORDIC clock enable during Sleep mode
    #[inline(always)]
    pub fn cordiclpen(&self) -> CORDICLPEN_R {
        CORDICLPEN_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 17 - RAMCFG clock enable during Sleep mode
    #[inline(always)]
    pub fn ramcfglpen(&self) -> RAMCFGLPEN_R {
        RAMCFGLPEN_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 18 - ETH internal clock enable during Sleep mode
    #[inline(always)]
    pub fn ethcklpen(&self) -> ETHCKLPEN_R {
        ETHCKLPEN_R::new(((self.bits >> 18) & 1) != 0)
    }
    ///Bit 19 - ETH clock enable during Sleep mode
    #[inline(always)]
    pub fn ethlpen(&self) -> ETHLPEN_R {
        ETHLPEN_R::new(((self.bits >> 19) & 1) != 0)
    }
    ///Bit 20 - ETHTX clock enable during Sleep mode
    #[inline(always)]
    pub fn ethtxlpen(&self) -> ETHTXLPEN_R {
        ETHTXLPEN_R::new(((self.bits >> 20) & 1) != 0)
    }
    ///Bit 21 - ETHRX clock enable during Sleep mode
    #[inline(always)]
    pub fn ethrxlpen(&self) -> ETHRXLPEN_R {
        ETHRXLPEN_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 26 - ICACHE clock enable during Sleep mode
    #[inline(always)]
    pub fn icachelpen(&self) -> ICACHELPEN_R {
        ICACHELPEN_R::new(((self.bits >> 26) & 1) != 0)
    }
    ///Bit 30 - SRAM2 clock enable during Sleep mode
    #[inline(always)]
    pub fn sram2lpen(&self) -> SRAM2LPEN_R {
        SRAM2LPEN_R::new(((self.bits >> 30) & 1) != 0)
    }
    ///Bit 31 - SRAM1 clock enable during Sleep mode
    #[inline(always)]
    pub fn sram1lpen(&self) -> SRAM1LPEN_R {
        SRAM1LPEN_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("AHB1LPENR")
            .field("lpdma1lpen", &self.lpdma1lpen())
            .field("lpdma2lpen", &self.lpdma2lpen())
            .field("flitflpen", &self.flitflpen())
            .field("crclpen", &self.crclpen())
            .field("cordiclpen", &self.cordiclpen())
            .field("ramcfglpen", &self.ramcfglpen())
            .field("ethcklpen", &self.ethcklpen())
            .field("ethlpen", &self.ethlpen())
            .field("ethtxlpen", &self.ethtxlpen())
            .field("ethrxlpen", &self.ethrxlpen())
            .field("icachelpen", &self.icachelpen())
            .field("sram2lpen", &self.sram2lpen())
            .field("sram1lpen", &self.sram1lpen())
            .finish()
    }
}
impl W {
    ///Bit 0 - LPDMA1 clock enable during Sleep mode
    #[inline(always)]
    pub fn lpdma1lpen(&mut self) -> LPDMA1LPEN_W<'_, AHB1LPENRrs> {
        LPDMA1LPEN_W::new(self, 0)
    }
    ///Bit 1 - LPDMA2 clock enable during Sleep mode
    #[inline(always)]
    pub fn lpdma2lpen(&mut self) -> LPDMA2LPEN_W<'_, AHB1LPENRrs> {
        LPDMA2LPEN_W::new(self, 1)
    }
    ///Bit 8 - Flash interface clock enable during Sleep mode
    #[inline(always)]
    pub fn flitflpen(&mut self) -> FLITFLPEN_W<'_, AHB1LPENRrs> {
        FLITFLPEN_W::new(self, 8)
    }
    ///Bit 12 - CRC clock enable during Sleep mode
    #[inline(always)]
    pub fn crclpen(&mut self) -> CRCLPEN_W<'_, AHB1LPENRrs> {
        CRCLPEN_W::new(self, 12)
    }
    ///Bit 14 - CORDIC clock enable during Sleep mode
    #[inline(always)]
    pub fn cordiclpen(&mut self) -> CORDICLPEN_W<'_, AHB1LPENRrs> {
        CORDICLPEN_W::new(self, 14)
    }
    ///Bit 17 - RAMCFG clock enable during Sleep mode
    #[inline(always)]
    pub fn ramcfglpen(&mut self) -> RAMCFGLPEN_W<'_, AHB1LPENRrs> {
        RAMCFGLPEN_W::new(self, 17)
    }
    ///Bit 18 - ETH internal clock enable during Sleep mode
    #[inline(always)]
    pub fn ethcklpen(&mut self) -> ETHCKLPEN_W<'_, AHB1LPENRrs> {
        ETHCKLPEN_W::new(self, 18)
    }
    ///Bit 19 - ETH clock enable during Sleep mode
    #[inline(always)]
    pub fn ethlpen(&mut self) -> ETHLPEN_W<'_, AHB1LPENRrs> {
        ETHLPEN_W::new(self, 19)
    }
    ///Bit 20 - ETHTX clock enable during Sleep mode
    #[inline(always)]
    pub fn ethtxlpen(&mut self) -> ETHTXLPEN_W<'_, AHB1LPENRrs> {
        ETHTXLPEN_W::new(self, 20)
    }
    ///Bit 21 - ETHRX clock enable during Sleep mode
    #[inline(always)]
    pub fn ethrxlpen(&mut self) -> ETHRXLPEN_W<'_, AHB1LPENRrs> {
        ETHRXLPEN_W::new(self, 21)
    }
    ///Bit 26 - ICACHE clock enable during Sleep mode
    #[inline(always)]
    pub fn icachelpen(&mut self) -> ICACHELPEN_W<'_, AHB1LPENRrs> {
        ICACHELPEN_W::new(self, 26)
    }
    ///Bit 30 - SRAM2 clock enable during Sleep mode
    #[inline(always)]
    pub fn sram2lpen(&mut self) -> SRAM2LPEN_W<'_, AHB1LPENRrs> {
        SRAM2LPEN_W::new(self, 30)
    }
    ///Bit 31 - SRAM1 clock enable during Sleep mode
    #[inline(always)]
    pub fn sram1lpen(&mut self) -> SRAM1LPEN_W<'_, AHB1LPENRrs> {
        SRAM1LPEN_W::new(self, 31)
    }
}
/**RCC AHB1 sleep clock register

You can [`read`](crate::Reg::read) this register and get [`ahb1lpenr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb1lpenr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RCC:AHB1LPENR)*/
pub struct AHB1LPENRrs;
impl crate::RegisterSpec for AHB1LPENRrs {
    type Ux = u32;
}
///`read()` method returns [`ahb1lpenr::R`](R) reader structure
impl crate::Readable for AHB1LPENRrs {}
///`write(|w| ..)` method takes [`ahb1lpenr::W`](W) writer structure
impl crate::Writable for AHB1LPENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets AHB1LPENR to value 0xc43e_5103
impl crate::Resettable for AHB1LPENRrs {
    const RESET_VALUE: u32 = 0xc43e_5103;
}
