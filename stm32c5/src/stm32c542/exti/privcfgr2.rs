///Register `PRIVCFGR2` reader
pub type R = crate::R<PRIVCFGR2rs>;
///Register `PRIVCFGR2` writer
pub type W = crate::W<PRIVCFGR2rs>;
///Field `PRIV32` reader - Privilege enable on event input x
pub type PRIV32_R = crate::BitReader;
///Field `PRIV32` writer - Privilege enable on event input x
pub type PRIV32_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PRIV33` reader - Privilege enable on event input x
pub type PRIV33_R = crate::BitReader;
///Field `PRIV33` writer - Privilege enable on event input x
pub type PRIV33_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PRIV34` reader - Privilege enable on event input x
pub type PRIV34_R = crate::BitReader;
///Field `PRIV34` writer - Privilege enable on event input x
pub type PRIV34_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PRIV35` reader - Privilege enable on event input x
pub type PRIV35_R = crate::BitReader;
///Field `PRIV35` writer - Privilege enable on event input x
pub type PRIV35_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PRIV36` reader - Privilege enable on event input x
pub type PRIV36_R = crate::BitReader;
///Field `PRIV36` writer - Privilege enable on event input x
pub type PRIV36_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - Privilege enable on event input x
    #[inline(always)]
    pub fn priv32(&self) -> PRIV32_R {
        PRIV32_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Privilege enable on event input x
    #[inline(always)]
    pub fn priv33(&self) -> PRIV33_R {
        PRIV33_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Privilege enable on event input x
    #[inline(always)]
    pub fn priv34(&self) -> PRIV34_R {
        PRIV34_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Privilege enable on event input x
    #[inline(always)]
    pub fn priv35(&self) -> PRIV35_R {
        PRIV35_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Privilege enable on event input x
    #[inline(always)]
    pub fn priv36(&self) -> PRIV36_R {
        PRIV36_R::new(((self.bits >> 4) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PRIVCFGR2")
            .field("priv32", &self.priv32())
            .field("priv33", &self.priv33())
            .field("priv34", &self.priv34())
            .field("priv35", &self.priv35())
            .field("priv36", &self.priv36())
            .finish()
    }
}
impl W {
    ///Bit 0 - Privilege enable on event input x
    #[inline(always)]
    pub fn priv32(&mut self) -> PRIV32_W<'_, PRIVCFGR2rs> {
        PRIV32_W::new(self, 0)
    }
    ///Bit 1 - Privilege enable on event input x
    #[inline(always)]
    pub fn priv33(&mut self) -> PRIV33_W<'_, PRIVCFGR2rs> {
        PRIV33_W::new(self, 1)
    }
    ///Bit 2 - Privilege enable on event input x
    #[inline(always)]
    pub fn priv34(&mut self) -> PRIV34_W<'_, PRIVCFGR2rs> {
        PRIV34_W::new(self, 2)
    }
    ///Bit 3 - Privilege enable on event input x
    #[inline(always)]
    pub fn priv35(&mut self) -> PRIV35_W<'_, PRIVCFGR2rs> {
        PRIV35_W::new(self, 3)
    }
    ///Bit 4 - Privilege enable on event input x
    #[inline(always)]
    pub fn priv36(&mut self) -> PRIV36_W<'_, PRIVCFGR2rs> {
        PRIV36_W::new(self, 4)
    }
}
/**EXTI privilege configuration register 2

You can [`read`](crate::Reg::read) this register and get [`privcfgr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`privcfgr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#EXTI:PRIVCFGR2)*/
pub struct PRIVCFGR2rs;
impl crate::RegisterSpec for PRIVCFGR2rs {
    type Ux = u32;
}
///`read()` method returns [`privcfgr2::R`](R) reader structure
impl crate::Readable for PRIVCFGR2rs {}
///`write(|w| ..)` method takes [`privcfgr2::W`](W) writer structure
impl crate::Writable for PRIVCFGR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets PRIVCFGR2 to value 0
impl crate::Resettable for PRIVCFGR2rs {}
