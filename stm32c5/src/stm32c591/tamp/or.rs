///Register `OR` reader
pub type R = crate::R<ORrs>;
///Register `OR` writer
pub type W = crate::W<ORrs>;
///Field `IN2_RMP` reader - TAMP_IN2 pin select
pub type IN2_RMP_R = crate::BitReader;
///Field `IN2_RMP` writer - TAMP_IN2 pin select
pub type IN2_RMP_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `IN3_RMP` reader - TAMP_IN3 pin select
pub type IN3_RMP_R = crate::BitReader;
///Field `IN3_RMP` writer - TAMP_IN3 pin select
pub type IN3_RMP_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - TAMP_IN2 pin select
    #[inline(always)]
    pub fn in2_rmp(&self) -> IN2_RMP_R {
        IN2_RMP_R::new((self.bits & 1) != 0)
    }
    ///Bit 2 - TAMP_IN3 pin select
    #[inline(always)]
    pub fn in3_rmp(&self) -> IN3_RMP_R {
        IN3_RMP_R::new(((self.bits >> 2) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OR")
            .field("in2_rmp", &self.in2_rmp())
            .field("in3_rmp", &self.in3_rmp())
            .finish()
    }
}
impl W {
    ///Bit 0 - TAMP_IN2 pin select
    #[inline(always)]
    pub fn in2_rmp(&mut self) -> IN2_RMP_W<'_, ORrs> {
        IN2_RMP_W::new(self, 0)
    }
    ///Bit 2 - TAMP_IN3 pin select
    #[inline(always)]
    pub fn in3_rmp(&mut self) -> IN3_RMP_W<'_, ORrs> {
        IN3_RMP_W::new(self, 2)
    }
}
/**TAMP option register

You can [`read`](crate::Reg::read) this register and get [`or::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`or::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#TAMP:OR)*/
pub struct ORrs;
impl crate::RegisterSpec for ORrs {
    type Ux = u32;
}
///`read()` method returns [`or::R`](R) reader structure
impl crate::Readable for ORrs {}
///`write(|w| ..)` method takes [`or::W`](W) writer structure
impl crate::Writable for ORrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets OR to value 0
impl crate::Resettable for ORrs {}
