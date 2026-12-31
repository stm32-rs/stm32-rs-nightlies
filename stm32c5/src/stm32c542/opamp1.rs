#[repr(C)]
#[derive(Debug)]
///Register block
pub struct RegisterBlock {
    opamp_csr: OPAMP_CSR,
    opamp_tcmr: OPAMP_TCMR,
}
impl RegisterBlock {
    ///0x00 - OPAMP control/status register
    #[inline(always)]
    pub const fn opamp_csr(&self) -> &OPAMP_CSR {
        &self.opamp_csr
    }
    ///0x04 - OPAMP timer-controlled mode register
    #[inline(always)]
    pub const fn opamp_tcmr(&self) -> &OPAMP_TCMR {
        &self.opamp_tcmr
    }
}
/**OPAMP_CSR (rw) register accessor: OPAMP control/status register

You can [`read`](crate::Reg::read) this register and get [`opamp_csr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`opamp_csr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#OPAMP1:OPAMP_CSR)

For information about available fields see [`mod@opamp_csr`] module*/
pub type OPAMP_CSR = crate::Reg<opamp_csr::OPAMP_CSRrs>;
///OPAMP control/status register
pub mod opamp_csr;
/**OPAMP_TCMR (rw) register accessor: OPAMP timer-controlled mode register

You can [`read`](crate::Reg::read) this register and get [`opamp_tcmr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`opamp_tcmr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C542.html#OPAMP1:OPAMP_TCMR)

For information about available fields see [`mod@opamp_tcmr`] module*/
pub type OPAMP_TCMR = crate::Reg<opamp_tcmr::OPAMP_TCMRrs>;
///OPAMP timer-controlled mode register
pub mod opamp_tcmr;
