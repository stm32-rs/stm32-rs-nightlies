#[repr(C)]
#[derive(Debug)]
///Register block
pub struct RegisterBlock {
    acr: ACR,
    keyr: KEYR,
    _reserved2: [u8; 0x04],
    optkeyr: OPTKEYR,
    _reserved3: [u8; 0x08],
    opsr: OPSR,
    optcr: OPTCR,
    sr: SR,
    _reserved6: [u8; 0x04],
    cr: CR,
    _reserved7: [u8; 0x04],
    ccr: CCR,
    _reserved8: [u8; 0x08],
    privcfgr: PRIVCFGR,
    _reserved9: [u8; 0x08],
    hdpextr: HDPEXTR,
    _reserved10: [u8; 0x04],
    optsr_cur: OPTSR_CUR,
    optsr_prg: OPTSR_PRG,
    _reserved12: [u8; 0x18],
    optsr2_cur: OPTSR2_CUR,
    optsr2_prg: OPTSR2_PRG,
    _reserved14: [u8; 0x08],
    bootr_cur: BOOTR_CUR,
    bootr_prg: BOOTR_PRG,
    _reserved16: [u8; 0x08],
    otpblr_cur: OTPBLR_CUR,
    otpblr_prg: OTPBLR_PRG,
    bl_com_cfg_cur: BL_COM_CFG_CUR,
    bl_com_cfg_prg: BL_COM_CFG_PRG,
    _reserved20: [u8; 0x04],
    oemkeyr1_prg: OEMKEYR1_PRG,
    _reserved21: [u8; 0x04],
    oemkeyr2_prg: OEMKEYR2_PRG,
    _reserved22: [u8; 0x04],
    oemkeyr3_prg: OEMKEYR3_PRG,
    _reserved23: [u8; 0x04],
    oemkeyr4_prg: OEMKEYR4_PRG,
    _reserved24: [u8; 0x04],
    bskeyr_prg: BSKEYR_PRG,
    _reserved25: [u8; 0x20],
    wrp1r_cur: WRP1R_CUR,
    wrp1r_prg: WRP1R_PRG,
    _reserved27: [u8; 0x08],
    hdp1r_cur: HDP1R_CUR,
    hdp1r_prg: HDP1R_PRG,
    ecccorr: ECCCORR,
    eccdetr: ECCDETR,
    eccdr: ECCDR,
    _reserved32: [u8; 0xdc],
    wrp2r_cur: WRP2R_CUR,
    wrp2r_prg: WRP2R_PRG,
    _reserved34: [u8; 0x08],
    hdp2r_cur: HDP2R_CUR,
    hdp2r_prg: HDP2R_PRG,
}
impl RegisterBlock {
    ///0x00 - Each register is assigned a offset address and a reset value. In case of registers representing option byte value, the reset value is determined by the OBL process. In case of success the reset value is loaded from OB. In case of OBL failure, a highly restrictive default value is set.FLASH access control register
    #[inline(always)]
    pub const fn acr(&self) -> &ACR {
        &self.acr
    }
    ///0x04 - FLASH key register
    #[inline(always)]
    pub const fn keyr(&self) -> &KEYR {
        &self.keyr
    }
    ///0x0c - FLASH option key register
    #[inline(always)]
    pub const fn optkeyr(&self) -> &OPTKEYR {
        &self.optkeyr
    }
    ///0x18 - FLASH operation status register
    #[inline(always)]
    pub const fn opsr(&self) -> &OPSR {
        &self.opsr
    }
    ///0x1c - FLASH option control register
    #[inline(always)]
    pub const fn optcr(&self) -> &OPTCR {
        &self.optcr
    }
    ///0x20 - FLASH status register
    #[inline(always)]
    pub const fn sr(&self) -> &SR {
        &self.sr
    }
    ///0x28 - FLASH control register
    #[inline(always)]
    pub const fn cr(&self) -> &CR {
        &self.cr
    }
    ///0x30 - FLASH clear control register
    #[inline(always)]
    pub const fn ccr(&self) -> &CCR {
        &self.ccr
    }
    ///0x3c - FLASH privilege configuration register
    #[inline(always)]
    pub const fn privcfgr(&self) -> &PRIVCFGR {
        &self.privcfgr
    }
    ///0x48 - FLASH HDP extension register
    #[inline(always)]
    pub const fn hdpextr(&self) -> &HDPEXTR {
        &self.hdpextr
    }
    ///0x50 - FLASH option status register
    #[inline(always)]
    pub const fn optsr_cur(&self) -> &OPTSR_CUR {
        &self.optsr_cur
    }
    ///0x54 - FLASH option status register
    #[inline(always)]
    pub const fn optsr_prg(&self) -> &OPTSR_PRG {
        &self.optsr_prg
    }
    ///0x70 - FLASH option status register 2
    #[inline(always)]
    pub const fn optsr2_cur(&self) -> &OPTSR2_CUR {
        &self.optsr2_cur
    }
    ///0x74 - FLASH option status register 2
    #[inline(always)]
    pub const fn optsr2_prg(&self) -> &OPTSR2_PRG {
        &self.optsr2_prg
    }
    ///0x80 - FLASH unique boot entry register
    #[inline(always)]
    pub const fn bootr_cur(&self) -> &BOOTR_CUR {
        &self.bootr_cur
    }
    ///0x84 - FLASH unique boot entry address
    #[inline(always)]
    pub const fn bootr_prg(&self) -> &BOOTR_PRG {
        &self.bootr_prg
    }
    ///0x90 - FLASH OTP block lock
    #[inline(always)]
    pub const fn otpblr_cur(&self) -> &OTPBLR_CUR {
        &self.otpblr_cur
    }
    ///0x94 - FLASH OTP block lock
    #[inline(always)]
    pub const fn otpblr_prg(&self) -> &OTPBLR_PRG {
        &self.otpblr_prg
    }
    ///0x98 - FLASH Bootloader interface selection
    #[inline(always)]
    pub const fn bl_com_cfg_cur(&self) -> &BL_COM_CFG_CUR {
        &self.bl_com_cfg_cur
    }
    ///0x9c - FLASH Bootloader interface selection
    #[inline(always)]
    pub const fn bl_com_cfg_prg(&self) -> &BL_COM_CFG_PRG {
        &self.bl_com_cfg_prg
    }
    ///0xa4 - FLASH OEM Key register 1
    #[inline(always)]
    pub const fn oemkeyr1_prg(&self) -> &OEMKEYR1_PRG {
        &self.oemkeyr1_prg
    }
    ///0xac - FLASH OEM Key register 2
    #[inline(always)]
    pub const fn oemkeyr2_prg(&self) -> &OEMKEYR2_PRG {
        &self.oemkeyr2_prg
    }
    ///0xb4 - FLASH OEM Key register 3
    #[inline(always)]
    pub const fn oemkeyr3_prg(&self) -> &OEMKEYR3_PRG {
        &self.oemkeyr3_prg
    }
    ///0xbc - FLASH OEM Key register 4
    #[inline(always)]
    pub const fn oemkeyr4_prg(&self) -> &OEMKEYR4_PRG {
        &self.oemkeyr4_prg
    }
    ///0xc4 - FLASH Boundary Scan key register
    #[inline(always)]
    pub const fn bskeyr_prg(&self) -> &BSKEYR_PRG {
        &self.bskeyr_prg
    }
    ///0xe8 - FLASH write page protection for bank1
    #[inline(always)]
    pub const fn wrp1r_cur(&self) -> &WRP1R_CUR {
        &self.wrp1r_cur
    }
    ///0xec - FLASH write page protection for bank1
    #[inline(always)]
    pub const fn wrp1r_prg(&self) -> &WRP1R_PRG {
        &self.wrp1r_prg
    }
    ///0xf8 - FLASH HDP bank1 register
    #[inline(always)]
    pub const fn hdp1r_cur(&self) -> &HDP1R_CUR {
        &self.hdp1r_cur
    }
    ///0xfc - FLASH HDP bank1 register
    #[inline(always)]
    pub const fn hdp1r_prg(&self) -> &HDP1R_PRG {
        &self.hdp1r_prg
    }
    ///0x100 - FLASH ECC correction register
    #[inline(always)]
    pub const fn ecccorr(&self) -> &ECCCORR {
        &self.ecccorr
    }
    ///0x104 - FLASH ECC detection register
    #[inline(always)]
    pub const fn eccdetr(&self) -> &ECCDETR {
        &self.eccdetr
    }
    ///0x108 - FLASH ECC data
    #[inline(always)]
    pub const fn eccdr(&self) -> &ECCDR {
        &self.eccdr
    }
    ///0x1e8 - FLASH write page protection for bank2
    #[inline(always)]
    pub const fn wrp2r_cur(&self) -> &WRP2R_CUR {
        &self.wrp2r_cur
    }
    ///0x1ec - FLASH write page protection for bank2
    #[inline(always)]
    pub const fn wrp2r_prg(&self) -> &WRP2R_PRG {
        &self.wrp2r_prg
    }
    ///0x1f8 - FLASH HDP bank2 register
    #[inline(always)]
    pub const fn hdp2r_cur(&self) -> &HDP2R_CUR {
        &self.hdp2r_cur
    }
    ///0x1fc - FLASH HDP bank2 register
    #[inline(always)]
    pub const fn hdp2r_prg(&self) -> &HDP2R_PRG {
        &self.hdp2r_prg
    }
}
/**ACR (rw) register accessor: Each register is assigned a offset address and a reset value. In case of registers representing option byte value, the reset value is determined by the OBL process. In case of success the reset value is loaded from OB. In case of OBL failure, a highly restrictive default value is set.FLASH access control register

You can [`read`](crate::Reg::read) this register and get [`acr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`acr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:ACR)

For information about available fields see [`mod@acr`] module*/
pub type ACR = crate::Reg<acr::ACRrs>;
///Each register is assigned a offset address and a reset value. In case of registers representing option byte value, the reset value is determined by the OBL process. In case of success the reset value is loaded from OB. In case of OBL failure, a highly restrictive default value is set.FLASH access control register
pub mod acr;
/**KEYR (w) register accessor: FLASH key register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`keyr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:KEYR)

For information about available fields see [`mod@keyr`] module*/
pub type KEYR = crate::Reg<keyr::KEYRrs>;
///FLASH key register
pub mod keyr;
/**OPTKEYR (w) register accessor: FLASH option key register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`optkeyr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OPTKEYR)

For information about available fields see [`mod@optkeyr`] module*/
pub type OPTKEYR = crate::Reg<optkeyr::OPTKEYRrs>;
///FLASH option key register
pub mod optkeyr;
/**OPSR (r) register accessor: FLASH operation status register

You can [`read`](crate::Reg::read) this register and get [`opsr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OPSR)

For information about available fields see [`mod@opsr`] module*/
pub type OPSR = crate::Reg<opsr::OPSRrs>;
///FLASH operation status register
pub mod opsr;
/**OPTCR (rw) register accessor: FLASH option control register

You can [`read`](crate::Reg::read) this register and get [`optcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`optcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OPTCR)

For information about available fields see [`mod@optcr`] module*/
pub type OPTCR = crate::Reg<optcr::OPTCRrs>;
///FLASH option control register
pub mod optcr;
/**SR (r) register accessor: FLASH status register

You can [`read`](crate::Reg::read) this register and get [`sr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:SR)

For information about available fields see [`mod@sr`] module*/
pub type SR = crate::Reg<sr::SRrs>;
///FLASH status register
pub mod sr;
/**CR (rw) register accessor: FLASH control register

You can [`read`](crate::Reg::read) this register and get [`cr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:CR)

For information about available fields see [`mod@cr`] module*/
pub type CR = crate::Reg<cr::CRrs>;
///FLASH control register
pub mod cr;
/**CCR (w) register accessor: FLASH clear control register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:CCR)

For information about available fields see [`mod@ccr`] module*/
pub type CCR = crate::Reg<ccr::CCRrs>;
///FLASH clear control register
pub mod ccr;
/**PRIVCFGR (rw) register accessor: FLASH privilege configuration register

You can [`read`](crate::Reg::read) this register and get [`privcfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`privcfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:PRIVCFGR)

For information about available fields see [`mod@privcfgr`] module*/
pub type PRIVCFGR = crate::Reg<privcfgr::PRIVCFGRrs>;
///FLASH privilege configuration register
pub mod privcfgr;
/**HDPEXTR (rw) register accessor: FLASH HDP extension register

You can [`read`](crate::Reg::read) this register and get [`hdpextr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hdpextr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:HDPEXTR)

For information about available fields see [`mod@hdpextr`] module*/
pub type HDPEXTR = crate::Reg<hdpextr::HDPEXTRrs>;
///FLASH HDP extension register
pub mod hdpextr;
/**OPTSR_CUR (r) register accessor: FLASH option status register

You can [`read`](crate::Reg::read) this register and get [`optsr_cur::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OPTSR_CUR)

For information about available fields see [`mod@optsr_cur`] module*/
pub type OPTSR_CUR = crate::Reg<optsr_cur::OPTSR_CURrs>;
///FLASH option status register
pub mod optsr_cur;
/**OPTSR_PRG (rw) register accessor: FLASH option status register

You can [`read`](crate::Reg::read) this register and get [`optsr_prg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`optsr_prg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OPTSR_PRG)

For information about available fields see [`mod@optsr_prg`] module*/
pub type OPTSR_PRG = crate::Reg<optsr_prg::OPTSR_PRGrs>;
///FLASH option status register
pub mod optsr_prg;
/**OPTSR2_CUR (r) register accessor: FLASH option status register 2

You can [`read`](crate::Reg::read) this register and get [`optsr2_cur::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OPTSR2_CUR)

For information about available fields see [`mod@optsr2_cur`] module*/
pub type OPTSR2_CUR = crate::Reg<optsr2_cur::OPTSR2_CURrs>;
///FLASH option status register 2
pub mod optsr2_cur;
/**OPTSR2_PRG (rw) register accessor: FLASH option status register 2

You can [`read`](crate::Reg::read) this register and get [`optsr2_prg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`optsr2_prg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OPTSR2_PRG)

For information about available fields see [`mod@optsr2_prg`] module*/
pub type OPTSR2_PRG = crate::Reg<optsr2_prg::OPTSR2_PRGrs>;
///FLASH option status register 2
pub mod optsr2_prg;
/**BOOTR_CUR (r) register accessor: FLASH unique boot entry register

You can [`read`](crate::Reg::read) this register and get [`bootr_cur::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:BOOTR_CUR)

For information about available fields see [`mod@bootr_cur`] module*/
pub type BOOTR_CUR = crate::Reg<bootr_cur::BOOTR_CURrs>;
///FLASH unique boot entry register
pub mod bootr_cur;
/**BOOTR_PRG (r) register accessor: FLASH unique boot entry address

You can [`read`](crate::Reg::read) this register and get [`bootr_prg::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:BOOTR_PRG)

For information about available fields see [`mod@bootr_prg`] module*/
pub type BOOTR_PRG = crate::Reg<bootr_prg::BOOTR_PRGrs>;
///FLASH unique boot entry address
pub mod bootr_prg;
/**OTPBLR_CUR (r) register accessor: FLASH OTP block lock

You can [`read`](crate::Reg::read) this register and get [`otpblr_cur::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OTPBLR_CUR)

For information about available fields see [`mod@otpblr_cur`] module*/
pub type OTPBLR_CUR = crate::Reg<otpblr_cur::OTPBLR_CURrs>;
///FLASH OTP block lock
pub mod otpblr_cur;
/**OTPBLR_PRG (rw) register accessor: FLASH OTP block lock

You can [`read`](crate::Reg::read) this register and get [`otpblr_prg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`otpblr_prg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OTPBLR_PRG)

For information about available fields see [`mod@otpblr_prg`] module*/
pub type OTPBLR_PRG = crate::Reg<otpblr_prg::OTPBLR_PRGrs>;
///FLASH OTP block lock
pub mod otpblr_prg;
/**BL_COM_CFG_CUR (r) register accessor: FLASH Bootloader interface selection

You can [`read`](crate::Reg::read) this register and get [`bl_com_cfg_cur::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:BL_COM_CFG_CUR)

For information about available fields see [`mod@bl_com_cfg_cur`] module*/
pub type BL_COM_CFG_CUR = crate::Reg<bl_com_cfg_cur::BL_COM_CFG_CURrs>;
///FLASH Bootloader interface selection
pub mod bl_com_cfg_cur;
/**BL_COM_CFG_PRG (r) register accessor: FLASH Bootloader interface selection

You can [`read`](crate::Reg::read) this register and get [`bl_com_cfg_prg::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:BL_COM_CFG_PRG)

For information about available fields see [`mod@bl_com_cfg_prg`] module*/
pub type BL_COM_CFG_PRG = crate::Reg<bl_com_cfg_prg::BL_COM_CFG_PRGrs>;
///FLASH Bootloader interface selection
pub mod bl_com_cfg_prg;
/**OEMKEYR1_PRG (w) register accessor: FLASH OEM Key register 1

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`oemkeyr1_prg::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OEMKEYR1_PRG)

For information about available fields see [`mod@oemkeyr1_prg`] module*/
pub type OEMKEYR1_PRG = crate::Reg<oemkeyr1_prg::OEMKEYR1_PRGrs>;
///FLASH OEM Key register 1
pub mod oemkeyr1_prg;
/**OEMKEYR2_PRG (w) register accessor: FLASH OEM Key register 2

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`oemkeyr2_prg::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OEMKEYR2_PRG)

For information about available fields see [`mod@oemkeyr2_prg`] module*/
pub type OEMKEYR2_PRG = crate::Reg<oemkeyr2_prg::OEMKEYR2_PRGrs>;
///FLASH OEM Key register 2
pub mod oemkeyr2_prg;
/**OEMKEYR3_PRG (w) register accessor: FLASH OEM Key register 3

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`oemkeyr3_prg::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OEMKEYR3_PRG)

For information about available fields see [`mod@oemkeyr3_prg`] module*/
pub type OEMKEYR3_PRG = crate::Reg<oemkeyr3_prg::OEMKEYR3_PRGrs>;
///FLASH OEM Key register 3
pub mod oemkeyr3_prg;
/**OEMKEYR4_PRG (w) register accessor: FLASH OEM Key register 4

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`oemkeyr4_prg::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:OEMKEYR4_PRG)

For information about available fields see [`mod@oemkeyr4_prg`] module*/
pub type OEMKEYR4_PRG = crate::Reg<oemkeyr4_prg::OEMKEYR4_PRGrs>;
///FLASH OEM Key register 4
pub mod oemkeyr4_prg;
/**BSKEYR_PRG (w) register accessor: FLASH Boundary Scan key register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bskeyr_prg::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:BSKEYR_PRG)

For information about available fields see [`mod@bskeyr_prg`] module*/
pub type BSKEYR_PRG = crate::Reg<bskeyr_prg::BSKEYR_PRGrs>;
///FLASH Boundary Scan key register
pub mod bskeyr_prg;
/**WRP1R_CUR (r) register accessor: FLASH write page protection for bank1

You can [`read`](crate::Reg::read) this register and get [`wrp1r_cur::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:WRP1R_CUR)

For information about available fields see [`mod@wrp1r_cur`] module*/
pub type WRP1R_CUR = crate::Reg<wrp1r_cur::WRP1R_CURrs>;
///FLASH write page protection for bank1
pub mod wrp1r_cur;
/**WRP1R_PRG (rw) register accessor: FLASH write page protection for bank1

You can [`read`](crate::Reg::read) this register and get [`wrp1r_prg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wrp1r_prg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:WRP1R_PRG)

For information about available fields see [`mod@wrp1r_prg`] module*/
pub type WRP1R_PRG = crate::Reg<wrp1r_prg::WRP1R_PRGrs>;
///FLASH write page protection for bank1
pub mod wrp1r_prg;
/**HDP1R_CUR (r) register accessor: FLASH HDP bank1 register

You can [`read`](crate::Reg::read) this register and get [`hdp1r_cur::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:HDP1R_CUR)

For information about available fields see [`mod@hdp1r_cur`] module*/
pub type HDP1R_CUR = crate::Reg<hdp1r_cur::HDP1R_CURrs>;
///FLASH HDP bank1 register
pub mod hdp1r_cur;
/**HDP1R_PRG (rw) register accessor: FLASH HDP bank1 register

You can [`read`](crate::Reg::read) this register and get [`hdp1r_prg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hdp1r_prg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:HDP1R_PRG)

For information about available fields see [`mod@hdp1r_prg`] module*/
pub type HDP1R_PRG = crate::Reg<hdp1r_prg::HDP1R_PRGrs>;
///FLASH HDP bank1 register
pub mod hdp1r_prg;
/**ECCCORR (rw) register accessor: FLASH ECC correction register

You can [`read`](crate::Reg::read) this register and get [`ecccorr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ecccorr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:ECCCORR)

For information about available fields see [`mod@ecccorr`] module*/
pub type ECCCORR = crate::Reg<ecccorr::ECCCORRrs>;
///FLASH ECC correction register
pub mod ecccorr;
/**ECCDETR (rw) register accessor: FLASH ECC detection register

You can [`read`](crate::Reg::read) this register and get [`eccdetr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`eccdetr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:ECCDETR)

For information about available fields see [`mod@eccdetr`] module*/
pub type ECCDETR = crate::Reg<eccdetr::ECCDETRrs>;
///FLASH ECC detection register
pub mod eccdetr;
/**ECCDR (r) register accessor: FLASH ECC data

You can [`read`](crate::Reg::read) this register and get [`eccdr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:ECCDR)

For information about available fields see [`mod@eccdr`] module*/
pub type ECCDR = crate::Reg<eccdr::ECCDRrs>;
///FLASH ECC data
pub mod eccdr;
/**WRP2R_CUR (r) register accessor: FLASH write page protection for bank2

You can [`read`](crate::Reg::read) this register and get [`wrp2r_cur::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:WRP2R_CUR)

For information about available fields see [`mod@wrp2r_cur`] module*/
pub type WRP2R_CUR = crate::Reg<wrp2r_cur::WRP2R_CURrs>;
///FLASH write page protection for bank2
pub mod wrp2r_cur;
/**WRP2R_PRG (rw) register accessor: FLASH write page protection for bank2

You can [`read`](crate::Reg::read) this register and get [`wrp2r_prg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wrp2r_prg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:WRP2R_PRG)

For information about available fields see [`mod@wrp2r_prg`] module*/
pub type WRP2R_PRG = crate::Reg<wrp2r_prg::WRP2R_PRGrs>;
///FLASH write page protection for bank2
pub mod wrp2r_prg;
/**HDP2R_CUR (r) register accessor: FLASH HDP bank2 register

You can [`read`](crate::Reg::read) this register and get [`hdp2r_cur::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:HDP2R_CUR)

For information about available fields see [`mod@hdp2r_cur`] module*/
pub type HDP2R_CUR = crate::Reg<hdp2r_cur::HDP2R_CURrs>;
///FLASH HDP bank2 register
pub mod hdp2r_cur;
/**HDP2R_PRG (rw) register accessor: FLASH HDP bank2 register

You can [`read`](crate::Reg::read) this register and get [`hdp2r_prg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hdp2r_prg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#FLASH:HDP2R_PRG)

For information about available fields see [`mod@hdp2r_prg`] module*/
pub type HDP2R_PRG = crate::Reg<hdp2r_prg::HDP2R_PRGrs>;
///FLASH HDP bank2 register
pub mod hdp2r_prg;
