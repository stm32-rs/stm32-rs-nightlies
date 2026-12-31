///Register `AHB1RSTR` reader
pub type R = crate::R<AHB1RSTRrs>;
///Register `AHB1RSTR` writer
pub type W = crate::W<AHB1RSTRrs>;
///Field `LPDMA1RST` reader - LPDMA1 reset
pub type LPDMA1RST_R = crate::BitReader;
///Field `LPDMA1RST` writer - LPDMA1 reset
pub type LPDMA1RST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LPDMA2RST` reader - LPDMA2 reset
pub type LPDMA2RST_R = crate::BitReader;
///Field `LPDMA2RST` writer - LPDMA2 reset
pub type LPDMA2RST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CRCRST` reader - CRC reset
pub type CRCRST_R = crate::BitReader;
///Field `CRCRST` writer - CRC reset
pub type CRCRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CORDICRST` reader - CORDIC reset
pub type CORDICRST_R = crate::BitReader;
///Field `CORDICRST` writer - CORDIC reset
pub type CORDICRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RAMCFGRST` reader - RAMCFG reset
pub type RAMCFGRST_R = crate::BitReader;
///Field `RAMCFGRST` writer - RAMCFG reset
pub type RAMCFGRST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHRST` reader - ETHERNET reset
pub type ETHRST_R = crate::BitReader;
///Field `ETHRST` writer - ETHERNET reset
pub type ETHRST_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - LPDMA1 reset
    #[inline(always)]
    pub fn lpdma1rst(&self) -> LPDMA1RST_R {
        LPDMA1RST_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - LPDMA2 reset
    #[inline(always)]
    pub fn lpdma2rst(&self) -> LPDMA2RST_R {
        LPDMA2RST_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 12 - CRC reset
    #[inline(always)]
    pub fn crcrst(&self) -> CRCRST_R {
        CRCRST_R::new(((self.bits >> 12) & 1) != 0)
    }
    ///Bit 14 - CORDIC reset
    #[inline(always)]
    pub fn cordicrst(&self) -> CORDICRST_R {
        CORDICRST_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 17 - RAMCFG reset
    #[inline(always)]
    pub fn ramcfgrst(&self) -> RAMCFGRST_R {
        RAMCFGRST_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 19 - ETHERNET reset
    #[inline(always)]
    pub fn ethrst(&self) -> ETHRST_R {
        ETHRST_R::new(((self.bits >> 19) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("AHB1RSTR")
            .field("lpdma1rst", &self.lpdma1rst())
            .field("lpdma2rst", &self.lpdma2rst())
            .field("crcrst", &self.crcrst())
            .field("cordicrst", &self.cordicrst())
            .field("ramcfgrst", &self.ramcfgrst())
            .field("ethrst", &self.ethrst())
            .finish()
    }
}
impl W {
    ///Bit 0 - LPDMA1 reset
    #[inline(always)]
    pub fn lpdma1rst(&mut self) -> LPDMA1RST_W<'_, AHB1RSTRrs> {
        LPDMA1RST_W::new(self, 0)
    }
    ///Bit 1 - LPDMA2 reset
    #[inline(always)]
    pub fn lpdma2rst(&mut self) -> LPDMA2RST_W<'_, AHB1RSTRrs> {
        LPDMA2RST_W::new(self, 1)
    }
    ///Bit 12 - CRC reset
    #[inline(always)]
    pub fn crcrst(&mut self) -> CRCRST_W<'_, AHB1RSTRrs> {
        CRCRST_W::new(self, 12)
    }
    ///Bit 14 - CORDIC reset
    #[inline(always)]
    pub fn cordicrst(&mut self) -> CORDICRST_W<'_, AHB1RSTRrs> {
        CORDICRST_W::new(self, 14)
    }
    ///Bit 17 - RAMCFG reset
    #[inline(always)]
    pub fn ramcfgrst(&mut self) -> RAMCFGRST_W<'_, AHB1RSTRrs> {
        RAMCFGRST_W::new(self, 17)
    }
    ///Bit 19 - ETHERNET reset
    #[inline(always)]
    pub fn ethrst(&mut self) -> ETHRST_W<'_, AHB1RSTRrs> {
        ETHRST_W::new(self, 19)
    }
}
/**RCC AHB1 reset register

You can [`read`](crate::Reg::read) this register and get [`ahb1rstr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb1rstr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#RCC:AHB1RSTR)*/
pub struct AHB1RSTRrs;
impl crate::RegisterSpec for AHB1RSTRrs {
    type Ux = u32;
}
///`read()` method returns [`ahb1rstr::R`](R) reader structure
impl crate::Readable for AHB1RSTRrs {}
///`write(|w| ..)` method takes [`ahb1rstr::W`](W) writer structure
impl crate::Writable for AHB1RSTRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets AHB1RSTR to value 0
impl crate::Resettable for AHB1RSTRrs {}
