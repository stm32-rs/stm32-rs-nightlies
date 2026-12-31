///Register `CIER` reader
pub type R = crate::R<CIERrs>;
///Register `CIER` writer
pub type W = crate::W<CIERrs>;
///Field `LSIRDYIE` reader - LSI ready interrupt enable
pub type LSIRDYIE_R = crate::BitReader;
///Field `LSIRDYIE` writer - LSI ready interrupt enable
pub type LSIRDYIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `LSERDYIE` reader - LSE ready interrupt enable
pub type LSERDYIE_R = crate::BitReader;
///Field `LSERDYIE` writer - LSE ready interrupt enable
pub type LSERDYIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSISRDYIE` reader - HSIS ready interrupt enable
pub type HSISRDYIE_R = crate::BitReader;
///Field `HSISRDYIE` writer - HSIS ready interrupt enable
pub type HSISRDYIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSIDIV3RDYIE` reader - HSIDIV3 ready interrupt enable
pub type HSIDIV3RDYIE_R = crate::BitReader;
///Field `HSIDIV3RDYIE` writer - HSIDIV3 ready interrupt enable
pub type HSIDIV3RDYIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSIKRDYIE` reader - HSIK ready interrupt enable
pub type HSIKRDYIE_R = crate::BitReader;
///Field `HSIKRDYIE` writer - HSIK ready interrupt enable
pub type HSIKRDYIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PSISRDYIE` reader - PSIS ready interrupt enable
pub type PSISRDYIE_R = crate::BitReader;
///Field `PSISRDYIE` writer - PSIS ready interrupt enable
pub type PSISRDYIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PSIDIV3RDYIE` reader - PSIDIV3 ready interrupt enable
pub type PSIDIV3RDYIE_R = crate::BitReader;
///Field `PSIDIV3RDYIE` writer - PSIDIV3 ready interrupt enable
pub type PSIDIV3RDYIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PSIKRDYIE` reader - PSIK ready interrupt enable
pub type PSIKRDYIE_R = crate::BitReader;
///Field `PSIKRDYIE` writer - PSIK ready interrupt enable
pub type PSIKRDYIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HSERDYIE` reader - HSE ready interrupt enable
pub type HSERDYIE_R = crate::BitReader;
///Field `HSERDYIE` writer - HSE ready interrupt enable
pub type HSERDYIE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - LSI ready interrupt enable
    #[inline(always)]
    pub fn lsirdyie(&self) -> LSIRDYIE_R {
        LSIRDYIE_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - LSE ready interrupt enable
    #[inline(always)]
    pub fn lserdyie(&self) -> LSERDYIE_R {
        LSERDYIE_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - HSIS ready interrupt enable
    #[inline(always)]
    pub fn hsisrdyie(&self) -> HSISRDYIE_R {
        HSISRDYIE_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - HSIDIV3 ready interrupt enable
    #[inline(always)]
    pub fn hsidiv3rdyie(&self) -> HSIDIV3RDYIE_R {
        HSIDIV3RDYIE_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - HSIK ready interrupt enable
    #[inline(always)]
    pub fn hsikrdyie(&self) -> HSIKRDYIE_R {
        HSIKRDYIE_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - PSIS ready interrupt enable
    #[inline(always)]
    pub fn psisrdyie(&self) -> PSISRDYIE_R {
        PSISRDYIE_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - PSIDIV3 ready interrupt enable
    #[inline(always)]
    pub fn psidiv3rdyie(&self) -> PSIDIV3RDYIE_R {
        PSIDIV3RDYIE_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - PSIK ready interrupt enable
    #[inline(always)]
    pub fn psikrdyie(&self) -> PSIKRDYIE_R {
        PSIKRDYIE_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - HSE ready interrupt enable
    #[inline(always)]
    pub fn hserdyie(&self) -> HSERDYIE_R {
        HSERDYIE_R::new(((self.bits >> 8) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CIER")
            .field("lsirdyie", &self.lsirdyie())
            .field("lserdyie", &self.lserdyie())
            .field("hsisrdyie", &self.hsisrdyie())
            .field("hsidiv3rdyie", &self.hsidiv3rdyie())
            .field("hsikrdyie", &self.hsikrdyie())
            .field("psisrdyie", &self.psisrdyie())
            .field("psidiv3rdyie", &self.psidiv3rdyie())
            .field("psikrdyie", &self.psikrdyie())
            .field("hserdyie", &self.hserdyie())
            .finish()
    }
}
impl W {
    ///Bit 0 - LSI ready interrupt enable
    #[inline(always)]
    pub fn lsirdyie(&mut self) -> LSIRDYIE_W<'_, CIERrs> {
        LSIRDYIE_W::new(self, 0)
    }
    ///Bit 1 - LSE ready interrupt enable
    #[inline(always)]
    pub fn lserdyie(&mut self) -> LSERDYIE_W<'_, CIERrs> {
        LSERDYIE_W::new(self, 1)
    }
    ///Bit 2 - HSIS ready interrupt enable
    #[inline(always)]
    pub fn hsisrdyie(&mut self) -> HSISRDYIE_W<'_, CIERrs> {
        HSISRDYIE_W::new(self, 2)
    }
    ///Bit 3 - HSIDIV3 ready interrupt enable
    #[inline(always)]
    pub fn hsidiv3rdyie(&mut self) -> HSIDIV3RDYIE_W<'_, CIERrs> {
        HSIDIV3RDYIE_W::new(self, 3)
    }
    ///Bit 4 - HSIK ready interrupt enable
    #[inline(always)]
    pub fn hsikrdyie(&mut self) -> HSIKRDYIE_W<'_, CIERrs> {
        HSIKRDYIE_W::new(self, 4)
    }
    ///Bit 5 - PSIS ready interrupt enable
    #[inline(always)]
    pub fn psisrdyie(&mut self) -> PSISRDYIE_W<'_, CIERrs> {
        PSISRDYIE_W::new(self, 5)
    }
    ///Bit 6 - PSIDIV3 ready interrupt enable
    #[inline(always)]
    pub fn psidiv3rdyie(&mut self) -> PSIDIV3RDYIE_W<'_, CIERrs> {
        PSIDIV3RDYIE_W::new(self, 6)
    }
    ///Bit 7 - PSIK ready interrupt enable
    #[inline(always)]
    pub fn psikrdyie(&mut self) -> PSIKRDYIE_W<'_, CIERrs> {
        PSIKRDYIE_W::new(self, 7)
    }
    ///Bit 8 - HSE ready interrupt enable
    #[inline(always)]
    pub fn hserdyie(&mut self) -> HSERDYIE_W<'_, CIERrs> {
        HSERDYIE_W::new(self, 8)
    }
}
/**RCC clock source interrupt enable register

You can [`read`](crate::Reg::read) this register and get [`cier::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cier::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#RCC:CIER)*/
pub struct CIERrs;
impl crate::RegisterSpec for CIERrs {
    type Ux = u32;
}
///`read()` method returns [`cier::R`](R) reader structure
impl crate::Readable for CIERrs {}
///`write(|w| ..)` method takes [`cier::W`](W) writer structure
impl crate::Writable for CIERrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CIER to value 0
impl crate::Resettable for CIERrs {}
