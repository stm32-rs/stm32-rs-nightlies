///Register `CCIPR3` reader
pub type R = crate::R<CCIPR3rs>;
///Register `CCIPR3` writer
pub type W = crate::W<CCIPR3rs>;
///Field `XSPI1SEL` reader - XSPI1 kernel clock source selection
pub type XSPI1SEL_R = crate::FieldReader;
///Field `XSPI1SEL` writer - XSPI1 kernel clock source selection
pub type XSPI1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `ETHREFCLKSEL` reader - ETH RMII reference clock source selection
pub type ETHREFCLKSEL_R = crate::BitReader;
///Field `ETHREFCLKSEL` writer - ETH RMII reference clock source selection
pub type ETHREFCLKSEL_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ETHPTPCLKSEL` reader - ETH PTP clock source selection
pub type ETHPTPCLKSEL_R = crate::FieldReader;
///Field `ETHPTPCLKSEL` writer - ETH PTP clock source selection
pub type ETHPTPCLKSEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `ETHCLKSEL` reader - ETH clock source selection
pub type ETHCLKSEL_R = crate::FieldReader;
///Field `ETHCLKSEL` writer - ETH clock source selection
pub type ETHCLKSEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `ETHCLKDIV` reader - Ethernet clock division
pub type ETHCLKDIV_R = crate::FieldReader;
///Field `ETHCLKDIV` writer - Ethernet clock division
pub type ETHCLKDIV_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `ETHPTPDIV` reader - Ethernet PTP clock division
pub type ETHPTPDIV_R = crate::FieldReader;
///Field `ETHPTPDIV` writer - Ethernet PTP clock division
pub type ETHPTPDIV_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    ///Bits 0:1 - XSPI1 kernel clock source selection
    #[inline(always)]
    pub fn xspi1sel(&self) -> XSPI1SEL_R {
        XSPI1SEL_R::new((self.bits & 3) as u8)
    }
    ///Bit 8 - ETH RMII reference clock source selection
    #[inline(always)]
    pub fn ethrefclksel(&self) -> ETHREFCLKSEL_R {
        ETHREFCLKSEL_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bits 10:11 - ETH PTP clock source selection
    #[inline(always)]
    pub fn ethptpclksel(&self) -> ETHPTPCLKSEL_R {
        ETHPTPCLKSEL_R::new(((self.bits >> 10) & 3) as u8)
    }
    ///Bits 13:14 - ETH clock source selection
    #[inline(always)]
    pub fn ethclksel(&self) -> ETHCLKSEL_R {
        ETHCLKSEL_R::new(((self.bits >> 13) & 3) as u8)
    }
    ///Bits 26:27 - Ethernet clock division
    #[inline(always)]
    pub fn ethclkdiv(&self) -> ETHCLKDIV_R {
        ETHCLKDIV_R::new(((self.bits >> 26) & 3) as u8)
    }
    ///Bits 28:31 - Ethernet PTP clock division
    #[inline(always)]
    pub fn ethptpdiv(&self) -> ETHPTPDIV_R {
        ETHPTPDIV_R::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCIPR3")
            .field("xspi1sel", &self.xspi1sel())
            .field("ethrefclksel", &self.ethrefclksel())
            .field("ethptpclksel", &self.ethptpclksel())
            .field("ethclksel", &self.ethclksel())
            .field("ethclkdiv", &self.ethclkdiv())
            .field("ethptpdiv", &self.ethptpdiv())
            .finish()
    }
}
impl W {
    ///Bits 0:1 - XSPI1 kernel clock source selection
    #[inline(always)]
    pub fn xspi1sel(&mut self) -> XSPI1SEL_W<'_, CCIPR3rs> {
        XSPI1SEL_W::new(self, 0)
    }
    ///Bit 8 - ETH RMII reference clock source selection
    #[inline(always)]
    pub fn ethrefclksel(&mut self) -> ETHREFCLKSEL_W<'_, CCIPR3rs> {
        ETHREFCLKSEL_W::new(self, 8)
    }
    ///Bits 10:11 - ETH PTP clock source selection
    #[inline(always)]
    pub fn ethptpclksel(&mut self) -> ETHPTPCLKSEL_W<'_, CCIPR3rs> {
        ETHPTPCLKSEL_W::new(self, 10)
    }
    ///Bits 13:14 - ETH clock source selection
    #[inline(always)]
    pub fn ethclksel(&mut self) -> ETHCLKSEL_W<'_, CCIPR3rs> {
        ETHCLKSEL_W::new(self, 13)
    }
    ///Bits 26:27 - Ethernet clock division
    #[inline(always)]
    pub fn ethclkdiv(&mut self) -> ETHCLKDIV_W<'_, CCIPR3rs> {
        ETHCLKDIV_W::new(self, 26)
    }
    ///Bits 28:31 - Ethernet PTP clock division
    #[inline(always)]
    pub fn ethptpdiv(&mut self) -> ETHPTPDIV_W<'_, CCIPR3rs> {
        ETHPTPDIV_W::new(self, 28)
    }
}
/**RCC kernel clock configuration register

You can [`read`](crate::Reg::read) this register and get [`ccipr3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccipr3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#RCC:CCIPR3)*/
pub struct CCIPR3rs;
impl crate::RegisterSpec for CCIPR3rs {
    type Ux = u32;
}
///`read()` method returns [`ccipr3::R`](R) reader structure
impl crate::Readable for CCIPR3rs {}
///`write(|w| ..)` method takes [`ccipr3::W`](W) writer structure
impl crate::Writable for CCIPR3rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CCIPR3 to value 0
impl crate::Resettable for CCIPR3rs {}
