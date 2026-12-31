///Register `CICR` reader
pub type R = crate::R<CICRrs>;
///Register `CICR` writer
pub type W = crate::W<CICRrs>;
///Field `LSIRDYC` reader - LSI ready interrupt clear
pub type LSIRDYC_R = crate::BitReader;
///Field `LSIRDYC` writer - LSI ready interrupt clear
pub type LSIRDYC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LSERDYC` reader - LSE ready interrupt clear
pub type LSERDYC_R = crate::BitReader;
///Field `LSERDYC` writer - LSE ready interrupt clear
pub type LSERDYC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSISRDYC` reader - HSIS ready interrupt clear
pub type HSISRDYC_R = crate::BitReader;
///Field `HSISRDYC` writer - HSIS ready interrupt clear
pub type HSISRDYC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSIDIV3RDYC` reader - HSIDIV3 ready interrupt clear
pub type HSIDIV3RDYC_R = crate::BitReader;
///Field `HSIDIV3RDYC` writer - HSIDIV3 ready interrupt clear
pub type HSIDIV3RDYC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSIKRDYC` reader - HSIK ready interrupt clear
pub type HSIKRDYC_R = crate::BitReader;
///Field `HSIKRDYC` writer - HSIK ready interrupt clear
pub type HSIKRDYC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PSISRDYC` reader - PSIS ready interrupt clear
pub type PSISRDYC_R = crate::BitReader;
///Field `PSISRDYC` writer - PSIS ready interrupt clear
pub type PSISRDYC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PSIDIV3RDYC` reader - PSIDIV3 ready interrupt clear
pub type PSIDIV3RDYC_R = crate::BitReader;
///Field `PSIDIV3RDYC` writer - PSIDIV3 ready interrupt clear
pub type PSIDIV3RDYC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PSIKRDYC` reader - PSIK ready interrupt clear
pub type PSIKRDYC_R = crate::BitReader;
///Field `PSIKRDYC` writer - PSIK ready interrupt clear
pub type PSIKRDYC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSERDYC` reader - HSE ready interrupt clear
pub type HSERDYC_R = crate::BitReader;
///Field `HSERDYC` writer - HSE ready interrupt clear
pub type HSERDYC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSECSSC` reader - HSE clock security system interrupt clear
pub type HSECSSC_R = crate::BitReader;
///Field `HSECSSC` writer - HSE clock security system interrupt clear
pub type HSECSSC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LSECSSC` reader - LSE clock security system interrupt clear
pub type LSECSSC_R = crate::BitReader;
///Field `LSECSSC` writer - LSE clock security system interrupt clear
pub type LSECSSC_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - LSI ready interrupt clear
    #[inline(always)]
    pub fn lsirdyc(&self) -> LSIRDYC_R {
        LSIRDYC_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - LSE ready interrupt clear
    #[inline(always)]
    pub fn lserdyc(&self) -> LSERDYC_R {
        LSERDYC_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - HSIS ready interrupt clear
    #[inline(always)]
    pub fn hsisrdyc(&self) -> HSISRDYC_R {
        HSISRDYC_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - HSIDIV3 ready interrupt clear
    #[inline(always)]
    pub fn hsidiv3rdyc(&self) -> HSIDIV3RDYC_R {
        HSIDIV3RDYC_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - HSIK ready interrupt clear
    #[inline(always)]
    pub fn hsikrdyc(&self) -> HSIKRDYC_R {
        HSIKRDYC_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - PSIS ready interrupt clear
    #[inline(always)]
    pub fn psisrdyc(&self) -> PSISRDYC_R {
        PSISRDYC_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - PSIDIV3 ready interrupt clear
    #[inline(always)]
    pub fn psidiv3rdyc(&self) -> PSIDIV3RDYC_R {
        PSIDIV3RDYC_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - PSIK ready interrupt clear
    #[inline(always)]
    pub fn psikrdyc(&self) -> PSIKRDYC_R {
        PSIKRDYC_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - HSE ready interrupt clear
    #[inline(always)]
    pub fn hserdyc(&self) -> HSERDYC_R {
        HSERDYC_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 10 - HSE clock security system interrupt clear
    #[inline(always)]
    pub fn hsecssc(&self) -> HSECSSC_R {
        HSECSSC_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 11 - LSE clock security system interrupt clear
    #[inline(always)]
    pub fn lsecssc(&self) -> LSECSSC_R {
        LSECSSC_R::new(((self.bits >> 11) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CICR")
            .field("lsirdyc", &self.lsirdyc())
            .field("lserdyc", &self.lserdyc())
            .field("hsisrdyc", &self.hsisrdyc())
            .field("hsidiv3rdyc", &self.hsidiv3rdyc())
            .field("hsikrdyc", &self.hsikrdyc())
            .field("psisrdyc", &self.psisrdyc())
            .field("psidiv3rdyc", &self.psidiv3rdyc())
            .field("psikrdyc", &self.psikrdyc())
            .field("hserdyc", &self.hserdyc())
            .field("hsecssc", &self.hsecssc())
            .field("lsecssc", &self.lsecssc())
            .finish()
    }
}
impl W {
    ///Bit 0 - LSI ready interrupt clear
    #[inline(always)]
    pub fn lsirdyc(&mut self) -> LSIRDYC_W<'_, CICRrs> {
        LSIRDYC_W::new(self, 0)
    }
    ///Bit 1 - LSE ready interrupt clear
    #[inline(always)]
    pub fn lserdyc(&mut self) -> LSERDYC_W<'_, CICRrs> {
        LSERDYC_W::new(self, 1)
    }
    ///Bit 2 - HSIS ready interrupt clear
    #[inline(always)]
    pub fn hsisrdyc(&mut self) -> HSISRDYC_W<'_, CICRrs> {
        HSISRDYC_W::new(self, 2)
    }
    ///Bit 3 - HSIDIV3 ready interrupt clear
    #[inline(always)]
    pub fn hsidiv3rdyc(&mut self) -> HSIDIV3RDYC_W<'_, CICRrs> {
        HSIDIV3RDYC_W::new(self, 3)
    }
    ///Bit 4 - HSIK ready interrupt clear
    #[inline(always)]
    pub fn hsikrdyc(&mut self) -> HSIKRDYC_W<'_, CICRrs> {
        HSIKRDYC_W::new(self, 4)
    }
    ///Bit 5 - PSIS ready interrupt clear
    #[inline(always)]
    pub fn psisrdyc(&mut self) -> PSISRDYC_W<'_, CICRrs> {
        PSISRDYC_W::new(self, 5)
    }
    ///Bit 6 - PSIDIV3 ready interrupt clear
    #[inline(always)]
    pub fn psidiv3rdyc(&mut self) -> PSIDIV3RDYC_W<'_, CICRrs> {
        PSIDIV3RDYC_W::new(self, 6)
    }
    ///Bit 7 - PSIK ready interrupt clear
    #[inline(always)]
    pub fn psikrdyc(&mut self) -> PSIKRDYC_W<'_, CICRrs> {
        PSIKRDYC_W::new(self, 7)
    }
    ///Bit 8 - HSE ready interrupt clear
    #[inline(always)]
    pub fn hserdyc(&mut self) -> HSERDYC_W<'_, CICRrs> {
        HSERDYC_W::new(self, 8)
    }
    ///Bit 10 - HSE clock security system interrupt clear
    #[inline(always)]
    pub fn hsecssc(&mut self) -> HSECSSC_W<'_, CICRrs> {
        HSECSSC_W::new(self, 10)
    }
    ///Bit 11 - LSE clock security system interrupt clear
    #[inline(always)]
    pub fn lsecssc(&mut self) -> LSECSSC_W<'_, CICRrs> {
        LSECSSC_W::new(self, 11)
    }
}
/**RCC clock source interrupt clear register

You can [`read`](crate::Reg::read) this register and get [`cicr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cicr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#RCC:CICR)*/
pub struct CICRrs;
impl crate::RegisterSpec for CICRrs {
    type Ux = u32;
}
///`read()` method returns [`cicr::R`](R) reader structure
impl crate::Readable for CICRrs {}
///`write(|w| ..)` method takes [`cicr::W`](W) writer structure
impl crate::Writable for CICRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CICR to value 0
impl crate::Resettable for CICRrs {}
