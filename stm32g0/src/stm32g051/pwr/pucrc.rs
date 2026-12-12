///Register `PUCRC` reader
pub type R = crate::R<PUCRCrs>;
///Register `PUCRC` writer
pub type W = crate::W<PUCRCrs>;
/**Port C pull-up bit y (y=0..15)

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PU6 {
    ///0: Pull-up disabled
    Disabled = 0,
    ///1: Pull-up enabled
    Enabled = 1,
}
impl From<PU6> for bool {
    #[inline(always)]
    fn from(variant: PU6) -> Self {
        variant as u8 != 0
    }
}
///Field `PU6` reader - Port C pull-up bit y (y=0..15)
pub type PU6_R = crate::BitReader<PU6>;
impl PU6_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PU6 {
        match self.bits {
            false => PU6::Disabled,
            true => PU6::Enabled,
        }
    }
    ///Pull-up disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == PU6::Disabled
    }
    ///Pull-up enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == PU6::Enabled
    }
}
///Field `PU6` writer - Port C pull-up bit y (y=0..15)
pub type PU6_W<'a, REG> = crate::BitWriter<'a, REG, PU6>;
impl<'a, REG> PU6_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Pull-up disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(PU6::Disabled)
    }
    ///Pull-up enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(PU6::Enabled)
    }
}
///Field `PU7` reader - Port C pull-up bit y (y=0..15)
pub use PU6_R as PU7_R;
///Field `PU13` reader - Port C pull-up bit y (y=0..15)
pub use PU6_R as PU13_R;
///Field `PU14` reader - Port C pull-up bit y (y=0..15)
pub use PU6_R as PU14_R;
///Field `PU15` reader - Port C pull-up bit y (y=0..15)
pub use PU6_R as PU15_R;
///Field `PU7` writer - Port C pull-up bit y (y=0..15)
pub use PU6_W as PU7_W;
///Field `PU13` writer - Port C pull-up bit y (y=0..15)
pub use PU6_W as PU13_W;
///Field `PU14` writer - Port C pull-up bit y (y=0..15)
pub use PU6_W as PU14_W;
///Field `PU15` writer - Port C pull-up bit y (y=0..15)
pub use PU6_W as PU15_W;
impl R {
    ///Bit 6 - Port C pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu6(&self) -> PU6_R {
        PU6_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - Port C pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu7(&self) -> PU7_R {
        PU7_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 13 - Port C pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu13(&self) -> PU13_R {
        PU13_R::new(((self.bits >> 13) & 1) != 0)
    }
    ///Bit 14 - Port C pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu14(&self) -> PU14_R {
        PU14_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 15 - Port C pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu15(&self) -> PU15_R {
        PU15_R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PUCRC")
            .field("pu6", &self.pu6())
            .field("pu15", &self.pu15())
            .field("pu14", &self.pu14())
            .field("pu13", &self.pu13())
            .field("pu7", &self.pu7())
            .finish()
    }
}
impl W {
    ///Bit 6 - Port C pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu6(&mut self) -> PU6_W<'_, PUCRCrs> {
        PU6_W::new(self, 6)
    }
    ///Bit 7 - Port C pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu7(&mut self) -> PU7_W<'_, PUCRCrs> {
        PU7_W::new(self, 7)
    }
    ///Bit 13 - Port C pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu13(&mut self) -> PU13_W<'_, PUCRCrs> {
        PU13_W::new(self, 13)
    }
    ///Bit 14 - Port C pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu14(&mut self) -> PU14_W<'_, PUCRCrs> {
        PU14_W::new(self, 14)
    }
    ///Bit 15 - Port C pull-up bit y (y=0..15)
    #[inline(always)]
    pub fn pu15(&mut self) -> PU15_W<'_, PUCRCrs> {
        PU15_W::new(self, 15)
    }
}
/**Power Port C pull-up control register

You can [`read`](crate::Reg::read) this register and get [`pucrc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pucrc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G051.html#PWR:PUCRC)*/
pub struct PUCRCrs;
impl crate::RegisterSpec for PUCRCrs {
    type Ux = u32;
}
///`read()` method returns [`pucrc::R`](R) reader structure
impl crate::Readable for PUCRCrs {}
///`write(|w| ..)` method takes [`pucrc::W`](W) writer structure
impl crate::Writable for PUCRCrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets PUCRC to value 0
impl crate::Resettable for PUCRCrs {}
