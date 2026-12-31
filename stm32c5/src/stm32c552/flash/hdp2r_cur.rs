///Register `HDP2R_CUR` reader
pub type R = crate::R<HDP2R_CURrs>;
///Field `HDP2_STRT` reader - Bank 2 HDPL barrier start set in number of 8Kbytes sectors
pub type HDP2_STRT_R = crate::FieldReader;
///Field `HDP2_END` reader - Bank 2 HDPL barrier end set in number of 8Kbytes sectors
pub type HDP2_END_R = crate::FieldReader;
impl R {
    ///Bits 0:5 - Bank 2 HDPL barrier start set in number of 8Kbytes sectors
    #[inline(always)]
    pub fn hdp2_strt(&self) -> HDP2_STRT_R {
        HDP2_STRT_R::new((self.bits & 0x3f) as u8)
    }
    ///Bits 16:21 - Bank 2 HDPL barrier end set in number of 8Kbytes sectors
    #[inline(always)]
    pub fn hdp2_end(&self) -> HDP2_END_R {
        HDP2_END_R::new(((self.bits >> 16) & 0x3f) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("HDP2R_CUR")
            .field("hdp2_strt", &self.hdp2_strt())
            .field("hdp2_end", &self.hdp2_end())
            .finish()
    }
}
/**FLASH HDP bank2 register

You can [`read`](crate::Reg::read) this register and get [`hdp2r_cur::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C552.html#FLASH:HDP2R_CUR)*/
pub struct HDP2R_CURrs;
impl crate::RegisterSpec for HDP2R_CURrs {
    type Ux = u32;
}
///`read()` method returns [`hdp2r_cur::R`](R) reader structure
impl crate::Readable for HDP2R_CURrs {}
///`reset()` method sets HDP2R_CUR to value 0
impl crate::Resettable for HDP2R_CURrs {}
