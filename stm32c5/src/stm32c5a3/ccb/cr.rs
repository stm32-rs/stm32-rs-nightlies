///Register `CR` reader
pub type R = crate::R<CRrs>;
///Register `CR` writer
pub type W = crate::W<CRrs>;
///Field `CCOP` reader - Coupling and chaining operation
pub type CCOP_R = crate::FieldReader;
///Field `CCOP` writer - Coupling and chaining operation
pub type CCOP_W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
///Field `IPRST` reader - CCB reset
pub type IPRST_R = crate::BitReader;
///Field `IPRST` writer - CCB reset
pub type IPRST_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bits 0:7 - Coupling and chaining operation
    #[inline(always)]
    pub fn ccop(&self) -> CCOP_R {
        CCOP_R::new((self.bits & 0xff) as u8)
    }
    ///Bit 31 - CCB reset
    #[inline(always)]
    pub fn iprst(&self) -> IPRST_R {
        IPRST_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CR")
            .field("ccop", &self.ccop())
            .field("iprst", &self.iprst())
            .finish()
    }
}
impl W {
    ///Bits 0:7 - Coupling and chaining operation
    #[inline(always)]
    pub fn ccop(&mut self) -> CCOP_W<'_, CRrs> {
        CCOP_W::new(self, 0)
    }
    ///Bit 31 - CCB reset
    #[inline(always)]
    pub fn iprst(&mut self) -> IPRST_W<'_, CRrs> {
        IPRST_W::new(self, 31)
    }
}
/**CCB control register

You can [`read`](crate::Reg::read) this register and get [`cr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#CCB:CR)*/
pub struct CRrs;
impl crate::RegisterSpec for CRrs {
    type Ux = u32;
}
///`read()` method returns [`cr::R`](R) reader structure
impl crate::Readable for CRrs {}
///`write(|w| ..)` method takes [`cr::W`](W) writer structure
impl crate::Writable for CRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CR to value 0
impl crate::Resettable for CRrs {}
