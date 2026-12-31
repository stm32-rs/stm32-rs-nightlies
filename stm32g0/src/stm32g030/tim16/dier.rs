///Register `DIER` reader
pub type R = crate::R<DIERrs>;
///Register `DIER` writer
pub type W = crate::W<DIERrs>;
///Break interrupt enable
pub use crate::stm32g030::tim1::dier::BIE;
///Field `BIE` reader - Break interrupt enable
pub use crate::stm32g030::tim1::dier::BIE_R;
///Field `BIE` writer - Break interrupt enable
pub use crate::stm32g030::tim1::dier::BIE_W;
///Capture/Compare %s DMA request enable
pub use crate::stm32g030::tim1::dier::CC1DE;
///Capture/Compare %s interrupt enable
pub use crate::stm32g030::tim1::dier::CC1IE;
///Field `CCDE(1-1)` reader - Capture/Compare %s DMA request enable
pub use crate::stm32g030::tim1::dier::CCDE_R;
///Field `CCDE(1-1)` writer - Capture/Compare %s DMA request enable
pub use crate::stm32g030::tim1::dier::CCDE_W;
///Field `CCIE(1-1)` reader - Capture/Compare %s interrupt enable
pub use crate::stm32g030::tim1::dier::CCIE_R;
///Field `CCIE(1-1)` writer - Capture/Compare %s interrupt enable
pub use crate::stm32g030::tim1::dier::CCIE_W;
///COM DMA request enable
pub use crate::stm32g030::tim1::dier::COMDE;
///Field `COMDE` reader - COM DMA request enable
pub use crate::stm32g030::tim1::dier::COMDE_R;
///Field `COMDE` writer - COM DMA request enable
pub use crate::stm32g030::tim1::dier::COMDE_W;
///COM interrupt enable
pub use crate::stm32g030::tim1::dier::COMIE;
///Field `COMIE` reader - COM interrupt enable
pub use crate::stm32g030::tim1::dier::COMIE_R;
///Field `COMIE` writer - COM interrupt enable
pub use crate::stm32g030::tim1::dier::COMIE_W;
///Update DMA request enable
pub use crate::stm32g030::tim1::dier::UDE;
///Field `UDE` reader - Update DMA request enable
pub use crate::stm32g030::tim1::dier::UDE_R;
///Field `UDE` writer - Update DMA request enable
pub use crate::stm32g030::tim1::dier::UDE_W;
///Update interrupt enable
pub use crate::stm32g030::tim1::dier::UIE;
///Field `UIE` reader - Update interrupt enable
pub use crate::stm32g030::tim1::dier::UIE_R;
///Field `UIE` writer - Update interrupt enable
pub use crate::stm32g030::tim1::dier::UIE_W;
impl R {
    ///Bit 0 - Update interrupt enable
    #[inline(always)]
    pub fn uie(&self) -> UIE_R {
        UIE_R::new((self.bits & 1) != 0)
    }
    ///Capture/Compare (1-1) interrupt enable
    ///
    ///<div class="warning">`n` is number of field in register. `n == 0` corresponds to `CC1IE` field.</div>
    #[inline(always)]
    pub fn ccie(&self, n: u8) -> CCIE_R {
        #[allow(clippy::no_effect)]
        [(); 1][n as usize];
        CCIE_R::new(((self.bits >> (n * 0 + 1)) & 1) != 0)
    }
    ///Iterator for array of:
    ///Capture/Compare (1-1) interrupt enable
    #[inline(always)]
    pub fn ccie_iter(&self) -> impl Iterator<Item = CCIE_R> + '_ {
        (0..1).map(move |n| CCIE_R::new(((self.bits >> (n * 0 + 1)) & 1) != 0))
    }
    ///Bit 1 - Capture/Compare 1 interrupt enable
    #[inline(always)]
    pub fn cc1ie(&self) -> CCIE_R {
        CCIE_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 5 - COM interrupt enable
    #[inline(always)]
    pub fn comie(&self) -> COMIE_R {
        COMIE_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 7 - Break interrupt enable
    #[inline(always)]
    pub fn bie(&self) -> BIE_R {
        BIE_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - Update DMA request enable
    #[inline(always)]
    pub fn ude(&self) -> UDE_R {
        UDE_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Capture/Compare (1-1) DMA request enable
    ///
    ///<div class="warning">`n` is number of field in register. `n == 0` corresponds to `CC1DE` field.</div>
    #[inline(always)]
    pub fn ccde(&self, n: u8) -> CCDE_R {
        #[allow(clippy::no_effect)]
        [(); 1][n as usize];
        CCDE_R::new(((self.bits >> (n * 0 + 9)) & 1) != 0)
    }
    ///Iterator for array of:
    ///Capture/Compare (1-1) DMA request enable
    #[inline(always)]
    pub fn ccde_iter(&self) -> impl Iterator<Item = CCDE_R> + '_ {
        (0..1).map(move |n| CCDE_R::new(((self.bits >> (n * 0 + 9)) & 1) != 0))
    }
    ///Bit 9 - Capture/Compare 1 DMA request enable
    #[inline(always)]
    pub fn cc1de(&self) -> CCDE_R {
        CCDE_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 13 - COM DMA request enable
    #[inline(always)]
    pub fn comde(&self) -> COMDE_R {
        COMDE_R::new(((self.bits >> 13) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DIER")
            .field("cc1de", &self.cc1de())
            .field("ude", &self.ude())
            .field("bie", &self.bie())
            .field("comie", &self.comie())
            .field("cc1ie", &self.cc1ie())
            .field("uie", &self.uie())
            .field("comde", &self.comde())
            .finish()
    }
}
impl W {
    ///Bit 0 - Update interrupt enable
    #[inline(always)]
    pub fn uie(&mut self) -> UIE_W<'_, DIERrs> {
        UIE_W::new(self, 0)
    }
    ///Capture/Compare (1-1) interrupt enable
    ///
    ///<div class="warning">`n` is number of field in register. `n == 0` corresponds to `CC1IE` field.</div>
    #[inline(always)]
    pub fn ccie(&mut self, n: u8) -> CCIE_W<'_, DIERrs> {
        #[allow(clippy::no_effect)]
        [(); 1][n as usize];
        CCIE_W::new(self, n * 0 + 1)
    }
    ///Bit 1 - Capture/Compare 1 interrupt enable
    #[inline(always)]
    pub fn cc1ie(&mut self) -> CCIE_W<'_, DIERrs> {
        CCIE_W::new(self, 1)
    }
    ///Bit 5 - COM interrupt enable
    #[inline(always)]
    pub fn comie(&mut self) -> COMIE_W<'_, DIERrs> {
        COMIE_W::new(self, 5)
    }
    ///Bit 7 - Break interrupt enable
    #[inline(always)]
    pub fn bie(&mut self) -> BIE_W<'_, DIERrs> {
        BIE_W::new(self, 7)
    }
    ///Bit 8 - Update DMA request enable
    #[inline(always)]
    pub fn ude(&mut self) -> UDE_W<'_, DIERrs> {
        UDE_W::new(self, 8)
    }
    ///Capture/Compare (1-1) DMA request enable
    ///
    ///<div class="warning">`n` is number of field in register. `n == 0` corresponds to `CC1DE` field.</div>
    #[inline(always)]
    pub fn ccde(&mut self, n: u8) -> CCDE_W<'_, DIERrs> {
        #[allow(clippy::no_effect)]
        [(); 1][n as usize];
        CCDE_W::new(self, n * 0 + 9)
    }
    ///Bit 9 - Capture/Compare 1 DMA request enable
    #[inline(always)]
    pub fn cc1de(&mut self) -> CCDE_W<'_, DIERrs> {
        CCDE_W::new(self, 9)
    }
    ///Bit 13 - COM DMA request enable
    #[inline(always)]
    pub fn comde(&mut self) -> COMDE_W<'_, DIERrs> {
        COMDE_W::new(self, 13)
    }
}
/**DMA/Interrupt enable register

You can [`read`](crate::Reg::read) this register and get [`dier::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dier::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G030.html#TIM16:DIER)*/
pub struct DIERrs;
impl crate::RegisterSpec for DIERrs {
    type Ux = u16;
}
///`read()` method returns [`dier::R`](R) reader structure
impl crate::Readable for DIERrs {}
///`write(|w| ..)` method takes [`dier::W`](W) writer structure
impl crate::Writable for DIERrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets DIER to value 0
impl crate::Resettable for DIERrs {}
