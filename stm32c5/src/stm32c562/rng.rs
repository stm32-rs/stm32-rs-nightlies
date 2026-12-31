#[repr(C)]
#[derive(Debug)]
///Register block
pub struct RegisterBlock {
    cr: CR,
    sr: SR,
    dr: DR,
    nscr: NSCR,
    htcr0: HTCR0,
    htcr1: HTCR1,
    htcr2: HTCR2,
    htcr3: HTCR3,
    htsr0: HTSR0,
    htsr1: HTSR1,
    _reserved10: [u8; 0x08],
    nsmr: NSMR,
}
impl RegisterBlock {
    ///0x00 - RNG control register
    #[inline(always)]
    pub const fn cr(&self) -> &CR {
        &self.cr
    }
    ///0x04 - RNG status register
    #[inline(always)]
    pub const fn sr(&self) -> &SR {
        &self.sr
    }
    ///0x08 - RNG data register
    #[inline(always)]
    pub const fn dr(&self) -> &DR {
        &self.dr
    }
    ///0x0c - RNG noise source control register
    #[inline(always)]
    pub const fn nscr(&self) -> &NSCR {
        &self.nscr
    }
    ///0x10 - RNG health test control register 0
    #[inline(always)]
    pub const fn htcr0(&self) -> &HTCR0 {
        &self.htcr0
    }
    ///0x14 - RNG health test control register 1
    #[inline(always)]
    pub const fn htcr1(&self) -> &HTCR1 {
        &self.htcr1
    }
    ///0x18 - RNG health test control register 2
    #[inline(always)]
    pub const fn htcr2(&self) -> &HTCR2 {
        &self.htcr2
    }
    ///0x1c - RNG health test control register 3
    #[inline(always)]
    pub const fn htcr3(&self) -> &HTCR3 {
        &self.htcr3
    }
    ///0x20 - RNG health test status register 0
    #[inline(always)]
    pub const fn htsr0(&self) -> &HTSR0 {
        &self.htsr0
    }
    ///0x24 - RNG health test status register 1
    #[inline(always)]
    pub const fn htsr1(&self) -> &HTSR1 {
        &self.htsr1
    }
    ///0x30 - RNG noise source mask register
    #[inline(always)]
    pub const fn nsmr(&self) -> &NSMR {
        &self.nsmr
    }
}
/**CR (rw) register accessor: RNG control register

You can [`read`](crate::Reg::read) this register and get [`cr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:CR)

For information about available fields see [`mod@cr`] module*/
pub type CR = crate::Reg<cr::CRrs>;
///RNG control register
pub mod cr;
/**SR (rw) register accessor: RNG status register

You can [`read`](crate::Reg::read) this register and get [`sr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:SR)

For information about available fields see [`mod@sr`] module*/
pub type SR = crate::Reg<sr::SRrs>;
///RNG status register
pub mod sr;
/**DR (r) register accessor: RNG data register

You can [`read`](crate::Reg::read) this register and get [`dr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:DR)

For information about available fields see [`mod@dr`] module*/
pub type DR = crate::Reg<dr::DRrs>;
///RNG data register
pub mod dr;
/**NSCR (rw) register accessor: RNG noise source control register

You can [`read`](crate::Reg::read) this register and get [`nscr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nscr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:NSCR)

For information about available fields see [`mod@nscr`] module*/
pub type NSCR = crate::Reg<nscr::NSCRrs>;
///RNG noise source control register
pub mod nscr;
/**HTCR0 (rw) register accessor: RNG health test control register 0

You can [`read`](crate::Reg::read) this register and get [`htcr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`htcr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:HTCR0)

For information about available fields see [`mod@htcr0`] module*/
pub type HTCR0 = crate::Reg<htcr0::HTCR0rs>;
///RNG health test control register 0
pub mod htcr0;
/**HTCR1 (rw) register accessor: RNG health test control register 1

You can [`read`](crate::Reg::read) this register and get [`htcr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`htcr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:HTCR1)

For information about available fields see [`mod@htcr1`] module*/
pub type HTCR1 = crate::Reg<htcr1::HTCR1rs>;
///RNG health test control register 1
pub mod htcr1;
/**HTCR2 (rw) register accessor: RNG health test control register 2

You can [`read`](crate::Reg::read) this register and get [`htcr2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`htcr2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:HTCR2)

For information about available fields see [`mod@htcr2`] module*/
pub type HTCR2 = crate::Reg<htcr2::HTCR2rs>;
///RNG health test control register 2
pub mod htcr2;
/**HTCR3 (rw) register accessor: RNG health test control register 3

You can [`read`](crate::Reg::read) this register and get [`htcr3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`htcr3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:HTCR3)

For information about available fields see [`mod@htcr3`] module*/
pub type HTCR3 = crate::Reg<htcr3::HTCR3rs>;
///RNG health test control register 3
pub mod htcr3;
/**HTSR0 (r) register accessor: RNG health test status register 0

You can [`read`](crate::Reg::read) this register and get [`htsr0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:HTSR0)

For information about available fields see [`mod@htsr0`] module*/
pub type HTSR0 = crate::Reg<htsr0::HTSR0rs>;
///RNG health test status register 0
pub mod htsr0;
/**HTSR1 (r) register accessor: RNG health test status register 1

You can [`read`](crate::Reg::read) this register and get [`htsr1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:HTSR1)

For information about available fields see [`mod@htsr1`] module*/
pub type HTSR1 = crate::Reg<htsr1::HTSR1rs>;
///RNG health test status register 1
pub mod htsr1;
/**NSMR (rw) register accessor: RNG noise source mask register

You can [`read`](crate::Reg::read) this register and get [`nsmr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nsmr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#RNG:NSMR)

For information about available fields see [`mod@nsmr`] module*/
pub type NSMR = crate::Reg<nsmr::NSMRrs>;
///RNG noise source mask register
pub mod nsmr;
