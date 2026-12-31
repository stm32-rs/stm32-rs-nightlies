///Register `MACTXDTI` reader
pub type R = crate::R<MACTXDTIrs>;
///Register `MACTXDTI` writer
pub type W = crate::W<MACTXDTIrs>;
///Field `TXNS` reader - Transmit domain time increment value in nanoseconds
pub type TXNS_R = crate::FieldReader<u16>;
///Field `TXNS` writer - Transmit domain time increment value in nanoseconds
pub type TXNS_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    ///Bits 16:31 - Transmit domain time increment value in nanoseconds
    #[inline(always)]
    pub fn txns(&self) -> TXNS_R {
        TXNS_R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MACTXDTI")
            .field("txns", &self.txns())
            .finish()
    }
}
impl W {
    ///Bits 16:31 - Transmit domain time increment value in nanoseconds
    #[inline(always)]
    pub fn txns(&mut self) -> TXNS_W<'_, MACTXDTIrs> {
        TXNS_W::new(self, 16)
    }
}
/**Tx domain time increment register

You can [`read`](crate::Reg::read) this register and get [`mactxdti::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mactxdti::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#ETH:MACTXDTI)*/
pub struct MACTXDTIrs;
impl crate::RegisterSpec for MACTXDTIrs {
    type Ux = u32;
}
///`read()` method returns [`mactxdti::R`](R) reader structure
impl crate::Readable for MACTXDTIrs {}
///`write(|w| ..)` method takes [`mactxdti::W`](W) writer structure
impl crate::Writable for MACTXDTIrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets MACTXDTI to value 0
impl crate::Resettable for MACTXDTIrs {}
