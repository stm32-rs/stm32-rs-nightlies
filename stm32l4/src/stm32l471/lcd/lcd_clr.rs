///Register `LCD_CLR` writer
pub type W = crate::W<LCD_CLRrs>;
/**Start of frame flag clear This bit is written by software to clear the SOF flag in the LCD_SR register.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SOFC {
    ///0: No effect
    B0x0 = 0,
    ///1: Clear SOF flag.
    B0x1 = 1,
}
impl From<SOFC> for bool {
    #[inline(always)]
    fn from(variant: SOFC) -> Self {
        variant as u8 != 0
    }
}
///Field `SOFC` writer - Start of frame flag clear This bit is written by software to clear the SOF flag in the LCD_SR register.
pub type SOFC_W<'a, REG> = crate::BitWriter<'a, REG, SOFC>;
impl<'a, REG> SOFC_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///No effect
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(SOFC::B0x0)
    }
    ///Clear SOF flag.
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(SOFC::B0x1)
    }
}
/**Update display done clear This bit is written by software to clear the UDD flag in the LCD_SR register.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UDDC {
    ///0: No effect
    B0x0 = 0,
    ///1: Clear UDD flag.
    B0x1 = 1,
}
impl From<UDDC> for bool {
    #[inline(always)]
    fn from(variant: UDDC) -> Self {
        variant as u8 != 0
    }
}
///Field `UDDC` writer - Update display done clear This bit is written by software to clear the UDD flag in the LCD_SR register.
pub type UDDC_W<'a, REG> = crate::BitWriter<'a, REG, UDDC>;
impl<'a, REG> UDDC_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///No effect
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(UDDC::B0x0)
    }
    ///Clear UDD flag.
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(UDDC::B0x1)
    }
}
impl core::fmt::Debug for crate::generic::Reg<LCD_CLRrs> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    ///Bit 1 - Start of frame flag clear This bit is written by software to clear the SOF flag in the LCD_SR register.
    #[inline(always)]
    pub fn sofc(&mut self) -> SOFC_W<'_, LCD_CLRrs> {
        SOFC_W::new(self, 1)
    }
    ///Bit 3 - Update display done clear This bit is written by software to clear the UDD flag in the LCD_SR register.
    #[inline(always)]
    pub fn uddc(&mut self) -> UDDC_W<'_, LCD_CLRrs> {
        UDDC_W::new(self, 3)
    }
}
/**LCD clear register

You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lcd_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L471.html#LCD:LCD_CLR)*/
pub struct LCD_CLRrs;
impl crate::RegisterSpec for LCD_CLRrs {
    type Ux = u32;
}
///`write(|w| ..)` method takes [`lcd_clr::W`](W) writer structure
impl crate::Writable for LCD_CLRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets LCD_CLR to value 0
impl crate::Resettable for LCD_CLRrs {}
