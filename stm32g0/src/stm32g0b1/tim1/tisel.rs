///Register `TISEL` reader
pub type R = crate::R<TISELrs>;
///Register `TISEL` writer
pub type W = crate::W<TISELrs>;
/**selects TI1\[0\] to TI1\[15\] input

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TI1SEL {
    ///0: TIM1_CH1 input
    Selected = 0,
    ///1: COMP1 output
    Comp1 = 1,
}
impl From<TI1SEL> for u8 {
    #[inline(always)]
    fn from(variant: TI1SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TI1SEL {
    type Ux = u8;
}
impl crate::IsEnum for TI1SEL {}
///Field `TI1SEL` reader - selects TI1\[0\] to TI1\[15\] input
pub type TI1SEL_R = crate::FieldReader<TI1SEL>;
impl TI1SEL_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<TI1SEL> {
        match self.bits {
            0 => Some(TI1SEL::Selected),
            1 => Some(TI1SEL::Comp1),
            _ => None,
        }
    }
    ///TIM1_CH1 input
    #[inline(always)]
    pub fn is_selected(&self) -> bool {
        *self == TI1SEL::Selected
    }
    ///COMP1 output
    #[inline(always)]
    pub fn is_comp1(&self) -> bool {
        *self == TI1SEL::Comp1
    }
}
///Field `TI1SEL` writer - selects TI1\[0\] to TI1\[15\] input
pub type TI1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 4, TI1SEL>;
impl<'a, REG> TI1SEL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///TIM1_CH1 input
    #[inline(always)]
    pub fn selected(self) -> &'a mut crate::W<REG> {
        self.variant(TI1SEL::Selected)
    }
    ///COMP1 output
    #[inline(always)]
    pub fn comp1(self) -> &'a mut crate::W<REG> {
        self.variant(TI1SEL::Comp1)
    }
}
/**selects TI2\[0\] to TI2\[15\] input

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TI2SEL {
    ///0: TIM1_CH2 input
    Selected = 0,
    ///1: COMP2 output
    Comp2 = 1,
}
impl From<TI2SEL> for u8 {
    #[inline(always)]
    fn from(variant: TI2SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TI2SEL {
    type Ux = u8;
}
impl crate::IsEnum for TI2SEL {}
///Field `TI2SEL` reader - selects TI2\[0\] to TI2\[15\] input
pub type TI2SEL_R = crate::FieldReader<TI2SEL>;
impl TI2SEL_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<TI2SEL> {
        match self.bits {
            0 => Some(TI2SEL::Selected),
            1 => Some(TI2SEL::Comp2),
            _ => None,
        }
    }
    ///TIM1_CH2 input
    #[inline(always)]
    pub fn is_selected(&self) -> bool {
        *self == TI2SEL::Selected
    }
    ///COMP2 output
    #[inline(always)]
    pub fn is_comp2(&self) -> bool {
        *self == TI2SEL::Comp2
    }
}
///Field `TI2SEL` writer - selects TI2\[0\] to TI2\[15\] input
pub type TI2SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 4, TI2SEL>;
impl<'a, REG> TI2SEL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///TIM1_CH2 input
    #[inline(always)]
    pub fn selected(self) -> &'a mut crate::W<REG> {
        self.variant(TI2SEL::Selected)
    }
    ///COMP2 output
    #[inline(always)]
    pub fn comp2(self) -> &'a mut crate::W<REG> {
        self.variant(TI2SEL::Comp2)
    }
}
/**selects TI3\[0\] to TI3\[15\] input

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TI3SEL {
    ///0: TIM1_CH3 input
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
///Field `TI3SEL` reader - selects TI3\[0\] to TI3\[15\] input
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
    ///TIM1_CH3 input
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
///Field `TI3SEL` writer - selects TI3\[0\] to TI3\[15\] input
pub type TI3SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 4, TI3SEL>;
impl<'a, REG> TI3SEL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///TIM1_CH3 input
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
/**selects TI4\[0\] to TI4\[15\] input

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TI4SEL {
    ///0: TIM1_CH4 input
    Selected = 0,
}
impl From<TI4SEL> for u8 {
    #[inline(always)]
    fn from(variant: TI4SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TI4SEL {
    type Ux = u8;
}
impl crate::IsEnum for TI4SEL {}
///Field `TI4SEL` reader - selects TI4\[0\] to TI4\[15\] input
pub type TI4SEL_R = crate::FieldReader<TI4SEL>;
impl TI4SEL_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<TI4SEL> {
        match self.bits {
            0 => Some(TI4SEL::Selected),
            _ => None,
        }
    }
    ///TIM1_CH4 input
    #[inline(always)]
    pub fn is_selected(&self) -> bool {
        *self == TI4SEL::Selected
    }
}
///Field `TI4SEL` writer - selects TI4\[0\] to TI4\[15\] input
pub type TI4SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 4, TI4SEL>;
impl<'a, REG> TI4SEL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///TIM1_CH4 input
    #[inline(always)]
    pub fn selected(self) -> &'a mut crate::W<REG> {
        self.variant(TI4SEL::Selected)
    }
}
impl R {
    ///Bits 0:3 - selects TI1\[0\] to TI1\[15\] input
    #[inline(always)]
    pub fn ti1sel(&self) -> TI1SEL_R {
        TI1SEL_R::new((self.bits & 0x0f) as u8)
    }
    ///Bits 8:11 - selects TI2\[0\] to TI2\[15\] input
    #[inline(always)]
    pub fn ti2sel(&self) -> TI2SEL_R {
        TI2SEL_R::new(((self.bits >> 8) & 0x0f) as u8)
    }
    ///Bits 16:19 - selects TI3\[0\] to TI3\[15\] input
    #[inline(always)]
    pub fn ti3sel(&self) -> TI3SEL_R {
        TI3SEL_R::new(((self.bits >> 16) & 0x0f) as u8)
    }
    ///Bits 24:27 - selects TI4\[0\] to TI4\[15\] input
    #[inline(always)]
    pub fn ti4sel(&self) -> TI4SEL_R {
        TI4SEL_R::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TISEL")
            .field("ti1sel", &self.ti1sel())
            .field("ti2sel", &self.ti2sel())
            .field("ti3sel", &self.ti3sel())
            .field("ti4sel", &self.ti4sel())
            .finish()
    }
}
impl W {
    ///Bits 0:3 - selects TI1\[0\] to TI1\[15\] input
    #[inline(always)]
    pub fn ti1sel(&mut self) -> TI1SEL_W<'_, TISELrs> {
        TI1SEL_W::new(self, 0)
    }
    ///Bits 8:11 - selects TI2\[0\] to TI2\[15\] input
    #[inline(always)]
    pub fn ti2sel(&mut self) -> TI2SEL_W<'_, TISELrs> {
        TI2SEL_W::new(self, 8)
    }
    ///Bits 16:19 - selects TI3\[0\] to TI3\[15\] input
    #[inline(always)]
    pub fn ti3sel(&mut self) -> TI3SEL_W<'_, TISELrs> {
        TI3SEL_W::new(self, 16)
    }
    ///Bits 24:27 - selects TI4\[0\] to TI4\[15\] input
    #[inline(always)]
    pub fn ti4sel(&mut self) -> TI4SEL_W<'_, TISELrs> {
        TI4SEL_W::new(self, 24)
    }
}
/**TIM1 timer input selection register

You can [`read`](crate::Reg::read) this register and get [`tisel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tisel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0B1.html#TIM1:TISEL)*/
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
