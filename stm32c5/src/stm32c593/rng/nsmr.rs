///Register `NSMR` reader
pub type R = crate::R<NSMRrs>;
///Register `NSMR` writer
pub type W = crate::W<NSMRrs>;
///Field `MOSC1` reader - Mask oscillator i
pub type MOSC1_R = crate::BitReader;
///Field `MOSC1` writer - Mask oscillator i
pub type MOSC1_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MOSC2` reader - Mask oscillator i
pub type MOSC2_R = crate::BitReader;
///Field `MOSC2` writer - Mask oscillator i
pub type MOSC2_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MOSC3` reader - Mask oscillator i
pub type MOSC3_R = crate::BitReader;
///Field `MOSC3` writer - Mask oscillator i
pub type MOSC3_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MOSC4` reader - Mask oscillator i
pub type MOSC4_R = crate::BitReader;
///Field `MOSC4` writer - Mask oscillator i
pub type MOSC4_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MOSC5` reader - Mask oscillator i
pub type MOSC5_R = crate::BitReader;
///Field `MOSC5` writer - Mask oscillator i
pub type MOSC5_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MOSC6` reader - Mask oscillator i
pub type MOSC6_R = crate::BitReader;
///Field `MOSC6` writer - Mask oscillator i
pub type MOSC6_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MOSC7` reader - Mask oscillator i
pub type MOSC7_R = crate::BitReader;
///Field `MOSC7` writer - Mask oscillator i
pub type MOSC7_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MOSC8` reader - Mask oscillator i
pub type MOSC8_R = crate::BitReader;
///Field `MOSC8` writer - Mask oscillator i
pub type MOSC8_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MOSC9` reader - Mask oscillator i
pub type MOSC9_R = crate::BitReader;
///Field `MOSC9` writer - Mask oscillator i
pub type MOSC9_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - Mask oscillator i
    #[inline(always)]
    pub fn mosc1(&self) -> MOSC1_R {
        MOSC1_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Mask oscillator i
    #[inline(always)]
    pub fn mosc2(&self) -> MOSC2_R {
        MOSC2_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Mask oscillator i
    #[inline(always)]
    pub fn mosc3(&self) -> MOSC3_R {
        MOSC3_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Mask oscillator i
    #[inline(always)]
    pub fn mosc4(&self) -> MOSC4_R {
        MOSC4_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Mask oscillator i
    #[inline(always)]
    pub fn mosc5(&self) -> MOSC5_R {
        MOSC5_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - Mask oscillator i
    #[inline(always)]
    pub fn mosc6(&self) -> MOSC6_R {
        MOSC6_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - Mask oscillator i
    #[inline(always)]
    pub fn mosc7(&self) -> MOSC7_R {
        MOSC7_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - Mask oscillator i
    #[inline(always)]
    pub fn mosc8(&self) -> MOSC8_R {
        MOSC8_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - Mask oscillator i
    #[inline(always)]
    pub fn mosc9(&self) -> MOSC9_R {
        MOSC9_R::new(((self.bits >> 8) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NSMR")
            .field("mosc1", &self.mosc1())
            .field("mosc2", &self.mosc2())
            .field("mosc3", &self.mosc3())
            .field("mosc4", &self.mosc4())
            .field("mosc5", &self.mosc5())
            .field("mosc6", &self.mosc6())
            .field("mosc7", &self.mosc7())
            .field("mosc8", &self.mosc8())
            .field("mosc9", &self.mosc9())
            .finish()
    }
}
impl W {
    ///Bit 0 - Mask oscillator i
    #[inline(always)]
    pub fn mosc1(&mut self) -> MOSC1_W<'_, NSMRrs> {
        MOSC1_W::new(self, 0)
    }
    ///Bit 1 - Mask oscillator i
    #[inline(always)]
    pub fn mosc2(&mut self) -> MOSC2_W<'_, NSMRrs> {
        MOSC2_W::new(self, 1)
    }
    ///Bit 2 - Mask oscillator i
    #[inline(always)]
    pub fn mosc3(&mut self) -> MOSC3_W<'_, NSMRrs> {
        MOSC3_W::new(self, 2)
    }
    ///Bit 3 - Mask oscillator i
    #[inline(always)]
    pub fn mosc4(&mut self) -> MOSC4_W<'_, NSMRrs> {
        MOSC4_W::new(self, 3)
    }
    ///Bit 4 - Mask oscillator i
    #[inline(always)]
    pub fn mosc5(&mut self) -> MOSC5_W<'_, NSMRrs> {
        MOSC5_W::new(self, 4)
    }
    ///Bit 5 - Mask oscillator i
    #[inline(always)]
    pub fn mosc6(&mut self) -> MOSC6_W<'_, NSMRrs> {
        MOSC6_W::new(self, 5)
    }
    ///Bit 6 - Mask oscillator i
    #[inline(always)]
    pub fn mosc7(&mut self) -> MOSC7_W<'_, NSMRrs> {
        MOSC7_W::new(self, 6)
    }
    ///Bit 7 - Mask oscillator i
    #[inline(always)]
    pub fn mosc8(&mut self) -> MOSC8_W<'_, NSMRrs> {
        MOSC8_W::new(self, 7)
    }
    ///Bit 8 - Mask oscillator i
    #[inline(always)]
    pub fn mosc9(&mut self) -> MOSC9_W<'_, NSMRrs> {
        MOSC9_W::new(self, 8)
    }
}
/**RNG noise source mask register

You can [`read`](crate::Reg::read) this register and get [`nsmr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nsmr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#RNG:NSMR)*/
pub struct NSMRrs;
impl crate::RegisterSpec for NSMRrs {
    type Ux = u32;
}
///`read()` method returns [`nsmr::R`](R) reader structure
impl crate::Readable for NSMRrs {}
///`write(|w| ..)` method takes [`nsmr::W`](W) writer structure
impl crate::Writable for NSMRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets NSMR to value 0x01ff
impl crate::Resettable for NSMRrs {
    const RESET_VALUE: u32 = 0x01ff;
}
