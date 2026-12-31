///Register `CCVALR` reader
pub type R = crate::R<CCVALRrs>;
///Field `ANSRC1` reader - Compensation value for the NMOS transistor
pub type ANSRC1_R = crate::FieldReader;
///Field `APSRC1` reader - Compensation value for the PMOS transistor
pub type APSRC1_R = crate::FieldReader;
impl R {
    ///Bits 0:3 - Compensation value for the NMOS transistor
    #[inline(always)]
    pub fn ansrc1(&self) -> ANSRC1_R {
        ANSRC1_R::new((self.bits & 0x0f) as u8)
    }
    ///Bits 4:7 - Compensation value for the PMOS transistor
    #[inline(always)]
    pub fn apsrc1(&self) -> APSRC1_R {
        APSRC1_R::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCVALR")
            .field("ansrc1", &self.ansrc1())
            .field("apsrc1", &self.apsrc1())
            .finish()
    }
}
/**SBS compensation cell for I/Os value register

You can [`read`](crate::Reg::read) this register and get [`ccvalr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#SBS:CCVALR)*/
pub struct CCVALRrs;
impl crate::RegisterSpec for CCVALRrs {
    type Ux = u32;
}
///`read()` method returns [`ccvalr::R`](R) reader structure
impl crate::Readable for CCVALRrs {}
///`reset()` method sets CCVALR to value 0
impl crate::Resettable for CCVALRrs {}
