#[repr(C)]
#[derive(Debug)]
///Register block
pub struct RegisterBlock {
    cr: CR,
    sr: SR,
    _reserved2: [u8; 0x08],
    reftagr0: REFTAGR0,
    reftagr1: REFTAGR1,
    reftagr2: REFTAGR2,
    reftagr3: REFTAGR3,
}
impl RegisterBlock {
    ///0x00 - CCB control register
    #[inline(always)]
    pub const fn cr(&self) -> &CR {
        &self.cr
    }
    ///0x04 - CCB status register
    #[inline(always)]
    pub const fn sr(&self) -> &SR {
        &self.sr
    }
    ///0x10 - CCB reference tag register
    #[inline(always)]
    pub const fn reftagr0(&self) -> &REFTAGR0 {
        &self.reftagr0
    }
    ///0x14 - CCB reference tag register
    #[inline(always)]
    pub const fn reftagr1(&self) -> &REFTAGR1 {
        &self.reftagr1
    }
    ///0x18 - CCB reference tag register
    #[inline(always)]
    pub const fn reftagr2(&self) -> &REFTAGR2 {
        &self.reftagr2
    }
    ///0x1c - CCB reference tag register
    #[inline(always)]
    pub const fn reftagr3(&self) -> &REFTAGR3 {
        &self.reftagr3
    }
}
/**CR (rw) register accessor: CCB control register

You can [`read`](crate::Reg::read) this register and get [`cr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#CCB:CR)

For information about available fields see [`mod@cr`] module*/
pub type CR = crate::Reg<cr::CRrs>;
///CCB control register
pub mod cr;
/**SR (r) register accessor: CCB status register

You can [`read`](crate::Reg::read) this register and get [`sr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#CCB:SR)

For information about available fields see [`mod@sr`] module*/
pub type SR = crate::Reg<sr::SRrs>;
///CCB status register
pub mod sr;
/**REFTAGR0 (rw) register accessor: CCB reference tag register

You can [`read`](crate::Reg::read) this register and get [`reftagr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reftagr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#CCB:REFTAGR0)

For information about available fields see [`mod@reftagr0`] module*/
pub type REFTAGR0 = crate::Reg<reftagr0::REFTAGR0rs>;
///CCB reference tag register
pub mod reftagr0;
/**REFTAGR1 (rw) register accessor: CCB reference tag register

You can [`read`](crate::Reg::read) this register and get [`reftagr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reftagr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#CCB:REFTAGR1)

For information about available fields see [`mod@reftagr1`] module*/
pub type REFTAGR1 = crate::Reg<reftagr1::REFTAGR1rs>;
///CCB reference tag register
pub mod reftagr1;
/**REFTAGR2 (rw) register accessor: CCB reference tag register

You can [`read`](crate::Reg::read) this register and get [`reftagr2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reftagr2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#CCB:REFTAGR2)

For information about available fields see [`mod@reftagr2`] module*/
pub type REFTAGR2 = crate::Reg<reftagr2::REFTAGR2rs>;
///CCB reference tag register
pub mod reftagr2;
/**REFTAGR3 (rw) register accessor: CCB reference tag register

You can [`read`](crate::Reg::read) this register and get [`reftagr3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reftagr3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#CCB:REFTAGR3)

For information about available fields see [`mod@reftagr3`] module*/
pub type REFTAGR3 = crate::Reg<reftagr3::REFTAGR3rs>;
///CCB reference tag register
pub mod reftagr3;
