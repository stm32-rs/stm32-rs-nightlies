///Register `OOR` reader
pub type R = crate::R<OORrs>;
///Register `OOR` writer
pub type W = crate::W<OORrs>;
///Field `OOS1` reader - Output override state for output tim_oc1
pub type OOS1_R = crate::BitReader;
///Field `OOS1` writer - Output override state for output tim_oc1
pub type OOS1_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OOS1N` reader - Output override state for output tim_oc1n
pub type OOS1N_R = crate::BitReader;
///Field `OOS1N` writer - Output override state for output tim_oc1n
pub type OOS1N_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OOS2` reader - Output override state for output tim_oc2
pub type OOS2_R = crate::BitReader;
///Field `OOS2` writer - Output override state for output tim_oc2
pub type OOS2_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OOS2N` reader - Output override state for output tim_oc2n
pub type OOS2N_R = crate::BitReader;
///Field `OOS2N` writer - Output override state for output tim_oc2n
pub type OOS2N_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OOS3` reader - Output override state for output tim_oc3
pub type OOS3_R = crate::BitReader;
///Field `OOS3` writer - Output override state for output tim_oc3
pub type OOS3_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OOS3N` reader - Output override state for output tim_oc3n
pub type OOS3N_R = crate::BitReader;
///Field `OOS3N` writer - Output override state for output tim_oc3n
pub type OOS3N_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OOS4` reader - Output override state for output tim_oc4
pub type OOS4_R = crate::BitReader;
///Field `OOS4` writer - Output override state for output tim_oc4
pub type OOS4_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OOS4N` reader - Output override state for output tim_oc4n
pub type OOS4N_R = crate::BitReader;
///Field `OOS4N` writer - Output override state for output tim_oc4n
pub type OOS4N_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OOC` reader - Output override control
pub type OOC_R = crate::BitReader;
///Field `OOC` writer - Output override control
pub type OOC_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - Output override state for output tim_oc1
    #[inline(always)]
    pub fn oos1(&self) -> OOS1_R {
        OOS1_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Output override state for output tim_oc1n
    #[inline(always)]
    pub fn oos1n(&self) -> OOS1N_R {
        OOS1N_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Output override state for output tim_oc2
    #[inline(always)]
    pub fn oos2(&self) -> OOS2_R {
        OOS2_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Output override state for output tim_oc2n
    #[inline(always)]
    pub fn oos2n(&self) -> OOS2N_R {
        OOS2N_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Output override state for output tim_oc3
    #[inline(always)]
    pub fn oos3(&self) -> OOS3_R {
        OOS3_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - Output override state for output tim_oc3n
    #[inline(always)]
    pub fn oos3n(&self) -> OOS3N_R {
        OOS3N_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - Output override state for output tim_oc4
    #[inline(always)]
    pub fn oos4(&self) -> OOS4_R {
        OOS4_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - Output override state for output tim_oc4n
    #[inline(always)]
    pub fn oos4n(&self) -> OOS4N_R {
        OOS4N_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 12 - Output override control
    #[inline(always)]
    pub fn ooc(&self) -> OOC_R {
        OOC_R::new(((self.bits >> 12) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OOR")
            .field("oos1", &self.oos1())
            .field("oos1n", &self.oos1n())
            .field("oos2", &self.oos2())
            .field("oos2n", &self.oos2n())
            .field("oos3", &self.oos3())
            .field("oos3n", &self.oos3n())
            .field("oos4", &self.oos4())
            .field("oos4n", &self.oos4n())
            .field("ooc", &self.ooc())
            .finish()
    }
}
impl W {
    ///Bit 0 - Output override state for output tim_oc1
    #[inline(always)]
    pub fn oos1(&mut self) -> OOS1_W<'_, OORrs> {
        OOS1_W::new(self, 0)
    }
    ///Bit 1 - Output override state for output tim_oc1n
    #[inline(always)]
    pub fn oos1n(&mut self) -> OOS1N_W<'_, OORrs> {
        OOS1N_W::new(self, 1)
    }
    ///Bit 2 - Output override state for output tim_oc2
    #[inline(always)]
    pub fn oos2(&mut self) -> OOS2_W<'_, OORrs> {
        OOS2_W::new(self, 2)
    }
    ///Bit 3 - Output override state for output tim_oc2n
    #[inline(always)]
    pub fn oos2n(&mut self) -> OOS2N_W<'_, OORrs> {
        OOS2N_W::new(self, 3)
    }
    ///Bit 4 - Output override state for output tim_oc3
    #[inline(always)]
    pub fn oos3(&mut self) -> OOS3_W<'_, OORrs> {
        OOS3_W::new(self, 4)
    }
    ///Bit 5 - Output override state for output tim_oc3n
    #[inline(always)]
    pub fn oos3n(&mut self) -> OOS3N_W<'_, OORrs> {
        OOS3N_W::new(self, 5)
    }
    ///Bit 6 - Output override state for output tim_oc4
    #[inline(always)]
    pub fn oos4(&mut self) -> OOS4_W<'_, OORrs> {
        OOS4_W::new(self, 6)
    }
    ///Bit 7 - Output override state for output tim_oc4n
    #[inline(always)]
    pub fn oos4n(&mut self) -> OOS4N_W<'_, OORrs> {
        OOS4N_W::new(self, 7)
    }
    ///Bit 12 - Output override control
    #[inline(always)]
    pub fn ooc(&mut self) -> OOC_W<'_, OORrs> {
        OOC_W::new(self, 12)
    }
}
/**TIM output override register

You can [`read`](crate::Reg::read) this register and get [`oor::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`oor::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#TIM1:OOR)*/
pub struct OORrs;
impl crate::RegisterSpec for OORrs {
    type Ux = u32;
}
///`read()` method returns [`oor::R`](R) reader structure
impl crate::Readable for OORrs {}
///`write(|w| ..)` method takes [`oor::W`](W) writer structure
impl crate::Writable for OORrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets OOR to value 0
impl crate::Resettable for OORrs {}
