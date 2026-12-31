///Register `MAC10BT1SCR` reader
pub type R = crate::R<MAC10BT1SCRrs>;
///Register `MAC10BT1SCR` writer
pub type W = crate::W<MAC10BT1SCRrs>;
///Field `RAT` reader - Register access type
pub type RAT_R = crate::BitReader;
///Field `RAT` writer - Register access type
pub type RAT_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LPRC` reader - Low-power (sleep) request control
pub type LPRC_R = crate::BitReader;
///Field `LPRC` writer - Low-power (sleep) request control
pub type LPRC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WKPT` reader - Wake-up timer
pub type WKPT_R = crate::FieldReader;
///Field `WKPT` writer - Wake-up timer
pub type WKPT_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `RCF` reader - Reset command frequency
pub type RCF_R = crate::FieldReader;
///Field `RCF` writer - Reset command frequency
pub type RCF_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `RWS` reader - 10BASE-T1S XCVR remote wake-up status
pub type RWS_R = crate::BitReader;
///Field `RWS` writer - 10BASE-T1S XCVR remote wake-up status
pub type RWS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LWS` reader - 10BASE-T1S XCVR local wake-up status
pub type LWS_R = crate::BitReader;
///Field `LWS` writer - 10BASE-T1S XCVR local wake-up status
pub type LWS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `UJTIS` reader - Unjab timer interrupt status
pub type UJTIS_R = crate::BitReader;
///Field `UJTIS` writer - Unjab timer interrupt status
pub type UJTIS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LWTES` reader - 10BASE-T1S local wake-up timer expiry status
pub type LWTES_R = crate::BitReader;
///Field `LWTES` writer - 10BASE-T1S local wake-up timer expiry status
pub type LWTES_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TS` reader - Transceiver state
pub type TS_R = crate::FieldReader;
///Field `XRTMP` reader - XCVR registers through MDIO pins
pub type XRTMP_R = crate::BitReader;
///Field `XRTMP` writer - XCVR registers through MDIO pins
pub type XRTMP_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - Register access type
    #[inline(always)]
    pub fn rat(&self) -> RAT_R {
        RAT_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Low-power (sleep) request control
    #[inline(always)]
    pub fn lprc(&self) -> LPRC_R {
        LPRC_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bits 2:4 - Wake-up timer
    #[inline(always)]
    pub fn wkpt(&self) -> WKPT_R {
        WKPT_R::new(((self.bits >> 2) & 7) as u8)
    }
    ///Bits 6:7 - Reset command frequency
    #[inline(always)]
    pub fn rcf(&self) -> RCF_R {
        RCF_R::new(((self.bits >> 6) & 3) as u8)
    }
    ///Bit 8 - 10BASE-T1S XCVR remote wake-up status
    #[inline(always)]
    pub fn rws(&self) -> RWS_R {
        RWS_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - 10BASE-T1S XCVR local wake-up status
    #[inline(always)]
    pub fn lws(&self) -> LWS_R {
        LWS_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 12 - Unjab timer interrupt status
    #[inline(always)]
    pub fn ujtis(&self) -> UJTIS_R {
        UJTIS_R::new(((self.bits >> 12) & 1) != 0)
    }
    ///Bit 13 - 10BASE-T1S local wake-up timer expiry status
    #[inline(always)]
    pub fn lwtes(&self) -> LWTES_R {
        LWTES_R::new(((self.bits >> 13) & 1) != 0)
    }
    ///Bits 16:18 - Transceiver state
    #[inline(always)]
    pub fn ts(&self) -> TS_R {
        TS_R::new(((self.bits >> 16) & 7) as u8)
    }
    ///Bit 19 - XCVR registers through MDIO pins
    #[inline(always)]
    pub fn xrtmp(&self) -> XRTMP_R {
        XRTMP_R::new(((self.bits >> 19) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MAC10BT1SCR")
            .field("rat", &self.rat())
            .field("lprc", &self.lprc())
            .field("wkpt", &self.wkpt())
            .field("rcf", &self.rcf())
            .field("rws", &self.rws())
            .field("lws", &self.lws())
            .field("ujtis", &self.ujtis())
            .field("lwtes", &self.lwtes())
            .field("ts", &self.ts())
            .field("xrtmp", &self.xrtmp())
            .finish()
    }
}
impl W {
    ///Bit 0 - Register access type
    #[inline(always)]
    pub fn rat(&mut self) -> RAT_W<'_, MAC10BT1SCRrs> {
        RAT_W::new(self, 0)
    }
    ///Bit 1 - Low-power (sleep) request control
    #[inline(always)]
    pub fn lprc(&mut self) -> LPRC_W<'_, MAC10BT1SCRrs> {
        LPRC_W::new(self, 1)
    }
    ///Bits 2:4 - Wake-up timer
    #[inline(always)]
    pub fn wkpt(&mut self) -> WKPT_W<'_, MAC10BT1SCRrs> {
        WKPT_W::new(self, 2)
    }
    ///Bits 6:7 - Reset command frequency
    #[inline(always)]
    pub fn rcf(&mut self) -> RCF_W<'_, MAC10BT1SCRrs> {
        RCF_W::new(self, 6)
    }
    ///Bit 8 - 10BASE-T1S XCVR remote wake-up status
    #[inline(always)]
    pub fn rws(&mut self) -> RWS_W<'_, MAC10BT1SCRrs> {
        RWS_W::new(self, 8)
    }
    ///Bit 9 - 10BASE-T1S XCVR local wake-up status
    #[inline(always)]
    pub fn lws(&mut self) -> LWS_W<'_, MAC10BT1SCRrs> {
        LWS_W::new(self, 9)
    }
    ///Bit 12 - Unjab timer interrupt status
    #[inline(always)]
    pub fn ujtis(&mut self) -> UJTIS_W<'_, MAC10BT1SCRrs> {
        UJTIS_W::new(self, 12)
    }
    ///Bit 13 - 10BASE-T1S local wake-up timer expiry status
    #[inline(always)]
    pub fn lwtes(&mut self) -> LWTES_W<'_, MAC10BT1SCRrs> {
        LWTES_W::new(self, 13)
    }
    ///Bit 19 - XCVR registers through MDIO pins
    #[inline(always)]
    pub fn xrtmp(&mut self) -> XRTMP_W<'_, MAC10BT1SCRrs> {
        XRTMP_W::new(self, 19)
    }
}
/**10BASE-T1S control register

You can [`read`](crate::Reg::read) this register and get [`mac10bt1scr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac10bt1scr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#ETH:MAC10BT1SCR)*/
pub struct MAC10BT1SCRrs;
impl crate::RegisterSpec for MAC10BT1SCRrs {
    type Ux = u32;
}
///`read()` method returns [`mac10bt1scr::R`](R) reader structure
impl crate::Readable for MAC10BT1SCRrs {}
///`write(|w| ..)` method takes [`mac10bt1scr::W`](W) writer structure
impl crate::Writable for MAC10BT1SCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets MAC10BT1SCR to value 0
impl crate::Resettable for MAC10BT1SCRrs {}
