///Register `SR` reader
pub type R = crate::R<SRrs>;
///Register `SR` writer
pub type W = crate::W<SRrs>;
///Field `UIF` reader - Update interrupt flag
pub type UIF_R = crate::BitReader;
///Field `UIF` writer - Update interrupt flag
pub type UIF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CC1IF` reader - Capture/Compare 1 interrupt flag
pub type CC1IF_R = crate::BitReader;
///Field `CC1IF` writer - Capture/Compare 1 interrupt flag
pub type CC1IF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CC2IF` reader - Capture/Compare 2 interrupt flag
pub type CC2IF_R = crate::BitReader;
///Field `CC2IF` writer - Capture/Compare 2 interrupt flag
pub type CC2IF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `COMIF` reader - COM interrupt flag
pub type COMIF_R = crate::BitReader;
///Field `COMIF` writer - COM interrupt flag
pub type COMIF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIF` reader - Trigger interrupt flag
pub type TIF_R = crate::BitReader;
///Field `TIF` writer - Trigger interrupt flag
pub type TIF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `BIF` reader - Break interrupt flag
pub type BIF_R = crate::BitReader;
///Field `BIF` writer - Break interrupt flag
pub type BIF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CC1OF` reader - Capture/Compare 1 overcapture flag
pub type CC1OF_R = crate::BitReader;
///Field `CC1OF` writer - Capture/Compare 1 overcapture flag
pub type CC1OF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CC2OF` reader - Capture/Compare 2 overcapture flag
pub type CC2OF_R = crate::BitReader;
///Field `CC2OF` writer - Capture/Compare 2 overcapture flag
pub type CC2OF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SBIF` reader - System break interrupt flag
pub type SBIF_R = crate::BitReader;
///Field `SBIF` writer - System break interrupt flag
pub type SBIF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `BGF` reader - Break generation flag
pub type BGF_R = crate::BitReader;
///Field `BGF` writer - Break generation flag
pub type BGF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `DIRF` reader - Direction change interrupt flag
pub type DIRF_R = crate::BitReader;
///Field `DIRF` writer - Direction change interrupt flag
pub type DIRF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TERRF` reader - Transition error interrupt flag
pub type TERRF_R = crate::BitReader;
///Field `TERRF` writer - Transition error interrupt flag
pub type TERRF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `UIOVRF` reader - Update Interrupt Overrun flag
pub type UIOVRF_R = crate::BitReader;
///Field `UIOVRF` writer - Update Interrupt Overrun flag
pub type UIOVRF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TI1FS` reader - tim_ti1f status
pub type TI1FS_R = crate::BitReader;
///Field `TI2FS` reader - tim_ti2f status
pub type TI2FS_R = crate::BitReader;
impl R {
    ///Bit 0 - Update interrupt flag
    #[inline(always)]
    pub fn uif(&self) -> UIF_R {
        UIF_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Capture/Compare 1 interrupt flag
    #[inline(always)]
    pub fn cc1if(&self) -> CC1IF_R {
        CC1IF_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Capture/Compare 2 interrupt flag
    #[inline(always)]
    pub fn cc2if(&self) -> CC2IF_R {
        CC2IF_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 5 - COM interrupt flag
    #[inline(always)]
    pub fn comif(&self) -> COMIF_R {
        COMIF_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - Trigger interrupt flag
    #[inline(always)]
    pub fn tif(&self) -> TIF_R {
        TIF_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - Break interrupt flag
    #[inline(always)]
    pub fn bif(&self) -> BIF_R {
        BIF_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 9 - Capture/Compare 1 overcapture flag
    #[inline(always)]
    pub fn cc1of(&self) -> CC1OF_R {
        CC1OF_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 10 - Capture/Compare 2 overcapture flag
    #[inline(always)]
    pub fn cc2of(&self) -> CC2OF_R {
        CC2OF_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 13 - System break interrupt flag
    #[inline(always)]
    pub fn sbif(&self) -> SBIF_R {
        SBIF_R::new(((self.bits >> 13) & 1) != 0)
    }
    ///Bit 14 - Break generation flag
    #[inline(always)]
    pub fn bgf(&self) -> BGF_R {
        BGF_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 21 - Direction change interrupt flag
    #[inline(always)]
    pub fn dirf(&self) -> DIRF_R {
        DIRF_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 23 - Transition error interrupt flag
    #[inline(always)]
    pub fn terrf(&self) -> TERRF_R {
        TERRF_R::new(((self.bits >> 23) & 1) != 0)
    }
    ///Bit 24 - Update Interrupt Overrun flag
    #[inline(always)]
    pub fn uiovrf(&self) -> UIOVRF_R {
        UIOVRF_R::new(((self.bits >> 24) & 1) != 0)
    }
    ///Bit 28 - tim_ti1f status
    #[inline(always)]
    pub fn ti1fs(&self) -> TI1FS_R {
        TI1FS_R::new(((self.bits >> 28) & 1) != 0)
    }
    ///Bit 29 - tim_ti2f status
    #[inline(always)]
    pub fn ti2fs(&self) -> TI2FS_R {
        TI2FS_R::new(((self.bits >> 29) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SR")
            .field("uif", &self.uif())
            .field("cc1if", &self.cc1if())
            .field("cc2if", &self.cc2if())
            .field("comif", &self.comif())
            .field("tif", &self.tif())
            .field("bif", &self.bif())
            .field("cc1of", &self.cc1of())
            .field("cc2of", &self.cc2of())
            .field("sbif", &self.sbif())
            .field("bgf", &self.bgf())
            .field("dirf", &self.dirf())
            .field("terrf", &self.terrf())
            .field("uiovrf", &self.uiovrf())
            .field("ti1fs", &self.ti1fs())
            .field("ti2fs", &self.ti2fs())
            .finish()
    }
}
impl W {
    ///Bit 0 - Update interrupt flag
    #[inline(always)]
    pub fn uif(&mut self) -> UIF_W<'_, SRrs> {
        UIF_W::new(self, 0)
    }
    ///Bit 1 - Capture/Compare 1 interrupt flag
    #[inline(always)]
    pub fn cc1if(&mut self) -> CC1IF_W<'_, SRrs> {
        CC1IF_W::new(self, 1)
    }
    ///Bit 2 - Capture/Compare 2 interrupt flag
    #[inline(always)]
    pub fn cc2if(&mut self) -> CC2IF_W<'_, SRrs> {
        CC2IF_W::new(self, 2)
    }
    ///Bit 5 - COM interrupt flag
    #[inline(always)]
    pub fn comif(&mut self) -> COMIF_W<'_, SRrs> {
        COMIF_W::new(self, 5)
    }
    ///Bit 6 - Trigger interrupt flag
    #[inline(always)]
    pub fn tif(&mut self) -> TIF_W<'_, SRrs> {
        TIF_W::new(self, 6)
    }
    ///Bit 7 - Break interrupt flag
    #[inline(always)]
    pub fn bif(&mut self) -> BIF_W<'_, SRrs> {
        BIF_W::new(self, 7)
    }
    ///Bit 9 - Capture/Compare 1 overcapture flag
    #[inline(always)]
    pub fn cc1of(&mut self) -> CC1OF_W<'_, SRrs> {
        CC1OF_W::new(self, 9)
    }
    ///Bit 10 - Capture/Compare 2 overcapture flag
    #[inline(always)]
    pub fn cc2of(&mut self) -> CC2OF_W<'_, SRrs> {
        CC2OF_W::new(self, 10)
    }
    ///Bit 13 - System break interrupt flag
    #[inline(always)]
    pub fn sbif(&mut self) -> SBIF_W<'_, SRrs> {
        SBIF_W::new(self, 13)
    }
    ///Bit 14 - Break generation flag
    #[inline(always)]
    pub fn bgf(&mut self) -> BGF_W<'_, SRrs> {
        BGF_W::new(self, 14)
    }
    ///Bit 21 - Direction change interrupt flag
    #[inline(always)]
    pub fn dirf(&mut self) -> DIRF_W<'_, SRrs> {
        DIRF_W::new(self, 21)
    }
    ///Bit 23 - Transition error interrupt flag
    #[inline(always)]
    pub fn terrf(&mut self) -> TERRF_W<'_, SRrs> {
        TERRF_W::new(self, 23)
    }
    ///Bit 24 - Update Interrupt Overrun flag
    #[inline(always)]
    pub fn uiovrf(&mut self) -> UIOVRF_W<'_, SRrs> {
        UIOVRF_W::new(self, 24)
    }
}
/**TIM status register

You can [`read`](crate::Reg::read) this register and get [`sr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C552.html#TIM15:SR)*/
pub struct SRrs;
impl crate::RegisterSpec for SRrs {
    type Ux = u32;
}
///`read()` method returns [`sr::R`](R) reader structure
impl crate::Readable for SRrs {}
///`write(|w| ..)` method takes [`sr::W`](W) writer structure
impl crate::Writable for SRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets SR to value 0
impl crate::Resettable for SRrs {}
