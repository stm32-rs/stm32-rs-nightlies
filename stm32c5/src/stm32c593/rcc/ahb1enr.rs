///Register `AHB1ENR` reader
pub type R = crate::R<AHB1ENRrs>;
///Register `AHB1ENR` writer
pub type W = crate::W<AHB1ENRrs>;
///Field `LPDMA1EN` reader - LPDMA1 clock enable
pub type LPDMA1EN_R = crate::BitReader;
///Field `LPDMA1EN` writer - LPDMA1 clock enable
pub type LPDMA1EN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LPDMA2EN` reader - LPDMA2 clock enable
pub type LPDMA2EN_R = crate::BitReader;
///Field `LPDMA2EN` writer - LPDMA2 clock enable
pub type LPDMA2EN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `FLITFEN` reader - Flash interface clock enable
pub type FLITFEN_R = crate::BitReader;
///Field `FLITFEN` writer - Flash interface clock enable
pub type FLITFEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CRCEN` reader - CRC clock enable
pub type CRCEN_R = crate::BitReader;
///Field `CRCEN` writer - CRC clock enable
pub type CRCEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CORDICEN` reader - CORDIC clock enable
pub type CORDICEN_R = crate::BitReader;
///Field `CORDICEN` writer - CORDIC clock enable
pub type CORDICEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RAMCFGEN` reader - RAMCFG clock enable
pub type RAMCFGEN_R = crate::BitReader;
///Field `RAMCFGEN` writer - RAMCFG clock enable
pub type RAMCFGEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHCKEN` reader - ETH internal clock enable
pub type ETHCKEN_R = crate::BitReader;
///Field `ETHCKEN` writer - ETH internal clock enable
pub type ETHCKEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHEN` reader - ETH clock enable
pub type ETHEN_R = crate::BitReader;
///Field `ETHEN` writer - ETH clock enable
pub type ETHEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHTXEN` reader - ETHTX clock enable
pub type ETHTXEN_R = crate::BitReader;
///Field `ETHTXEN` writer - ETHTX clock enable
pub type ETHTXEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHRXEN` reader - ETHRX clock enable
pub type ETHRXEN_R = crate::BitReader;
///Field `ETHRXEN` writer - ETHRX clock enable
pub type ETHRXEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SRAM2EN` reader - SRAM2 clock enable
pub type SRAM2EN_R = crate::BitReader;
///Field `SRAM2EN` writer - SRAM2 clock enable
pub type SRAM2EN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SRAM1EN` reader - SRAM1 clock enable
pub type SRAM1EN_R = crate::BitReader;
///Field `SRAM1EN` writer - SRAM1 clock enable
pub type SRAM1EN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - LPDMA1 clock enable
    #[inline(always)]
    pub fn lpdma1en(&self) -> LPDMA1EN_R {
        LPDMA1EN_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - LPDMA2 clock enable
    #[inline(always)]
    pub fn lpdma2en(&self) -> LPDMA2EN_R {
        LPDMA2EN_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 8 - Flash interface clock enable
    #[inline(always)]
    pub fn flitfen(&self) -> FLITFEN_R {
        FLITFEN_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 12 - CRC clock enable
    #[inline(always)]
    pub fn crcen(&self) -> CRCEN_R {
        CRCEN_R::new(((self.bits >> 12) & 1) != 0)
    }
    ///Bit 14 - CORDIC clock enable
    #[inline(always)]
    pub fn cordicen(&self) -> CORDICEN_R {
        CORDICEN_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 17 - RAMCFG clock enable
    #[inline(always)]
    pub fn ramcfgen(&self) -> RAMCFGEN_R {
        RAMCFGEN_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 18 - ETH internal clock enable
    #[inline(always)]
    pub fn ethcken(&self) -> ETHCKEN_R {
        ETHCKEN_R::new(((self.bits >> 18) & 1) != 0)
    }
    ///Bit 19 - ETH clock enable
    #[inline(always)]
    pub fn ethen(&self) -> ETHEN_R {
        ETHEN_R::new(((self.bits >> 19) & 1) != 0)
    }
    ///Bit 20 - ETHTX clock enable
    #[inline(always)]
    pub fn ethtxen(&self) -> ETHTXEN_R {
        ETHTXEN_R::new(((self.bits >> 20) & 1) != 0)
    }
    ///Bit 21 - ETHRX clock enable
    #[inline(always)]
    pub fn ethrxen(&self) -> ETHRXEN_R {
        ETHRXEN_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 30 - SRAM2 clock enable
    #[inline(always)]
    pub fn sram2en(&self) -> SRAM2EN_R {
        SRAM2EN_R::new(((self.bits >> 30) & 1) != 0)
    }
    ///Bit 31 - SRAM1 clock enable
    #[inline(always)]
    pub fn sram1en(&self) -> SRAM1EN_R {
        SRAM1EN_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("AHB1ENR")
            .field("lpdma1en", &self.lpdma1en())
            .field("lpdma2en", &self.lpdma2en())
            .field("flitfen", &self.flitfen())
            .field("crcen", &self.crcen())
            .field("cordicen", &self.cordicen())
            .field("ramcfgen", &self.ramcfgen())
            .field("ethcken", &self.ethcken())
            .field("ethen", &self.ethen())
            .field("ethtxen", &self.ethtxen())
            .field("ethrxen", &self.ethrxen())
            .field("sram2en", &self.sram2en())
            .field("sram1en", &self.sram1en())
            .finish()
    }
}
impl W {
    ///Bit 0 - LPDMA1 clock enable
    #[inline(always)]
    pub fn lpdma1en(&mut self) -> LPDMA1EN_W<'_, AHB1ENRrs> {
        LPDMA1EN_W::new(self, 0)
    }
    ///Bit 1 - LPDMA2 clock enable
    #[inline(always)]
    pub fn lpdma2en(&mut self) -> LPDMA2EN_W<'_, AHB1ENRrs> {
        LPDMA2EN_W::new(self, 1)
    }
    ///Bit 8 - Flash interface clock enable
    #[inline(always)]
    pub fn flitfen(&mut self) -> FLITFEN_W<'_, AHB1ENRrs> {
        FLITFEN_W::new(self, 8)
    }
    ///Bit 12 - CRC clock enable
    #[inline(always)]
    pub fn crcen(&mut self) -> CRCEN_W<'_, AHB1ENRrs> {
        CRCEN_W::new(self, 12)
    }
    ///Bit 14 - CORDIC clock enable
    #[inline(always)]
    pub fn cordicen(&mut self) -> CORDICEN_W<'_, AHB1ENRrs> {
        CORDICEN_W::new(self, 14)
    }
    ///Bit 17 - RAMCFG clock enable
    #[inline(always)]
    pub fn ramcfgen(&mut self) -> RAMCFGEN_W<'_, AHB1ENRrs> {
        RAMCFGEN_W::new(self, 17)
    }
    ///Bit 18 - ETH internal clock enable
    #[inline(always)]
    pub fn ethcken(&mut self) -> ETHCKEN_W<'_, AHB1ENRrs> {
        ETHCKEN_W::new(self, 18)
    }
    ///Bit 19 - ETH clock enable
    #[inline(always)]
    pub fn ethen(&mut self) -> ETHEN_W<'_, AHB1ENRrs> {
        ETHEN_W::new(self, 19)
    }
    ///Bit 20 - ETHTX clock enable
    #[inline(always)]
    pub fn ethtxen(&mut self) -> ETHTXEN_W<'_, AHB1ENRrs> {
        ETHTXEN_W::new(self, 20)
    }
    ///Bit 21 - ETHRX clock enable
    #[inline(always)]
    pub fn ethrxen(&mut self) -> ETHRXEN_W<'_, AHB1ENRrs> {
        ETHRXEN_W::new(self, 21)
    }
    ///Bit 30 - SRAM2 clock enable
    #[inline(always)]
    pub fn sram2en(&mut self) -> SRAM2EN_W<'_, AHB1ENRrs> {
        SRAM2EN_W::new(self, 30)
    }
    ///Bit 31 - SRAM1 clock enable
    #[inline(always)]
    pub fn sram1en(&mut self) -> SRAM1EN_W<'_, AHB1ENRrs> {
        SRAM1EN_W::new(self, 31)
    }
}
/**RCC AHB1 peripherals clock register

You can [`read`](crate::Reg::read) this register and get [`ahb1enr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb1enr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#RCC:AHB1ENR)*/
pub struct AHB1ENRrs;
impl crate::RegisterSpec for AHB1ENRrs {
    type Ux = u32;
}
///`read()` method returns [`ahb1enr::R`](R) reader structure
impl crate::Readable for AHB1ENRrs {}
///`write(|w| ..)` method takes [`ahb1enr::W`](W) writer structure
impl crate::Writable for AHB1ENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets AHB1ENR to value 0xc000_0100
impl crate::Resettable for AHB1ENRrs {
    const RESET_VALUE: u32 = 0xc000_0100;
}
