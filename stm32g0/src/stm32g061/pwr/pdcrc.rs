///Register `PDCRC` reader
pub type R = crate::R<PDCRCrs>;
///Register `PDCRC` writer
pub type W = crate::W<PDCRCrs>;
/**Port C pull-down bit y (y=0..15)

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PD6 {
    ///0: Pull-down disabled
    Disabled = 0,
    ///1: Pull-down enabled
    Enabled = 1,
}
impl From<PD6> for bool {
    #[inline(always)]
    fn from(variant: PD6) -> Self {
        variant as u8 != 0
    }
}
///Field `PD6` reader - Port C pull-down bit y (y=0..15)
pub type PD6_R = crate::BitReader<PD6>;
impl PD6_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PD6 {
        match self.bits {
            false => PD6::Disabled,
            true => PD6::Enabled,
        }
    }
    ///Pull-down disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == PD6::Disabled
    }
    ///Pull-down enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == PD6::Enabled
    }
}
///Field `PD6` writer - Port C pull-down bit y (y=0..15)
pub type PD6_W<'a, REG> = crate::BitWriter<'a, REG, PD6>;
impl<'a, REG> PD6_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Pull-down disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(PD6::Disabled)
    }
    ///Pull-down enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(PD6::Enabled)
    }
}
///Field `PD7` reader - Port C pull-down bit y (y=0..15)
pub use PD6_R as PD7_R;
///Field `PD13` reader - Port C pull-down bit y (y=0..15)
pub use PD6_R as PD13_R;
///Field `PD14` reader - Port C pull-down bit y (y=0..15)
pub use PD6_R as PD14_R;
///Field `PD15` reader - Port C pull-down bit y (y=0..15)
pub use PD6_R as PD15_R;
///Field `PD7` writer - Port C pull-down bit y (y=0..15)
pub use PD6_W as PD7_W;
///Field `PD13` writer - Port C pull-down bit y (y=0..15)
pub use PD6_W as PD13_W;
///Field `PD14` writer - Port C pull-down bit y (y=0..15)
pub use PD6_W as PD14_W;
///Field `PD15` writer - Port C pull-down bit y (y=0..15)
pub use PD6_W as PD15_W;
impl R {
    ///Bit 6 - Port C pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd6(&self) -> PD6_R {
        PD6_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - Port C pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd7(&self) -> PD7_R {
        PD7_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 13 - Port C pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd13(&self) -> PD13_R {
        PD13_R::new(((self.bits >> 13) & 1) != 0)
    }
    ///Bit 14 - Port C pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd14(&self) -> PD14_R {
        PD14_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 15 - Port C pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd15(&self) -> PD15_R {
        PD15_R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PDCRC")
            .field("pd6", &self.pd6())
            .field("pd15", &self.pd15())
            .field("pd14", &self.pd14())
            .field("pd13", &self.pd13())
            .field("pd7", &self.pd7())
            .finish()
    }
}
impl W {
    ///Bit 6 - Port C pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd6(&mut self) -> PD6_W<'_, PDCRCrs> {
        PD6_W::new(self, 6)
    }
    ///Bit 7 - Port C pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd7(&mut self) -> PD7_W<'_, PDCRCrs> {
        PD7_W::new(self, 7)
    }
    ///Bit 13 - Port C pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd13(&mut self) -> PD13_W<'_, PDCRCrs> {
        PD13_W::new(self, 13)
    }
    ///Bit 14 - Port C pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd14(&mut self) -> PD14_W<'_, PDCRCrs> {
        PD14_W::new(self, 14)
    }
    ///Bit 15 - Port C pull-down bit y (y=0..15)
    #[inline(always)]
    pub fn pd15(&mut self) -> PD15_W<'_, PDCRCrs> {
        PD15_W::new(self, 15)
    }
}
/**Power Port C pull-down control register

You can [`read`](crate::Reg::read) this register and get [`pdcrc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdcrc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G061.html#PWR:PDCRC)*/
pub struct PDCRCrs;
impl crate::RegisterSpec for PDCRCrs {
    type Ux = u32;
}
///`read()` method returns [`pdcrc::R`](R) reader structure
impl crate::Readable for PDCRCrs {}
///`write(|w| ..)` method takes [`pdcrc::W`](W) writer structure
impl crate::Writable for PDCRCrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets PDCRC to value 0
impl crate::Resettable for PDCRCrs {}
