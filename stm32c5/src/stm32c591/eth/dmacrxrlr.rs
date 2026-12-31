///Register `DMACRXRLR` reader
pub type R = crate::R<DMACRXRLRrs>;
///Register `DMACRXRLR` writer
pub type W = crate::W<DMACRXRLRrs>;
///Field `RDRL` reader - Receive Descriptor Ring Length
pub type RDRL_R = crate::FieldReader<u16>;
///Field `RDRL` writer - Receive Descriptor Ring Length
pub type RDRL_W<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
///Field `ARBS` reader - Alternate Receive Buffer Size
pub type ARBS_R = crate::FieldReader;
///Field `ARBS` writer - Alternate Receive Buffer Size
pub type ARBS_W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    ///Bits 0:9 - Receive Descriptor Ring Length
    #[inline(always)]
    pub fn rdrl(&self) -> RDRL_R {
        RDRL_R::new((self.bits & 0x03ff) as u16)
    }
    ///Bits 16:23 - Alternate Receive Buffer Size
    #[inline(always)]
    pub fn arbs(&self) -> ARBS_R {
        ARBS_R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACRXRLR")
            .field("rdrl", &self.rdrl())
            .field("arbs", &self.arbs())
            .finish()
    }
}
impl W {
    ///Bits 0:9 - Receive Descriptor Ring Length
    #[inline(always)]
    pub fn rdrl(&mut self) -> RDRL_W<'_, DMACRXRLRrs> {
        RDRL_W::new(self, 0)
    }
    ///Bits 16:23 - Alternate Receive Buffer Size
    #[inline(always)]
    pub fn arbs(&mut self) -> ARBS_W<'_, DMACRXRLRrs> {
        ARBS_W::new(self, 16)
    }
}
/**Channel Rx descriptor ring length register

You can [`read`](crate::Reg::read) this register and get [`dmacrxrlr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmacrxrlr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#ETH:DMACRXRLR)*/
pub struct DMACRXRLRrs;
impl crate::RegisterSpec for DMACRXRLRrs {
    type Ux = u32;
}
///`read()` method returns [`dmacrxrlr::R`](R) reader structure
impl crate::Readable for DMACRXRLRrs {}
///`write(|w| ..)` method takes [`dmacrxrlr::W`](W) writer structure
impl crate::Writable for DMACRXRLRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets DMACRXRLR to value 0
impl crate::Resettable for DMACRXRLRrs {}
