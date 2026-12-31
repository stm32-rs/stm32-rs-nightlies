#[repr(C)]
#[derive(Debug)]
///Register block
pub struct RegisterBlock {
    m1cr: M1CR,
    _reserved1: [u8; 0x04],
    m1isr: M1ISR,
    _reserved2: [u8; 0x1c],
    m1erkeyr: M1ERKEYR,
    _reserved3: [u8; 0x14],
    m2cr: M2CR,
    m2ier: M2IER,
    m2isr: M2ISR,
    m2sear: M2SEAR,
    m2dear: M2DEAR,
    m2icr: M2ICR,
    m2wpr1: M2WPR1,
    m2wpr2: M2WPR2,
    _reserved11: [u8; 0x04],
    m2ecckeyr: M2ECCKEYR,
    m2erkeyr: M2ERKEYR,
    _reserved13: [u8; 0x04],
    m2wpr3: M2WPR3,
    m2wpr4: M2WPR4,
}
impl RegisterBlock {
    ///0x00 - RAMCFG memory 1 control register
    #[inline(always)]
    pub const fn m1cr(&self) -> &M1CR {
        &self.m1cr
    }
    ///0x08 - RAMCFG memory 1 interrupt status register
    #[inline(always)]
    pub const fn m1isr(&self) -> &M1ISR {
        &self.m1isr
    }
    ///0x28 - RAMCFG memory 1 erase key register
    #[inline(always)]
    pub const fn m1erkeyr(&self) -> &M1ERKEYR {
        &self.m1erkeyr
    }
    ///0x40 - RAMCFG memory 2 control register
    #[inline(always)]
    pub const fn m2cr(&self) -> &M2CR {
        &self.m2cr
    }
    ///0x44 - RAMCFG memory 2 interrupt enable register
    #[inline(always)]
    pub const fn m2ier(&self) -> &M2IER {
        &self.m2ier
    }
    ///0x48 - RAMCFG memory 2 interrupt status register
    #[inline(always)]
    pub const fn m2isr(&self) -> &M2ISR {
        &self.m2isr
    }
    ///0x4c - RAMCFG memory 2 ECC single error address register
    #[inline(always)]
    pub const fn m2sear(&self) -> &M2SEAR {
        &self.m2sear
    }
    ///0x50 - RAMCFG memory 2 ECC double error address register
    #[inline(always)]
    pub const fn m2dear(&self) -> &M2DEAR {
        &self.m2dear
    }
    ///0x54 - RAMCFG memory 2 interrupt clear register
    #[inline(always)]
    pub const fn m2icr(&self) -> &M2ICR {
        &self.m2icr
    }
    ///0x58 - RAMCFG memory 2 write protection register 1
    #[inline(always)]
    pub const fn m2wpr1(&self) -> &M2WPR1 {
        &self.m2wpr1
    }
    ///0x5c - RAMCFG memory 2 write protection register 2
    #[inline(always)]
    pub const fn m2wpr2(&self) -> &M2WPR2 {
        &self.m2wpr2
    }
    ///0x64 - RAMCFG memory 2ECC key register
    #[inline(always)]
    pub const fn m2ecckeyr(&self) -> &M2ECCKEYR {
        &self.m2ecckeyr
    }
    ///0x68 - RAMCFG memory 2 erase key register
    #[inline(always)]
    pub const fn m2erkeyr(&self) -> &M2ERKEYR {
        &self.m2erkeyr
    }
    ///0x70 - RAMCFG memory 2 write protection register 3
    #[inline(always)]
    pub const fn m2wpr3(&self) -> &M2WPR3 {
        &self.m2wpr3
    }
    ///0x74 - RAMCFG memory 2 write protection register 4
    #[inline(always)]
    pub const fn m2wpr4(&self) -> &M2WPR4 {
        &self.m2wpr4
    }
}
/**M1CR (rw) register accessor: RAMCFG memory 1 control register

You can [`read`](crate::Reg::read) this register and get [`m1cr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m1cr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M1CR)

For information about available fields see [`mod@m1cr`] module*/
pub type M1CR = crate::Reg<m1cr::M1CRrs>;
///RAMCFG memory 1 control register
pub mod m1cr;
/**M1ISR (r) register accessor: RAMCFG memory 1 interrupt status register

You can [`read`](crate::Reg::read) this register and get [`m1isr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M1ISR)

For information about available fields see [`mod@m1isr`] module*/
pub type M1ISR = crate::Reg<m1isr::M1ISRrs>;
///RAMCFG memory 1 interrupt status register
pub mod m1isr;
/**M1ERKEYR (w) register accessor: RAMCFG memory 1 erase key register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m1erkeyr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M1ERKEYR)

For information about available fields see [`mod@m1erkeyr`] module*/
pub type M1ERKEYR = crate::Reg<m1erkeyr::M1ERKEYRrs>;
///RAMCFG memory 1 erase key register
pub mod m1erkeyr;
/**M2CR (rw) register accessor: RAMCFG memory 2 control register

You can [`read`](crate::Reg::read) this register and get [`m2cr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m2cr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2CR)

For information about available fields see [`mod@m2cr`] module*/
pub type M2CR = crate::Reg<m2cr::M2CRrs>;
///RAMCFG memory 2 control register
pub mod m2cr;
/**M2IER (rw) register accessor: RAMCFG memory 2 interrupt enable register

You can [`read`](crate::Reg::read) this register and get [`m2ier::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m2ier::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2IER)

For information about available fields see [`mod@m2ier`] module*/
pub type M2IER = crate::Reg<m2ier::M2IERrs>;
///RAMCFG memory 2 interrupt enable register
pub mod m2ier;
/**M2ISR (r) register accessor: RAMCFG memory 2 interrupt status register

You can [`read`](crate::Reg::read) this register and get [`m2isr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2ISR)

For information about available fields see [`mod@m2isr`] module*/
pub type M2ISR = crate::Reg<m2isr::M2ISRrs>;
///RAMCFG memory 2 interrupt status register
pub mod m2isr;
/**M2SEAR (r) register accessor: RAMCFG memory 2 ECC single error address register

You can [`read`](crate::Reg::read) this register and get [`m2sear::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2SEAR)

For information about available fields see [`mod@m2sear`] module*/
pub type M2SEAR = crate::Reg<m2sear::M2SEARrs>;
///RAMCFG memory 2 ECC single error address register
pub mod m2sear;
/**M2DEAR (r) register accessor: RAMCFG memory 2 ECC double error address register

You can [`read`](crate::Reg::read) this register and get [`m2dear::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2DEAR)

For information about available fields see [`mod@m2dear`] module*/
pub type M2DEAR = crate::Reg<m2dear::M2DEARrs>;
///RAMCFG memory 2 ECC double error address register
pub mod m2dear;
/**M2ICR (rw) register accessor: RAMCFG memory 2 interrupt clear register

You can [`read`](crate::Reg::read) this register and get [`m2icr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m2icr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2ICR)

For information about available fields see [`mod@m2icr`] module*/
pub type M2ICR = crate::Reg<m2icr::M2ICRrs>;
///RAMCFG memory 2 interrupt clear register
pub mod m2icr;
/**M2WPR1 (rw) register accessor: RAMCFG memory 2 write protection register 1

You can [`read`](crate::Reg::read) this register and get [`m2wpr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m2wpr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2WPR1)

For information about available fields see [`mod@m2wpr1`] module*/
pub type M2WPR1 = crate::Reg<m2wpr1::M2WPR1rs>;
///RAMCFG memory 2 write protection register 1
pub mod m2wpr1;
/**M2WPR2 (rw) register accessor: RAMCFG memory 2 write protection register 2

You can [`read`](crate::Reg::read) this register and get [`m2wpr2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m2wpr2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2WPR2)

For information about available fields see [`mod@m2wpr2`] module*/
pub type M2WPR2 = crate::Reg<m2wpr2::M2WPR2rs>;
///RAMCFG memory 2 write protection register 2
pub mod m2wpr2;
/**M2ECCKEYR (w) register accessor: RAMCFG memory 2ECC key register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m2ecckeyr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2ECCKEYR)

For information about available fields see [`mod@m2ecckeyr`] module*/
pub type M2ECCKEYR = crate::Reg<m2ecckeyr::M2ECCKEYRrs>;
///RAMCFG memory 2ECC key register
pub mod m2ecckeyr;
/**M2ERKEYR (w) register accessor: RAMCFG memory 2 erase key register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m2erkeyr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2ERKEYR)

For information about available fields see [`mod@m2erkeyr`] module*/
pub type M2ERKEYR = crate::Reg<m2erkeyr::M2ERKEYRrs>;
///RAMCFG memory 2 erase key register
pub mod m2erkeyr;
/**M2WPR3 (rw) register accessor: RAMCFG memory 2 write protection register 3

You can [`read`](crate::Reg::read) this register and get [`m2wpr3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m2wpr3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2WPR3)

For information about available fields see [`mod@m2wpr3`] module*/
pub type M2WPR3 = crate::Reg<m2wpr3::M2WPR3rs>;
///RAMCFG memory 2 write protection register 3
pub mod m2wpr3;
/**M2WPR4 (rw) register accessor: RAMCFG memory 2 write protection register 4

You can [`read`](crate::Reg::read) this register and get [`m2wpr4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m2wpr4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RAMCFG:M2WPR4)

For information about available fields see [`mod@m2wpr4`] module*/
pub type M2WPR4 = crate::Reg<m2wpr4::M2WPR4rs>;
///RAMCFG memory 2 write protection register 4
pub mod m2wpr4;
