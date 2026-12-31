///Register `DBG_VALR` reader
pub type R = crate::R<DBG_VALRrs>;
///Field `VAL_RDY` reader - Validation ready.
pub type VAL_RDY_R = crate::BitReader;
///Field `VAL_OEMKEY` reader - Validation of the OEMKEY.
pub type VAL_OEMKEY_R = crate::BitReader;
impl R {
    ///Bit 0 - Validation ready.
    #[inline(always)]
    pub fn val_rdy(&self) -> VAL_RDY_R {
        VAL_RDY_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Validation of the OEMKEY.
    #[inline(always)]
    pub fn val_oemkey(&self) -> VAL_OEMKEY_R {
        VAL_OEMKEY_R::new(((self.bits >> 1) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DBG_VALR")
            .field("val_rdy", &self.val_rdy())
            .field("val_oemkey", &self.val_oemkey())
            .finish()
    }
}
/**DBGMCU debug OEMKEY validation register

You can [`read`](crate::Reg::read) this register and get [`dbg_valr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C551.html#DBGMCU:DBG_VALR)*/
pub struct DBG_VALRrs;
impl crate::RegisterSpec for DBG_VALRrs {
    type Ux = u32;
}
///`read()` method returns [`dbg_valr::R`](R) reader structure
impl crate::Readable for DBG_VALRrs {}
///`reset()` method sets DBG_VALR to value 0
impl crate::Resettable for DBG_VALRrs {}
