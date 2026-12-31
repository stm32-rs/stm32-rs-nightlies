///Register `CIFR` reader
pub type R = crate::R<CIFRrs>;
///Field `LSIRDYF` reader - LSI ready interrupt flag
pub type LSIRDYF_R = crate::BitReader;
///Field `LSERDYF` reader - LSE ready interrupt flag
pub type LSERDYF_R = crate::BitReader;
///Field `HSISRDYF` reader - HSIS ready interrupt flag
pub type HSISRDYF_R = crate::BitReader;
///Field `HSIDIV3RDYF` reader - HSIDIV3 ready interrupt flag
pub type HSIDIV3RDYF_R = crate::BitReader;
///Field `HSIKRDYF` reader - HSIK ready interrupt flag
pub type HSIKRDYF_R = crate::BitReader;
///Field `PSISRDYF` reader - PSIS ready interrupt flag
pub type PSISRDYF_R = crate::BitReader;
///Field `PSIDIV3RDYF` reader - PSIDIV3 ready interrupt flag
pub type PSIDIV3RDYF_R = crate::BitReader;
///Field `PSIKRDYF` reader - PSIK ready interrupt flag
pub type PSIKRDYF_R = crate::BitReader;
///Field `HSERDYF` reader - HSE ready interrupt flag
pub type HSERDYF_R = crate::BitReader;
///Field `HSECSSF` reader - HSE clock security system interrupt flag
pub type HSECSSF_R = crate::BitReader;
///Field `LSECSSF` reader - LSE clock security system interrupt flag
pub type LSECSSF_R = crate::BitReader;
impl R {
    ///Bit 0 - LSI ready interrupt flag
    #[inline(always)]
    pub fn lsirdyf(&self) -> LSIRDYF_R {
        LSIRDYF_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - LSE ready interrupt flag
    #[inline(always)]
    pub fn lserdyf(&self) -> LSERDYF_R {
        LSERDYF_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - HSIS ready interrupt flag
    #[inline(always)]
    pub fn hsisrdyf(&self) -> HSISRDYF_R {
        HSISRDYF_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - HSIDIV3 ready interrupt flag
    #[inline(always)]
    pub fn hsidiv3rdyf(&self) -> HSIDIV3RDYF_R {
        HSIDIV3RDYF_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - HSIK ready interrupt flag
    #[inline(always)]
    pub fn hsikrdyf(&self) -> HSIKRDYF_R {
        HSIKRDYF_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - PSIS ready interrupt flag
    #[inline(always)]
    pub fn psisrdyf(&self) -> PSISRDYF_R {
        PSISRDYF_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - PSIDIV3 ready interrupt flag
    #[inline(always)]
    pub fn psidiv3rdyf(&self) -> PSIDIV3RDYF_R {
        PSIDIV3RDYF_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - PSIK ready interrupt flag
    #[inline(always)]
    pub fn psikrdyf(&self) -> PSIKRDYF_R {
        PSIKRDYF_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - HSE ready interrupt flag
    #[inline(always)]
    pub fn hserdyf(&self) -> HSERDYF_R {
        HSERDYF_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 10 - HSE clock security system interrupt flag
    #[inline(always)]
    pub fn hsecssf(&self) -> HSECSSF_R {
        HSECSSF_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 11 - LSE clock security system interrupt flag
    #[inline(always)]
    pub fn lsecssf(&self) -> LSECSSF_R {
        LSECSSF_R::new(((self.bits >> 11) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CIFR")
            .field("lsirdyf", &self.lsirdyf())
            .field("lserdyf", &self.lserdyf())
            .field("hsisrdyf", &self.hsisrdyf())
            .field("hsidiv3rdyf", &self.hsidiv3rdyf())
            .field("hsikrdyf", &self.hsikrdyf())
            .field("psisrdyf", &self.psisrdyf())
            .field("psidiv3rdyf", &self.psidiv3rdyf())
            .field("psikrdyf", &self.psikrdyf())
            .field("hserdyf", &self.hserdyf())
            .field("hsecssf", &self.hsecssf())
            .field("lsecssf", &self.lsecssf())
            .finish()
    }
}
/**RCC clock source interrupt flag register

You can [`read`](crate::Reg::read) this register and get [`cifr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#RCC:CIFR)*/
pub struct CIFRrs;
impl crate::RegisterSpec for CIFRrs {
    type Ux = u32;
}
///`read()` method returns [`cifr::R`](R) reader structure
impl crate::Readable for CIFRrs {}
///`reset()` method sets CIFR to value 0
impl crate::Resettable for CIFRrs {}
