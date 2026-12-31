///Register `TISEL` reader
pub type R = crate::R<TISELrs>;
///Register `TISEL` writer
pub type W = crate::W<TISELrs>;
///TI1\[0\] to TI1\[15\] input selection These bits select the TI1\[0\] to TI1\[15\] input source. Others: Reserved
pub use crate::stm32g0c1::tim1::tisel::TI1SEL;
///Field `TI1SEL` reader - TI1\[0\] to TI1\[15\] input selection These bits select the TI1\[0\] to TI1\[15\] input source. Others: Reserved
pub use crate::stm32g0c1::tim1::tisel::TI1SEL_R;
///Field `TI1SEL` writer - TI1\[0\] to TI1\[15\] input selection These bits select the TI1\[0\] to TI1\[15\] input source. Others: Reserved
pub use crate::stm32g0c1::tim1::tisel::TI1SEL_W;
///TI2\[0\] to TI2\[15\] input selection These bits select the TI2\[0\] to TI2\[15\] input source. Others: Reserved
pub use crate::stm32g0c1::tim1::tisel::TI2SEL;
///Field `TI2SEL` reader - TI2\[0\] to TI2\[15\] input selection These bits select the TI2\[0\] to TI2\[15\] input source. Others: Reserved
pub use crate::stm32g0c1::tim1::tisel::TI2SEL_R;
///Field `TI2SEL` writer - TI2\[0\] to TI2\[15\] input selection These bits select the TI2\[0\] to TI2\[15\] input source. Others: Reserved
pub use crate::stm32g0c1::tim1::tisel::TI2SEL_W;
/**TI3\[0\] to TI3\[15\] input selection

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TI3SEL {
    ///0: TIMx_CH3 input
    Selected = 0,
    ///1: COMP3 output
    Comp3 = 1,
}
impl From<TI3SEL> for u8 {
    #[inline(always)]
    fn from(variant: TI3SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TI3SEL {
    type Ux = u8;
}
impl crate::IsEnum for TI3SEL {}
///Field `TI3SEL` reader - TI3\[0\] to TI3\[15\] input selection
pub type TI3SEL_R = crate::FieldReader<TI3SEL>;
impl TI3SEL_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<TI3SEL> {
        match self.bits {
            0 => Some(TI3SEL::Selected),
            1 => Some(TI3SEL::Comp3),
            _ => None,
        }
    }
    ///TIMx_CH3 input
    #[inline(always)]
    pub fn is_selected(&self) -> bool {
        *self == TI3SEL::Selected
    }
    ///COMP3 output
    #[inline(always)]
    pub fn is_comp3(&self) -> bool {
        *self == TI3SEL::Comp3
    }
}
///Field `TI3SEL` writer - TI3\[0\] to TI3\[15\] input selection
pub type TI3SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 4, TI3SEL>;
impl<'a, REG> TI3SEL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///TIMx_CH3 input
    #[inline(always)]
    pub fn selected(self) -> &'a mut crate::W<REG> {
        self.variant(TI3SEL::Selected)
    }
    ///COMP3 output
    #[inline(always)]
    pub fn comp3(self) -> &'a mut crate::W<REG> {
        self.variant(TI3SEL::Comp3)
    }
}
impl R {
    ///Bits 0:3 - TI1\[0\] to TI1\[15\] input selection These bits select the TI1\[0\] to TI1\[15\] input source. Others: Reserved
    #[inline(always)]
    pub fn ti1sel(&self) -> TI1SEL_R {
        TI1SEL_R::new((self.bits & 0x0f) as u8)
    }
    ///Bits 8:11 - TI2\[0\] to TI2\[15\] input selection These bits select the TI2\[0\] to TI2\[15\] input source. Others: Reserved
    #[inline(always)]
    pub fn ti2sel(&self) -> TI2SEL_R {
        TI2SEL_R::new(((self.bits >> 8) & 0x0f) as u8)
    }
    ///Bits 16:19 - TI3\[0\] to TI3\[15\] input selection
    #[inline(always)]
    pub fn ti3sel(&self) -> TI3SEL_R {
        TI3SEL_R::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TISEL")
            .field("ti1sel", &self.ti1sel())
            .field("ti2sel", &self.ti2sel())
            .field("ti3sel", &self.ti3sel())
            .finish()
    }
}
impl W {
    ///Bits 0:3 - TI1\[0\] to TI1\[15\] input selection These bits select the TI1\[0\] to TI1\[15\] input source. Others: Reserved
    #[inline(always)]
    pub fn ti1sel(&mut self) -> TI1SEL_W<'_, TISELrs> {
        TI1SEL_W::new(self, 0)
    }
    ///Bits 8:11 - TI2\[0\] to TI2\[15\] input selection These bits select the TI2\[0\] to TI2\[15\] input source. Others: Reserved
    #[inline(always)]
    pub fn ti2sel(&mut self) -> TI2SEL_W<'_, TISELrs> {
        TI2SEL_W::new(self, 8)
    }
    ///Bits 16:19 - TI3\[0\] to TI3\[15\] input selection
    #[inline(always)]
    pub fn ti3sel(&mut self) -> TI3SEL_W<'_, TISELrs> {
        TI3SEL_W::new(self, 16)
    }
}
/**TIM alternate function option register 1

You can [`read`](crate::Reg::read) this register and get [`tisel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tisel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0C1.html#TIM3:TISEL)*/
pub struct TISELrs;
impl crate::RegisterSpec for TISELrs {
    type Ux = u32;
}
///`read()` method returns [`tisel::R`](R) reader structure
impl crate::Readable for TISELrs {}
///`write(|w| ..)` method takes [`tisel::W`](W) writer structure
impl crate::Writable for TISELrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets TISEL to value 0
impl crate::Resettable for TISELrs {}
