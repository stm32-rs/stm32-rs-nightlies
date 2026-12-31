///Register `DMACTXRLR` reader
pub type R = crate::R<DMACTXRLRrs>;
///Register `DMACTXRLR` writer
pub type W = crate::W<DMACTXRLRrs>;
///Field `TDRL` reader - Transmit Descriptor Ring Length
pub type TDRL_R = crate::FieldReader<u16>;
///Field `TDRL` writer - Transmit Descriptor Ring Length
pub type TDRL_W<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    ///Bits 0:9 - Transmit Descriptor Ring Length
    #[inline(always)]
    pub fn tdrl(&self) -> TDRL_R {
        TDRL_R::new((self.bits & 0x03ff) as u16)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTXRLR")
            .field("tdrl", &self.tdrl())
            .finish()
    }
}
impl W {
    ///Bits 0:9 - Transmit Descriptor Ring Length
    #[inline(always)]
    pub fn tdrl(&mut self) -> TDRL_W<'_, DMACTXRLRrs> {
        TDRL_W::new(self, 0)
    }
}
/**Channel Tx descriptor ring length register

You can [`read`](crate::Reg::read) this register and get [`dmactxrlr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactxrlr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#ETH:DMACTXRLR)*/
pub struct DMACTXRLRrs;
impl crate::RegisterSpec for DMACTXRLRrs {
    type Ux = u32;
}
///`read()` method returns [`dmactxrlr::R`](R) reader structure
impl crate::Readable for DMACTXRLRrs {}
///`write(|w| ..)` method takes [`dmactxrlr::W`](W) writer structure
impl crate::Writable for DMACTXRLRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets DMACTXRLR to value 0
impl crate::Resettable for DMACTXRLRrs {}
