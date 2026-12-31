///Register `DMACRXIWTR` reader
pub type R = crate::R<DMACRXIWTRrs>;
///Register `DMACRXIWTR` writer
pub type W = crate::W<DMACRXIWTRrs>;
///Field `RWT` reader - Receive Interrupt Watchdog Timer Count
pub type RWT_R = crate::FieldReader;
///Field `RWT` writer - Receive Interrupt Watchdog Timer Count
pub type RWT_W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
///Field `ITW` reader - Rx Idle Timer Window
pub type ITW_R = crate::FieldReader;
///Field `ITW` writer - Rx Idle Timer Window
pub type ITW_W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
///Field `RWTU` reader - Receive Interrupt Watchdog Timer Count Units
pub type RWTU_R = crate::FieldReader;
///Field `RWTU` writer - Receive Interrupt Watchdog Timer Count Units
pub type RWTU_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `ITCU` reader - Rx Idle Timer Count Units
pub type ITCU_R = crate::FieldReader;
///Field `ITCU` writer - Rx Idle Timer Count Units
pub type ITCU_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `RBCT` reader - Receive Byte Count Threshold
pub type RBCT_R = crate::FieldReader<u16>;
///Field `RBCT` writer - Receive Byte Count Threshold
pub type RBCT_W<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
///Field `PSEL` reader - Packet Count Interrupt Select
pub type PSEL_R = crate::BitReader;
///Field `PSEL` writer - Packet Count Interrupt Select
pub type PSEL_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bits 0:7 - Receive Interrupt Watchdog Timer Count
    #[inline(always)]
    pub fn rwt(&self) -> RWT_R {
        RWT_R::new((self.bits & 0xff) as u8)
    }
    ///Bits 8:12 - Rx Idle Timer Window
    #[inline(always)]
    pub fn itw(&self) -> ITW_R {
        ITW_R::new(((self.bits >> 8) & 0x1f) as u8)
    }
    ///Bits 16:17 - Receive Interrupt Watchdog Timer Count Units
    #[inline(always)]
    pub fn rwtu(&self) -> RWTU_R {
        RWTU_R::new(((self.bits >> 16) & 3) as u8)
    }
    ///Bits 18:19 - Rx Idle Timer Count Units
    #[inline(always)]
    pub fn itcu(&self) -> ITCU_R {
        ITCU_R::new(((self.bits >> 18) & 3) as u8)
    }
    ///Bits 20:29 - Receive Byte Count Threshold
    #[inline(always)]
    pub fn rbct(&self) -> RBCT_R {
        RBCT_R::new(((self.bits >> 20) & 0x03ff) as u16)
    }
    ///Bit 31 - Packet Count Interrupt Select
    #[inline(always)]
    pub fn psel(&self) -> PSEL_R {
        PSEL_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACRXIWTR")
            .field("rwt", &self.rwt())
            .field("itw", &self.itw())
            .field("rwtu", &self.rwtu())
            .field("itcu", &self.itcu())
            .field("rbct", &self.rbct())
            .field("psel", &self.psel())
            .finish()
    }
}
impl W {
    ///Bits 0:7 - Receive Interrupt Watchdog Timer Count
    #[inline(always)]
    pub fn rwt(&mut self) -> RWT_W<'_, DMACRXIWTRrs> {
        RWT_W::new(self, 0)
    }
    ///Bits 8:12 - Rx Idle Timer Window
    #[inline(always)]
    pub fn itw(&mut self) -> ITW_W<'_, DMACRXIWTRrs> {
        ITW_W::new(self, 8)
    }
    ///Bits 16:17 - Receive Interrupt Watchdog Timer Count Units
    #[inline(always)]
    pub fn rwtu(&mut self) -> RWTU_W<'_, DMACRXIWTRrs> {
        RWTU_W::new(self, 16)
    }
    ///Bits 18:19 - Rx Idle Timer Count Units
    #[inline(always)]
    pub fn itcu(&mut self) -> ITCU_W<'_, DMACRXIWTRrs> {
        ITCU_W::new(self, 18)
    }
    ///Bits 20:29 - Receive Byte Count Threshold
    #[inline(always)]
    pub fn rbct(&mut self) -> RBCT_W<'_, DMACRXIWTRrs> {
        RBCT_W::new(self, 20)
    }
    ///Bit 31 - Packet Count Interrupt Select
    #[inline(always)]
    pub fn psel(&mut self) -> PSEL_W<'_, DMACRXIWTRrs> {
        PSEL_W::new(self, 31)
    }
}
/**Channel Rx interrupt watchdog timer register

You can [`read`](crate::Reg::read) this register and get [`dmacrxiwtr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmacrxiwtr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#ETH:DMACRXIWTR)*/
pub struct DMACRXIWTRrs;
impl crate::RegisterSpec for DMACRXIWTRrs {
    type Ux = u32;
}
///`read()` method returns [`dmacrxiwtr::R`](R) reader structure
impl crate::Readable for DMACRXIWTRrs {}
///`write(|w| ..)` method takes [`dmacrxiwtr::W`](W) writer structure
impl crate::Writable for DMACRXIWTRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets DMACRXIWTR to value 0
impl crate::Resettable for DMACRXIWTRrs {}
