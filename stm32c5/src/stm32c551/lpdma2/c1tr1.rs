///Register `C1TR1` reader
pub type R = crate::R<C1TR1rs>;
///Register `C1TR1` writer
pub type W = crate::W<C1TR1rs>;
///Field `SDW_LOG2` reader - binary logarithm of the source data width of a single in bytes
pub type SDW_LOG2_R = crate::FieldReader;
///Field `SDW_LOG2` writer - binary logarithm of the source data width of a single in bytes
pub type SDW_LOG2_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `SINC` reader - source incrementing single
pub type SINC_R = crate::BitReader;
///Field `SINC` writer - source incrementing single
pub type SINC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `PAM` reader - padding/alignment mode
pub type PAM_R = crate::BitReader;
///Field `PAM` writer - padding/alignment mode
pub type PAM_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `DDW_LOG2` reader - binary logarithm of the destination data width of a single in bytes
pub type DDW_LOG2_R = crate::FieldReader;
///Field `DDW_LOG2` writer - binary logarithm of the destination data width of a single in bytes
pub type DDW_LOG2_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `DINC` reader - destination incrementing single
pub type DINC_R = crate::BitReader;
///Field `DINC` writer - destination incrementing single
pub type DINC_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bits 0:1 - binary logarithm of the source data width of a single in bytes
    #[inline(always)]
    pub fn sdw_log2(&self) -> SDW_LOG2_R {
        SDW_LOG2_R::new((self.bits & 3) as u8)
    }
    ///Bit 3 - source incrementing single
    #[inline(always)]
    pub fn sinc(&self) -> SINC_R {
        SINC_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 11 - padding/alignment mode
    #[inline(always)]
    pub fn pam(&self) -> PAM_R {
        PAM_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bits 16:17 - binary logarithm of the destination data width of a single in bytes
    #[inline(always)]
    pub fn ddw_log2(&self) -> DDW_LOG2_R {
        DDW_LOG2_R::new(((self.bits >> 16) & 3) as u8)
    }
    ///Bit 19 - destination incrementing single
    #[inline(always)]
    pub fn dinc(&self) -> DINC_R {
        DINC_R::new(((self.bits >> 19) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C1TR1")
            .field("sdw_log2", &self.sdw_log2())
            .field("sinc", &self.sinc())
            .field("pam", &self.pam())
            .field("ddw_log2", &self.ddw_log2())
            .field("dinc", &self.dinc())
            .finish()
    }
}
impl W {
    ///Bits 0:1 - binary logarithm of the source data width of a single in bytes
    #[inline(always)]
    pub fn sdw_log2(&mut self) -> SDW_LOG2_W<'_, C1TR1rs> {
        SDW_LOG2_W::new(self, 0)
    }
    ///Bit 3 - source incrementing single
    #[inline(always)]
    pub fn sinc(&mut self) -> SINC_W<'_, C1TR1rs> {
        SINC_W::new(self, 3)
    }
    ///Bit 11 - padding/alignment mode
    #[inline(always)]
    pub fn pam(&mut self) -> PAM_W<'_, C1TR1rs> {
        PAM_W::new(self, 11)
    }
    ///Bits 16:17 - binary logarithm of the destination data width of a single in bytes
    #[inline(always)]
    pub fn ddw_log2(&mut self) -> DDW_LOG2_W<'_, C1TR1rs> {
        DDW_LOG2_W::new(self, 16)
    }
    ///Bit 19 - destination incrementing single
    #[inline(always)]
    pub fn dinc(&mut self) -> DINC_W<'_, C1TR1rs> {
        DINC_W::new(self, 19)
    }
}
/**LPDMA channel 1 transfer register 1

You can [`read`](crate::Reg::read) this register and get [`c1tr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`c1tr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C551.html#LPDMA2:C1TR1)*/
pub struct C1TR1rs;
impl crate::RegisterSpec for C1TR1rs {
    type Ux = u32;
}
///`read()` method returns [`c1tr1::R`](R) reader structure
impl crate::Readable for C1TR1rs {}
///`write(|w| ..)` method takes [`c1tr1::W`](W) writer structure
impl crate::Writable for C1TR1rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets C1TR1 to value 0
impl crate::Resettable for C1TR1rs {}
