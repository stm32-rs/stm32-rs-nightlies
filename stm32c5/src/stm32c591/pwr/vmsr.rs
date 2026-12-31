///Register `VMSR` reader
pub type R = crate::R<VMSRrs>;
///Field `PVDO` reader - programmable voltage detect output
pub type PVDO_R = crate::BitReader;
impl R {
    ///Bit 22 - programmable voltage detect output
    #[inline(always)]
    pub fn pvdo(&self) -> PVDO_R {
        PVDO_R::new(((self.bits >> 22) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("VMSR").field("pvdo", &self.pvdo()).finish()
    }
}
/**PWR voltage monitor status register

You can [`read`](crate::Reg::read) this register and get [`vmsr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#PWR:VMSR)*/
pub struct VMSRrs;
impl crate::RegisterSpec for VMSRrs {
    type Ux = u32;
}
///`read()` method returns [`vmsr::R`](R) reader structure
impl crate::Readable for VMSRrs {}
///`reset()` method sets VMSR to value 0
impl crate::Resettable for VMSRrs {}
