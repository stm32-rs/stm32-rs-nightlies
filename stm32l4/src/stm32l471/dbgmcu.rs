#[repr(C)]
#[derive(Debug)]
///Register block
pub struct RegisterBlock {
    idcode: IDCODE,
    cr: CR,
    apb1_fzr1: APB1_FZR1,
    apb1_fzr2: APB1_FZR2,
    apb2_fzr: APB2_FZR,
}
impl RegisterBlock {
    ///0x00 - MCU Device ID Code Register
    #[inline(always)]
    pub const fn idcode(&self) -> &IDCODE {
        &self.idcode
    }
    ///0x04 - Debug MCU Configuration Register
    #[inline(always)]
    pub const fn cr(&self) -> &CR {
        &self.cr
    }
    ///0x08 - APB Low Freeze Register 1
    #[inline(always)]
    pub const fn apb1_fzr1(&self) -> &APB1_FZR1 {
        &self.apb1_fzr1
    }
    ///0x0c - APB Low Freeze Register 2
    #[inline(always)]
    pub const fn apb1_fzr2(&self) -> &APB1_FZR2 {
        &self.apb1_fzr2
    }
    ///0x10 - APB High Freeze Register
    #[inline(always)]
    pub const fn apb2_fzr(&self) -> &APB2_FZR {
        &self.apb2_fzr
    }
}
/**IDCODE (r) register accessor: MCU Device ID Code Register

You can [`read`](crate::Reg::read) this register and get [`idcode::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L471.html#DBGMCU:IDCODE)

For information about available fields see [`mod@idcode`] module*/
pub type IDCODE = crate::Reg<idcode::IDCODErs>;
///MCU Device ID Code Register
pub mod idcode;
/**CR (rw) register accessor: Debug MCU Configuration Register

You can [`read`](crate::Reg::read) this register and get [`cr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L471.html#DBGMCU:CR)

For information about available fields see [`mod@cr`] module*/
pub type CR = crate::Reg<cr::CRrs>;
///Debug MCU Configuration Register
pub mod cr;
/**APB1_FZR1 (rw) register accessor: APB Low Freeze Register 1

You can [`read`](crate::Reg::read) this register and get [`apb1_fzr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb1_fzr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L471.html#DBGMCU:APB1_FZR1)

For information about available fields see [`mod@apb1_fzr1`] module*/
pub type APB1_FZR1 = crate::Reg<apb1_fzr1::APB1_FZR1rs>;
///APB Low Freeze Register 1
pub mod apb1_fzr1;
/**APB1_FZR2 (rw) register accessor: APB Low Freeze Register 2

You can [`read`](crate::Reg::read) this register and get [`apb1_fzr2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb1_fzr2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L471.html#DBGMCU:APB1_FZR2)

For information about available fields see [`mod@apb1_fzr2`] module*/
pub type APB1_FZR2 = crate::Reg<apb1_fzr2::APB1_FZR2rs>;
///APB Low Freeze Register 2
pub mod apb1_fzr2;
/**APB2_FZR (rw) register accessor: APB High Freeze Register

You can [`read`](crate::Reg::read) this register and get [`apb2_fzr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb2_fzr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L471.html#DBGMCU:APB2_FZR)

For information about available fields see [`mod@apb2_fzr`] module*/
pub type APB2_FZR = crate::Reg<apb2_fzr::APB2_FZRrs>;
///APB High Freeze Register
pub mod apb2_fzr;
