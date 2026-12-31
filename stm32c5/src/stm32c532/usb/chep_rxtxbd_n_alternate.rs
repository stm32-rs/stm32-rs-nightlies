///Register `CHEP_RXTXBD_n_alternate` reader
pub type R = crate::R<CHEP_RXTXBD_N_ALTERNATErs>;
///Register `CHEP_RXTXBD_n_alternate` writer
pub type W = crate::W<CHEP_RXTXBD_N_ALTERNATErs>;
///Field `ADDR_TX` reader - Transmission buffer address
pub type ADDR_TX_R = crate::FieldReader<u16>;
///Field `ADDR_TX` writer - Transmission buffer address
pub type ADDR_TX_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
///Field `COUNT_TX` reader - Transmission byte count
pub type COUNT_TX_R = crate::FieldReader<u16>;
///Field `COUNT_TX` writer - Transmission byte count
pub type COUNT_TX_W<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    ///Bits 0:15 - Transmission buffer address
    #[inline(always)]
    pub fn addr_tx(&self) -> ADDR_TX_R {
        ADDR_TX_R::new((self.bits & 0xffff) as u16)
    }
    ///Bits 16:25 - Transmission byte count
    #[inline(always)]
    pub fn count_tx(&self) -> COUNT_TX_R {
        COUNT_TX_R::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CHEP_RXTXBD_n_alternate")
            .field("addr_tx", &self.addr_tx())
            .field("count_tx", &self.count_tx())
            .finish()
    }
}
impl W {
    ///Bits 0:15 - Transmission buffer address
    #[inline(always)]
    pub fn addr_tx(&mut self) -> ADDR_TX_W<'_, CHEP_RXTXBD_N_ALTERNATErs> {
        ADDR_TX_W::new(self, 0)
    }
    ///Bits 16:25 - Transmission byte count
    #[inline(always)]
    pub fn count_tx(&mut self) -> COUNT_TX_W<'_, CHEP_RXTXBD_N_ALTERNATErs> {
        COUNT_TX_W::new(self, 16)
    }
}
/**

You can [`read`](crate::Reg::read) this register and get [`chep_rxtxbd_n_alternate::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chep_rxtxbd_n_alternate::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#USB:CHEP_RXTXBD_n_alternate)*/
pub struct CHEP_RXTXBD_N_ALTERNATErs;
impl crate::RegisterSpec for CHEP_RXTXBD_N_ALTERNATErs {
    type Ux = u32;
}
///`read()` method returns [`chep_rxtxbd_n_alternate::R`](R) reader structure
impl crate::Readable for CHEP_RXTXBD_N_ALTERNATErs {}
///`write(|w| ..)` method takes [`chep_rxtxbd_n_alternate::W`](W) writer structure
impl crate::Writable for CHEP_RXTXBD_N_ALTERNATErs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CHEP_RXTXBD_n_alternate to value 0
impl crate::Resettable for CHEP_RXTXBD_N_ALTERNATErs {}
