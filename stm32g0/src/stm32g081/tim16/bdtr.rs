///Register `BDTR` reader
pub type R = crate::R<BDTRrs>;
///Register `BDTR` writer
pub type W = crate::W<BDTRrs>;
///Field `DTG` reader - Dead-time generator setup
pub type DTG_R = crate::FieldReader;
///Field `DTG` writer - Dead-time generator setup
pub type DTG_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
///Automatic output enable
pub use crate::stm32g081::tim1::bdtr::AOE;
///Field `AOE` reader - Automatic output enable
pub use crate::stm32g081::tim1::bdtr::AOE_R;
///Field `AOE` writer - Automatic output enable
pub use crate::stm32g081::tim1::bdtr::AOE_W;
///Break Bidirectional
pub use crate::stm32g081::tim1::bdtr::BKBID;
///Field `BKBID` reader - Break Bidirectional
pub use crate::stm32g081::tim1::bdtr::BKBID_R;
///Field `BKBID` writer - Break Bidirectional
pub use crate::stm32g081::tim1::bdtr::BKBID_W;
///Break Disarm
pub use crate::stm32g081::tim1::bdtr::BKDSRM;
///Field `BKDSRM` reader - Break Disarm
pub use crate::stm32g081::tim1::bdtr::BKDSRM_R;
///Field `BKDSRM` writer - Break Disarm
pub use crate::stm32g081::tim1::bdtr::BKDSRM_W;
///Break enable
pub use crate::stm32g081::tim1::bdtr::BKE;
///Field `BKE` reader - Break enable
pub use crate::stm32g081::tim1::bdtr::BKE_R;
///Field `BKE` writer - Break enable
pub use crate::stm32g081::tim1::bdtr::BKE_W;
///Break filter
pub use crate::stm32g081::tim1::bdtr::BKF;
///Field `BKF` reader - Break filter
pub use crate::stm32g081::tim1::bdtr::BKF_R;
///Field `BKF` writer - Break filter
pub use crate::stm32g081::tim1::bdtr::BKF_W;
///Break polarity
pub use crate::stm32g081::tim1::bdtr::BKP;
///Field `BKP` reader - Break polarity
pub use crate::stm32g081::tim1::bdtr::BKP_R;
///Field `BKP` writer - Break polarity
pub use crate::stm32g081::tim1::bdtr::BKP_W;
///Lock configuration
pub use crate::stm32g081::tim1::bdtr::LOCK;
///Field `LOCK` reader - Lock configuration
pub use crate::stm32g081::tim1::bdtr::LOCK_R;
///Field `LOCK` writer - Lock configuration
pub use crate::stm32g081::tim1::bdtr::LOCK_W;
///Main output enable
pub use crate::stm32g081::tim1::bdtr::MOE;
///Field `MOE` reader - Main output enable
pub use crate::stm32g081::tim1::bdtr::MOE_R;
///Field `MOE` writer - Main output enable
pub use crate::stm32g081::tim1::bdtr::MOE_W;
///Off-state selection for Idle mode
pub use crate::stm32g081::tim1::bdtr::OSSI;
///Field `OSSI` reader - Off-state selection for Idle mode
pub use crate::stm32g081::tim1::bdtr::OSSI_R;
///Field `OSSI` writer - Off-state selection for Idle mode
pub use crate::stm32g081::tim1::bdtr::OSSI_W;
///Off-state selection for Run mode
pub use crate::stm32g081::tim1::bdtr::OSSR;
///Field `OSSR` reader - Off-state selection for Run mode
pub use crate::stm32g081::tim1::bdtr::OSSR_R;
///Field `OSSR` writer - Off-state selection for Run mode
pub use crate::stm32g081::tim1::bdtr::OSSR_W;
impl R {
    ///Bits 0:7 - Dead-time generator setup
    #[inline(always)]
    pub fn dtg(&self) -> DTG_R {
        DTG_R::new((self.bits & 0xff) as u8)
    }
    ///Bits 8:9 - Lock configuration
    #[inline(always)]
    pub fn lock(&self) -> LOCK_R {
        LOCK_R::new(((self.bits >> 8) & 3) as u8)
    }
    ///Bit 10 - Off-state selection for Idle mode
    #[inline(always)]
    pub fn ossi(&self) -> OSSI_R {
        OSSI_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 11 - Off-state selection for Run mode
    #[inline(always)]
    pub fn ossr(&self) -> OSSR_R {
        OSSR_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 12 - Break enable
    #[inline(always)]
    pub fn bke(&self) -> BKE_R {
        BKE_R::new(((self.bits >> 12) & 1) != 0)
    }
    ///Bit 13 - Break polarity
    #[inline(always)]
    pub fn bkp(&self) -> BKP_R {
        BKP_R::new(((self.bits >> 13) & 1) != 0)
    }
    ///Bit 14 - Automatic output enable
    #[inline(always)]
    pub fn aoe(&self) -> AOE_R {
        AOE_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 15 - Main output enable
    #[inline(always)]
    pub fn moe(&self) -> MOE_R {
        MOE_R::new(((self.bits >> 15) & 1) != 0)
    }
    ///Bits 16:19 - Break filter
    #[inline(always)]
    pub fn bkf(&self) -> BKF_R {
        BKF_R::new(((self.bits >> 16) & 0x0f) as u8)
    }
    ///Bit 26 - Break Disarm
    #[inline(always)]
    pub fn bkdsrm(&self) -> BKDSRM_R {
        BKDSRM_R::new(((self.bits >> 26) & 1) != 0)
    }
    ///Bit 28 - Break Bidirectional
    #[inline(always)]
    pub fn bkbid(&self) -> BKBID_R {
        BKBID_R::new(((self.bits >> 28) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BDTR")
            .field("dtg", &self.dtg())
            .field("lock", &self.lock())
            .field("ossi", &self.ossi())
            .field("ossr", &self.ossr())
            .field("bke", &self.bke())
            .field("bkp", &self.bkp())
            .field("aoe", &self.aoe())
            .field("moe", &self.moe())
            .field("bkf", &self.bkf())
            .field("bkdsrm", &self.bkdsrm())
            .field("bkbid", &self.bkbid())
            .finish()
    }
}
impl W {
    ///Bits 0:7 - Dead-time generator setup
    #[inline(always)]
    pub fn dtg(&mut self) -> DTG_W<'_, BDTRrs> {
        DTG_W::new(self, 0)
    }
    ///Bits 8:9 - Lock configuration
    #[inline(always)]
    pub fn lock(&mut self) -> LOCK_W<'_, BDTRrs> {
        LOCK_W::new(self, 8)
    }
    ///Bit 10 - Off-state selection for Idle mode
    #[inline(always)]
    pub fn ossi(&mut self) -> OSSI_W<'_, BDTRrs> {
        OSSI_W::new(self, 10)
    }
    ///Bit 11 - Off-state selection for Run mode
    #[inline(always)]
    pub fn ossr(&mut self) -> OSSR_W<'_, BDTRrs> {
        OSSR_W::new(self, 11)
    }
    ///Bit 12 - Break enable
    #[inline(always)]
    pub fn bke(&mut self) -> BKE_W<'_, BDTRrs> {
        BKE_W::new(self, 12)
    }
    ///Bit 13 - Break polarity
    #[inline(always)]
    pub fn bkp(&mut self) -> BKP_W<'_, BDTRrs> {
        BKP_W::new(self, 13)
    }
    ///Bit 14 - Automatic output enable
    #[inline(always)]
    pub fn aoe(&mut self) -> AOE_W<'_, BDTRrs> {
        AOE_W::new(self, 14)
    }
    ///Bit 15 - Main output enable
    #[inline(always)]
    pub fn moe(&mut self) -> MOE_W<'_, BDTRrs> {
        MOE_W::new(self, 15)
    }
    ///Bits 16:19 - Break filter
    #[inline(always)]
    pub fn bkf(&mut self) -> BKF_W<'_, BDTRrs> {
        BKF_W::new(self, 16)
    }
    ///Bit 26 - Break Disarm
    #[inline(always)]
    pub fn bkdsrm(&mut self) -> BKDSRM_W<'_, BDTRrs> {
        BKDSRM_W::new(self, 26)
    }
    ///Bit 28 - Break Bidirectional
    #[inline(always)]
    pub fn bkbid(&mut self) -> BKBID_W<'_, BDTRrs> {
        BKBID_W::new(self, 28)
    }
}
/**break and dead-time register

You can [`read`](crate::Reg::read) this register and get [`bdtr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bdtr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G081.html#TIM16:BDTR)*/
pub struct BDTRrs;
impl crate::RegisterSpec for BDTRrs {
    type Ux = u32;
}
///`read()` method returns [`bdtr::R`](R) reader structure
impl crate::Readable for BDTRrs {}
///`write(|w| ..)` method takes [`bdtr::W`](W) writer structure
impl crate::Writable for BDTRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets BDTR to value 0
impl crate::Resettable for BDTRrs {}
