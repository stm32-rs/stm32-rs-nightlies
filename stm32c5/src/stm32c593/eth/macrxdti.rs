///Register `MACRXDTI` reader
pub type R = crate::R<MACRXDTIrs>;
///Register `MACRXDTI` writer
pub type W = crate::W<MACRXDTIrs>;
///Field `RXNS` reader - Receive domain time increment value in nanoseconds
pub type RXNS_R = crate::FieldReader<u16>;
///Field `RXNS` writer - Receive domain time increment value in nanoseconds
pub type RXNS_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    ///Bits 16:31 - Receive domain time increment value in nanoseconds
    #[inline(always)]
    pub fn rxns(&self) -> RXNS_R {
        RXNS_R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MACRXDTI")
            .field("rxns", &self.rxns())
            .finish()
    }
}
impl W {
    ///Bits 16:31 - Receive domain time increment value in nanoseconds
    #[inline(always)]
    pub fn rxns(&mut self) -> RXNS_W<'_, MACRXDTIrs> {
        RXNS_W::new(self, 16)
    }
}
/**Rx domain time increment register

You can [`read`](crate::Reg::read) this register and get [`macrxdti::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`macrxdti::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#ETH:MACRXDTI)*/
pub struct MACRXDTIrs;
impl crate::RegisterSpec for MACRXDTIrs {
    type Ux = u32;
}
///`read()` method returns [`macrxdti::R`](R) reader structure
impl crate::Readable for MACRXDTIrs {}
///`write(|w| ..)` method takes [`macrxdti::W`](W) writer structure
impl crate::Writable for MACRXDTIrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets MACRXDTI to value 0
impl crate::Resettable for MACRXDTIrs {}
