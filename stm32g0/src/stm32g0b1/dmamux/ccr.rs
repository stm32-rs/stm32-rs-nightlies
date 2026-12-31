///Register `CCR%s` reader
pub type R = crate::R<CCRrs>;
///Register `CCR%s` writer
pub type W = crate::W<CCRrs>;
/**DMA request identification Selects the input DMA request. See the DMAMUX table about assignments of multiplexer inputs to resources.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DMAREQ_ID {
    ///0: No signal selected as request input
    None = 0,
    ///1: Signal `dmamux_req_gen0` selected as request input
    DmamuxReqGen0 = 1,
    ///2: Signal `dmamux_req_gen1` selected as request input
    DmamuxReqGen1 = 2,
    ///3: Signal `dmamux_req_gen2` selected as request input
    DmamuxReqGen2 = 3,
    ///4: Signal `dmamux_req_gen3` selected as request input
    DmamuxReqGen3 = 4,
    ///5: Signal `ADC` selected as request input
    Adc = 5,
    ///6: Signal `AES_IN` selected as request input
    AesIn = 6,
    ///7: Signal `AES_OUT` selected as request input
    AesOut = 7,
    ///8: Signal `DAC_Channel1` selected as request input
    DacCh1 = 8,
    ///9: Signal `DAC_Channel2` selected as request input
    DacCh2 = 9,
    ///10: Signal `I2C1_RX` selected as request input
    I2c1Rx = 10,
    ///11: Signal `I2C1_TX` selected as request input
    I2c1Tx = 11,
    ///12: Signal `I2C2_RX` selected as request input
    I2c2Rx = 12,
    ///13: Signal `I2C2_TX` selected as request input
    I2c2Tx = 13,
    ///14: Signal `LPUART1_RX` selected as request input
    Lpuart1Rx = 14,
    ///15: Signal `LPUART1_TX` selected as request input
    Lpuart1Tx = 15,
    ///16: Signal `SPI1_RX` selected as request input
    Spi1Rx = 16,
    ///17: Signal `SPI1_TX` selected as request input
    Spi1Tx = 17,
    ///18: Signal `SPI2_RX` selected as request input
    Spi2Rx = 18,
    ///19: Signal `SPI2_TX` selected as request input
    Spi2Tx = 19,
    ///20: Signal `TIM1_CH1` selected as request input
    Tim1Ch1 = 20,
    ///21: Signal `TIM1_CH2` selected as request input
    Tim1Ch2 = 21,
    ///22: Signal `TIM1_CH3` selected as request input
    Tim1Ch3 = 22,
    ///23: Signal `TIM1_CH4` selected as request input
    Tim1Ch4 = 23,
    ///24: Signal `TIM1_TRIG_COM` selected as request input
    Tim1TrigCom = 24,
    ///25: Signal `TIM1_UP` selected as request input
    Tim1Up = 25,
    ///26: Signal `TIM2_CH1` selected as request input
    Tim2Ch1 = 26,
    ///27: Signal `TIM2_CH2` selected as request input
    Tim2Ch2 = 27,
    ///28: Signal `TIM2_CH3` selected as request input
    Tim2Ch3 = 28,
    ///29: Signal `TIM2_CH4` selected as request input
    Tim2Ch4 = 29,
    ///30: Signal `TIM2_TRIG` selected as request input
    Tim2Trig = 30,
    ///31: Signal `TIM2_UP` selected as request input
    Tim2Up = 31,
    ///32: Signal `TIM3_CH1` selected as request input
    Tim3Ch1 = 32,
    ///33: Signal `TIM3_CH2` selected as request input
    Tim3Ch2 = 33,
    ///34: Signal `TIM3_CH3` selected as request input
    Tim3Ch3 = 34,
    ///35: Signal `TIM3_CH4` selected as request input
    Tim3Ch4 = 35,
    ///36: Signal `TIM3_TRIG` selected as request input
    Tim3Trig = 36,
    ///37: Signal `TIM3_UP` selected as request input
    Tim3Up = 37,
    ///38: Signal `TIM6_UP` selected as request input
    Tim6Up = 38,
    ///39: Signal `TIM7_UP` selected as request input
    Tim7Up = 39,
    ///40: Signal `TIM15_CH1` selected as request input
    Tim15Ch1 = 40,
    ///41: Signal `TIM15_CH2` selected as request input
    Tim15Ch2 = 41,
    ///42: Signal `TIM15_TRIG_COM` selected as request input
    Tim15TrigCom = 42,
    ///43: Signal `TIM15_UP` selected as request input
    Tim15Up = 43,
    ///44: Signal `TIM16_CH1` selected as request input
    Tim16Ch1 = 44,
    ///45: Signal `TIM16_COM` selected as request input
    Tim16Com = 45,
    ///46: Signal `TIM16_UP` selected as request input
    Tim16Up = 46,
    ///47: Signal `TIM17_CH1` selected as request input
    Tim17Ch1 = 47,
    ///48: Signal `TIM17_COM` selected as request input
    Tim17Com = 48,
    ///49: Signal `TIM17_UP` selected as request input
    Tim17Up = 49,
    ///50: Signal `USART1_RX` selected as request input
    Usart1Rx = 50,
    ///51: Signal `USART1_TX` selected as request input
    Usart1Tx = 51,
    ///52: Signal `USART2_RX` selected as request input
    Usart2Rx = 52,
    ///53: Signal `USART2_TX` selected as request input
    Usart2Tx = 53,
    ///54: Signal `USART3_RX` selected as request input
    Usart3Rx = 54,
    ///55: Signal `USART3_TX` selected as request input
    Usart3Tx = 55,
    ///56: Signal `USART4_RX` selected as request input
    Usart4Rx = 56,
    ///57: Signal `USART4_TX` selected as request input
    Usart4Tx = 57,
    ///58: Signal `UCPD1_RX` selected as request input
    Ucpd1Rx = 58,
    ///59: Signal `UCPD1_TX` selected as request input
    Ucpd1Tx = 59,
    ///60: Signal `UCPD2_RX` selected as request input
    Ucpd2Rx = 60,
    ///61: Signal `UCPD2_TX` selected as request input
    Ucpd2Tx = 61,
    ///62: Signal `I2C3_RX` selected as request input
    I2c3Rx = 62,
    ///63: Signal `I2C3_TX` selected as request input
    I2c3Tx = 63,
    ///64: Signal `LPUART2_RX` selected as request input
    Lpuart2Rx = 64,
    ///65: Signal `LPUART2_TX` selected as request input
    Lpuart2Tx = 65,
    ///66: Signal `SPI3_RX` selected as request input
    Spi3Rx = 66,
    ///67: Signal `SPI3_TX` selected as request input
    Spi3Tx = 67,
    ///68: Signal `TIM4_CH1` selected as request input
    Tim4Ch1 = 68,
    ///69: Signal `TIM4_CH2` selected as request input
    Tim4Ch2 = 69,
    ///70: Signal `TIM4_CH3` selected as request input
    Tim4Ch3 = 70,
    ///71: Signal `TIM4_CH4` selected as request input
    Tim4Ch4 = 71,
    ///72: Signal `TIM4_TRIG` selected as request input
    Tim4Trig = 72,
    ///73: Signal `TIM4_UP` selected as request input
    Tim4Up = 73,
    ///74: Signal `USART5_RX` selected as request input
    Usart5Rx = 74,
    ///75: Signal `USART5_TX` selected as request input
    Usart5Tx = 75,
    ///76: Signal `USART6_RX` selected as request input
    Usart6Rx = 76,
    ///77: Signal `USART6_TX` selected as request input
    Usart6Tx = 77,
}
impl From<DMAREQ_ID> for u8 {
    #[inline(always)]
    fn from(variant: DMAREQ_ID) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DMAREQ_ID {
    type Ux = u8;
}
impl crate::IsEnum for DMAREQ_ID {}
///Field `DMAREQ_ID` reader - DMA request identification Selects the input DMA request. See the DMAMUX table about assignments of multiplexer inputs to resources.
pub type DMAREQ_ID_R = crate::FieldReader<DMAREQ_ID>;
impl DMAREQ_ID_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<DMAREQ_ID> {
        match self.bits {
            0 => Some(DMAREQ_ID::None),
            1 => Some(DMAREQ_ID::DmamuxReqGen0),
            2 => Some(DMAREQ_ID::DmamuxReqGen1),
            3 => Some(DMAREQ_ID::DmamuxReqGen2),
            4 => Some(DMAREQ_ID::DmamuxReqGen3),
            5 => Some(DMAREQ_ID::Adc),
            6 => Some(DMAREQ_ID::AesIn),
            7 => Some(DMAREQ_ID::AesOut),
            8 => Some(DMAREQ_ID::DacCh1),
            9 => Some(DMAREQ_ID::DacCh2),
            10 => Some(DMAREQ_ID::I2c1Rx),
            11 => Some(DMAREQ_ID::I2c1Tx),
            12 => Some(DMAREQ_ID::I2c2Rx),
            13 => Some(DMAREQ_ID::I2c2Tx),
            14 => Some(DMAREQ_ID::Lpuart1Rx),
            15 => Some(DMAREQ_ID::Lpuart1Tx),
            16 => Some(DMAREQ_ID::Spi1Rx),
            17 => Some(DMAREQ_ID::Spi1Tx),
            18 => Some(DMAREQ_ID::Spi2Rx),
            19 => Some(DMAREQ_ID::Spi2Tx),
            20 => Some(DMAREQ_ID::Tim1Ch1),
            21 => Some(DMAREQ_ID::Tim1Ch2),
            22 => Some(DMAREQ_ID::Tim1Ch3),
            23 => Some(DMAREQ_ID::Tim1Ch4),
            24 => Some(DMAREQ_ID::Tim1TrigCom),
            25 => Some(DMAREQ_ID::Tim1Up),
            26 => Some(DMAREQ_ID::Tim2Ch1),
            27 => Some(DMAREQ_ID::Tim2Ch2),
            28 => Some(DMAREQ_ID::Tim2Ch3),
            29 => Some(DMAREQ_ID::Tim2Ch4),
            30 => Some(DMAREQ_ID::Tim2Trig),
            31 => Some(DMAREQ_ID::Tim2Up),
            32 => Some(DMAREQ_ID::Tim3Ch1),
            33 => Some(DMAREQ_ID::Tim3Ch2),
            34 => Some(DMAREQ_ID::Tim3Ch3),
            35 => Some(DMAREQ_ID::Tim3Ch4),
            36 => Some(DMAREQ_ID::Tim3Trig),
            37 => Some(DMAREQ_ID::Tim3Up),
            38 => Some(DMAREQ_ID::Tim6Up),
            39 => Some(DMAREQ_ID::Tim7Up),
            40 => Some(DMAREQ_ID::Tim15Ch1),
            41 => Some(DMAREQ_ID::Tim15Ch2),
            42 => Some(DMAREQ_ID::Tim15TrigCom),
            43 => Some(DMAREQ_ID::Tim15Up),
            44 => Some(DMAREQ_ID::Tim16Ch1),
            45 => Some(DMAREQ_ID::Tim16Com),
            46 => Some(DMAREQ_ID::Tim16Up),
            47 => Some(DMAREQ_ID::Tim17Ch1),
            48 => Some(DMAREQ_ID::Tim17Com),
            49 => Some(DMAREQ_ID::Tim17Up),
            50 => Some(DMAREQ_ID::Usart1Rx),
            51 => Some(DMAREQ_ID::Usart1Tx),
            52 => Some(DMAREQ_ID::Usart2Rx),
            53 => Some(DMAREQ_ID::Usart2Tx),
            54 => Some(DMAREQ_ID::Usart3Rx),
            55 => Some(DMAREQ_ID::Usart3Tx),
            56 => Some(DMAREQ_ID::Usart4Rx),
            57 => Some(DMAREQ_ID::Usart4Tx),
            58 => Some(DMAREQ_ID::Ucpd1Rx),
            59 => Some(DMAREQ_ID::Ucpd1Tx),
            60 => Some(DMAREQ_ID::Ucpd2Rx),
            61 => Some(DMAREQ_ID::Ucpd2Tx),
            62 => Some(DMAREQ_ID::I2c3Rx),
            63 => Some(DMAREQ_ID::I2c3Tx),
            64 => Some(DMAREQ_ID::Lpuart2Rx),
            65 => Some(DMAREQ_ID::Lpuart2Tx),
            66 => Some(DMAREQ_ID::Spi3Rx),
            67 => Some(DMAREQ_ID::Spi3Tx),
            68 => Some(DMAREQ_ID::Tim4Ch1),
            69 => Some(DMAREQ_ID::Tim4Ch2),
            70 => Some(DMAREQ_ID::Tim4Ch3),
            71 => Some(DMAREQ_ID::Tim4Ch4),
            72 => Some(DMAREQ_ID::Tim4Trig),
            73 => Some(DMAREQ_ID::Tim4Up),
            74 => Some(DMAREQ_ID::Usart5Rx),
            75 => Some(DMAREQ_ID::Usart5Tx),
            76 => Some(DMAREQ_ID::Usart6Rx),
            77 => Some(DMAREQ_ID::Usart6Tx),
            _ => None,
        }
    }
    ///No signal selected as request input
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == DMAREQ_ID::None
    }
    ///Signal `dmamux_req_gen0` selected as request input
    #[inline(always)]
    pub fn is_dmamux_req_gen0(&self) -> bool {
        *self == DMAREQ_ID::DmamuxReqGen0
    }
    ///Signal `dmamux_req_gen1` selected as request input
    #[inline(always)]
    pub fn is_dmamux_req_gen1(&self) -> bool {
        *self == DMAREQ_ID::DmamuxReqGen1
    }
    ///Signal `dmamux_req_gen2` selected as request input
    #[inline(always)]
    pub fn is_dmamux_req_gen2(&self) -> bool {
        *self == DMAREQ_ID::DmamuxReqGen2
    }
    ///Signal `dmamux_req_gen3` selected as request input
    #[inline(always)]
    pub fn is_dmamux_req_gen3(&self) -> bool {
        *self == DMAREQ_ID::DmamuxReqGen3
    }
    ///Signal `ADC` selected as request input
    #[inline(always)]
    pub fn is_adc(&self) -> bool {
        *self == DMAREQ_ID::Adc
    }
    ///Signal `AES_IN` selected as request input
    #[inline(always)]
    pub fn is_aes_in(&self) -> bool {
        *self == DMAREQ_ID::AesIn
    }
    ///Signal `AES_OUT` selected as request input
    #[inline(always)]
    pub fn is_aes_out(&self) -> bool {
        *self == DMAREQ_ID::AesOut
    }
    ///Signal `DAC_Channel1` selected as request input
    #[inline(always)]
    pub fn is_dac_ch1(&self) -> bool {
        *self == DMAREQ_ID::DacCh1
    }
    ///Signal `DAC_Channel2` selected as request input
    #[inline(always)]
    pub fn is_dac_ch2(&self) -> bool {
        *self == DMAREQ_ID::DacCh2
    }
    ///Signal `I2C1_RX` selected as request input
    #[inline(always)]
    pub fn is_i2c1_rx(&self) -> bool {
        *self == DMAREQ_ID::I2c1Rx
    }
    ///Signal `I2C1_TX` selected as request input
    #[inline(always)]
    pub fn is_i2c1_tx(&self) -> bool {
        *self == DMAREQ_ID::I2c1Tx
    }
    ///Signal `I2C2_RX` selected as request input
    #[inline(always)]
    pub fn is_i2c2_rx(&self) -> bool {
        *self == DMAREQ_ID::I2c2Rx
    }
    ///Signal `I2C2_TX` selected as request input
    #[inline(always)]
    pub fn is_i2c2_tx(&self) -> bool {
        *self == DMAREQ_ID::I2c2Tx
    }
    ///Signal `LPUART1_RX` selected as request input
    #[inline(always)]
    pub fn is_lpuart1_rx(&self) -> bool {
        *self == DMAREQ_ID::Lpuart1Rx
    }
    ///Signal `LPUART1_TX` selected as request input
    #[inline(always)]
    pub fn is_lpuart1_tx(&self) -> bool {
        *self == DMAREQ_ID::Lpuart1Tx
    }
    ///Signal `SPI1_RX` selected as request input
    #[inline(always)]
    pub fn is_spi1_rx(&self) -> bool {
        *self == DMAREQ_ID::Spi1Rx
    }
    ///Signal `SPI1_TX` selected as request input
    #[inline(always)]
    pub fn is_spi1_tx(&self) -> bool {
        *self == DMAREQ_ID::Spi1Tx
    }
    ///Signal `SPI2_RX` selected as request input
    #[inline(always)]
    pub fn is_spi2_rx(&self) -> bool {
        *self == DMAREQ_ID::Spi2Rx
    }
    ///Signal `SPI2_TX` selected as request input
    #[inline(always)]
    pub fn is_spi2_tx(&self) -> bool {
        *self == DMAREQ_ID::Spi2Tx
    }
    ///Signal `TIM1_CH1` selected as request input
    #[inline(always)]
    pub fn is_tim1_ch1(&self) -> bool {
        *self == DMAREQ_ID::Tim1Ch1
    }
    ///Signal `TIM1_CH2` selected as request input
    #[inline(always)]
    pub fn is_tim1_ch2(&self) -> bool {
        *self == DMAREQ_ID::Tim1Ch2
    }
    ///Signal `TIM1_CH3` selected as request input
    #[inline(always)]
    pub fn is_tim1_ch3(&self) -> bool {
        *self == DMAREQ_ID::Tim1Ch3
    }
    ///Signal `TIM1_CH4` selected as request input
    #[inline(always)]
    pub fn is_tim1_ch4(&self) -> bool {
        *self == DMAREQ_ID::Tim1Ch4
    }
    ///Signal `TIM1_TRIG_COM` selected as request input
    #[inline(always)]
    pub fn is_tim1_trig_com(&self) -> bool {
        *self == DMAREQ_ID::Tim1TrigCom
    }
    ///Signal `TIM1_UP` selected as request input
    #[inline(always)]
    pub fn is_tim1_up(&self) -> bool {
        *self == DMAREQ_ID::Tim1Up
    }
    ///Signal `TIM2_CH1` selected as request input
    #[inline(always)]
    pub fn is_tim2_ch1(&self) -> bool {
        *self == DMAREQ_ID::Tim2Ch1
    }
    ///Signal `TIM2_CH2` selected as request input
    #[inline(always)]
    pub fn is_tim2_ch2(&self) -> bool {
        *self == DMAREQ_ID::Tim2Ch2
    }
    ///Signal `TIM2_CH3` selected as request input
    #[inline(always)]
    pub fn is_tim2_ch3(&self) -> bool {
        *self == DMAREQ_ID::Tim2Ch3
    }
    ///Signal `TIM2_CH4` selected as request input
    #[inline(always)]
    pub fn is_tim2_ch4(&self) -> bool {
        *self == DMAREQ_ID::Tim2Ch4
    }
    ///Signal `TIM2_TRIG` selected as request input
    #[inline(always)]
    pub fn is_tim2_trig(&self) -> bool {
        *self == DMAREQ_ID::Tim2Trig
    }
    ///Signal `TIM2_UP` selected as request input
    #[inline(always)]
    pub fn is_tim2_up(&self) -> bool {
        *self == DMAREQ_ID::Tim2Up
    }
    ///Signal `TIM3_CH1` selected as request input
    #[inline(always)]
    pub fn is_tim3_ch1(&self) -> bool {
        *self == DMAREQ_ID::Tim3Ch1
    }
    ///Signal `TIM3_CH2` selected as request input
    #[inline(always)]
    pub fn is_tim3_ch2(&self) -> bool {
        *self == DMAREQ_ID::Tim3Ch2
    }
    ///Signal `TIM3_CH3` selected as request input
    #[inline(always)]
    pub fn is_tim3_ch3(&self) -> bool {
        *self == DMAREQ_ID::Tim3Ch3
    }
    ///Signal `TIM3_CH4` selected as request input
    #[inline(always)]
    pub fn is_tim3_ch4(&self) -> bool {
        *self == DMAREQ_ID::Tim3Ch4
    }
    ///Signal `TIM3_TRIG` selected as request input
    #[inline(always)]
    pub fn is_tim3_trig(&self) -> bool {
        *self == DMAREQ_ID::Tim3Trig
    }
    ///Signal `TIM3_UP` selected as request input
    #[inline(always)]
    pub fn is_tim3_up(&self) -> bool {
        *self == DMAREQ_ID::Tim3Up
    }
    ///Signal `TIM6_UP` selected as request input
    #[inline(always)]
    pub fn is_tim6_up(&self) -> bool {
        *self == DMAREQ_ID::Tim6Up
    }
    ///Signal `TIM7_UP` selected as request input
    #[inline(always)]
    pub fn is_tim7_up(&self) -> bool {
        *self == DMAREQ_ID::Tim7Up
    }
    ///Signal `TIM15_CH1` selected as request input
    #[inline(always)]
    pub fn is_tim15_ch1(&self) -> bool {
        *self == DMAREQ_ID::Tim15Ch1
    }
    ///Signal `TIM15_CH2` selected as request input
    #[inline(always)]
    pub fn is_tim15_ch2(&self) -> bool {
        *self == DMAREQ_ID::Tim15Ch2
    }
    ///Signal `TIM15_TRIG_COM` selected as request input
    #[inline(always)]
    pub fn is_tim15_trig_com(&self) -> bool {
        *self == DMAREQ_ID::Tim15TrigCom
    }
    ///Signal `TIM15_UP` selected as request input
    #[inline(always)]
    pub fn is_tim15_up(&self) -> bool {
        *self == DMAREQ_ID::Tim15Up
    }
    ///Signal `TIM16_CH1` selected as request input
    #[inline(always)]
    pub fn is_tim16_ch1(&self) -> bool {
        *self == DMAREQ_ID::Tim16Ch1
    }
    ///Signal `TIM16_COM` selected as request input
    #[inline(always)]
    pub fn is_tim16_com(&self) -> bool {
        *self == DMAREQ_ID::Tim16Com
    }
    ///Signal `TIM16_UP` selected as request input
    #[inline(always)]
    pub fn is_tim16_up(&self) -> bool {
        *self == DMAREQ_ID::Tim16Up
    }
    ///Signal `TIM17_CH1` selected as request input
    #[inline(always)]
    pub fn is_tim17_ch1(&self) -> bool {
        *self == DMAREQ_ID::Tim17Ch1
    }
    ///Signal `TIM17_COM` selected as request input
    #[inline(always)]
    pub fn is_tim17_com(&self) -> bool {
        *self == DMAREQ_ID::Tim17Com
    }
    ///Signal `TIM17_UP` selected as request input
    #[inline(always)]
    pub fn is_tim17_up(&self) -> bool {
        *self == DMAREQ_ID::Tim17Up
    }
    ///Signal `USART1_RX` selected as request input
    #[inline(always)]
    pub fn is_usart1_rx(&self) -> bool {
        *self == DMAREQ_ID::Usart1Rx
    }
    ///Signal `USART1_TX` selected as request input
    #[inline(always)]
    pub fn is_usart1_tx(&self) -> bool {
        *self == DMAREQ_ID::Usart1Tx
    }
    ///Signal `USART2_RX` selected as request input
    #[inline(always)]
    pub fn is_usart2_rx(&self) -> bool {
        *self == DMAREQ_ID::Usart2Rx
    }
    ///Signal `USART2_TX` selected as request input
    #[inline(always)]
    pub fn is_usart2_tx(&self) -> bool {
        *self == DMAREQ_ID::Usart2Tx
    }
    ///Signal `USART3_RX` selected as request input
    #[inline(always)]
    pub fn is_usart3_rx(&self) -> bool {
        *self == DMAREQ_ID::Usart3Rx
    }
    ///Signal `USART3_TX` selected as request input
    #[inline(always)]
    pub fn is_usart3_tx(&self) -> bool {
        *self == DMAREQ_ID::Usart3Tx
    }
    ///Signal `USART4_RX` selected as request input
    #[inline(always)]
    pub fn is_usart4_rx(&self) -> bool {
        *self == DMAREQ_ID::Usart4Rx
    }
    ///Signal `USART4_TX` selected as request input
    #[inline(always)]
    pub fn is_usart4_tx(&self) -> bool {
        *self == DMAREQ_ID::Usart4Tx
    }
    ///Signal `UCPD1_RX` selected as request input
    #[inline(always)]
    pub fn is_ucpd1_rx(&self) -> bool {
        *self == DMAREQ_ID::Ucpd1Rx
    }
    ///Signal `UCPD1_TX` selected as request input
    #[inline(always)]
    pub fn is_ucpd1_tx(&self) -> bool {
        *self == DMAREQ_ID::Ucpd1Tx
    }
    ///Signal `UCPD2_RX` selected as request input
    #[inline(always)]
    pub fn is_ucpd2_rx(&self) -> bool {
        *self == DMAREQ_ID::Ucpd2Rx
    }
    ///Signal `UCPD2_TX` selected as request input
    #[inline(always)]
    pub fn is_ucpd2_tx(&self) -> bool {
        *self == DMAREQ_ID::Ucpd2Tx
    }
    ///Signal `I2C3_RX` selected as request input
    #[inline(always)]
    pub fn is_i2c3_rx(&self) -> bool {
        *self == DMAREQ_ID::I2c3Rx
    }
    ///Signal `I2C3_TX` selected as request input
    #[inline(always)]
    pub fn is_i2c3_tx(&self) -> bool {
        *self == DMAREQ_ID::I2c3Tx
    }
    ///Signal `LPUART2_RX` selected as request input
    #[inline(always)]
    pub fn is_lpuart2_rx(&self) -> bool {
        *self == DMAREQ_ID::Lpuart2Rx
    }
    ///Signal `LPUART2_TX` selected as request input
    #[inline(always)]
    pub fn is_lpuart2_tx(&self) -> bool {
        *self == DMAREQ_ID::Lpuart2Tx
    }
    ///Signal `SPI3_RX` selected as request input
    #[inline(always)]
    pub fn is_spi3_rx(&self) -> bool {
        *self == DMAREQ_ID::Spi3Rx
    }
    ///Signal `SPI3_TX` selected as request input
    #[inline(always)]
    pub fn is_spi3_tx(&self) -> bool {
        *self == DMAREQ_ID::Spi3Tx
    }
    ///Signal `TIM4_CH1` selected as request input
    #[inline(always)]
    pub fn is_tim4_ch1(&self) -> bool {
        *self == DMAREQ_ID::Tim4Ch1
    }
    ///Signal `TIM4_CH2` selected as request input
    #[inline(always)]
    pub fn is_tim4_ch2(&self) -> bool {
        *self == DMAREQ_ID::Tim4Ch2
    }
    ///Signal `TIM4_CH3` selected as request input
    #[inline(always)]
    pub fn is_tim4_ch3(&self) -> bool {
        *self == DMAREQ_ID::Tim4Ch3
    }
    ///Signal `TIM4_CH4` selected as request input
    #[inline(always)]
    pub fn is_tim4_ch4(&self) -> bool {
        *self == DMAREQ_ID::Tim4Ch4
    }
    ///Signal `TIM4_TRIG` selected as request input
    #[inline(always)]
    pub fn is_tim4_trig(&self) -> bool {
        *self == DMAREQ_ID::Tim4Trig
    }
    ///Signal `TIM4_UP` selected as request input
    #[inline(always)]
    pub fn is_tim4_up(&self) -> bool {
        *self == DMAREQ_ID::Tim4Up
    }
    ///Signal `USART5_RX` selected as request input
    #[inline(always)]
    pub fn is_usart5_rx(&self) -> bool {
        *self == DMAREQ_ID::Usart5Rx
    }
    ///Signal `USART5_TX` selected as request input
    #[inline(always)]
    pub fn is_usart5_tx(&self) -> bool {
        *self == DMAREQ_ID::Usart5Tx
    }
    ///Signal `USART6_RX` selected as request input
    #[inline(always)]
    pub fn is_usart6_rx(&self) -> bool {
        *self == DMAREQ_ID::Usart6Rx
    }
    ///Signal `USART6_TX` selected as request input
    #[inline(always)]
    pub fn is_usart6_tx(&self) -> bool {
        *self == DMAREQ_ID::Usart6Tx
    }
}
///Field `DMAREQ_ID` writer - DMA request identification Selects the input DMA request. See the DMAMUX table about assignments of multiplexer inputs to resources.
pub type DMAREQ_ID_W<'a, REG> = crate::FieldWriter<'a, REG, 7, DMAREQ_ID>;
impl<'a, REG> DMAREQ_ID_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///No signal selected as request input
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::None)
    }
    ///Signal `dmamux_req_gen0` selected as request input
    #[inline(always)]
    pub fn dmamux_req_gen0(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::DmamuxReqGen0)
    }
    ///Signal `dmamux_req_gen1` selected as request input
    #[inline(always)]
    pub fn dmamux_req_gen1(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::DmamuxReqGen1)
    }
    ///Signal `dmamux_req_gen2` selected as request input
    #[inline(always)]
    pub fn dmamux_req_gen2(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::DmamuxReqGen2)
    }
    ///Signal `dmamux_req_gen3` selected as request input
    #[inline(always)]
    pub fn dmamux_req_gen3(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::DmamuxReqGen3)
    }
    ///Signal `ADC` selected as request input
    #[inline(always)]
    pub fn adc(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Adc)
    }
    ///Signal `AES_IN` selected as request input
    #[inline(always)]
    pub fn aes_in(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::AesIn)
    }
    ///Signal `AES_OUT` selected as request input
    #[inline(always)]
    pub fn aes_out(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::AesOut)
    }
    ///Signal `DAC_Channel1` selected as request input
    #[inline(always)]
    pub fn dac_ch1(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::DacCh1)
    }
    ///Signal `DAC_Channel2` selected as request input
    #[inline(always)]
    pub fn dac_ch2(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::DacCh2)
    }
    ///Signal `I2C1_RX` selected as request input
    #[inline(always)]
    pub fn i2c1_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::I2c1Rx)
    }
    ///Signal `I2C1_TX` selected as request input
    #[inline(always)]
    pub fn i2c1_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::I2c1Tx)
    }
    ///Signal `I2C2_RX` selected as request input
    #[inline(always)]
    pub fn i2c2_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::I2c2Rx)
    }
    ///Signal `I2C2_TX` selected as request input
    #[inline(always)]
    pub fn i2c2_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::I2c2Tx)
    }
    ///Signal `LPUART1_RX` selected as request input
    #[inline(always)]
    pub fn lpuart1_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Lpuart1Rx)
    }
    ///Signal `LPUART1_TX` selected as request input
    #[inline(always)]
    pub fn lpuart1_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Lpuart1Tx)
    }
    ///Signal `SPI1_RX` selected as request input
    #[inline(always)]
    pub fn spi1_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Spi1Rx)
    }
    ///Signal `SPI1_TX` selected as request input
    #[inline(always)]
    pub fn spi1_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Spi1Tx)
    }
    ///Signal `SPI2_RX` selected as request input
    #[inline(always)]
    pub fn spi2_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Spi2Rx)
    }
    ///Signal `SPI2_TX` selected as request input
    #[inline(always)]
    pub fn spi2_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Spi2Tx)
    }
    ///Signal `TIM1_CH1` selected as request input
    #[inline(always)]
    pub fn tim1_ch1(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim1Ch1)
    }
    ///Signal `TIM1_CH2` selected as request input
    #[inline(always)]
    pub fn tim1_ch2(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim1Ch2)
    }
    ///Signal `TIM1_CH3` selected as request input
    #[inline(always)]
    pub fn tim1_ch3(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim1Ch3)
    }
    ///Signal `TIM1_CH4` selected as request input
    #[inline(always)]
    pub fn tim1_ch4(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim1Ch4)
    }
    ///Signal `TIM1_TRIG_COM` selected as request input
    #[inline(always)]
    pub fn tim1_trig_com(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim1TrigCom)
    }
    ///Signal `TIM1_UP` selected as request input
    #[inline(always)]
    pub fn tim1_up(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim1Up)
    }
    ///Signal `TIM2_CH1` selected as request input
    #[inline(always)]
    pub fn tim2_ch1(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim2Ch1)
    }
    ///Signal `TIM2_CH2` selected as request input
    #[inline(always)]
    pub fn tim2_ch2(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim2Ch2)
    }
    ///Signal `TIM2_CH3` selected as request input
    #[inline(always)]
    pub fn tim2_ch3(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim2Ch3)
    }
    ///Signal `TIM2_CH4` selected as request input
    #[inline(always)]
    pub fn tim2_ch4(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim2Ch4)
    }
    ///Signal `TIM2_TRIG` selected as request input
    #[inline(always)]
    pub fn tim2_trig(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim2Trig)
    }
    ///Signal `TIM2_UP` selected as request input
    #[inline(always)]
    pub fn tim2_up(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim2Up)
    }
    ///Signal `TIM3_CH1` selected as request input
    #[inline(always)]
    pub fn tim3_ch1(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim3Ch1)
    }
    ///Signal `TIM3_CH2` selected as request input
    #[inline(always)]
    pub fn tim3_ch2(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim3Ch2)
    }
    ///Signal `TIM3_CH3` selected as request input
    #[inline(always)]
    pub fn tim3_ch3(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim3Ch3)
    }
    ///Signal `TIM3_CH4` selected as request input
    #[inline(always)]
    pub fn tim3_ch4(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim3Ch4)
    }
    ///Signal `TIM3_TRIG` selected as request input
    #[inline(always)]
    pub fn tim3_trig(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim3Trig)
    }
    ///Signal `TIM3_UP` selected as request input
    #[inline(always)]
    pub fn tim3_up(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim3Up)
    }
    ///Signal `TIM6_UP` selected as request input
    #[inline(always)]
    pub fn tim6_up(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim6Up)
    }
    ///Signal `TIM7_UP` selected as request input
    #[inline(always)]
    pub fn tim7_up(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim7Up)
    }
    ///Signal `TIM15_CH1` selected as request input
    #[inline(always)]
    pub fn tim15_ch1(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim15Ch1)
    }
    ///Signal `TIM15_CH2` selected as request input
    #[inline(always)]
    pub fn tim15_ch2(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim15Ch2)
    }
    ///Signal `TIM15_TRIG_COM` selected as request input
    #[inline(always)]
    pub fn tim15_trig_com(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim15TrigCom)
    }
    ///Signal `TIM15_UP` selected as request input
    #[inline(always)]
    pub fn tim15_up(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim15Up)
    }
    ///Signal `TIM16_CH1` selected as request input
    #[inline(always)]
    pub fn tim16_ch1(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim16Ch1)
    }
    ///Signal `TIM16_COM` selected as request input
    #[inline(always)]
    pub fn tim16_com(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim16Com)
    }
    ///Signal `TIM16_UP` selected as request input
    #[inline(always)]
    pub fn tim16_up(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim16Up)
    }
    ///Signal `TIM17_CH1` selected as request input
    #[inline(always)]
    pub fn tim17_ch1(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim17Ch1)
    }
    ///Signal `TIM17_COM` selected as request input
    #[inline(always)]
    pub fn tim17_com(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim17Com)
    }
    ///Signal `TIM17_UP` selected as request input
    #[inline(always)]
    pub fn tim17_up(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim17Up)
    }
    ///Signal `USART1_RX` selected as request input
    #[inline(always)]
    pub fn usart1_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart1Rx)
    }
    ///Signal `USART1_TX` selected as request input
    #[inline(always)]
    pub fn usart1_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart1Tx)
    }
    ///Signal `USART2_RX` selected as request input
    #[inline(always)]
    pub fn usart2_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart2Rx)
    }
    ///Signal `USART2_TX` selected as request input
    #[inline(always)]
    pub fn usart2_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart2Tx)
    }
    ///Signal `USART3_RX` selected as request input
    #[inline(always)]
    pub fn usart3_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart3Rx)
    }
    ///Signal `USART3_TX` selected as request input
    #[inline(always)]
    pub fn usart3_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart3Tx)
    }
    ///Signal `USART4_RX` selected as request input
    #[inline(always)]
    pub fn usart4_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart4Rx)
    }
    ///Signal `USART4_TX` selected as request input
    #[inline(always)]
    pub fn usart4_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart4Tx)
    }
    ///Signal `UCPD1_RX` selected as request input
    #[inline(always)]
    pub fn ucpd1_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Ucpd1Rx)
    }
    ///Signal `UCPD1_TX` selected as request input
    #[inline(always)]
    pub fn ucpd1_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Ucpd1Tx)
    }
    ///Signal `UCPD2_RX` selected as request input
    #[inline(always)]
    pub fn ucpd2_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Ucpd2Rx)
    }
    ///Signal `UCPD2_TX` selected as request input
    #[inline(always)]
    pub fn ucpd2_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Ucpd2Tx)
    }
    ///Signal `I2C3_RX` selected as request input
    #[inline(always)]
    pub fn i2c3_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::I2c3Rx)
    }
    ///Signal `I2C3_TX` selected as request input
    #[inline(always)]
    pub fn i2c3_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::I2c3Tx)
    }
    ///Signal `LPUART2_RX` selected as request input
    #[inline(always)]
    pub fn lpuart2_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Lpuart2Rx)
    }
    ///Signal `LPUART2_TX` selected as request input
    #[inline(always)]
    pub fn lpuart2_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Lpuart2Tx)
    }
    ///Signal `SPI3_RX` selected as request input
    #[inline(always)]
    pub fn spi3_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Spi3Rx)
    }
    ///Signal `SPI3_TX` selected as request input
    #[inline(always)]
    pub fn spi3_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Spi3Tx)
    }
    ///Signal `TIM4_CH1` selected as request input
    #[inline(always)]
    pub fn tim4_ch1(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim4Ch1)
    }
    ///Signal `TIM4_CH2` selected as request input
    #[inline(always)]
    pub fn tim4_ch2(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim4Ch2)
    }
    ///Signal `TIM4_CH3` selected as request input
    #[inline(always)]
    pub fn tim4_ch3(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim4Ch3)
    }
    ///Signal `TIM4_CH4` selected as request input
    #[inline(always)]
    pub fn tim4_ch4(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim4Ch4)
    }
    ///Signal `TIM4_TRIG` selected as request input
    #[inline(always)]
    pub fn tim4_trig(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim4Trig)
    }
    ///Signal `TIM4_UP` selected as request input
    #[inline(always)]
    pub fn tim4_up(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Tim4Up)
    }
    ///Signal `USART5_RX` selected as request input
    #[inline(always)]
    pub fn usart5_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart5Rx)
    }
    ///Signal `USART5_TX` selected as request input
    #[inline(always)]
    pub fn usart5_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart5Tx)
    }
    ///Signal `USART6_RX` selected as request input
    #[inline(always)]
    pub fn usart6_rx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart6Rx)
    }
    ///Signal `USART6_TX` selected as request input
    #[inline(always)]
    pub fn usart6_tx(self) -> &'a mut crate::W<REG> {
        self.variant(DMAREQ_ID::Usart6Tx)
    }
}
/**Synchronization overrun interrupt enable

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SOIE {
    ///0: Synchronization overrun interrupt disabled
    Disabled = 0,
    ///1: Synchronization overrun interrupt enabled
    Enabled = 1,
}
impl From<SOIE> for bool {
    #[inline(always)]
    fn from(variant: SOIE) -> Self {
        variant as u8 != 0
    }
}
///Field `SOIE` reader - Synchronization overrun interrupt enable
pub type SOIE_R = crate::BitReader<SOIE>;
impl SOIE_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> SOIE {
        match self.bits {
            false => SOIE::Disabled,
            true => SOIE::Enabled,
        }
    }
    ///Synchronization overrun interrupt disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == SOIE::Disabled
    }
    ///Synchronization overrun interrupt enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == SOIE::Enabled
    }
}
///Field `SOIE` writer - Synchronization overrun interrupt enable
pub type SOIE_W<'a, REG> = crate::BitWriter<'a, REG, SOIE>;
impl<'a, REG> SOIE_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Synchronization overrun interrupt disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(SOIE::Disabled)
    }
    ///Synchronization overrun interrupt enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(SOIE::Enabled)
    }
}
/**Event generation enable

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EGE {
    ///0: Event generation disabled
    Disabled = 0,
    ///1: Event generation enabled
    Enabled = 1,
}
impl From<EGE> for bool {
    #[inline(always)]
    fn from(variant: EGE) -> Self {
        variant as u8 != 0
    }
}
///Field `EGE` reader - Event generation enable
pub type EGE_R = crate::BitReader<EGE>;
impl EGE_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> EGE {
        match self.bits {
            false => EGE::Disabled,
            true => EGE::Enabled,
        }
    }
    ///Event generation disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == EGE::Disabled
    }
    ///Event generation enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == EGE::Enabled
    }
}
///Field `EGE` writer - Event generation enable
pub type EGE_W<'a, REG> = crate::BitWriter<'a, REG, EGE>;
impl<'a, REG> EGE_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Event generation disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(EGE::Disabled)
    }
    ///Event generation enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(EGE::Enabled)
    }
}
/**Synchronization enable

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SE {
    ///0: Synchronization disabled
    Disabled = 0,
    ///1: Synchronization enabled
    Enabled = 1,
}
impl From<SE> for bool {
    #[inline(always)]
    fn from(variant: SE) -> Self {
        variant as u8 != 0
    }
}
///Field `SE` reader - Synchronization enable
pub type SE_R = crate::BitReader<SE>;
impl SE_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> SE {
        match self.bits {
            false => SE::Disabled,
            true => SE::Enabled,
        }
    }
    ///Synchronization disabled
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == SE::Disabled
    }
    ///Synchronization enabled
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == SE::Enabled
    }
}
///Field `SE` writer - Synchronization enable
pub type SE_W<'a, REG> = crate::BitWriter<'a, REG, SE>;
impl<'a, REG> SE_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Synchronization disabled
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(SE::Disabled)
    }
    ///Synchronization enabled
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(SE::Enabled)
    }
}
/**Synchronization polarity Defines the edge polarity of the selected synchronization input:

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SPOL {
    ///0: No event, i.e. no synchronization nor detection
    NoEdge = 0,
    ///1: Rising edge
    RisingEdge = 1,
    ///2: Falling edge
    FallingEdge = 2,
    ///3: Rising and falling edges
    BothEdges = 3,
}
impl From<SPOL> for u8 {
    #[inline(always)]
    fn from(variant: SPOL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SPOL {
    type Ux = u8;
}
impl crate::IsEnum for SPOL {}
///Field `SPOL` reader - Synchronization polarity Defines the edge polarity of the selected synchronization input:
pub type SPOL_R = crate::FieldReader<SPOL>;
impl SPOL_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> SPOL {
        match self.bits {
            0 => SPOL::NoEdge,
            1 => SPOL::RisingEdge,
            2 => SPOL::FallingEdge,
            3 => SPOL::BothEdges,
            _ => unreachable!(),
        }
    }
    ///No event, i.e. no synchronization nor detection
    #[inline(always)]
    pub fn is_no_edge(&self) -> bool {
        *self == SPOL::NoEdge
    }
    ///Rising edge
    #[inline(always)]
    pub fn is_rising_edge(&self) -> bool {
        *self == SPOL::RisingEdge
    }
    ///Falling edge
    #[inline(always)]
    pub fn is_falling_edge(&self) -> bool {
        *self == SPOL::FallingEdge
    }
    ///Rising and falling edges
    #[inline(always)]
    pub fn is_both_edges(&self) -> bool {
        *self == SPOL::BothEdges
    }
}
///Field `SPOL` writer - Synchronization polarity Defines the edge polarity of the selected synchronization input:
pub type SPOL_W<'a, REG> = crate::FieldWriter<'a, REG, 2, SPOL, crate::Safe>;
impl<'a, REG> SPOL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///No event, i.e. no synchronization nor detection
    #[inline(always)]
    pub fn no_edge(self) -> &'a mut crate::W<REG> {
        self.variant(SPOL::NoEdge)
    }
    ///Rising edge
    #[inline(always)]
    pub fn rising_edge(self) -> &'a mut crate::W<REG> {
        self.variant(SPOL::RisingEdge)
    }
    ///Falling edge
    #[inline(always)]
    pub fn falling_edge(self) -> &'a mut crate::W<REG> {
        self.variant(SPOL::FallingEdge)
    }
    ///Rising and falling edges
    #[inline(always)]
    pub fn both_edges(self) -> &'a mut crate::W<REG> {
        self.variant(SPOL::BothEdges)
    }
}
///Field `NBREQ` reader - Number of DMA requests minus 1 to forward Defines the number of DMA requests to forward to the DMA controller after a synchronization event, and/or the number of DMA requests before an output event is generated. This field shall only be written when both SE and EGE bits are low.
pub type NBREQ_R = crate::FieldReader;
///Field `NBREQ` writer - Number of DMA requests minus 1 to forward Defines the number of DMA requests to forward to the DMA controller after a synchronization event, and/or the number of DMA requests before an output event is generated. This field shall only be written when both SE and EGE bits are low.
pub type NBREQ_W<'a, REG> = crate::FieldWriter<'a, REG, 5, u8, crate::Safe>;
/**Synchronization identification Selects the synchronization input (see inputs to resources STM32G0).

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SYNC_ID {
    ///0: Signal `EXTI0` selected as synchronization input
    Exti0 = 0,
    ///1: Signal `EXTI1` selected as synchronization input
    Exti1 = 1,
    ///2: Signal `EXTI2` selected as synchronization input
    Exti2 = 2,
    ///3: Signal `EXTI3` selected as synchronization input
    Exti3 = 3,
    ///4: Signal `EXTI4` selected as synchronization input
    Exti4 = 4,
    ///5: Signal `EXTI5` selected as synchronization input
    Exti5 = 5,
    ///6: Signal `EXTI6` selected as synchronization input
    Exti6 = 6,
    ///7: Signal `EXTI7` selected as synchronization input
    Exti7 = 7,
    ///8: Signal `EXTI8` selected as synchronization input
    Exti8 = 8,
    ///9: Signal `EXTI9` selected as synchronization input
    Exti9 = 9,
    ///10: Signal `EXTI10` selected as synchronization input
    Exti10 = 10,
    ///11: Signal `EXTI11` selected as synchronization input
    Exti11 = 11,
    ///12: Signal `EXTI12` selected as synchronization input
    Exti12 = 12,
    ///13: Signal `EXTI13` selected as synchronization input
    Exti13 = 13,
    ///14: Signal `EXTI14` selected as synchronization input
    Exti14 = 14,
    ///15: Signal `EXTI15` selected as synchronization input
    Exti15 = 15,
    ///16: Signal `dmamux_evt0` selected as synchronization input
    DmamuxEvt0 = 16,
    ///17: Signal `dmamux_evt1` selected as synchronization input
    DmamuxEvt1 = 17,
    ///18: Signal `dmamux_evt2` selected as synchronization input
    DmamuxEvt2 = 18,
    ///19: Signal `dmamux_evt3` selected as synchronization input
    DmamuxEvt3 = 19,
    ///20: Signal `LPTIM1_OUT` selected as synchronization input
    Lptim1Out = 20,
    ///21: Signal `LPTIM2_OUT` selected as synchronization input
    Lptim2Out = 21,
    ///22: Signal `TIM14_OC` selected as synchronization input
    Tim14Oc = 22,
}
impl From<SYNC_ID> for u8 {
    #[inline(always)]
    fn from(variant: SYNC_ID) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SYNC_ID {
    type Ux = u8;
}
impl crate::IsEnum for SYNC_ID {}
///Field `SYNC_ID` reader - Synchronization identification Selects the synchronization input (see inputs to resources STM32G0).
pub type SYNC_ID_R = crate::FieldReader<SYNC_ID>;
impl SYNC_ID_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<SYNC_ID> {
        match self.bits {
            0 => Some(SYNC_ID::Exti0),
            1 => Some(SYNC_ID::Exti1),
            2 => Some(SYNC_ID::Exti2),
            3 => Some(SYNC_ID::Exti3),
            4 => Some(SYNC_ID::Exti4),
            5 => Some(SYNC_ID::Exti5),
            6 => Some(SYNC_ID::Exti6),
            7 => Some(SYNC_ID::Exti7),
            8 => Some(SYNC_ID::Exti8),
            9 => Some(SYNC_ID::Exti9),
            10 => Some(SYNC_ID::Exti10),
            11 => Some(SYNC_ID::Exti11),
            12 => Some(SYNC_ID::Exti12),
            13 => Some(SYNC_ID::Exti13),
            14 => Some(SYNC_ID::Exti14),
            15 => Some(SYNC_ID::Exti15),
            16 => Some(SYNC_ID::DmamuxEvt0),
            17 => Some(SYNC_ID::DmamuxEvt1),
            18 => Some(SYNC_ID::DmamuxEvt2),
            19 => Some(SYNC_ID::DmamuxEvt3),
            20 => Some(SYNC_ID::Lptim1Out),
            21 => Some(SYNC_ID::Lptim2Out),
            22 => Some(SYNC_ID::Tim14Oc),
            _ => None,
        }
    }
    ///Signal `EXTI0` selected as synchronization input
    #[inline(always)]
    pub fn is_exti0(&self) -> bool {
        *self == SYNC_ID::Exti0
    }
    ///Signal `EXTI1` selected as synchronization input
    #[inline(always)]
    pub fn is_exti1(&self) -> bool {
        *self == SYNC_ID::Exti1
    }
    ///Signal `EXTI2` selected as synchronization input
    #[inline(always)]
    pub fn is_exti2(&self) -> bool {
        *self == SYNC_ID::Exti2
    }
    ///Signal `EXTI3` selected as synchronization input
    #[inline(always)]
    pub fn is_exti3(&self) -> bool {
        *self == SYNC_ID::Exti3
    }
    ///Signal `EXTI4` selected as synchronization input
    #[inline(always)]
    pub fn is_exti4(&self) -> bool {
        *self == SYNC_ID::Exti4
    }
    ///Signal `EXTI5` selected as synchronization input
    #[inline(always)]
    pub fn is_exti5(&self) -> bool {
        *self == SYNC_ID::Exti5
    }
    ///Signal `EXTI6` selected as synchronization input
    #[inline(always)]
    pub fn is_exti6(&self) -> bool {
        *self == SYNC_ID::Exti6
    }
    ///Signal `EXTI7` selected as synchronization input
    #[inline(always)]
    pub fn is_exti7(&self) -> bool {
        *self == SYNC_ID::Exti7
    }
    ///Signal `EXTI8` selected as synchronization input
    #[inline(always)]
    pub fn is_exti8(&self) -> bool {
        *self == SYNC_ID::Exti8
    }
    ///Signal `EXTI9` selected as synchronization input
    #[inline(always)]
    pub fn is_exti9(&self) -> bool {
        *self == SYNC_ID::Exti9
    }
    ///Signal `EXTI10` selected as synchronization input
    #[inline(always)]
    pub fn is_exti10(&self) -> bool {
        *self == SYNC_ID::Exti10
    }
    ///Signal `EXTI11` selected as synchronization input
    #[inline(always)]
    pub fn is_exti11(&self) -> bool {
        *self == SYNC_ID::Exti11
    }
    ///Signal `EXTI12` selected as synchronization input
    #[inline(always)]
    pub fn is_exti12(&self) -> bool {
        *self == SYNC_ID::Exti12
    }
    ///Signal `EXTI13` selected as synchronization input
    #[inline(always)]
    pub fn is_exti13(&self) -> bool {
        *self == SYNC_ID::Exti13
    }
    ///Signal `EXTI14` selected as synchronization input
    #[inline(always)]
    pub fn is_exti14(&self) -> bool {
        *self == SYNC_ID::Exti14
    }
    ///Signal `EXTI15` selected as synchronization input
    #[inline(always)]
    pub fn is_exti15(&self) -> bool {
        *self == SYNC_ID::Exti15
    }
    ///Signal `dmamux_evt0` selected as synchronization input
    #[inline(always)]
    pub fn is_dmamux_evt0(&self) -> bool {
        *self == SYNC_ID::DmamuxEvt0
    }
    ///Signal `dmamux_evt1` selected as synchronization input
    #[inline(always)]
    pub fn is_dmamux_evt1(&self) -> bool {
        *self == SYNC_ID::DmamuxEvt1
    }
    ///Signal `dmamux_evt2` selected as synchronization input
    #[inline(always)]
    pub fn is_dmamux_evt2(&self) -> bool {
        *self == SYNC_ID::DmamuxEvt2
    }
    ///Signal `dmamux_evt3` selected as synchronization input
    #[inline(always)]
    pub fn is_dmamux_evt3(&self) -> bool {
        *self == SYNC_ID::DmamuxEvt3
    }
    ///Signal `LPTIM1_OUT` selected as synchronization input
    #[inline(always)]
    pub fn is_lptim1_out(&self) -> bool {
        *self == SYNC_ID::Lptim1Out
    }
    ///Signal `LPTIM2_OUT` selected as synchronization input
    #[inline(always)]
    pub fn is_lptim2_out(&self) -> bool {
        *self == SYNC_ID::Lptim2Out
    }
    ///Signal `TIM14_OC` selected as synchronization input
    #[inline(always)]
    pub fn is_tim14_oc(&self) -> bool {
        *self == SYNC_ID::Tim14Oc
    }
}
///Field `SYNC_ID` writer - Synchronization identification Selects the synchronization input (see inputs to resources STM32G0).
pub type SYNC_ID_W<'a, REG> = crate::FieldWriter<'a, REG, 5, SYNC_ID>;
impl<'a, REG> SYNC_ID_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///Signal `EXTI0` selected as synchronization input
    #[inline(always)]
    pub fn exti0(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti0)
    }
    ///Signal `EXTI1` selected as synchronization input
    #[inline(always)]
    pub fn exti1(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti1)
    }
    ///Signal `EXTI2` selected as synchronization input
    #[inline(always)]
    pub fn exti2(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti2)
    }
    ///Signal `EXTI3` selected as synchronization input
    #[inline(always)]
    pub fn exti3(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti3)
    }
    ///Signal `EXTI4` selected as synchronization input
    #[inline(always)]
    pub fn exti4(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti4)
    }
    ///Signal `EXTI5` selected as synchronization input
    #[inline(always)]
    pub fn exti5(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti5)
    }
    ///Signal `EXTI6` selected as synchronization input
    #[inline(always)]
    pub fn exti6(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti6)
    }
    ///Signal `EXTI7` selected as synchronization input
    #[inline(always)]
    pub fn exti7(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti7)
    }
    ///Signal `EXTI8` selected as synchronization input
    #[inline(always)]
    pub fn exti8(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti8)
    }
    ///Signal `EXTI9` selected as synchronization input
    #[inline(always)]
    pub fn exti9(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti9)
    }
    ///Signal `EXTI10` selected as synchronization input
    #[inline(always)]
    pub fn exti10(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti10)
    }
    ///Signal `EXTI11` selected as synchronization input
    #[inline(always)]
    pub fn exti11(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti11)
    }
    ///Signal `EXTI12` selected as synchronization input
    #[inline(always)]
    pub fn exti12(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti12)
    }
    ///Signal `EXTI13` selected as synchronization input
    #[inline(always)]
    pub fn exti13(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti13)
    }
    ///Signal `EXTI14` selected as synchronization input
    #[inline(always)]
    pub fn exti14(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti14)
    }
    ///Signal `EXTI15` selected as synchronization input
    #[inline(always)]
    pub fn exti15(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Exti15)
    }
    ///Signal `dmamux_evt0` selected as synchronization input
    #[inline(always)]
    pub fn dmamux_evt0(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::DmamuxEvt0)
    }
    ///Signal `dmamux_evt1` selected as synchronization input
    #[inline(always)]
    pub fn dmamux_evt1(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::DmamuxEvt1)
    }
    ///Signal `dmamux_evt2` selected as synchronization input
    #[inline(always)]
    pub fn dmamux_evt2(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::DmamuxEvt2)
    }
    ///Signal `dmamux_evt3` selected as synchronization input
    #[inline(always)]
    pub fn dmamux_evt3(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::DmamuxEvt3)
    }
    ///Signal `LPTIM1_OUT` selected as synchronization input
    #[inline(always)]
    pub fn lptim1_out(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Lptim1Out)
    }
    ///Signal `LPTIM2_OUT` selected as synchronization input
    #[inline(always)]
    pub fn lptim2_out(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Lptim2Out)
    }
    ///Signal `TIM14_OC` selected as synchronization input
    #[inline(always)]
    pub fn tim14_oc(self) -> &'a mut crate::W<REG> {
        self.variant(SYNC_ID::Tim14Oc)
    }
}
impl R {
    ///Bits 0:6 - DMA request identification Selects the input DMA request. See the DMAMUX table about assignments of multiplexer inputs to resources.
    #[inline(always)]
    pub fn dmareq_id(&self) -> DMAREQ_ID_R {
        DMAREQ_ID_R::new((self.bits & 0x7f) as u8)
    }
    ///Bit 8 - Synchronization overrun interrupt enable
    #[inline(always)]
    pub fn soie(&self) -> SOIE_R {
        SOIE_R::new(((self.bits >> 8) & 1) != 0)
    }
    ///Bit 9 - Event generation enable
    #[inline(always)]
    pub fn ege(&self) -> EGE_R {
        EGE_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 16 - Synchronization enable
    #[inline(always)]
    pub fn se(&self) -> SE_R {
        SE_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bits 17:18 - Synchronization polarity Defines the edge polarity of the selected synchronization input:
    #[inline(always)]
    pub fn spol(&self) -> SPOL_R {
        SPOL_R::new(((self.bits >> 17) & 3) as u8)
    }
    ///Bits 19:23 - Number of DMA requests minus 1 to forward Defines the number of DMA requests to forward to the DMA controller after a synchronization event, and/or the number of DMA requests before an output event is generated. This field shall only be written when both SE and EGE bits are low.
    #[inline(always)]
    pub fn nbreq(&self) -> NBREQ_R {
        NBREQ_R::new(((self.bits >> 19) & 0x1f) as u8)
    }
    ///Bits 24:28 - Synchronization identification Selects the synchronization input (see inputs to resources STM32G0).
    #[inline(always)]
    pub fn sync_id(&self) -> SYNC_ID_R {
        SYNC_ID_R::new(((self.bits >> 24) & 0x1f) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCR")
            .field("dmareq_id", &self.dmareq_id())
            .field("soie", &self.soie())
            .field("ege", &self.ege())
            .field("se", &self.se())
            .field("spol", &self.spol())
            .field("nbreq", &self.nbreq())
            .field("sync_id", &self.sync_id())
            .finish()
    }
}
impl W {
    ///Bits 0:6 - DMA request identification Selects the input DMA request. See the DMAMUX table about assignments of multiplexer inputs to resources.
    #[inline(always)]
    pub fn dmareq_id(&mut self) -> DMAREQ_ID_W<'_, CCRrs> {
        DMAREQ_ID_W::new(self, 0)
    }
    ///Bit 8 - Synchronization overrun interrupt enable
    #[inline(always)]
    pub fn soie(&mut self) -> SOIE_W<'_, CCRrs> {
        SOIE_W::new(self, 8)
    }
    ///Bit 9 - Event generation enable
    #[inline(always)]
    pub fn ege(&mut self) -> EGE_W<'_, CCRrs> {
        EGE_W::new(self, 9)
    }
    ///Bit 16 - Synchronization enable
    #[inline(always)]
    pub fn se(&mut self) -> SE_W<'_, CCRrs> {
        SE_W::new(self, 16)
    }
    ///Bits 17:18 - Synchronization polarity Defines the edge polarity of the selected synchronization input:
    #[inline(always)]
    pub fn spol(&mut self) -> SPOL_W<'_, CCRrs> {
        SPOL_W::new(self, 17)
    }
    ///Bits 19:23 - Number of DMA requests minus 1 to forward Defines the number of DMA requests to forward to the DMA controller after a synchronization event, and/or the number of DMA requests before an output event is generated. This field shall only be written when both SE and EGE bits are low.
    #[inline(always)]
    pub fn nbreq(&mut self) -> NBREQ_W<'_, CCRrs> {
        NBREQ_W::new(self, 19)
    }
    ///Bits 24:28 - Synchronization identification Selects the synchronization input (see inputs to resources STM32G0).
    #[inline(always)]
    pub fn sync_id(&mut self) -> SYNC_ID_W<'_, CCRrs> {
        SYNC_ID_W::new(self, 24)
    }
}
/**DMA Multiplexer Channel %s Control register

You can [`read`](crate::Reg::read) this register and get [`ccr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0B1.html#DMAMUX:CCR[0])*/
pub struct CCRrs;
impl crate::RegisterSpec for CCRrs {
    type Ux = u32;
}
///`read()` method returns [`ccr::R`](R) reader structure
impl crate::Readable for CCRrs {}
///`write(|w| ..)` method takes [`ccr::W`](W) writer structure
impl crate::Writable for CCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CCR%s to value 0
impl crate::Resettable for CCRrs {}
