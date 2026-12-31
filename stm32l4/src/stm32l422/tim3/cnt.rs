///Register `CNT` reader
pub type R = crate::R<CNTrs>;
///Register `CNT` writer
pub type W = crate::W<CNTrs>;
///Field `CNT` reader - Counter value
pub type CNT_R = crate::FieldReader<u16>;
///Field `CNT` writer - Counter value
pub type CNT_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
///Field `CNT_M` reader - Most significant part counter value
pub type CNT_M_R = crate::FieldReader<u16>;
///Field `CNT_M` writer - Most significant part counter value
pub type CNT_M_W<'a, REG> = crate::FieldWriter<'a, REG, 15, u16>;
///Field `CNT_31` reader - Value depends on IUFREMAP in TIMx_CR1.
pub type CNT_31_R = crate::BitReader;
///Field `CNT_31` writer - Value depends on IUFREMAP in TIMx_CR1.
pub type CNT_31_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bits 0:15 - Counter value
    #[inline(always)]
    pub fn cnt(&self) -> CNT_R {
        CNT_R::new((self.bits & 0xffff) as u16)
    }
    ///Bits 16:30 - Most significant part counter value
    #[inline(always)]
    pub fn cnt_m(&self) -> CNT_M_R {
        CNT_M_R::new(((self.bits >> 16) & 0x7fff) as u16)
    }
    ///Bit 31 - Value depends on IUFREMAP in TIMx_CR1.
    #[inline(always)]
    pub fn cnt_31(&self) -> CNT_31_R {
        CNT_31_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CNT")
            .field("cnt_m", &self.cnt_m())
            .field("cnt", &self.cnt())
            .field("cnt_31", &self.cnt_31())
            .finish()
    }
}
impl W {
    ///Bits 0:15 - Counter value
    #[inline(always)]
    pub fn cnt(&mut self) -> CNT_W<'_, CNTrs> {
        CNT_W::new(self, 0)
    }
    ///Bits 16:30 - Most significant part counter value
    #[inline(always)]
    pub fn cnt_m(&mut self) -> CNT_M_W<'_, CNTrs> {
        CNT_M_W::new(self, 16)
    }
    ///Bit 31 - Value depends on IUFREMAP in TIMx_CR1.
    #[inline(always)]
    pub fn cnt_31(&mut self) -> CNT_31_W<'_, CNTrs> {
        CNT_31_W::new(self, 31)
    }
}
/**counter

You can [`read`](crate::Reg::read) this register and get [`cnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L422.html#TIM3:CNT)*/
pub struct CNTrs;
impl crate::RegisterSpec for CNTrs {
    type Ux = u32;
}
///`read()` method returns [`cnt::R`](R) reader structure
impl crate::Readable for CNTrs {}
///`write(|w| ..)` method takes [`cnt::W`](W) writer structure
impl crate::Writable for CNTrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CNT to value 0
impl crate::Resettable for CNTrs {}
