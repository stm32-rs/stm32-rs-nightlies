///Register `CFGR1` reader
pub type R = crate::R<CFGR1rs>;
///Register `CFGR1` writer
pub type W = crate::W<CFGR1rs>;
///Field `SW` reader - System clock and trace clock switch
pub type SW_R = crate::FieldReader;
///Field `SW` writer - System clock and trace clock switch
pub type SW_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `SWS` reader - System clock switch status
pub type SWS_R = crate::FieldReader;
///Field `STOPWUCK` reader - System clock selection after a wake-up from system Stop mode
pub type STOPWUCK_R = crate::BitReader;
///Field `STOPWUCK` writer - System clock selection after a wake-up from system Stop mode
pub type STOPWUCK_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RTCPRE` reader - HSE division factor for RTC clock (source of HSE_1MHz clock)
pub type RTCPRE_R = crate::FieldReader<u16>;
///Field `RTCPRE` writer - HSE division factor for RTC clock (source of HSE_1MHz clock)
pub type RTCPRE_W<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
///Field `MCO1PRE` reader - MCO1 prescaler
pub type MCO1PRE_R = crate::FieldReader;
///Field `MCO1PRE` writer - MCO1 prescaler
pub type MCO1PRE_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `MCO1SEL` reader - Microcontroller clock output 1
pub type MCO1SEL_R = crate::FieldReader;
///Field `MCO1SEL` writer - Microcontroller clock output 1
pub type MCO1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
///Field `MCO2PRE` reader - MCO2 prescaler
pub type MCO2PRE_R = crate::FieldReader;
///Field `MCO2PRE` writer - MCO2 prescaler
pub type MCO2PRE_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
///Field `MCO2SEL` reader - Microcontroller clock output 2
pub type MCO2SEL_R = crate::FieldReader;
///Field `MCO2SEL` writer - Microcontroller clock output 2
pub type MCO2SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    ///Bits 0:1 - System clock and trace clock switch
    #[inline(always)]
    pub fn sw(&self) -> SW_R {
        SW_R::new((self.bits & 3) as u8)
    }
    ///Bits 3:4 - System clock switch status
    #[inline(always)]
    pub fn sws(&self) -> SWS_R {
        SWS_R::new(((self.bits >> 3) & 3) as u8)
    }
    ///Bit 6 - System clock selection after a wake-up from system Stop mode
    #[inline(always)]
    pub fn stopwuck(&self) -> STOPWUCK_R {
        STOPWUCK_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bits 7:15 - HSE division factor for RTC clock (source of HSE_1MHz clock)
    #[inline(always)]
    pub fn rtcpre(&self) -> RTCPRE_R {
        RTCPRE_R::new(((self.bits >> 7) & 0x01ff) as u16)
    }
    ///Bits 18:21 - MCO1 prescaler
    #[inline(always)]
    pub fn mco1pre(&self) -> MCO1PRE_R {
        MCO1PRE_R::new(((self.bits >> 18) & 0x0f) as u8)
    }
    ///Bits 22:24 - Microcontroller clock output 1
    #[inline(always)]
    pub fn mco1sel(&self) -> MCO1SEL_R {
        MCO1SEL_R::new(((self.bits >> 22) & 7) as u8)
    }
    ///Bits 25:28 - MCO2 prescaler
    #[inline(always)]
    pub fn mco2pre(&self) -> MCO2PRE_R {
        MCO2PRE_R::new(((self.bits >> 25) & 0x0f) as u8)
    }
    ///Bits 29:31 - Microcontroller clock output 2
    #[inline(always)]
    pub fn mco2sel(&self) -> MCO2SEL_R {
        MCO2SEL_R::new(((self.bits >> 29) & 7) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CFGR1")
            .field("sw", &self.sw())
            .field("sws", &self.sws())
            .field("stopwuck", &self.stopwuck())
            .field("rtcpre", &self.rtcpre())
            .field("mco1pre", &self.mco1pre())
            .field("mco1sel", &self.mco1sel())
            .field("mco2pre", &self.mco2pre())
            .field("mco2sel", &self.mco2sel())
            .finish()
    }
}
impl W {
    ///Bits 0:1 - System clock and trace clock switch
    #[inline(always)]
    pub fn sw(&mut self) -> SW_W<'_, CFGR1rs> {
        SW_W::new(self, 0)
    }
    ///Bit 6 - System clock selection after a wake-up from system Stop mode
    #[inline(always)]
    pub fn stopwuck(&mut self) -> STOPWUCK_W<'_, CFGR1rs> {
        STOPWUCK_W::new(self, 6)
    }
    ///Bits 7:15 - HSE division factor for RTC clock (source of HSE_1MHz clock)
    #[inline(always)]
    pub fn rtcpre(&mut self) -> RTCPRE_W<'_, CFGR1rs> {
        RTCPRE_W::new(self, 7)
    }
    ///Bits 18:21 - MCO1 prescaler
    #[inline(always)]
    pub fn mco1pre(&mut self) -> MCO1PRE_W<'_, CFGR1rs> {
        MCO1PRE_W::new(self, 18)
    }
    ///Bits 22:24 - Microcontroller clock output 1
    #[inline(always)]
    pub fn mco1sel(&mut self) -> MCO1SEL_W<'_, CFGR1rs> {
        MCO1SEL_W::new(self, 22)
    }
    ///Bits 25:28 - MCO2 prescaler
    #[inline(always)]
    pub fn mco2pre(&mut self) -> MCO2PRE_W<'_, CFGR1rs> {
        MCO2PRE_W::new(self, 25)
    }
    ///Bits 29:31 - Microcontroller clock output 2
    #[inline(always)]
    pub fn mco2sel(&mut self) -> MCO2SEL_W<'_, CFGR1rs> {
        MCO2SEL_W::new(self, 29)
    }
}
/**RCC clock configuration register1

You can [`read`](crate::Reg::read) this register and get [`cfgr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfgr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#RCC:CFGR1)*/
pub struct CFGR1rs;
impl crate::RegisterSpec for CFGR1rs {
    type Ux = u32;
}
///`read()` method returns [`cfgr1::R`](R) reader structure
impl crate::Readable for CFGR1rs {}
///`write(|w| ..)` method takes [`cfgr1::W`](W) writer structure
impl crate::Writable for CFGR1rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CFGR1 to value 0
impl crate::Resettable for CFGR1rs {}
