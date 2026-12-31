///Register `CR1` reader
pub type R = crate::R<CR1rs>;
///Register `CR1` writer
pub type W = crate::W<CR1rs>;
///Field `HSISON` reader - HSIS clock enable
pub type HSISON_R = crate::BitReader;
///Field `HSISON` writer - HSIS clock enable
pub type HSISON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSIDIV3ON` reader - HSIDIV3 clock enable
pub type HSIDIV3ON_R = crate::BitReader;
///Field `HSIDIV3ON` writer - HSIDIV3 clock enable
pub type HSIDIV3ON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSIKON` reader - HSIK clock enable
pub type HSIKON_R = crate::BitReader;
///Field `HSIKON` writer - HSIK clock enable
pub type HSIKON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSIKERON` reader - HSI clock enable in Stop mode
pub type HSIKERON_R = crate::BitReader;
///Field `HSIKERON` writer - HSI clock enable in Stop mode
pub type HSIKERON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSISRDY` reader - HSIS clock ready flag
pub type HSISRDY_R = crate::BitReader;
///Field `HSIDIV3RDY` reader - HSIDIV3 clock ready flag
pub type HSIDIV3RDY_R = crate::BitReader;
///Field `HSIKRDY` reader - HSIK clock ready flag
pub type HSIKRDY_R = crate::BitReader;
///Field `PSISON` reader - PSIS clock enable
pub type PSISON_R = crate::BitReader;
///Field `PSISON` writer - PSIS clock enable
pub type PSISON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PSIDIV3ON` reader - PSIDIV3 clock enable
pub type PSIDIV3ON_R = crate::BitReader;
///Field `PSIDIV3ON` writer - PSIDIV3 clock enable
pub type PSIDIV3ON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PSIKON` reader - PSIK clock enable
pub type PSIKON_R = crate::BitReader;
///Field `PSIKON` writer - PSIK clock enable
pub type PSIKON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PSIKERON` reader - PSI clock enable in Stop mode
pub type PSIKERON_R = crate::BitReader;
///Field `PSIKERON` writer - PSI clock enable in Stop mode
pub type PSIKERON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PSISRDY` reader - PSIS clock ready flag
pub type PSISRDY_R = crate::BitReader;
///Field `PSIDIV3RDY` reader - PSIDIV3 clock ready flag
pub type PSIDIV3RDY_R = crate::BitReader;
///Field `PSIKRDY` reader - PSIK clock ready flag
pub type PSIKRDY_R = crate::BitReader;
///Field `HSEON` reader - HSE clock enable
pub type HSEON_R = crate::BitReader;
///Field `HSEON` writer - HSE clock enable
pub type HSEON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSERDY` reader - HSE clock ready flag
pub type HSERDY_R = crate::BitReader;
///Field `HSEBYP` reader - HSE clock bypass
pub type HSEBYP_R = crate::BitReader;
///Field `HSEBYP` writer - HSE clock bypass
pub type HSEBYP_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSECSSON` reader - HSE clock security system enable
pub type HSECSSON_R = crate::BitReader;
///Field `HSECSSON` writer - HSE clock security system enable
pub type HSECSSON_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSEEXT` reader - External high speed clock type in Bypass mode
pub type HSEEXT_R = crate::BitReader;
///Field `HSEEXT` writer - External high speed clock type in Bypass mode
pub type HSEEXT_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - HSIS clock enable
    #[inline(always)]
    pub fn hsison(&self) -> HSISON_R {
        HSISON_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - HSIDIV3 clock enable
    #[inline(always)]
    pub fn hsidiv3on(&self) -> HSIDIV3ON_R {
        HSIDIV3ON_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - HSIK clock enable
    #[inline(always)]
    pub fn hsikon(&self) -> HSIKON_R {
        HSIKON_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - HSI clock enable in Stop mode
    #[inline(always)]
    pub fn hsikeron(&self) -> HSIKERON_R {
        HSIKERON_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - HSIS clock ready flag
    #[inline(always)]
    pub fn hsisrdy(&self) -> HSISRDY_R {
        HSISRDY_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - HSIDIV3 clock ready flag
    #[inline(always)]
    pub fn hsidiv3rdy(&self) -> HSIDIV3RDY_R {
        HSIDIV3RDY_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - HSIK clock ready flag
    #[inline(always)]
    pub fn hsikrdy(&self) -> HSIKRDY_R {
        HSIKRDY_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 8 - PSIS clock enable
    #[inline(always)]
    pub fn psison(&self) -> PSISON_R {
        PSISON_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - PSIDIV3 clock enable
    #[inline(always)]
    pub fn psidiv3on(&self) -> PSIDIV3ON_R {
        PSIDIV3ON_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 10 - PSIK clock enable
    #[inline(always)]
    pub fn psikon(&self) -> PSIKON_R {
        PSIKON_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 11 - PSI clock enable in Stop mode
    #[inline(always)]
    pub fn psikeron(&self) -> PSIKERON_R {
        PSIKERON_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 12 - PSIS clock ready flag
    #[inline(always)]
    pub fn psisrdy(&self) -> PSISRDY_R {
        PSISRDY_R::new(((self.bits >> 12) & 1) != 0)
    }
    ///Bit 13 - PSIDIV3 clock ready flag
    #[inline(always)]
    pub fn psidiv3rdy(&self) -> PSIDIV3RDY_R {
        PSIDIV3RDY_R::new(((self.bits >> 13) & 1) != 0)
    }
    ///Bit 14 - PSIK clock ready flag
    #[inline(always)]
    pub fn psikrdy(&self) -> PSIKRDY_R {
        PSIKRDY_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 16 - HSE clock enable
    #[inline(always)]
    pub fn hseon(&self) -> HSEON_R {
        HSEON_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bit 17 - HSE clock ready flag
    #[inline(always)]
    pub fn hserdy(&self) -> HSERDY_R {
        HSERDY_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 18 - HSE clock bypass
    #[inline(always)]
    pub fn hsebyp(&self) -> HSEBYP_R {
        HSEBYP_R::new(((self.bits >> 18) & 1) != 0)
    }
    ///Bit 19 - HSE clock security system enable
    #[inline(always)]
    pub fn hsecsson(&self) -> HSECSSON_R {
        HSECSSON_R::new(((self.bits >> 19) & 1) != 0)
    }
    ///Bit 20 - External high speed clock type in Bypass mode
    #[inline(always)]
    pub fn hseext(&self) -> HSEEXT_R {
        HSEEXT_R::new(((self.bits >> 20) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CR1")
            .field("hsison", &self.hsison())
            .field("hsidiv3on", &self.hsidiv3on())
            .field("hsikon", &self.hsikon())
            .field("hsikeron", &self.hsikeron())
            .field("hsisrdy", &self.hsisrdy())
            .field("hsidiv3rdy", &self.hsidiv3rdy())
            .field("hsikrdy", &self.hsikrdy())
            .field("psison", &self.psison())
            .field("psidiv3on", &self.psidiv3on())
            .field("psikon", &self.psikon())
            .field("psikeron", &self.psikeron())
            .field("psisrdy", &self.psisrdy())
            .field("psidiv3rdy", &self.psidiv3rdy())
            .field("psikrdy", &self.psikrdy())
            .field("hseon", &self.hseon())
            .field("hserdy", &self.hserdy())
            .field("hsebyp", &self.hsebyp())
            .field("hsecsson", &self.hsecsson())
            .field("hseext", &self.hseext())
            .finish()
    }
}
impl W {
    ///Bit 0 - HSIS clock enable
    #[inline(always)]
    pub fn hsison(&mut self) -> HSISON_W<'_, CR1rs> {
        HSISON_W::new(self, 0)
    }
    ///Bit 1 - HSIDIV3 clock enable
    #[inline(always)]
    pub fn hsidiv3on(&mut self) -> HSIDIV3ON_W<'_, CR1rs> {
        HSIDIV3ON_W::new(self, 1)
    }
    ///Bit 2 - HSIK clock enable
    #[inline(always)]
    pub fn hsikon(&mut self) -> HSIKON_W<'_, CR1rs> {
        HSIKON_W::new(self, 2)
    }
    ///Bit 3 - HSI clock enable in Stop mode
    #[inline(always)]
    pub fn hsikeron(&mut self) -> HSIKERON_W<'_, CR1rs> {
        HSIKERON_W::new(self, 3)
    }
    ///Bit 8 - PSIS clock enable
    #[inline(always)]
    pub fn psison(&mut self) -> PSISON_W<'_, CR1rs> {
        PSISON_W::new(self, 8)
    }
    ///Bit 9 - PSIDIV3 clock enable
    #[inline(always)]
    pub fn psidiv3on(&mut self) -> PSIDIV3ON_W<'_, CR1rs> {
        PSIDIV3ON_W::new(self, 9)
    }
    ///Bit 10 - PSIK clock enable
    #[inline(always)]
    pub fn psikon(&mut self) -> PSIKON_W<'_, CR1rs> {
        PSIKON_W::new(self, 10)
    }
    ///Bit 11 - PSI clock enable in Stop mode
    #[inline(always)]
    pub fn psikeron(&mut self) -> PSIKERON_W<'_, CR1rs> {
        PSIKERON_W::new(self, 11)
    }
    ///Bit 16 - HSE clock enable
    #[inline(always)]
    pub fn hseon(&mut self) -> HSEON_W<'_, CR1rs> {
        HSEON_W::new(self, 16)
    }
    ///Bit 18 - HSE clock bypass
    #[inline(always)]
    pub fn hsebyp(&mut self) -> HSEBYP_W<'_, CR1rs> {
        HSEBYP_W::new(self, 18)
    }
    ///Bit 19 - HSE clock security system enable
    #[inline(always)]
    pub fn hsecsson(&mut self) -> HSECSSON_W<'_, CR1rs> {
        HSECSSON_W::new(self, 19)
    }
    ///Bit 20 - External high speed clock type in Bypass mode
    #[inline(always)]
    pub fn hseext(&mut self) -> HSEEXT_W<'_, CR1rs> {
        HSEEXT_W::new(self, 20)
    }
}
/**RCC clock control register

You can [`read`](crate::Reg::read) this register and get [`cr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C552.html#RCC:CR1)*/
pub struct CR1rs;
impl crate::RegisterSpec for CR1rs {
    type Ux = u32;
}
///`read()` method returns [`cr1::R`](R) reader structure
impl crate::Readable for CR1rs {}
///`write(|w| ..)` method takes [`cr1::W`](W) writer structure
impl crate::Writable for CR1rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CR1 to value 0x22
impl crate::Resettable for CR1rs {
    const RESET_VALUE: u32 = 0x22;
}
