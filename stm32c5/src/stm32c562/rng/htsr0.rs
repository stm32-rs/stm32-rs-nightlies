///Register `HTSR0` reader
pub type R = crate::R<HTSR0rs>;
///Field `RPERRX` reader - Repetitive error after the XOR
pub type RPERRX_R = crate::BitReader;
///Field `RPERR1` reader - Repetitive error for oscillator i
pub type RPERR1_R = crate::BitReader;
///Field `RPERR2` reader - Repetitive error for oscillator i
pub type RPERR2_R = crate::BitReader;
///Field `RPERR3` reader - Repetitive error for oscillator i
pub type RPERR3_R = crate::BitReader;
///Field `RPERR4` reader - Repetitive error for oscillator i
pub type RPERR4_R = crate::BitReader;
///Field `RPERR5` reader - Repetitive error for oscillator i
pub type RPERR5_R = crate::BitReader;
///Field `RPERR6` reader - Repetitive error for oscillator i
pub type RPERR6_R = crate::BitReader;
///Field `RPERR7` reader - Repetitive error for oscillator i
pub type RPERR7_R = crate::BitReader;
///Field `RPERR8` reader - Repetitive error for oscillator i
pub type RPERR8_R = crate::BitReader;
///Field `RPERR9` reader - Repetitive error for oscillator i
pub type RPERR9_R = crate::BitReader;
impl R {
    ///Bit 0 - Repetitive error after the XOR
    #[inline(always)]
    pub fn rperrx(&self) -> RPERRX_R {
        RPERRX_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Repetitive error for oscillator i
    #[inline(always)]
    pub fn rperr1(&self) -> RPERR1_R {
        RPERR1_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Repetitive error for oscillator i
    #[inline(always)]
    pub fn rperr2(&self) -> RPERR2_R {
        RPERR2_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Repetitive error for oscillator i
    #[inline(always)]
    pub fn rperr3(&self) -> RPERR3_R {
        RPERR3_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Repetitive error for oscillator i
    #[inline(always)]
    pub fn rperr4(&self) -> RPERR4_R {
        RPERR4_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - Repetitive error for oscillator i
    #[inline(always)]
    pub fn rperr5(&self) -> RPERR5_R {
        RPERR5_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - Repetitive error for oscillator i
    #[inline(always)]
    pub fn rperr6(&self) -> RPERR6_R {
        RPERR6_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - Repetitive error for oscillator i
    #[inline(always)]
    pub fn rperr7(&self) -> RPERR7_R {
        RPERR7_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - Repetitive error for oscillator i
    #[inline(always)]
    pub fn rperr8(&self) -> RPERR8_R {
        RPERR8_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - Repetitive error for oscillator i
    #[inline(always)]
    pub fn rperr9(&self) -> RPERR9_R {
        RPERR9_R::new(((self.bits >> 9) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("HTSR0")
            .field("rperrx", &self.rperrx())
            .field("rperr1", &self.rperr1())
            .field("rperr2", &self.rperr2())
            .field("rperr3", &self.rperr3())
            .field("rperr4", &self.rperr4())
            .field("rperr5", &self.rperr5())
            .field("rperr6", &self.rperr6())
            .field("rperr7", &self.rperr7())
            .field("rperr8", &self.rperr8())
            .field("rperr9", &self.rperr9())
            .finish()
    }
}
/**RNG health test status register 0

You can [`read`](crate::Reg::read) this register and get [`htsr0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:HTSR0)*/
pub struct HTSR0rs;
impl crate::RegisterSpec for HTSR0rs {
    type Ux = u32;
}
///`read()` method returns [`htsr0::R`](R) reader structure
impl crate::Readable for HTSR0rs {}
///`reset()` method sets HTSR0 to value 0
impl crate::Resettable for HTSR0rs {}
