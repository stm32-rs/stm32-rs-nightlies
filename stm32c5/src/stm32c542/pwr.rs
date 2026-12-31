#[repr(C)]
#[derive(Debug)]
///Register block
pub struct RegisterBlock {
    pmcr: PMCR,
    pmsr: PMSR,
    _reserved2: [u8; 0x1c],
    rtccr: RTCCR,
    _reserved3: [u8; 0x0c],
    vmcr: VMCR,
    _reserved4: [u8; 0x04],
    vmsr: VMSR,
    wuscr: WUSCR,
    wusr: WUSR,
    wucr: WUCR,
    _reserved8: [u8; 0x04],
    ioretr: IORETR,
    _reserved9: [u8; 0xb0],
    privcfgr: PRIVCFGR,
}
impl RegisterBlock {
    ///0x00 - PWR power mode control register
    #[inline(always)]
    pub const fn pmcr(&self) -> &PMCR {
        &self.pmcr
    }
    ///0x04 - PWR status register
    #[inline(always)]
    pub const fn pmsr(&self) -> &PMSR {
        &self.pmsr
    }
    ///0x24 - PWR RTC domain control register
    #[inline(always)]
    pub const fn rtccr(&self) -> &RTCCR {
        &self.rtccr
    }
    ///0x34 - PWR voltage monitor control register
    #[inline(always)]
    pub const fn vmcr(&self) -> &VMCR {
        &self.vmcr
    }
    ///0x3c - PWR voltage monitor status register
    #[inline(always)]
    pub const fn vmsr(&self) -> &VMSR {
        &self.vmsr
    }
    ///0x40 - PWR wake-up status clear register
    #[inline(always)]
    pub const fn wuscr(&self) -> &WUSCR {
        &self.wuscr
    }
    ///0x44 - PWR wake-up status register
    #[inline(always)]
    pub const fn wusr(&self) -> &WUSR {
        &self.wusr
    }
    ///0x48 - PWR wake-up configuration register
    #[inline(always)]
    pub const fn wucr(&self) -> &WUCR {
        &self.wucr
    }
    ///0x50 - PWR I/O retention register
    #[inline(always)]
    pub const fn ioretr(&self) -> &IORETR {
        &self.ioretr
    }
    ///0x104 - PWR privilege configuration register
    #[inline(always)]
    pub const fn privcfgr(&self) -> &PRIVCFGR {
        &self.privcfgr
    }
}
/**PMCR (rw) register accessor: PWR power mode control register

You can [`read`](crate::Reg::read) this register and get [`pmcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pmcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:PMCR)

For information about available fields see [`mod@pmcr`] module*/
pub type PMCR = crate::Reg<pmcr::PMCRrs>;
///PWR power mode control register
pub mod pmcr;
/**PMSR (r) register accessor: PWR status register

You can [`read`](crate::Reg::read) this register and get [`pmsr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:PMSR)

For information about available fields see [`mod@pmsr`] module*/
pub type PMSR = crate::Reg<pmsr::PMSRrs>;
///PWR status register
pub mod pmsr;
/**RTCCR (rw) register accessor: PWR RTC domain control register

You can [`read`](crate::Reg::read) this register and get [`rtccr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtccr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:RTCCR)

For information about available fields see [`mod@rtccr`] module*/
pub type RTCCR = crate::Reg<rtccr::RTCCRrs>;
///PWR RTC domain control register
pub mod rtccr;
/**VMCR (rw) register accessor: PWR voltage monitor control register

You can [`read`](crate::Reg::read) this register and get [`vmcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`vmcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:VMCR)

For information about available fields see [`mod@vmcr`] module*/
pub type VMCR = crate::Reg<vmcr::VMCRrs>;
///PWR voltage monitor control register
pub mod vmcr;
/**VMSR (r) register accessor: PWR voltage monitor status register

You can [`read`](crate::Reg::read) this register and get [`vmsr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:VMSR)

For information about available fields see [`mod@vmsr`] module*/
pub type VMSR = crate::Reg<vmsr::VMSRrs>;
///PWR voltage monitor status register
pub mod vmsr;
/**WUSCR (w) register accessor: PWR wake-up status clear register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wuscr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:WUSCR)

For information about available fields see [`mod@wuscr`] module*/
pub type WUSCR = crate::Reg<wuscr::WUSCRrs>;
///PWR wake-up status clear register
pub mod wuscr;
/**WUSR (r) register accessor: PWR wake-up status register

You can [`read`](crate::Reg::read) this register and get [`wusr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:WUSR)

For information about available fields see [`mod@wusr`] module*/
pub type WUSR = crate::Reg<wusr::WUSRrs>;
///PWR wake-up status register
pub mod wusr;
/**WUCR (rw) register accessor: PWR wake-up configuration register

You can [`read`](crate::Reg::read) this register and get [`wucr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wucr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:WUCR)

For information about available fields see [`mod@wucr`] module*/
pub type WUCR = crate::Reg<wucr::WUCRrs>;
///PWR wake-up configuration register
pub mod wucr;
/**IORETR (rw) register accessor: PWR I/O retention register

You can [`read`](crate::Reg::read) this register and get [`ioretr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ioretr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:IORETR)

For information about available fields see [`mod@ioretr`] module*/
pub type IORETR = crate::Reg<ioretr::IORETRrs>;
///PWR I/O retention register
pub mod ioretr;
/**PRIVCFGR (rw) register accessor: PWR privilege configuration register

You can [`read`](crate::Reg::read) this register and get [`privcfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`privcfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#PWR:PRIVCFGR)

For information about available fields see [`mod@privcfgr`] module*/
pub type PRIVCFGR = crate::Reg<privcfgr::PRIVCFGRrs>;
///PWR privilege configuration register
pub mod privcfgr;
