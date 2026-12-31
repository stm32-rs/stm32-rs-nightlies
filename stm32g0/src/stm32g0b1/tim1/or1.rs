///Register `OR1` reader
pub type R = crate::R<OR1rs>;
///Register `OR1` writer
pub type W = crate::W<OR1rs>;
/**Ocref_clr source selection

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OCREF_CLR {
    ///0: COMP1 output is connected to the OCREF_CLR input
    Comp1 = 0,
    ///1: COMP2 output is connected to the OCREF_CLR input
    Comp2 = 1,
    ///2: COMP3 output is connected to the OCREF_CLR input
    Comp3 = 2,
}
impl From<OCREF_CLR> for u8 {
    #[inline(always)]
    fn from(variant: OCREF_CLR) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for OCREF_CLR {
    type Ux = u8;
}
impl crate::IsEnum for OCREF_CLR {}
///Field `OCREF_CLR` reader - Ocref_clr source selection
pub type OCREF_CLR_R = crate::FieldReader<OCREF_CLR>;
impl OCREF_CLR_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<OCREF_CLR> {
        match self.bits {
            0 => Some(OCREF_CLR::Comp1),
            1 => Some(OCREF_CLR::Comp2),
            2 => Some(OCREF_CLR::Comp3),
            _ => None,
        }
    }
    ///COMP1 output is connected to the OCREF_CLR input
    #[inline(always)]
    pub fn is_comp1(&self) -> bool {
        *self == OCREF_CLR::Comp1
    }
    ///COMP2 output is connected to the OCREF_CLR input
    #[inline(always)]
    pub fn is_comp2(&self) -> bool {
        *self == OCREF_CLR::Comp2
    }
    ///COMP3 output is connected to the OCREF_CLR input
    #[inline(always)]
    pub fn is_comp3(&self) -> bool {
        *self == OCREF_CLR::Comp3
    }
}
///Field `OCREF_CLR` writer - Ocref_clr source selection
pub type OCREF_CLR_W<'a, REG> = crate::FieldWriter<'a, REG, 2, OCREF_CLR>;
impl<'a, REG> OCREF_CLR_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///COMP1 output is connected to the OCREF_CLR input
    #[inline(always)]
    pub fn comp1(self) -> &'a mut crate::W<REG> {
        self.variant(OCREF_CLR::Comp1)
    }
    ///COMP2 output is connected to the OCREF_CLR input
    #[inline(always)]
    pub fn comp2(self) -> &'a mut crate::W<REG> {
        self.variant(OCREF_CLR::Comp2)
    }
    ///COMP3 output is connected to the OCREF_CLR input
    #[inline(always)]
    pub fn comp3(self) -> &'a mut crate::W<REG> {
        self.variant(OCREF_CLR::Comp3)
    }
}
impl R {
    ///Bits 0:1 - Ocref_clr source selection
    #[inline(always)]
    pub fn ocref_clr(&self) -> OCREF_CLR_R {
        OCREF_CLR_R::new((self.bits & 3) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OR1")
            .field("ocref_clr", &self.ocref_clr())
            .finish()
    }
}
impl W {
    ///Bits 0:1 - Ocref_clr source selection
    #[inline(always)]
    pub fn ocref_clr(&mut self) -> OCREF_CLR_W<'_, OR1rs> {
        OCREF_CLR_W::new(self, 0)
    }
}
/**option register 1

You can [`read`](crate::Reg::read) this register and get [`or1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`or1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0B1.html#TIM1:OR1)*/
pub struct OR1rs;
impl crate::RegisterSpec for OR1rs {
    type Ux = u32;
}
///`read()` method returns [`or1::R`](R) reader structure
impl crate::Readable for OR1rs {}
///`write(|w| ..)` method takes [`or1::W`](W) writer structure
impl crate::Writable for OR1rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets OR1 to value 0
impl crate::Resettable for OR1rs {}
