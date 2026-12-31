///Register `BOOTR_PRG` reader
pub type R = crate::R<BOOTR_PRGrs>;
///Field `BOOT_LOCK` reader - A field locking the values of BOOT0, BOOT_SEL, SWAP_BANK, and BOOTADD option settings.
pub type BOOT_LOCK_R = crate::FieldReader;
///Field `BOOTADD` reader - unique boot entry address
pub type BOOTADD_R = crate::FieldReader<u32>;
impl R {
    ///Bits 0:7 - A field locking the values of BOOT0, BOOT_SEL, SWAP_BANK, and BOOTADD option settings.
    #[inline(always)]
    pub fn boot_lock(&self) -> BOOT_LOCK_R {
        BOOT_LOCK_R::new((self.bits & 0xff) as u8)
    }
    ///Bits 8:31 - unique boot entry address
    #[inline(always)]
    pub fn bootadd(&self) -> BOOTADD_R {
        BOOTADD_R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BOOTR_PRG")
            .field("boot_lock", &self.boot_lock())
            .field("bootadd", &self.bootadd())
            .finish()
    }
}
/**FLASH unique boot entry address

You can [`read`](crate::Reg::read) this register and get [`bootr_prg::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#FLASH:BOOTR_PRG)*/
pub struct BOOTR_PRGrs;
impl crate::RegisterSpec for BOOTR_PRGrs {
    type Ux = u32;
}
///`read()` method returns [`bootr_prg::R`](R) reader structure
impl crate::Readable for BOOTR_PRGrs {}
///`reset()` method sets BOOTR_PRG to value 0
impl crate::Resettable for BOOTR_PRGrs {}
