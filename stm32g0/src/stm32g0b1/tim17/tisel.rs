///Register `TISEL` reader
pub type R = crate::R<TISELrs>;
///Register `TISEL` writer
pub type W = crate::W<TISELrs>;
/**selects TI1\[0\] to TI1\[15\] input Others: Reserved

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TI1SEL {
    ///0: TIM17_CH1 input
    Selected = 0,
    ///1: HSI48/256
    Hsi48Div256 = 1,
    ///2: HSE/32
    HseDiv32 = 2,
    ///3: MCO
    Mco = 3,
    ///4: MCO2
    Mco2 = 4,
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
///Field `TI1SEL` reader - selects TI1\[0\] to TI1\[15\] input Others: Reserved
pub type TI1SEL_R = crate::FieldReader<TI1SEL>;
impl TI1SEL_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<TI1SEL> {
        match self.bits {
            0 => Some(TI1SEL::Selected),
            1 => Some(TI1SEL::Hsi48Div256),
            2 => Some(TI1SEL::HseDiv32),
            3 => Some(TI1SEL::Mco),
            4 => Some(TI1SEL::Mco2),
            _ => None,
        }
    }
    ///TIM17_CH1 input
    #[inline(always)]
    pub fn is_selected(&self) -> bool {
        *self == TI1SEL::Selected
    }
    ///HSI48/256
    #[inline(always)]
    pub fn is_hsi48_div256(&self) -> bool {
        *self == TI1SEL::Hsi48Div256
    }
    ///HSE/32
    #[inline(always)]
    pub fn is_hse_div32(&self) -> bool {
        *self == TI1SEL::HseDiv32
    }
    ///MCO
    #[inline(always)]
    pub fn is_mco(&self) -> bool {
        *self == TI1SEL::Mco
    }
    ///MCO2
    #[inline(always)]
    pub fn is_mco2(&self) -> bool {
        *self == TI1SEL::Mco2
    }
}
///Field `TI1SEL` writer - selects TI1\[0\] to TI1\[15\] input Others: Reserved
pub type TI1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 4, TI1SEL>;
impl<'a, REG> TI1SEL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///TIM17_CH1 input
    #[inline(always)]
    pub fn selected(self) -> &'a mut crate::W<REG> {
        self.variant(TI1SEL::Selected)
    }
    ///HSI48/256
    #[inline(always)]
    pub fn hsi48_div256(self) -> &'a mut crate::W<REG> {
        self.variant(TI1SEL::Hsi48Div256)
    }
    ///HSE/32
    #[inline(always)]
    pub fn hse_div32(self) -> &'a mut crate::W<REG> {
        self.variant(TI1SEL::HseDiv32)
    }
    ///MCO
    #[inline(always)]
    pub fn mco(self) -> &'a mut crate::W<REG> {
        self.variant(TI1SEL::Mco)
    }
    ///MCO2
    #[inline(always)]
    pub fn mco2(self) -> &'a mut crate::W<REG> {
        self.variant(TI1SEL::Mco2)
    }
}
impl R {
    ///Bits 0:3 - selects TI1\[0\] to TI1\[15\] input Others: Reserved
    #[inline(always)]
    pub fn ti1sel(&self) -> TI1SEL_R {
        TI1SEL_R::new((self.bits & 0x0f) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TISEL")
            .field("ti1sel", &self.ti1sel())
            .finish()
    }
}
impl W {
    ///Bits 0:3 - selects TI1\[0\] to TI1\[15\] input Others: Reserved
    #[inline(always)]
    pub fn ti1sel(&mut self) -> TI1SEL_W<'_, TISELrs> {
        TI1SEL_W::new(self, 0)
    }
}
/**input selection register

You can [`read`](crate::Reg::read) this register and get [`tisel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tisel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0B1.html#TIM17:TISEL)*/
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
