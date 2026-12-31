///Register `MACWJBTR` reader
pub type R = crate::R<MACWJBTRrs>;
///Register `MACWJBTR` writer
pub type W = crate::W<MACWJBTRrs>;
///Field `WTO` reader - Watchdog Timeout
pub type WTO_R = crate::FieldReader;
///Field `WTO` writer - Watchdog Timeout
pub type WTO_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `PWE` reader - Programmable Watchdog Enable
pub type PWE_R = crate::BitReader;
///Field `PWE` writer - Programmable Watchdog Enable
pub type PWE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `JTO` reader - Jabber Timeout
pub type JTO_R = crate::FieldReader;
///Field `JTO` writer - Jabber Timeout
pub type JTO_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `PJE` reader - Programmable Jabber Enable
pub type PJE_R = crate::BitReader;
///Field `PJE` writer - Programmable Jabber Enable
pub type PJE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bits 0:3 - Watchdog Timeout
    #[inline(always)]
    pub fn wto(&self) -> WTO_R {
        WTO_R::new((self.bits & 0x0f) as u8)
    }
    ///Bit 8 - Programmable Watchdog Enable
    #[inline(always)]
    pub fn pwe(&self) -> PWE_R {
        PWE_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bits 16:19 - Jabber Timeout
    #[inline(always)]
    pub fn jto(&self) -> JTO_R {
        JTO_R::new(((self.bits >> 16) & 0x0f) as u8)
    }
    ///Bit 24 - Programmable Jabber Enable
    #[inline(always)]
    pub fn pje(&self) -> PJE_R {
        PJE_R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MACWJBTR")
            .field("wto", &self.wto())
            .field("pwe", &self.pwe())
            .field("jto", &self.jto())
            .field("pje", &self.pje())
            .finish()
    }
}
impl W {
    ///Bits 0:3 - Watchdog Timeout
    #[inline(always)]
    pub fn wto(&mut self) -> WTO_W<'_, MACWJBTRrs> {
        WTO_W::new(self, 0)
    }
    ///Bit 8 - Programmable Watchdog Enable
    #[inline(always)]
    pub fn pwe(&mut self) -> PWE_W<'_, MACWJBTRrs> {
        PWE_W::new(self, 8)
    }
    ///Bits 16:19 - Jabber Timeout
    #[inline(always)]
    pub fn jto(&mut self) -> JTO_W<'_, MACWJBTRrs> {
        JTO_W::new(self, 16)
    }
    ///Bit 24 - Programmable Jabber Enable
    #[inline(always)]
    pub fn pje(&mut self) -> PJE_W<'_, MACWJBTRrs> {
        PJE_W::new(self, 24)
    }
}
/**Watchdog and jabber timeout register

You can [`read`](crate::Reg::read) this register and get [`macwjbtr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`macwjbtr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#ETH:MACWJBTR)*/
pub struct MACWJBTRrs;
impl crate::RegisterSpec for MACWJBTRrs {
    type Ux = u32;
}
///`read()` method returns [`macwjbtr::R`](R) reader structure
impl crate::Readable for MACWJBTRrs {}
///`write(|w| ..)` method takes [`macwjbtr::W`](W) writer structure
impl crate::Writable for MACWJBTRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets MACWJBTR to value 0
impl crate::Resettable for MACWJBTRrs {}
