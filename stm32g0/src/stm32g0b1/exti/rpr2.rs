///Register `RPR2` reader
pub type R = crate::R<RPR2rs>;
///Register `RPR2` writer
pub type W = crate::W<RPR2rs>;
/**Rising edge event pending for configurable line 34

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RPIF34R {
    ///0: No trigger request occurred
    NotPending = 0,
    ///1: Selected trigger request occurred
    Pending = 1,
}
impl From<RPIF34R> for bool {
    #[inline(always)]
    fn from(variant: RPIF34R) -> Self {
        variant as u8 != 0
    }
}
///Field `RPIF34` reader - Rising edge event pending for configurable line 34
pub type RPIF34_R = crate::BitReader<RPIF34R>;
impl RPIF34_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> RPIF34R {
        match self.bits {
            false => RPIF34R::NotPending,
            true => RPIF34R::Pending,
        }
    }
    ///No trigger request occurred
    #[inline(always)]
    pub fn is_not_pending(&self) -> bool {
        *self == RPIF34R::NotPending
    }
    ///Selected trigger request occurred
    #[inline(always)]
    pub fn is_pending(&self) -> bool {
        *self == RPIF34R::Pending
    }
}
/**Rising edge event pending for configurable line 34

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RPIF34W {
    ///1: Clears pending bit
    Clear = 1,
}
impl From<RPIF34W> for bool {
    #[inline(always)]
    fn from(variant: RPIF34W) -> Self {
        variant as u8 != 0
    }
}
///Field `RPIF34` writer - Rising edge event pending for configurable line 34
pub type RPIF34_W<'a, REG> = crate::BitWriter1C<'a, REG, RPIF34W>;
impl<'a, REG> RPIF34_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Clears pending bit
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(RPIF34W::Clear)
    }
}
impl R {
    ///Bit 2 - Rising edge event pending for configurable line 34
    #[inline(always)]
    pub fn rpif34(&self) -> RPIF34_R {
        RPIF34_R::new(((self.bits >> 2) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RPR2")
            .field("rpif34", &self.rpif34())
            .finish()
    }
}
impl W {
    ///Bit 2 - Rising edge event pending for configurable line 34
    #[inline(always)]
    pub fn rpif34(&mut self) -> RPIF34_W<'_, RPR2rs> {
        RPIF34_W::new(self, 2)
    }
}
/**EXTI rising edge pending register 2

You can [`read`](crate::Reg::read) this register and get [`rpr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rpr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0B1.html#EXTI:RPR2)*/
pub struct RPR2rs;
impl crate::RegisterSpec for RPR2rs {
    type Ux = u32;
}
///`read()` method returns [`rpr2::R`](R) reader structure
impl crate::Readable for RPR2rs {}
///`write(|w| ..)` method takes [`rpr2::W`](W) writer structure
impl crate::Writable for RPR2rs {
    type Safety = crate::Unsafe;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x04;
}
///`reset()` method sets RPR2 to value 0
impl crate::Resettable for RPR2rs {}
