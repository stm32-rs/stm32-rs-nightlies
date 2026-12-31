///Register `DBG_BSKEY_PWD` writer
pub type W = crate::W<DBG_BSKEY_PWDrs>;
///Field `DBG_BSKEY_PWD` writer - Boundary scan key
pub type DBG_BSKEY_PWD_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl core::fmt::Debug for crate::generic::Reg<DBG_BSKEY_PWDrs> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    ///Bits 0:31 - Boundary scan key
    #[inline(always)]
    pub fn dbg_bskey_pwd(&mut self) -> DBG_BSKEY_PWD_W<'_, DBG_BSKEY_PWDrs> {
        DBG_BSKEY_PWD_W::new(self, 0)
    }
}
/**DBGMCU Boundary Scan KEY password register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_bskey_pwd::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#DBGMCU:DBG_BSKEY_PWD)*/
pub struct DBG_BSKEY_PWDrs;
impl crate::RegisterSpec for DBG_BSKEY_PWDrs {
    type Ux = u32;
}
///`write(|w| ..)` method takes [`dbg_bskey_pwd::W`](W) writer structure
impl crate::Writable for DBG_BSKEY_PWDrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets DBG_BSKEY_PWD to value 0
impl crate::Resettable for DBG_BSKEY_PWDrs {}
