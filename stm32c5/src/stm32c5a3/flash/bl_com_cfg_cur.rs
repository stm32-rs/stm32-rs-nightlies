///Register `BL_COM_CFG_CUR` reader
pub type R = crate::R<BL_COM_CFG_CURrs>;
///Field `BL_COM_CFG` reader - Bootloader interface selection/configuration
pub type BL_COM_CFG_R = crate::FieldReader<u32>;
impl R {
    ///Bits 0:31 - Bootloader interface selection/configuration
    #[inline(always)]
    pub fn bl_com_cfg(&self) -> BL_COM_CFG_R {
        BL_COM_CFG_R::new(self.bits)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BL_COM_CFG_CUR")
            .field("bl_com_cfg", &self.bl_com_cfg())
            .finish()
    }
}
/**FLASH Bootloader interface selection

You can [`read`](crate::Reg::read) this register and get [`bl_com_cfg_cur::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#FLASH:BL_COM_CFG_CUR)*/
pub struct BL_COM_CFG_CURrs;
impl crate::RegisterSpec for BL_COM_CFG_CURrs {
    type Ux = u32;
}
///`read()` method returns [`bl_com_cfg_cur::R`](R) reader structure
impl crate::Readable for BL_COM_CFG_CURrs {}
///`reset()` method sets BL_COM_CFG_CUR to value 0
impl crate::Resettable for BL_COM_CFG_CURrs {}
