///Register `WUCR` reader
pub type R = crate::R<WUCRrs>;
///Register `WUCR` writer
pub type W = crate::W<WUCRrs>;
///Field `WUPEN1` reader - Enable wake-up pin WKUPx (x=5to1)
pub type WUPEN1_R = crate::BitReader;
///Field `WUPEN1` writer - Enable wake-up pin WKUPx (x=5to1)
pub type WUPEN1_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WUPEN2` reader - Enable wake-up pin WKUPx (x=5to1)
pub type WUPEN2_R = crate::BitReader;
///Field `WUPEN2` writer - Enable wake-up pin WKUPx (x=5to1)
pub type WUPEN2_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WUPEN4` reader - Enable wake-up pin WKUPx (x=5to1)
pub type WUPEN4_R = crate::BitReader;
///Field `WUPEN4` writer - Enable wake-up pin WKUPx (x=5to1)
pub type WUPEN4_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WUPEN5` reader - Enable wake-up pin WKUPx (x=5to1)
pub type WUPEN5_R = crate::BitReader;
///Field `WUPEN5` writer - Enable wake-up pin WKUPx (x=5to1)
pub type WUPEN5_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WUPP1` reader - Wake-up pin polarity bit for WKUPx (x=5to1)
pub type WUPP1_R = crate::BitReader;
///Field `WUPP1` writer - Wake-up pin polarity bit for WKUPx (x=5to1)
pub type WUPP1_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WUPP2` reader - Wake-up pin polarity bit for WKUPx (x=5to1)
pub type WUPP2_R = crate::BitReader;
///Field `WUPP2` writer - Wake-up pin polarity bit for WKUPx (x=5to1)
pub type WUPP2_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WUPP4` reader - Wake-up pin polarity bit for WKUPx (x=5to1)
pub type WUPP4_R = crate::BitReader;
///Field `WUPP4` writer - Wake-up pin polarity bit for WKUPx (x=5to1)
pub type WUPP4_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WUPP5` reader - Wake-up pin polarity bit for WKUPx (x=5to1)
pub type WUPP5_R = crate::BitReader;
///Field `WUPP5` writer - Wake-up pin polarity bit for WKUPx (x=5to1)
pub type WUPP5_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WUPPUPD1` reader - Wake-up pin pull configuration for WKUPx (x=5to1)
pub type WUPPUPD1_R = crate::FieldReader;
///Field `WUPPUPD1` writer - Wake-up pin pull configuration for WKUPx (x=5to1)
pub type WUPPUPD1_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `WUPPUPD2` reader - Wake-up pin pull configuration for WKUPx (x=5to1)
pub type WUPPUPD2_R = crate::FieldReader;
///Field `WUPPUPD2` writer - Wake-up pin pull configuration for WKUPx (x=5to1)
pub type WUPPUPD2_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `WUPPUPD4` reader - Wake-up pin pull configuration for WKUPx (x=5to1)
pub type WUPPUPD4_R = crate::FieldReader;
///Field `WUPPUPD4` writer - Wake-up pin pull configuration for WKUPx (x=5to1)
pub type WUPPUPD4_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `WUPPUPD5` reader - Wake-up pin pull configuration for WKUPx (x=5to1)
pub type WUPPUPD5_R = crate::FieldReader;
///Field `WUPPUPD5` writer - Wake-up pin pull configuration for WKUPx (x=5to1)
pub type WUPPUPD5_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    ///Bit 0 - Enable wake-up pin WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupen1(&self) -> WUPEN1_R {
        WUPEN1_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Enable wake-up pin WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupen2(&self) -> WUPEN2_R {
        WUPEN2_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 3 - Enable wake-up pin WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupen4(&self) -> WUPEN4_R {
        WUPEN4_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Enable wake-up pin WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupen5(&self) -> WUPEN5_R {
        WUPEN5_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 8 - Wake-up pin polarity bit for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupp1(&self) -> WUPP1_R {
        WUPP1_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - Wake-up pin polarity bit for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupp2(&self) -> WUPP2_R {
        WUPP2_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 11 - Wake-up pin polarity bit for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupp4(&self) -> WUPP4_R {
        WUPP4_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 12 - Wake-up pin polarity bit for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupp5(&self) -> WUPP5_R {
        WUPP5_R::new(((self.bits >> 12) & 1) != 0)
    }
    ///Bits 16:17 - Wake-up pin pull configuration for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wuppupd1(&self) -> WUPPUPD1_R {
        WUPPUPD1_R::new(((self.bits >> 16) & 3) as u8)
    }
    ///Bits 18:19 - Wake-up pin pull configuration for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wuppupd2(&self) -> WUPPUPD2_R {
        WUPPUPD2_R::new(((self.bits >> 18) & 3) as u8)
    }
    ///Bits 22:23 - Wake-up pin pull configuration for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wuppupd4(&self) -> WUPPUPD4_R {
        WUPPUPD4_R::new(((self.bits >> 22) & 3) as u8)
    }
    ///Bits 24:25 - Wake-up pin pull configuration for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wuppupd5(&self) -> WUPPUPD5_R {
        WUPPUPD5_R::new(((self.bits >> 24) & 3) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WUCR")
            .field("wupen1", &self.wupen1())
            .field("wupen2", &self.wupen2())
            .field("wupen4", &self.wupen4())
            .field("wupen5", &self.wupen5())
            .field("wupp1", &self.wupp1())
            .field("wupp2", &self.wupp2())
            .field("wupp4", &self.wupp4())
            .field("wupp5", &self.wupp5())
            .field("wuppupd1", &self.wuppupd1())
            .field("wuppupd2", &self.wuppupd2())
            .field("wuppupd4", &self.wuppupd4())
            .field("wuppupd5", &self.wuppupd5())
            .finish()
    }
}
impl W {
    ///Bit 0 - Enable wake-up pin WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupen1(&mut self) -> WUPEN1_W<'_, WUCRrs> {
        WUPEN1_W::new(self, 0)
    }
    ///Bit 1 - Enable wake-up pin WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupen2(&mut self) -> WUPEN2_W<'_, WUCRrs> {
        WUPEN2_W::new(self, 1)
    }
    ///Bit 3 - Enable wake-up pin WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupen4(&mut self) -> WUPEN4_W<'_, WUCRrs> {
        WUPEN4_W::new(self, 3)
    }
    ///Bit 4 - Enable wake-up pin WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupen5(&mut self) -> WUPEN5_W<'_, WUCRrs> {
        WUPEN5_W::new(self, 4)
    }
    ///Bit 8 - Wake-up pin polarity bit for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupp1(&mut self) -> WUPP1_W<'_, WUCRrs> {
        WUPP1_W::new(self, 8)
    }
    ///Bit 9 - Wake-up pin polarity bit for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupp2(&mut self) -> WUPP2_W<'_, WUCRrs> {
        WUPP2_W::new(self, 9)
    }
    ///Bit 11 - Wake-up pin polarity bit for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupp4(&mut self) -> WUPP4_W<'_, WUCRrs> {
        WUPP4_W::new(self, 11)
    }
    ///Bit 12 - Wake-up pin polarity bit for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wupp5(&mut self) -> WUPP5_W<'_, WUCRrs> {
        WUPP5_W::new(self, 12)
    }
    ///Bits 16:17 - Wake-up pin pull configuration for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wuppupd1(&mut self) -> WUPPUPD1_W<'_, WUCRrs> {
        WUPPUPD1_W::new(self, 16)
    }
    ///Bits 18:19 - Wake-up pin pull configuration for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wuppupd2(&mut self) -> WUPPUPD2_W<'_, WUCRrs> {
        WUPPUPD2_W::new(self, 18)
    }
    ///Bits 22:23 - Wake-up pin pull configuration for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wuppupd4(&mut self) -> WUPPUPD4_W<'_, WUCRrs> {
        WUPPUPD4_W::new(self, 22)
    }
    ///Bits 24:25 - Wake-up pin pull configuration for WKUPx (x=5to1)
    #[inline(always)]
    pub fn wuppupd5(&mut self) -> WUPPUPD5_W<'_, WUCRrs> {
        WUPPUPD5_W::new(self, 24)
    }
}
/**PWR wake-up configuration register

You can [`read`](crate::Reg::read) this register and get [`wucr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wucr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C531.html#PWR:WUCR)*/
pub struct WUCRrs;
impl crate::RegisterSpec for WUCRrs {
    type Ux = u32;
}
///`read()` method returns [`wucr::R`](R) reader structure
impl crate::Readable for WUCRrs {}
///`write(|w| ..)` method takes [`wucr::W`](W) writer structure
impl crate::Writable for WUCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets WUCR to value 0
impl crate::Resettable for WUCRrs {}
