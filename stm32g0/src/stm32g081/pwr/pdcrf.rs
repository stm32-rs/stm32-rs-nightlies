///Register `PDCRF` reader
pub type R = crate::R<PDCRFrs>;
///Register `PDCRF` writer
pub type W = crate::W<PDCRFrs>;
/**Port F pull-down bit y (y=0..15)

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PD0 {
    ///0: Pull-down disabled
    Disabled = 0,
    ///1: Pull-down enabled
    Enabled = 1,
}
impl From<PD0> for bool {
    #[inline(always)]
    fn from(variant: PD0) -> Self {
        variant as u8 != 0
    }
}
///Field `PD0` reader - Port F pull-down bit y (y=0..15)
pub type PD0_R = crate::BitReader<PD0>;
impl PD0_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PD0 {
        match self.bits {
            false => PD0::Disabled,
            true => PD0::Enabled,
        }
    }
    ///Pull-down disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == PD0::Disabled
    }
    ///Pull-down enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == PD0::Enabled
    }
}
///Field `PD0` writer - Port F pull-down bit y (y=0..15)
pub type PD0_W<'a, REG> = crate::BitWriter<'a, REG, PD0>;
impl<'a, REG> PD0_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Pull-down disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(PD0::Disabled)
    }
    ///Pull-down enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(PD0::Enabled)
    }
}
///Field `PD1` reader - Port F pull-down bit y (y=0..15)
pub use PD0_R as PD1_R;
///Field `PD2` reader - Port F pull-down bit y (y=0..15)
pub use PD0_R as PD2_R;
///Field `PD1` writer - Port F pull-down bit y (y=0..15)
pub use PD0_W as PD1_W;
///Field `PD2` writer - Port F pull-down bit y (y=0..15)
pub use PD0_W as PD2_W;
impl R {
    ///Bit 0 - Port F pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd0(&self) -> PD0_R {
        PD0_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Port F pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd1(&self) -> PD1_R {
        PD1_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Port F pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd2(&self) -> PD2_R {
        PD2_R::new(((self.bits >> 2) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PDCRF")
            .field("pd0", &self.pd0())
            .field("pd2", &self.pd2())
            .field("pd1", &self.pd1())
            .finish()
    }
}
impl W {
    ///Bit 0 - Port F pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd0(&mut self) -> PD0_W<'_, PDCRFrs> {
        PD0_W::new(self, 0)
    }
    ///Bit 1 - Port F pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd1(&mut self) -> PD1_W<'_, PDCRFrs> {
        PD1_W::new(self, 1)
    }
    ///Bit 2 - Port F pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd2(&mut self) -> PD2_W<'_, PDCRFrs> {
        PD2_W::new(self, 2)
    }
}
/**Power Port F pull-down control register

You can [`read`](crate::Reg::read) this register and get [`pdcrf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdcrf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G081.html#PWR:PDCRF)*/
pub struct PDCRFrs;
impl crate::RegisterSpec for PDCRFrs {
    type Ux = u32;
}
///`read()` method returns [`pdcrf::R`](R) reader structure
impl crate::Readable for PDCRFrs {}
///`write(|w| ..)` method takes [`pdcrf::W`](W) writer structure
impl crate::Writable for PDCRFrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets PDCRF to value 0
impl crate::Resettable for PDCRFrs {}
