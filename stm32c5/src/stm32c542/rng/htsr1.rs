///Register `HTSR1` reader
pub type R = crate::R<HTSR1rs>;
///Field `ADERRX` reader - Adaptative error after the XOR
pub type ADERRX_R = crate::BitReader;
///Field `ADERR1` reader - Adaptative error for oscillator i
pub type ADERR1_R = crate::BitReader;
///Field `ADERR2` reader - Adaptative error for oscillator i
pub type ADERR2_R = crate::BitReader;
///Field `ADERR3` reader - Adaptative error for oscillator i
pub type ADERR3_R = crate::BitReader;
///Field `ADERR4` reader - Adaptative error for oscillator i
pub type ADERR4_R = crate::BitReader;
///Field `ADERR5` reader - Adaptative error for oscillator i
pub type ADERR5_R = crate::BitReader;
///Field `ADERR6` reader - Adaptative error for oscillator i
pub type ADERR6_R = crate::BitReader;
///Field `ADERR7` reader - Adaptative error for oscillator i
pub type ADERR7_R = crate::BitReader;
///Field `ADERR8` reader - Adaptative error for oscillator i
pub type ADERR8_R = crate::BitReader;
///Field `ADERR9` reader - Adaptative error for oscillator i
pub type ADERR9_R = crate::BitReader;
impl R {
    ///Bit 0 - Adaptative error after the XOR
    #[inline(always)]
    pub fn aderrx(&self) -> ADERRX_R {
        ADERRX_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Adaptative error for oscillator i
    #[inline(always)]
    pub fn aderr1(&self) -> ADERR1_R {
        ADERR1_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Adaptative error for oscillator i
    #[inline(always)]
    pub fn aderr2(&self) -> ADERR2_R {
        ADERR2_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Adaptative error for oscillator i
    #[inline(always)]
    pub fn aderr3(&self) -> ADERR3_R {
        ADERR3_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Adaptative error for oscillator i
    #[inline(always)]
    pub fn aderr4(&self) -> ADERR4_R {
        ADERR4_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - Adaptative error for oscillator i
    #[inline(always)]
    pub fn aderr5(&self) -> ADERR5_R {
        ADERR5_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - Adaptative error for oscillator i
    #[inline(always)]
    pub fn aderr6(&self) -> ADERR6_R {
        ADERR6_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - Adaptative error for oscillator i
    #[inline(always)]
    pub fn aderr7(&self) -> ADERR7_R {
        ADERR7_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - Adaptative error for oscillator i
    #[inline(always)]
    pub fn aderr8(&self) -> ADERR8_R {
        ADERR8_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - Adaptative error for oscillator i
    #[inline(always)]
    pub fn aderr9(&self) -> ADERR9_R {
        ADERR9_R::new(((self.bits >> 9) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("HTSR1")
            .field("aderrx", &self.aderrx())
            .field("aderr1", &self.aderr1())
            .field("aderr2", &self.aderr2())
            .field("aderr3", &self.aderr3())
            .field("aderr4", &self.aderr4())
            .field("aderr5", &self.aderr5())
            .field("aderr6", &self.aderr6())
            .field("aderr7", &self.aderr7())
            .field("aderr8", &self.aderr8())
            .field("aderr9", &self.aderr9())
            .finish()
    }
}
/**RNG health test status register 1

You can [`read`](crate::Reg::read) this register and get [`htsr1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#RNG:HTSR1)*/
pub struct HTSR1rs;
impl crate::RegisterSpec for HTSR1rs {
    type Ux = u32;
}
///`read()` method returns [`htsr1::R`](R) reader structure
impl crate::Readable for HTSR1rs {}
///`reset()` method sets HTSR1 to value 0
impl crate::Resettable for HTSR1rs {}
