///Register `CFGR2` reader
pub type R = crate::R<CFGR2rs>;
///Register `CFGR2` writer
pub type W = crate::W<CFGR2rs>;
///Field `HPRE` reader - AHB prescaler
pub type HPRE_R = crate::FieldReader;
///Field `HPRE` writer - AHB prescaler
pub type HPRE_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `PPRE1` reader - APB low-speed prescaler (APB1)
pub type PPRE1_R = crate::FieldReader;
///Field `PPRE1` writer - APB low-speed prescaler (APB1)
pub type PPRE1_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `PPRE2` reader - APB high-speed prescaler (APB2)
pub type PPRE2_R = crate::FieldReader;
///Field `PPRE2` writer - APB high-speed prescaler (APB2)
pub type PPRE2_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `PPRE3` reader - APB low-speed prescaler (APB3)
pub type PPRE3_R = crate::FieldReader;
///Field `PPRE3` writer - APB low-speed prescaler (APB3)
pub type PPRE3_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `AHB1DIS` reader - AHB1 clock disable
pub type AHB1DIS_R = crate::BitReader;
///Field `AHB1DIS` writer - AHB1 clock disable
pub type AHB1DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `AHB2DIS` reader - AHB2 clock disable
pub type AHB2DIS_R = crate::BitReader;
///Field `AHB2DIS` writer - AHB2 clock disable
pub type AHB2DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `AHB4DIS` reader - AHB4 clock disable
pub type AHB4DIS_R = crate::BitReader;
///Field `AHB4DIS` writer - AHB4 clock disable
pub type AHB4DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `APB1DIS` reader - APB1 clock disable value
pub type APB1DIS_R = crate::BitReader;
///Field `APB1DIS` writer - APB1 clock disable value
pub type APB1DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `APB2DIS` reader - APB2 clock disable value
pub type APB2DIS_R = crate::BitReader;
///Field `APB2DIS` writer - APB2 clock disable value
pub type APB2DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `APB3DIS` reader - APB3 clock disable value.
pub type APB3DIS_R = crate::BitReader;
///Field `APB3DIS` writer - APB3 clock disable value.
pub type APB3DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bits 0:3 - AHB prescaler
    #[inline(always)]
    pub fn hpre(&self) -> HPRE_R {
        HPRE_R::new((self.bits & 0x0f) as u8)
    }
    ///Bits 4:6 - APB low-speed prescaler (APB1)
    #[inline(always)]
    pub fn ppre1(&self) -> PPRE1_R {
        PPRE1_R::new(((self.bits >> 4) & 7) as u8)
    }
    ///Bits 8:10 - APB high-speed prescaler (APB2)
    #[inline(always)]
    pub fn ppre2(&self) -> PPRE2_R {
        PPRE2_R::new(((self.bits >> 8) & 7) as u8)
    }
    ///Bits 12:14 - APB low-speed prescaler (APB3)
    #[inline(always)]
    pub fn ppre3(&self) -> PPRE3_R {
        PPRE3_R::new(((self.bits >> 12) & 7) as u8)
    }
    ///Bit 16 - AHB1 clock disable
    #[inline(always)]
    pub fn ahb1dis(&self) -> AHB1DIS_R {
        AHB1DIS_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bit 17 - AHB2 clock disable
    #[inline(always)]
    pub fn ahb2dis(&self) -> AHB2DIS_R {
        AHB2DIS_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 19 - AHB4 clock disable
    #[inline(always)]
    pub fn ahb4dis(&self) -> AHB4DIS_R {
        AHB4DIS_R::new(((self.bits >> 19) & 1) != 0)
    }
    ///Bit 20 - APB1 clock disable value
    #[inline(always)]
    pub fn apb1dis(&self) -> APB1DIS_R {
        APB1DIS_R::new(((self.bits >> 20) & 1) != 0)
    }
    ///Bit 21 - APB2 clock disable value
    #[inline(always)]
    pub fn apb2dis(&self) -> APB2DIS_R {
        APB2DIS_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 22 - APB3 clock disable value.
    #[inline(always)]
    pub fn apb3dis(&self) -> APB3DIS_R {
        APB3DIS_R::new(((self.bits >> 22) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CFGR2")
            .field("hpre", &self.hpre())
            .field("ppre1", &self.ppre1())
            .field("ppre2", &self.ppre2())
            .field("ppre3", &self.ppre3())
            .field("ahb1dis", &self.ahb1dis())
            .field("ahb2dis", &self.ahb2dis())
            .field("ahb4dis", &self.ahb4dis())
            .field("apb1dis", &self.apb1dis())
            .field("apb2dis", &self.apb2dis())
            .field("apb3dis", &self.apb3dis())
            .finish()
    }
}
impl W {
    ///Bits 0:3 - AHB prescaler
    #[inline(always)]
    pub fn hpre(&mut self) -> HPRE_W<'_, CFGR2rs> {
        HPRE_W::new(self, 0)
    }
    ///Bits 4:6 - APB low-speed prescaler (APB1)
    #[inline(always)]
    pub fn ppre1(&mut self) -> PPRE1_W<'_, CFGR2rs> {
        PPRE1_W::new(self, 4)
    }
    ///Bits 8:10 - APB high-speed prescaler (APB2)
    #[inline(always)]
    pub fn ppre2(&mut self) -> PPRE2_W<'_, CFGR2rs> {
        PPRE2_W::new(self, 8)
    }
    ///Bits 12:14 - APB low-speed prescaler (APB3)
    #[inline(always)]
    pub fn ppre3(&mut self) -> PPRE3_W<'_, CFGR2rs> {
        PPRE3_W::new(self, 12)
    }
    ///Bit 16 - AHB1 clock disable
    #[inline(always)]
    pub fn ahb1dis(&mut self) -> AHB1DIS_W<'_, CFGR2rs> {
        AHB1DIS_W::new(self, 16)
    }
    ///Bit 17 - AHB2 clock disable
    #[inline(always)]
    pub fn ahb2dis(&mut self) -> AHB2DIS_W<'_, CFGR2rs> {
        AHB2DIS_W::new(self, 17)
    }
    ///Bit 19 - AHB4 clock disable
    #[inline(always)]
    pub fn ahb4dis(&mut self) -> AHB4DIS_W<'_, CFGR2rs> {
        AHB4DIS_W::new(self, 19)
    }
    ///Bit 20 - APB1 clock disable value
    #[inline(always)]
    pub fn apb1dis(&mut self) -> APB1DIS_W<'_, CFGR2rs> {
        APB1DIS_W::new(self, 20)
    }
    ///Bit 21 - APB2 clock disable value
    #[inline(always)]
    pub fn apb2dis(&mut self) -> APB2DIS_W<'_, CFGR2rs> {
        APB2DIS_W::new(self, 21)
    }
    ///Bit 22 - APB3 clock disable value.
    #[inline(always)]
    pub fn apb3dis(&mut self) -> APB3DIS_W<'_, CFGR2rs> {
        APB3DIS_W::new(self, 22)
    }
}
/**RCC CPU domain clock configuration register 2

You can [`read`](crate::Reg::read) this register and get [`cfgr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfgr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#RCC:CFGR2)*/
pub struct CFGR2rs;
impl crate::RegisterSpec for CFGR2rs {
    type Ux = u32;
}
///`read()` method returns [`cfgr2::R`](R) reader structure
impl crate::Readable for CFGR2rs {}
///`write(|w| ..)` method takes [`cfgr2::W`](W) writer structure
impl crate::Writable for CFGR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CFGR2 to value 0
impl crate::Resettable for CFGR2rs {}
