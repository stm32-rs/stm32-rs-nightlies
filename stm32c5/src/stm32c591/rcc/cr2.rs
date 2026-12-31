///Register `CR2` reader
pub type R = crate::R<CR2rs>;
///Register `CR2` writer
pub type W = crate::W<CR2rs>;
///Field `HSIKDIV` reader - HSI clock out divider factor
pub type HSIKDIV_R = crate::FieldReader;
///Field `HSIKDIV` writer - HSI clock out divider factor
pub type HSIKDIV_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `PSIKDIV` reader - PSI clock out divider factor
pub type PSIKDIV_R = crate::FieldReader;
///Field `PSIKDIV` writer - PSI clock out divider factor
pub type PSIKDIV_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `PSIREFSRC` reader - PSI reference clock source selection
pub type PSIREFSRC_R = crate::FieldReader;
///Field `PSIREFSRC` writer - PSI reference clock source selection
pub type PSIREFSRC_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `PSIREF` reader - PSI reference clock frequency selection
pub type PSIREF_R = crate::FieldReader;
///Field `PSIREF` writer - PSI reference clock frequency selection
pub type PSIREF_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `PSIFREQ` reader - PSI target frequency configuration
pub type PSIFREQ_R = crate::FieldReader;
///Field `PSIFREQ` writer - PSI target frequency configuration
pub type PSIFREQ_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    ///Bits 0:3 - HSI clock out divider factor
    #[inline(always)]
    pub fn hsikdiv(&self) -> HSIKDIV_R {
        HSIKDIV_R::new((self.bits & 0x0f) as u8)
    }
    ///Bits 8:11 - PSI clock out divider factor
    #[inline(always)]
    pub fn psikdiv(&self) -> PSIKDIV_R {
        PSIKDIV_R::new(((self.bits >> 8) & 0x0f) as u8)
    }
    ///Bits 16:17 - PSI reference clock source selection
    #[inline(always)]
    pub fn psirefsrc(&self) -> PSIREFSRC_R {
        PSIREFSRC_R::new(((self.bits >> 16) & 3) as u8)
    }
    ///Bits 20:22 - PSI reference clock frequency selection
    #[inline(always)]
    pub fn psiref(&self) -> PSIREF_R {
        PSIREF_R::new(((self.bits >> 20) & 7) as u8)
    }
    ///Bits 28:29 - PSI target frequency configuration
    #[inline(always)]
    pub fn psifreq(&self) -> PSIFREQ_R {
        PSIFREQ_R::new(((self.bits >> 28) & 3) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CR2")
            .field("hsikdiv", &self.hsikdiv())
            .field("psikdiv", &self.psikdiv())
            .field("psirefsrc", &self.psirefsrc())
            .field("psiref", &self.psiref())
            .field("psifreq", &self.psifreq())
            .finish()
    }
}
impl W {
    ///Bits 0:3 - HSI clock out divider factor
    #[inline(always)]
    pub fn hsikdiv(&mut self) -> HSIKDIV_W<'_, CR2rs> {
        HSIKDIV_W::new(self, 0)
    }
    ///Bits 8:11 - PSI clock out divider factor
    #[inline(always)]
    pub fn psikdiv(&mut self) -> PSIKDIV_W<'_, CR2rs> {
        PSIKDIV_W::new(self, 8)
    }
    ///Bits 16:17 - PSI reference clock source selection
    #[inline(always)]
    pub fn psirefsrc(&mut self) -> PSIREFSRC_W<'_, CR2rs> {
        PSIREFSRC_W::new(self, 16)
    }
    ///Bits 20:22 - PSI reference clock frequency selection
    #[inline(always)]
    pub fn psiref(&mut self) -> PSIREF_W<'_, CR2rs> {
        PSIREF_W::new(self, 20)
    }
    ///Bits 28:29 - PSI target frequency configuration
    #[inline(always)]
    pub fn psifreq(&mut self) -> PSIFREQ_W<'_, CR2rs> {
        PSIFREQ_W::new(self, 28)
    }
}
/**RCC clock control register

You can [`read`](crate::Reg::read) this register and get [`cr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RCC:CR2)*/
pub struct CR2rs;
impl crate::RegisterSpec for CR2rs {
    type Ux = u32;
}
///`read()` method returns [`cr2::R`](R) reader structure
impl crate::Readable for CR2rs {}
///`write(|w| ..)` method takes [`cr2::W`](W) writer structure
impl crate::Writable for CR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CR2 to value 0
impl crate::Resettable for CR2rs {}
