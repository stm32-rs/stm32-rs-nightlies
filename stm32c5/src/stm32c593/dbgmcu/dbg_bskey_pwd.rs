///Register `DBG_BSKEY_PWD` reader
pub type R = crate::R<DBG_BSKEY_PWDrs>;
///Register `DBG_BSKEY_PWD` writer
pub type W = crate::W<DBG_BSKEY_PWDrs>;
///Field `DBG_BSKEY_PWD` reader - Boundary-scan key (BS key)
pub type DBG_BSKEY_PWD_R = crate::FieldReader<u32>;
///Field `DBG_BSKEY_PWD` writer - Boundary-scan key (BS key)
pub type DBG_BSKEY_PWD_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    ///Bits 0:31 - Boundary-scan key (BS key)
    #[inline(always)]
    pub fn dbg_bskey_pwd(&self) -> DBG_BSKEY_PWD_R {
        DBG_BSKEY_PWD_R::new(self.bits)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DBG_BSKEY_PWD")
            .field("dbg_bskey_pwd", &self.dbg_bskey_pwd())
            .finish()
    }
}
impl W {
    ///Bits 0:31 - Boundary-scan key (BS key)
    #[inline(always)]
    pub fn dbg_bskey_pwd(&mut self) -> DBG_BSKEY_PWD_W<'_, DBG_BSKEY_PWDrs> {
        DBG_BSKEY_PWD_W::new(self, 0)
    }
}
/**DBGMCU boundary-scan key password register

You can [`read`](crate::Reg::read) this register and get [`dbg_bskey_pwd::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_bskey_pwd::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#DBGMCU:DBG_BSKEY_PWD)*/
pub struct DBG_BSKEY_PWDrs;
impl crate::RegisterSpec for DBG_BSKEY_PWDrs {
    type Ux = u32;
}
///`read()` method returns [`dbg_bskey_pwd::R`](R) reader structure
impl crate::Readable for DBG_BSKEY_PWDrs {}
///`write(|w| ..)` method takes [`dbg_bskey_pwd::W`](W) writer structure
impl crate::Writable for DBG_BSKEY_PWDrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets DBG_BSKEY_PWD to value 0
impl crate::Resettable for DBG_BSKEY_PWDrs {}
