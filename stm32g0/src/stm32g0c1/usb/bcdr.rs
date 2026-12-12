///Register `BCDR` reader
pub type R = crate::R<BCDRrs>;
///Register `BCDR` writer
pub type W = crate::W<BCDRrs>;
/**Battery charging detector (BCD) enable Device mode This bit is set by the software to enable the BCD support within the USB device. When enabled, the USB PHY is fully controlled by BCD and cannot be used for normal communication. Once the BCD discovery is finished, the BCD should be placed in OFF mode by clearing this bit to '0 in order to allow the normal USB operation.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BCDEN {
    ///0: Mode disabled
    Disabled = 0,
    ///1: Mode enabled
    Enabled = 1,
}
impl From<BCDEN> for bool {
    #[inline(always)]
    fn from(variant: BCDEN) -> Self {
        variant as u8 != 0
    }
}
///Field `BCDEN` reader - Battery charging detector (BCD) enable Device mode This bit is set by the software to enable the BCD support within the USB device. When enabled, the USB PHY is fully controlled by BCD and cannot be used for normal communication. Once the BCD discovery is finished, the BCD should be placed in OFF mode by clearing this bit to '0 in order to allow the normal USB operation.
pub type BCDEN_R = crate::BitReader<BCDEN>;
impl BCDEN_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> BCDEN {
        match self.bits {
            false => BCDEN::Disabled,
            true => BCDEN::Enabled,
        }
    }
    ///Mode disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == BCDEN::Disabled
    }
    ///Mode enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == BCDEN::Enabled
    }
}
///Field `BCDEN` writer - Battery charging detector (BCD) enable Device mode This bit is set by the software to enable the BCD support within the USB device. When enabled, the USB PHY is fully controlled by BCD and cannot be used for normal communication. Once the BCD discovery is finished, the BCD should be placed in OFF mode by clearing this bit to '0 in order to allow the normal USB operation.
pub type BCDEN_W<'a, REG> = crate::BitWriter<'a, REG, BCDEN>;
impl<'a, REG> BCDEN_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Mode disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(BCDEN::Disabled)
    }
    ///Mode enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(BCDEN::Enabled)
    }
}
///Field `DCDEN` reader - Data contact detection (DCD) mode enable Device mode This bit is set by the software to put the BCD into DCD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
pub use BCDEN_R as DCDEN_R;
///Field `PDEN` reader - Primary detection (PD) mode enable Device mode This bit is set by the software to put the BCD into PD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
pub use BCDEN_R as PDEN_R;
///Field `SDEN` reader - Secondary detection (SD) mode enable Device mode This bit is set by the software to put the BCD into SD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
pub use BCDEN_R as SDEN_R;
///Field `DCDEN` writer - Data contact detection (DCD) mode enable Device mode This bit is set by the software to put the BCD into DCD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
pub use BCDEN_W as DCDEN_W;
///Field `PDEN` writer - Primary detection (PD) mode enable Device mode This bit is set by the software to put the BCD into PD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
pub use BCDEN_W as PDEN_W;
///Field `SDEN` writer - Secondary detection (SD) mode enable Device mode This bit is set by the software to put the BCD into SD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
pub use BCDEN_W as SDEN_W;
/**Data contact detection (DCD) status Device mode This bit gives the result of DCD.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DCDET {
    ///0: Data lines contact not detected
    NotDetected = 0,
    ///1: Data lines contact detected
    Detected = 1,
}
impl From<DCDET> for bool {
    #[inline(always)]
    fn from(variant: DCDET) -> Self {
        variant as u8 != 0
    }
}
///Field `DCDET` reader - Data contact detection (DCD) status Device mode This bit gives the result of DCD.
pub type DCDET_R = crate::BitReader<DCDET>;
impl DCDET_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> DCDET {
        match self.bits {
            false => DCDET::NotDetected,
            true => DCDET::Detected,
        }
    }
    ///Data lines contact not detected
    #[inline(always)]
    pub fn is_not_detected(&self) -> bool {
        *self == DCDET::NotDetected
    }
    ///Data lines contact detected
    #[inline(always)]
    pub fn is_detected(&self) -> bool {
        *self == DCDET::Detected
    }
}
/**Primary detection (PD) status Device mode This bit gives the result of PD.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PDET {
    ///0: No BCD support detected
    NoBcd = 0,
    ///1: BCD support detected
    Bcd = 1,
}
impl From<PDET> for bool {
    #[inline(always)]
    fn from(variant: PDET) -> Self {
        variant as u8 != 0
    }
}
///Field `PDET` reader - Primary detection (PD) status Device mode This bit gives the result of PD.
pub type PDET_R = crate::BitReader<PDET>;
impl PDET_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PDET {
        match self.bits {
            false => PDET::NoBcd,
            true => PDET::Bcd,
        }
    }
    ///No BCD support detected
    #[inline(always)]
    pub fn is_no_bcd(&self) -> bool {
        *self == PDET::NoBcd
    }
    ///BCD support detected
    #[inline(always)]
    pub fn is_bcd(&self) -> bool {
        *self == PDET::Bcd
    }
}
/**Secondary detection (SD) status Device mode This bit gives the result of SD.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SDET {
    ///0: Charging Downstream Port (CDP) detected
    Cdp = 0,
    ///1: Dedicated Charging Port (DCP) detected
    Dcp = 1,
}
impl From<SDET> for bool {
    #[inline(always)]
    fn from(variant: SDET) -> Self {
        variant as u8 != 0
    }
}
///Field `SDET` reader - Secondary detection (SD) status Device mode This bit gives the result of SD.
pub type SDET_R = crate::BitReader<SDET>;
impl SDET_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> SDET {
        match self.bits {
            false => SDET::Cdp,
            true => SDET::Dcp,
        }
    }
    ///Charging Downstream Port (CDP) detected
    #[inline(always)]
    pub fn is_cdp(&self) -> bool {
        *self == SDET::Cdp
    }
    ///Dedicated Charging Port (DCP) detected
    #[inline(always)]
    pub fn is_dcp(&self) -> bool {
        *self == SDET::Dcp
    }
}
/**DM pull-up detection status Device mode This bit is active only during PD and gives the result of comparison between DM voltage level and VLGC threshold. In normal situation, the DM level should be below this threshold. If it is above, it means that the DM is externally pulled high. This can be caused by connection to a PS2 port (which pulls-up both DP and DM lines) or to some proprietary charger not following the BCD specification.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PS2DET {
    ///0: Normal port detected
    Normal = 0,
    ///1: PS2 port or proprietary charger detected
    Ps2 = 1,
}
impl From<PS2DET> for bool {
    #[inline(always)]
    fn from(variant: PS2DET) -> Self {
        variant as u8 != 0
    }
}
///Field `PS2DET` reader - DM pull-up detection status Device mode This bit is active only during PD and gives the result of comparison between DM voltage level and VLGC threshold. In normal situation, the DM level should be below this threshold. If it is above, it means that the DM is externally pulled high. This can be caused by connection to a PS2 port (which pulls-up both DP and DM lines) or to some proprietary charger not following the BCD specification.
pub type PS2DET_R = crate::BitReader<PS2DET>;
impl PS2DET_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PS2DET {
        match self.bits {
            false => PS2DET::Normal,
            true => PS2DET::Ps2,
        }
    }
    ///Normal port detected
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == PS2DET::Normal
    }
    ///PS2 port or proprietary charger detected
    #[inline(always)]
    pub fn is_ps2(&self) -> bool {
        *self == PS2DET::Ps2
    }
}
/**DP pull-up / DPDM pull-down Device mode This bit is set by software to enable the embedded pull-up on DP line. Clearing it to '0 can be used to signal disconnect to the host when needed by the user software. Host mode This bit is set by software to enable the embedded pull-down on DP and DM lines.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DPPU_DPD {
    ///0: Pull-up (Device) or pull-down (Host) disabled
    Disabled = 0,
    ///1: DP pull-up (Device) or DP/DM pull-down (Host) enabled
    Enabled = 1,
}
impl From<DPPU_DPD> for bool {
    #[inline(always)]
    fn from(variant: DPPU_DPD) -> Self {
        variant as u8 != 0
    }
}
///Field `DPPU_DPD` reader - DP pull-up / DPDM pull-down Device mode This bit is set by software to enable the embedded pull-up on DP line. Clearing it to '0 can be used to signal disconnect to the host when needed by the user software. Host mode This bit is set by software to enable the embedded pull-down on DP and DM lines.
pub type DPPU_DPD_R = crate::BitReader<DPPU_DPD>;
impl DPPU_DPD_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> DPPU_DPD {
        match self.bits {
            false => DPPU_DPD::Disabled,
            true => DPPU_DPD::Enabled,
        }
    }
    ///Pull-up (Device) or pull-down (Host) disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == DPPU_DPD::Disabled
    }
    ///DP pull-up (Device) or DP/DM pull-down (Host) enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == DPPU_DPD::Enabled
    }
}
///Field `DPPU_DPD` writer - DP pull-up / DPDM pull-down Device mode This bit is set by software to enable the embedded pull-up on DP line. Clearing it to '0 can be used to signal disconnect to the host when needed by the user software. Host mode This bit is set by software to enable the embedded pull-down on DP and DM lines.
pub type DPPU_DPD_W<'a, REG> = crate::BitWriter<'a, REG, DPPU_DPD>;
impl<'a, REG> DPPU_DPD_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Pull-up (Device) or pull-down (Host) disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(DPPU_DPD::Disabled)
    }
    ///DP pull-up (Device) or DP/DM pull-down (Host) enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(DPPU_DPD::Enabled)
    }
}
impl R {
    ///Bit 0 - Battery charging detector (BCD) enable Device mode This bit is set by the software to enable the BCD support within the USB device. When enabled, the USB PHY is fully controlled by BCD and cannot be used for normal communication. Once the BCD discovery is finished, the BCD should be placed in OFF mode by clearing this bit to '0 in order to allow the normal USB operation.
    #[inline(always)]
    pub fn bcden(&self) -> BCDEN_R {
        BCDEN_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Data contact detection (DCD) mode enable Device mode This bit is set by the software to put the BCD into DCD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
    #[inline(always)]
    pub fn dcden(&self) -> DCDEN_R {
        DCDEN_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Primary detection (PD) mode enable Device mode This bit is set by the software to put the BCD into PD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
    #[inline(always)]
    pub fn pden(&self) -> PDEN_R {
        PDEN_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Secondary detection (SD) mode enable Device mode This bit is set by the software to put the BCD into SD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
    #[inline(always)]
    pub fn sden(&self) -> SDEN_R {
        SDEN_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Data contact detection (DCD) status Device mode This bit gives the result of DCD.
    #[inline(always)]
    pub fn dcdet(&self) -> DCDET_R {
        DCDET_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - Primary detection (PD) status Device mode This bit gives the result of PD.
    #[inline(always)]
    pub fn pdet(&self) -> PDET_R {
        PDET_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - Secondary detection (SD) status Device mode This bit gives the result of SD.
    #[inline(always)]
    pub fn sdet(&self) -> SDET_R {
        SDET_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 7 - DM pull-up detection status Device mode This bit is active only during PD and gives the result of comparison between DM voltage level and VLGC threshold. In normal situation, the DM level should be below this threshold. If it is above, it means that the DM is externally pulled high. This can be caused by connection to a PS2 port (which pulls-up both DP and DM lines) or to some proprietary charger not following the BCD specification.
    #[inline(always)]
    pub fn ps2det(&self) -> PS2DET_R {
        PS2DET_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 15 - DP pull-up / DPDM pull-down Device mode This bit is set by software to enable the embedded pull-up on DP line. Clearing it to '0 can be used to signal disconnect to the host when needed by the user software. Host mode This bit is set by software to enable the embedded pull-down on DP and DM lines.
    #[inline(always)]
    pub fn dppu_dpd(&self) -> DPPU_DPD_R {
        DPPU_DPD_R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BCDR")
            .field("bcden", &self.bcden())
            .field("dcden", &self.dcden())
            .field("pden", &self.pden())
            .field("sden", &self.sden())
            .field("dcdet", &self.dcdet())
            .field("pdet", &self.pdet())
            .field("sdet", &self.sdet())
            .field("ps2det", &self.ps2det())
            .field("dppu_dpd", &self.dppu_dpd())
            .finish()
    }
}
impl W {
    ///Bit 0 - Battery charging detector (BCD) enable Device mode This bit is set by the software to enable the BCD support within the USB device. When enabled, the USB PHY is fully controlled by BCD and cannot be used for normal communication. Once the BCD discovery is finished, the BCD should be placed in OFF mode by clearing this bit to '0 in order to allow the normal USB operation.
    #[inline(always)]
    pub fn bcden(&mut self) -> BCDEN_W<'_, BCDRrs> {
        BCDEN_W::new(self, 0)
    }
    ///Bit 1 - Data contact detection (DCD) mode enable Device mode This bit is set by the software to put the BCD into DCD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
    #[inline(always)]
    pub fn dcden(&mut self) -> DCDEN_W<'_, BCDRrs> {
        DCDEN_W::new(self, 1)
    }
    ///Bit 2 - Primary detection (PD) mode enable Device mode This bit is set by the software to put the BCD into PD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
    #[inline(always)]
    pub fn pden(&mut self) -> PDEN_W<'_, BCDRrs> {
        PDEN_W::new(self, 2)
    }
    ///Bit 3 - Secondary detection (SD) mode enable Device mode This bit is set by the software to put the BCD into SD mode. Only one detection mode (DCD, PD, SD or OFF) should be selected to work correctly.
    #[inline(always)]
    pub fn sden(&mut self) -> SDEN_W<'_, BCDRrs> {
        SDEN_W::new(self, 3)
    }
    ///Bit 15 - DP pull-up / DPDM pull-down Device mode This bit is set by software to enable the embedded pull-up on DP line. Clearing it to '0 can be used to signal disconnect to the host when needed by the user software. Host mode This bit is set by software to enable the embedded pull-down on DP and DM lines.
    #[inline(always)]
    pub fn dppu_dpd(&mut self) -> DPPU_DPD_W<'_, BCDRrs> {
        DPPU_DPD_W::new(self, 15)
    }
}
/**Battery charging detector

You can [`read`](crate::Reg::read) this register and get [`bcdr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bcdr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0C1.html#USB:BCDR)*/
pub struct BCDRrs;
impl crate::RegisterSpec for BCDRrs {
    type Ux = u32;
}
///`read()` method returns [`bcdr::R`](R) reader structure
impl crate::Readable for BCDRrs {}
///`write(|w| ..)` method takes [`bcdr::W`](W) writer structure
impl crate::Writable for BCDRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets BCDR to value 0
impl crate::Resettable for BCDRrs {}
