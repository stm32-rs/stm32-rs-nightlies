///Register `MPR1` reader
pub type R = crate::R<MPR1rs>;
///Register `MPR1` writer
pub type W = crate::W<MPR1rs>;
///Field `BK1M` reader - Break mode for tim_oc1 output
pub type BK1M_R = crate::FieldReader;
///Field `BK1M` writer - Break mode for tim_oc1 output
pub type BK1M_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `BK1NM` reader - Break mode for tim_oc1n output
pub type BK1NM_R = crate::FieldReader;
///Field `BK1NM` writer - Break mode for tim_oc1n output
pub type BK1NM_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `BK2M` reader - Break mode for tim_oc2 output
pub type BK2M_R = crate::FieldReader;
///Field `BK2M` writer - Break mode for tim_oc2 output
pub type BK2M_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `BK2NM` reader - Break mode for tim_oc2n output
pub type BK2NM_R = crate::FieldReader;
///Field `BK2NM` writer - Break mode for tim_oc2n output
pub type BK2NM_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `BK3M` reader - Break mode for tim_oc3 output
pub type BK3M_R = crate::FieldReader;
///Field `BK3M` writer - Break mode for tim_oc3 output
pub type BK3M_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `BK3NM` reader - Break mode for tim_oc3n output
pub type BK3NM_R = crate::FieldReader;
///Field `BK3NM` writer - Break mode for tim_oc3n output
pub type BK3NM_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `BK4M` reader - Break mode for tim_oc4 output
pub type BK4M_R = crate::FieldReader;
///Field `BK4M` writer - Break mode for tim_oc4 output
pub type BK4M_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `BK4NM` reader - Break mode for tim_oc4n output
pub type BK4NM_R = crate::FieldReader;
///Field `BK4NM` writer - Break mode for tim_oc4n output
pub type BK4NM_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    ///Bits 0:1 - Break mode for tim_oc1 output
    #[inline(always)]
    pub fn bk1m(&self) -> BK1M_R {
        BK1M_R::new((self.bits & 3) as u8)
    }
    ///Bits 2:3 - Break mode for tim_oc1n output
    #[inline(always)]
    pub fn bk1nm(&self) -> BK1NM_R {
        BK1NM_R::new(((self.bits >> 2) & 3) as u8)
    }
    ///Bits 4:5 - Break mode for tim_oc2 output
    #[inline(always)]
    pub fn bk2m(&self) -> BK2M_R {
        BK2M_R::new(((self.bits >> 4) & 3) as u8)
    }
    ///Bits 6:7 - Break mode for tim_oc2n output
    #[inline(always)]
    pub fn bk2nm(&self) -> BK2NM_R {
        BK2NM_R::new(((self.bits >> 6) & 3) as u8)
    }
    ///Bits 8:9 - Break mode for tim_oc3 output
    #[inline(always)]
    pub fn bk3m(&self) -> BK3M_R {
        BK3M_R::new(((self.bits >> 8) & 3) as u8)
    }
    ///Bits 10:11 - Break mode for tim_oc3n output
    #[inline(always)]
    pub fn bk3nm(&self) -> BK3NM_R {
        BK3NM_R::new(((self.bits >> 10) & 3) as u8)
    }
    ///Bits 12:13 - Break mode for tim_oc4 output
    #[inline(always)]
    pub fn bk4m(&self) -> BK4M_R {
        BK4M_R::new(((self.bits >> 12) & 3) as u8)
    }
    ///Bits 14:15 - Break mode for tim_oc4n output
    #[inline(always)]
    pub fn bk4nm(&self) -> BK4NM_R {
        BK4NM_R::new(((self.bits >> 14) & 3) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MPR1")
            .field("bk1m", &self.bk1m())
            .field("bk1nm", &self.bk1nm())
            .field("bk2m", &self.bk2m())
            .field("bk2nm", &self.bk2nm())
            .field("bk3m", &self.bk3m())
            .field("bk3nm", &self.bk3nm())
            .field("bk4m", &self.bk4m())
            .field("bk4nm", &self.bk4nm())
            .finish()
    }
}
impl W {
    ///Bits 0:1 - Break mode for tim_oc1 output
    #[inline(always)]
    pub fn bk1m(&mut self) -> BK1M_W<'_, MPR1rs> {
        BK1M_W::new(self, 0)
    }
    ///Bits 2:3 - Break mode for tim_oc1n output
    #[inline(always)]
    pub fn bk1nm(&mut self) -> BK1NM_W<'_, MPR1rs> {
        BK1NM_W::new(self, 2)
    }
    ///Bits 4:5 - Break mode for tim_oc2 output
    #[inline(always)]
    pub fn bk2m(&mut self) -> BK2M_W<'_, MPR1rs> {
        BK2M_W::new(self, 4)
    }
    ///Bits 6:7 - Break mode for tim_oc2n output
    #[inline(always)]
    pub fn bk2nm(&mut self) -> BK2NM_W<'_, MPR1rs> {
        BK2NM_W::new(self, 6)
    }
    ///Bits 8:9 - Break mode for tim_oc3 output
    #[inline(always)]
    pub fn bk3m(&mut self) -> BK3M_W<'_, MPR1rs> {
        BK3M_W::new(self, 8)
    }
    ///Bits 10:11 - Break mode for tim_oc3n output
    #[inline(always)]
    pub fn bk3nm(&mut self) -> BK3NM_W<'_, MPR1rs> {
        BK3NM_W::new(self, 10)
    }
    ///Bits 12:13 - Break mode for tim_oc4 output
    #[inline(always)]
    pub fn bk4m(&mut self) -> BK4M_W<'_, MPR1rs> {
        BK4M_W::new(self, 12)
    }
    ///Bits 14:15 - Break mode for tim_oc4n output
    #[inline(always)]
    pub fn bk4nm(&mut self) -> BK4NM_W<'_, MPR1rs> {
        BK4NM_W::new(self, 14)
    }
}
/**TIM multilevel protection register 1

You can [`read`](crate::Reg::read) this register and get [`mpr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mpr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#TIM8:MPR1)*/
pub struct MPR1rs;
impl crate::RegisterSpec for MPR1rs {
    type Ux = u32;
}
///`read()` method returns [`mpr1::R`](R) reader structure
impl crate::Readable for MPR1rs {}
///`write(|w| ..)` method takes [`mpr1::W`](W) writer structure
impl crate::Writable for MPR1rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets MPR1 to value 0
impl crate::Resettable for MPR1rs {}
