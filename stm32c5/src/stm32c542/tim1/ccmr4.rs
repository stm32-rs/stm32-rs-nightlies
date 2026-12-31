///Register `CCMR4` reader
pub type R = crate::R<CCMR4rs>;
///Register `CCMR4` writer
pub type W = crate::W<CCMR4rs>;
///Field `OC7FE` reader - Output compare 7 fast enable
pub type OC7FE_R = crate::BitReader;
///Field `OC7FE` writer - Output compare 7 fast enable
pub type OC7FE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OC7PE` reader - Output compare 7 preload enable
pub type OC7PE_R = crate::BitReader;
///Field `OC7PE` writer - Output compare 7 preload enable
pub type OC7PE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OC7M` reader - OC7M\[2:0\]: Output compare 7 mode
pub type OC7M_R = crate::FieldReader;
///Field `OC7M` writer - OC7M\[2:0\]: Output compare 7 mode
pub type OC7M_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `OC7CE` reader - Output compare 7 clear enable
pub type OC7CE_R = crate::BitReader;
///Field `OC7CE` writer - Output compare 7 clear enable
pub type OC7CE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OC7M_1` reader - OC7M\[4:3\]
pub type OC7M_1_R = crate::FieldReader;
///Field `OC7M_1` writer - OC7M\[4:3\]
pub type OC7M_1_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    ///Bit 2 - Output compare 7 fast enable
    #[inline(always)]
    pub fn oc7fe(&self) -> OC7FE_R {
        OC7FE_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Output compare 7 preload enable
    #[inline(always)]
    pub fn oc7pe(&self) -> OC7PE_R {
        OC7PE_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bits 4:6 - OC7M\[2:0\]: Output compare 7 mode
    #[inline(always)]
    pub fn oc7m(&self) -> OC7M_R {
        OC7M_R::new(((self.bits >> 4) & 7) as u8)
    }
    ///Bit 7 - Output compare 7 clear enable
    #[inline(always)]
    pub fn oc7ce(&self) -> OC7CE_R {
        OC7CE_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bits 16:17 - OC7M\[4:3\]
    #[inline(always)]
    pub fn oc7m_1(&self) -> OC7M_1_R {
        OC7M_1_R::new(((self.bits >> 16) & 3) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCMR4")
            .field("oc7fe", &self.oc7fe())
            .field("oc7pe", &self.oc7pe())
            .field("oc7m", &self.oc7m())
            .field("oc7ce", &self.oc7ce())
            .field("oc7m_1", &self.oc7m_1())
            .finish()
    }
}
impl W {
    ///Bit 2 - Output compare 7 fast enable
    #[inline(always)]
    pub fn oc7fe(&mut self) -> OC7FE_W<'_, CCMR4rs> {
        OC7FE_W::new(self, 2)
    }
    ///Bit 3 - Output compare 7 preload enable
    #[inline(always)]
    pub fn oc7pe(&mut self) -> OC7PE_W<'_, CCMR4rs> {
        OC7PE_W::new(self, 3)
    }
    ///Bits 4:6 - OC7M\[2:0\]: Output compare 7 mode
    #[inline(always)]
    pub fn oc7m(&mut self) -> OC7M_W<'_, CCMR4rs> {
        OC7M_W::new(self, 4)
    }
    ///Bit 7 - Output compare 7 clear enable
    #[inline(always)]
    pub fn oc7ce(&mut self) -> OC7CE_W<'_, CCMR4rs> {
        OC7CE_W::new(self, 7)
    }
    ///Bits 16:17 - OC7M\[4:3\]
    #[inline(always)]
    pub fn oc7m_1(&mut self) -> OC7M_1_W<'_, CCMR4rs> {
        OC7M_1_W::new(self, 16)
    }
}
/**TIM capture/compare mode register 4

You can [`read`](crate::Reg::read) this register and get [`ccmr4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccmr4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#TIM1:CCMR4)*/
pub struct CCMR4rs;
impl crate::RegisterSpec for CCMR4rs {
    type Ux = u32;
}
///`read()` method returns [`ccmr4::R`](R) reader structure
impl crate::Readable for CCMR4rs {}
///`write(|w| ..)` method takes [`ccmr4::W`](W) writer structure
impl crate::Writable for CCMR4rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CCMR4 to value 0
impl crate::Resettable for CCMR4rs {}
