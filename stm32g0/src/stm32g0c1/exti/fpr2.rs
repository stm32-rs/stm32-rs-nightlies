///Register `FPR2` reader
pub type R = crate::R<FPR2rs>;
///Register `FPR2` writer
pub type W = crate::W<FPR2rs>;
/**Falling edge event pending for configurable line 34

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FPIF34R {
    ///0: No trigger request occurred
    NotPending = 0,
    ///1: Selected trigger request occurred
    Pending = 1,
}
impl From<FPIF34R> for bool {
    #[inline(always)]
    fn from(variant: FPIF34R) -> Self {
        variant as u8 != 0
    }
}
///Field `FPIF34` reader - Falling edge event pending for configurable line 34
pub type FPIF34_R = crate::BitReader<FPIF34R>;
impl FPIF34_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> FPIF34R {
        match self.bits {
            false => FPIF34R::NotPending,
            true => FPIF34R::Pending,
        }
    }
    ///No trigger request occurred
    #[inline(always)]
    pub fn is_not_pending(&self) -> bool {
        *self == FPIF34R::NotPending
    }
    ///Selected trigger request occurred
    #[inline(always)]
    pub fn is_pending(&self) -> bool {
        *self == FPIF34R::Pending
    }
}
/**Falling edge event pending for configurable line 34

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FPIF34W {
    ///1: Clears pending bit
    Clear = 1,
}
impl From<FPIF34W> for bool {
    #[inline(always)]
    fn from(variant: FPIF34W) -> Self {
        variant as u8 != 0
    }
}
///Field `FPIF34` writer - Falling edge event pending for configurable line 34
pub type FPIF34_W<'a, REG> = crate::BitWriter1C<'a, REG, FPIF34W>;
impl<'a, REG> FPIF34_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Clears pending bit
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(FPIF34W::Clear)
    }
}
impl R {
    ///Bit 2 - Falling edge event pending for configurable line 34
    #[inline(always)]
    pub fn fpif34(&self) -> FPIF34_R {
        FPIF34_R::new(((self.bits >> 2) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FPR2")
            .field("fpif34", &self.fpif34())
            .finish()
    }
}
impl W {
    ///Bit 2 - Falling edge event pending for configurable line 34
    #[inline(always)]
    pub fn fpif34(&mut self) -> FPIF34_W<'_, FPR2rs> {
        FPIF34_W::new(self, 2)
    }
}
/**EXTI falling edge pending register 2

You can [`read`](crate::Reg::read) this register and get [`fpr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fpr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0C1.html#EXTI:FPR2)*/
pub struct FPR2rs;
impl crate::RegisterSpec for FPR2rs {
    type Ux = u32;
}
///`read()` method returns [`fpr2::R`](R) reader structure
impl crate::Readable for FPR2rs {}
///`write(|w| ..)` method takes [`fpr2::W`](W) writer structure
impl crate::Writable for FPR2rs {
    type Safety = crate::Unsafe;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x04;
}
///`reset()` method sets FPR2 to value 0
impl crate::Resettable for FPR2rs {}
