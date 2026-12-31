///Register `CR2` reader
pub type R = crate::R<CR2rs>;
///Register `CR2` writer
pub type W = crate::W<CR2rs>;
///Field `CCPC` reader - Capture/compare preloaded control
pub type CCPC_R = crate::BitReader;
///Field `CCPC` writer - Capture/compare preloaded control
pub type CCPC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CCUS` reader - Capture/compare control update selection
pub type CCUS_R = crate::BitReader;
///Field `CCUS` writer - Capture/compare control update selection
pub type CCUS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CCDS` reader - Capture/compare DMA selection
pub type CCDS_R = crate::BitReader;
///Field `CCDS` writer - Capture/compare DMA selection
pub type CCDS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MMS` reader - MMS\[2:0\]: Master mode selection
pub type MMS_R = crate::FieldReader;
///Field `MMS` writer - MMS\[2:0\]: Master mode selection
pub type MMS_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `TI1S` reader - tim_ti1 selection
pub type TI1S_R = crate::BitReader;
///Field `TI1S` writer - tim_ti1 selection
pub type TI1S_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OIS1` reader - Output Idle state 1 (tim_oc1 output)
pub type OIS1_R = crate::BitReader;
///Field `OIS1` writer - Output Idle state 1 (tim_oc1 output)
pub type OIS1_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OIS1N` reader - Output Idle state 1 (tim_oc1n output)
pub type OIS1N_R = crate::BitReader;
///Field `OIS1N` writer - Output Idle state 1 (tim_oc1n output)
pub type OIS1N_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OIS2` reader - Output idle state 2 (tim_oc2 output)
pub type OIS2_R = crate::BitReader;
///Field `OIS2` writer - Output idle state 2 (tim_oc2 output)
pub type OIS2_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MMS_1` reader - MMS\[3\]
pub type MMS_1_R = crate::BitReader;
///Field `MMS_1` writer - MMS\[3\]
pub type MMS_1_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `XORPS` reader - XOR gate position selection
pub type XORPS_R = crate::BitReader;
///Field `XORPS` writer - XOR gate position selection
pub type XORPS_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ADSYNC` reader - ADC synchronization
pub type ADSYNC_R = crate::BitReader;
///Field `ADSYNC` writer - ADC synchronization
pub type ADSYNC_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TI1INV` reader - tim_ti1 signal inversion on XOR gate input
pub type TI1INV_R = crate::BitReader;
///Field `TI1INV` writer - tim_ti1 signal inversion on XOR gate input
pub type TI1INV_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TI2INV` reader - tim_ti2 signal inversion on XOR gate input
pub type TI2INV_R = crate::BitReader;
///Field `TI2INV` writer - tim_ti2 signal inversion on XOR gate input
pub type TI2INV_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - Capture/compare preloaded control
    #[inline(always)]
    pub fn ccpc(&self) -> CCPC_R {
        CCPC_R::new((self.bits & 1) != 0)
    }
    ///Bit 2 - Capture/compare control update selection
    #[inline(always)]
    pub fn ccus(&self) -> CCUS_R {
        CCUS_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Capture/compare DMA selection
    #[inline(always)]
    pub fn ccds(&self) -> CCDS_R {
        CCDS_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bits 4:6 - MMS\[2:0\]: Master mode selection
    #[inline(always)]
    pub fn mms(&self) -> MMS_R {
        MMS_R::new(((self.bits >> 4) & 7) as u8)
    }
    ///Bit 7 - tim_ti1 selection
    #[inline(always)]
    pub fn ti1s(&self) -> TI1S_R {
        TI1S_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - Output Idle state 1 (tim_oc1 output)
    #[inline(always)]
    pub fn ois1(&self) -> OIS1_R {
        OIS1_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - Output Idle state 1 (tim_oc1n output)
    #[inline(always)]
    pub fn ois1n(&self) -> OIS1N_R {
        OIS1N_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 10 - Output idle state 2 (tim_oc2 output)
    #[inline(always)]
    pub fn ois2(&self) -> OIS2_R {
        OIS2_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 25 - MMS\[3\]
    #[inline(always)]
    pub fn mms_1(&self) -> MMS_1_R {
        MMS_1_R::new(((self.bits >> 25) & 1) != 0)
    }
    ///Bit 27 - XOR gate position selection
    #[inline(always)]
    pub fn xorps(&self) -> XORPS_R {
        XORPS_R::new(((self.bits >> 27) & 1) != 0)
    }
    ///Bit 28 - ADC synchronization
    #[inline(always)]
    pub fn adsync(&self) -> ADSYNC_R {
        ADSYNC_R::new(((self.bits >> 28) & 1) != 0)
    }
    ///Bit 29 - tim_ti1 signal inversion on XOR gate input
    #[inline(always)]
    pub fn ti1inv(&self) -> TI1INV_R {
        TI1INV_R::new(((self.bits >> 29) & 1) != 0)
    }
    ///Bit 30 - tim_ti2 signal inversion on XOR gate input
    #[inline(always)]
    pub fn ti2inv(&self) -> TI2INV_R {
        TI2INV_R::new(((self.bits >> 30) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CR2")
            .field("ccpc", &self.ccpc())
            .field("ccus", &self.ccus())
            .field("ccds", &self.ccds())
            .field("mms", &self.mms())
            .field("ti1s", &self.ti1s())
            .field("ois1", &self.ois1())
            .field("ois1n", &self.ois1n())
            .field("ois2", &self.ois2())
            .field("mms_1", &self.mms_1())
            .field("xorps", &self.xorps())
            .field("adsync", &self.adsync())
            .field("ti1inv", &self.ti1inv())
            .field("ti2inv", &self.ti2inv())
            .finish()
    }
}
impl W {
    ///Bit 0 - Capture/compare preloaded control
    #[inline(always)]
    pub fn ccpc(&mut self) -> CCPC_W<'_, CR2rs> {
        CCPC_W::new(self, 0)
    }
    ///Bit 2 - Capture/compare control update selection
    #[inline(always)]
    pub fn ccus(&mut self) -> CCUS_W<'_, CR2rs> {
        CCUS_W::new(self, 2)
    }
    ///Bit 3 - Capture/compare DMA selection
    #[inline(always)]
    pub fn ccds(&mut self) -> CCDS_W<'_, CR2rs> {
        CCDS_W::new(self, 3)
    }
    ///Bits 4:6 - MMS\[2:0\]: Master mode selection
    #[inline(always)]
    pub fn mms(&mut self) -> MMS_W<'_, CR2rs> {
        MMS_W::new(self, 4)
    }
    ///Bit 7 - tim_ti1 selection
    #[inline(always)]
    pub fn ti1s(&mut self) -> TI1S_W<'_, CR2rs> {
        TI1S_W::new(self, 7)
    }
    ///Bit 8 - Output Idle state 1 (tim_oc1 output)
    #[inline(always)]
    pub fn ois1(&mut self) -> OIS1_W<'_, CR2rs> {
        OIS1_W::new(self, 8)
    }
    ///Bit 9 - Output Idle state 1 (tim_oc1n output)
    #[inline(always)]
    pub fn ois1n(&mut self) -> OIS1N_W<'_, CR2rs> {
        OIS1N_W::new(self, 9)
    }
    ///Bit 10 - Output idle state 2 (tim_oc2 output)
    #[inline(always)]
    pub fn ois2(&mut self) -> OIS2_W<'_, CR2rs> {
        OIS2_W::new(self, 10)
    }
    ///Bit 25 - MMS\[3\]
    #[inline(always)]
    pub fn mms_1(&mut self) -> MMS_1_W<'_, CR2rs> {
        MMS_1_W::new(self, 25)
    }
    ///Bit 27 - XOR gate position selection
    #[inline(always)]
    pub fn xorps(&mut self) -> XORPS_W<'_, CR2rs> {
        XORPS_W::new(self, 27)
    }
    ///Bit 28 - ADC synchronization
    #[inline(always)]
    pub fn adsync(&mut self) -> ADSYNC_W<'_, CR2rs> {
        ADSYNC_W::new(self, 28)
    }
    ///Bit 29 - tim_ti1 signal inversion on XOR gate input
    #[inline(always)]
    pub fn ti1inv(&mut self) -> TI1INV_W<'_, CR2rs> {
        TI1INV_W::new(self, 29)
    }
    ///Bit 30 - tim_ti2 signal inversion on XOR gate input
    #[inline(always)]
    pub fn ti2inv(&mut self) -> TI2INV_W<'_, CR2rs> {
        TI2INV_W::new(self, 30)
    }
}
/**TIM control register 2

You can [`read`](crate::Reg::read) this register and get [`cr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C552.html#TIM15:CR2)*/
pub struct CR2rs;
impl crate::RegisterSpec for CR2rs {
    type Ux = u32;
}
///`read()` method returns [`cr2::R`](R) reader structure
impl crate::Readable for CR2rs {}
///`write(|w| ..)` method takes [`cr2::W`](W) writer structure
impl crate::Writable for CR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CR2 to value 0
impl crate::Resettable for CR2rs {}
