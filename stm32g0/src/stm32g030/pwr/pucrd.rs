///Register `PUCRD` reader
pub type R = crate::R<PUCRDrs>;
///Register `PUCRD` writer
pub type W = crate::W<PUCRDrs>;
/**Port D pull-up bit y (y=0..15)

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PU0 {
    ///0: Pull-up disabled
    Disabled = 0,
    ///1: Pull-up enabled
    Enabled = 1,
}
impl From<PU0> for bool {
    #[inline(always)]
    fn from(variant: PU0) -> Self {
        variant as u8 != 0
    }
}
///Field `PU0` reader - Port D pull-up bit y (y=0..15)
pub type PU0_R = crate::BitReader<PU0>;
impl PU0_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PU0 {
        match self.bits {
            false => PU0::Disabled,
            true => PU0::Enabled,
        }
    }
    ///Pull-up disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == PU0::Disabled
    }
    ///Pull-up enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == PU0::Enabled
    }
}
///Field `PU0` writer - Port D pull-up bit y (y=0..15)
pub type PU0_W<'a, REG> = crate::BitWriter<'a, REG, PU0>;
impl<'a, REG> PU0_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Pull-up disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(PU0::Disabled)
    }
    ///Pull-up enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(PU0::Enabled)
    }
}
///Field `PU1` reader - Port D pull-up bit y (y=0..15)
pub use PU0_R as PU1_R;
///Field `PU2` reader - Port D pull-up bit y (y=0..15)
pub use PU0_R as PU2_R;
///Field `PU3` reader - Port D pull-up bit y (y=0..15)
pub use PU0_R as PU3_R;
///Field `PU1` writer - Port D pull-up bit y (y=0..15)
pub use PU0_W as PU1_W;
///Field `PU2` writer - Port D pull-up bit y (y=0..15)
pub use PU0_W as PU2_W;
///Field `PU3` writer - Port D pull-up bit y (y=0..15)
pub use PU0_W as PU3_W;
impl R {
    ///Bit 0 - Port D pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu0(&self) -> PU0_R {
        PU0_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Port D pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu1(&self) -> PU1_R {
        PU1_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Port D pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu2(&self) -> PU2_R {
        PU2_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Port D pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu3(&self) -> PU3_R {
        PU3_R::new(((self.bits >> 3) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PUCRD")
            .field("pu0", &self.pu0())
            .field("pu3", &self.pu3())
            .field("pu2", &self.pu2())
            .field("pu1", &self.pu1())
            .finish()
    }
}
impl W {
    ///Bit 0 - Port D pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu0(&mut self) -> PU0_W<'_, PUCRDrs> {
        PU0_W::new(self, 0)
    }
    ///Bit 1 - Port D pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu1(&mut self) -> PU1_W<'_, PUCRDrs> {
        PU1_W::new(self, 1)
    }
    ///Bit 2 - Port D pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu2(&mut self) -> PU2_W<'_, PUCRDrs> {
        PU2_W::new(self, 2)
    }
    ///Bit 3 - Port D pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu3(&mut self) -> PU3_W<'_, PUCRDrs> {
        PU3_W::new(self, 3)
    }
}
/**Power Port D pull-up control register

You can [`read`](crate::Reg::read) this register and get [`pucrd::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pucrd::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G030.html#PWR:PUCRD)*/
pub struct PUCRDrs;
impl crate::RegisterSpec for PUCRDrs {
    type Ux = u32;
}
///`read()` method returns [`pucrd::R`](R) reader structure
impl crate::Readable for PUCRDrs {}
///`write(|w| ..)` method takes [`pucrd::W`](W) writer structure
impl crate::Writable for PUCRDrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets PUCRD to value 0
impl crate::Resettable for PUCRDrs {}
