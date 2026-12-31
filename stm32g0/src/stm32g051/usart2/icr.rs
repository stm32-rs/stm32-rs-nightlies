///Register `ICR` writer
pub type W = crate::W<ICRrs>;
///Character match clear flag Writing 1 to this bit clears the CMF flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::CMCF;
///Field `CMCF` writer - Character match clear flag Writing 1 to this bit clears the CMF flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::CMCF_W;
///CTS clear flag Writing 1 to this bit clears the CTSIF flag in the USART_ISR register. Note: If the hardware flow control feature is not supported, this bit is reserved and must be kept at reset value. Refer to .
pub use crate::stm32g051::usart1::icr::CTSCF;
///Field `CTSCF` writer - CTS clear flag Writing 1 to this bit clears the CTSIF flag in the USART_ISR register. Note: If the hardware flow control feature is not supported, this bit is reserved and must be kept at reset value. Refer to .
pub use crate::stm32g051::usart1::icr::CTSCF_W;
///Framing error clear flag Writing 1 to this bit clears the FE flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::FECF;
///Field `FECF` writer - Framing error clear flag Writing 1 to this bit clears the FE flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::FECF_W;
///Idle line detected clear flag Writing 1 to this bit clears the IDLE flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::IDLECF;
///Field `IDLECF` writer - Idle line detected clear flag Writing 1 to this bit clears the IDLE flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::IDLECF_W;
///Noise detected clear flag Writing 1 to this bit clears the NE flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::NECF;
///Field `NECF` writer - Noise detected clear flag Writing 1 to this bit clears the NE flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::NECF_W;
///Overrun error clear flag Writing 1 to this bit clears the ORE flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::ORECF;
///Field `ORECF` writer - Overrun error clear flag Writing 1 to this bit clears the ORE flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::ORECF_W;
///Parity error clear flag Writing 1 to this bit clears the PE flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::PECF;
///Field `PECF` writer - Parity error clear flag Writing 1 to this bit clears the PE flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::PECF_W;
///Transmission complete clear flag Writing 1 to this bit clears the TC flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::TCCF;
///Field `TCCF` writer - Transmission complete clear flag Writing 1 to this bit clears the TC flag in the USART_ISR register.
pub use crate::stm32g051::usart1::icr::TCCF_W;
///SPI slave underrun clear flag Writing 1 to this bit clears the UDRF flag in the USART_ISR register. Note: If the USART does not support SPI slave mode, this bit is reserved and must be kept at reset value. Refer to
pub use crate::stm32g051::usart1::icr::UDRCF;
///Field `UDRCF` writer - SPI slave underrun clear flag Writing 1 to this bit clears the UDRF flag in the USART_ISR register. Note: If the USART does not support SPI slave mode, this bit is reserved and must be kept at reset value. Refer to
pub use crate::stm32g051::usart1::icr::UDRCF_W;
impl core::fmt::Debug for crate::generic::Reg<ICRrs> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    ///Bit 0 - Parity error clear flag Writing 1 to this bit clears the PE flag in the USART_ISR register.
    #[inline(always)]
    pub fn pecf(&mut self) -> PECF_W<'_, ICRrs> {
        PECF_W::new(self, 0)
    }
    ///Bit 1 - Framing error clear flag Writing 1 to this bit clears the FE flag in the USART_ISR register.
    #[inline(always)]
    pub fn fecf(&mut self) -> FECF_W<'_, ICRrs> {
        FECF_W::new(self, 1)
    }
    ///Bit 2 - Noise detected clear flag Writing 1 to this bit clears the NE flag in the USART_ISR register.
    #[inline(always)]
    pub fn necf(&mut self) -> NECF_W<'_, ICRrs> {
        NECF_W::new(self, 2)
    }
    ///Bit 3 - Overrun error clear flag Writing 1 to this bit clears the ORE flag in the USART_ISR register.
    #[inline(always)]
    pub fn orecf(&mut self) -> ORECF_W<'_, ICRrs> {
        ORECF_W::new(self, 3)
    }
    ///Bit 4 - Idle line detected clear flag Writing 1 to this bit clears the IDLE flag in the USART_ISR register.
    #[inline(always)]
    pub fn idlecf(&mut self) -> IDLECF_W<'_, ICRrs> {
        IDLECF_W::new(self, 4)
    }
    ///Bit 6 - Transmission complete clear flag Writing 1 to this bit clears the TC flag in the USART_ISR register.
    #[inline(always)]
    pub fn tccf(&mut self) -> TCCF_W<'_, ICRrs> {
        TCCF_W::new(self, 6)
    }
    ///Bit 9 - CTS clear flag Writing 1 to this bit clears the CTSIF flag in the USART_ISR register. Note: If the hardware flow control feature is not supported, this bit is reserved and must be kept at reset value. Refer to .
    #[inline(always)]
    pub fn ctscf(&mut self) -> CTSCF_W<'_, ICRrs> {
        CTSCF_W::new(self, 9)
    }
    ///Bit 13 - SPI slave underrun clear flag Writing 1 to this bit clears the UDRF flag in the USART_ISR register. Note: If the USART does not support SPI slave mode, this bit is reserved and must be kept at reset value. Refer to
    #[inline(always)]
    pub fn udrcf(&mut self) -> UDRCF_W<'_, ICRrs> {
        UDRCF_W::new(self, 13)
    }
    ///Bit 17 - Character match clear flag Writing 1 to this bit clears the CMF flag in the USART_ISR register.
    #[inline(always)]
    pub fn cmcf(&mut self) -> CMCF_W<'_, ICRrs> {
        CMCF_W::new(self, 17)
    }
}
/**Interrupt flag clear register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G051.html#USART2:ICR)*/
pub struct ICRrs;
impl crate::RegisterSpec for ICRrs {
    type Ux = u32;
}
///`write(|w| ..)` method takes [`icr::W`](W) writer structure
impl crate::Writable for ICRrs {
    type Safety = crate::Unsafe;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x0002_225f;
}
///`reset()` method sets ICR to value 0
impl crate::Resettable for ICRrs {}
