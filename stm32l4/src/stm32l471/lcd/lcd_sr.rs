///Register `LCD_SR` reader
pub type R = crate::R<LCD_SRrs>;
///Register `LCD_SR` writer
pub type W = crate::W<LCD_SRrs>;
/**LCD enabled status This bit is set and cleared by hardware. It indicates the LCD controller status. The ENS bit is set immediately when the LCDEN bit in the LCD_CR goes from 0 to 1. On deactivation it reflects the real status of LCD so it becomes 0 at the end of the last displayed frame.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ENS {
    ///0: LCD controller disabled
    B0x0 = 0,
    ///1: LCD controller enabled
    B0x1 = 1,
}
impl From<ENS> for bool {
    #[inline(always)]
    fn from(variant: ENS) -> Self {
        variant as u8 != 0
    }
}
///Field `ENS` reader - LCD enabled status This bit is set and cleared by hardware. It indicates the LCD controller status. The ENS bit is set immediately when the LCDEN bit in the LCD_CR goes from 0 to 1. On deactivation it reflects the real status of LCD so it becomes 0 at the end of the last displayed frame.
pub type ENS_R = crate::BitReader<ENS>;
impl ENS_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> ENS {
        match self.bits {
            false => ENS::B0x0,
            true => ENS::B0x1,
        }
    }
    ///LCD controller disabled
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == ENS::B0x0
    }
    ///LCD controller enabled
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == ENS::B0x1
    }
}
/**Start-of-frame flag This bit is set by hardware at the beginning of a new frame, at the same time as the display data is updated. It is cleared by writing a 1 to the SOFC bit in the LCD_CLR register. The bit clear has priority over the set.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SOF {
    ///0: No event
    B0x0 = 0,
    ///1: Start-of-frame event occurred.
    B0x1 = 1,
}
impl From<SOF> for bool {
    #[inline(always)]
    fn from(variant: SOF) -> Self {
        variant as u8 != 0
    }
}
///Field `SOF` reader - Start-of-frame flag This bit is set by hardware at the beginning of a new frame, at the same time as the display data is updated. It is cleared by writing a 1 to the SOFC bit in the LCD_CLR register. The bit clear has priority over the set.
pub type SOF_R = crate::BitReader<SOF>;
impl SOF_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> SOF {
        match self.bits {
            false => SOF::B0x0,
            true => SOF::B0x1,
        }
    }
    ///No event
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == SOF::B0x0
    }
    ///Start-of-frame event occurred.
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == SOF::B0x1
    }
}
/**Update display request

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UDR {
    ///0: No effect
    B0x0 = 0,
    ///1: Update display request
    B0x1 = 1,
}
impl From<UDR> for bool {
    #[inline(always)]
    fn from(variant: UDR) -> Self {
        variant as u8 != 0
    }
}
///Field `UDR` reader - Update display request
pub type UDR_R = crate::BitReader<UDR>;
impl UDR_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> UDR {
        match self.bits {
            false => UDR::B0x0,
            true => UDR::B0x1,
        }
    }
    ///No effect
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == UDR::B0x0
    }
    ///Update display request
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == UDR::B0x1
    }
}
///Field `UDR` writer - Update display request
pub type UDR_W<'a, REG> = crate::BitWriter<'a, REG, UDR>;
impl<'a, REG> UDR_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///No effect
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(UDR::B0x0)
    }
    ///Update display request
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(UDR::B0x1)
    }
}
/**Update display done This bit is set by hardware. It is cleared by writing 1 to the UDDC bit in the LCD_CLR register. The bit set has priority over the clear. If the device is in Stop mode (PCLK not provided), UDD does not generate an interrupt even if UDDIE = 1. If the display is not enabled the UDD interrupt never occurs.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UDD {
    ///0: No event
    B0x0 = 0,
    ///1: Update Display Request done.
    B0x1 = 1,
}
impl From<UDD> for bool {
    #[inline(always)]
    fn from(variant: UDD) -> Self {
        variant as u8 != 0
    }
}
///Field `UDD` reader - Update display done This bit is set by hardware. It is cleared by writing 1 to the UDDC bit in the LCD_CLR register. The bit set has priority over the clear. If the device is in Stop mode (PCLK not provided), UDD does not generate an interrupt even if UDDIE = 1. If the display is not enabled the UDD interrupt never occurs.
pub type UDD_R = crate::BitReader<UDD>;
impl UDD_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> UDD {
        match self.bits {
            false => UDD::B0x0,
            true => UDD::B0x1,
        }
    }
    ///No event
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == UDD::B0x0
    }
    ///Update Display Request done.
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == UDD::B0x1
    }
}
/**Ready flag This bit is set and cleared by hardware. It indicates the status of the step-up converter.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RDY {
    ///0: Not ready
    B0x0 = 0,
    ///1: Step-up converter is enabled and ready to provide the correct voltage.
    B0x1 = 1,
}
impl From<RDY> for bool {
    #[inline(always)]
    fn from(variant: RDY) -> Self {
        variant as u8 != 0
    }
}
///Field `RDY` reader - Ready flag This bit is set and cleared by hardware. It indicates the status of the step-up converter.
pub type RDY_R = crate::BitReader<RDY>;
impl RDY_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> RDY {
        match self.bits {
            false => RDY::B0x0,
            true => RDY::B0x1,
        }
    }
    ///Not ready
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == RDY::B0x0
    }
    ///Step-up converter is enabled and ready to provide the correct voltage.
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == RDY::B0x1
    }
}
/**LCD frame control register synchronization flag This bit is set by hardware each time the LCD_FCR register is updated in the LCDCLK domain. It is cleared by hardware when writing to the LCD_FCR register.

Value on reset: 1*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FCRSF {
    ///0: LCD frame control register not yet synchronized
    B0x0 = 0,
    ///1: LCD frame control register synchronized
    B0x1 = 1,
}
impl From<FCRSF> for bool {
    #[inline(always)]
    fn from(variant: FCRSF) -> Self {
        variant as u8 != 0
    }
}
///Field `FCRSF` reader - LCD frame control register synchronization flag This bit is set by hardware each time the LCD_FCR register is updated in the LCDCLK domain. It is cleared by hardware when writing to the LCD_FCR register.
pub type FCRSF_R = crate::BitReader<FCRSF>;
impl FCRSF_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> FCRSF {
        match self.bits {
            false => FCRSF::B0x0,
            true => FCRSF::B0x1,
        }
    }
    ///LCD frame control register not yet synchronized
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == FCRSF::B0x0
    }
    ///LCD frame control register synchronized
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == FCRSF::B0x1
    }
}
impl R {
    ///Bit 0 - LCD enabled status This bit is set and cleared by hardware. It indicates the LCD controller status. The ENS bit is set immediately when the LCDEN bit in the LCD_CR goes from 0 to 1. On deactivation it reflects the real status of LCD so it becomes 0 at the end of the last displayed frame.
    #[inline(always)]
    pub fn ens(&self) -> ENS_R {
        ENS_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Start-of-frame flag This bit is set by hardware at the beginning of a new frame, at the same time as the display data is updated. It is cleared by writing a 1 to the SOFC bit in the LCD_CLR register. The bit clear has priority over the set.
    #[inline(always)]
    pub fn sof(&self) -> SOF_R {
        SOF_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - Update display request
    #[inline(always)]
    pub fn udr(&self) -> UDR_R {
        UDR_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - Update display done This bit is set by hardware. It is cleared by writing 1 to the UDDC bit in the LCD_CLR register. The bit set has priority over the clear. If the device is in Stop mode (PCLK not provided), UDD does not generate an interrupt even if UDDIE = 1. If the display is not enabled the UDD interrupt never occurs.
    #[inline(always)]
    pub fn udd(&self) -> UDD_R {
        UDD_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - Ready flag This bit is set and cleared by hardware. It indicates the status of the step-up converter.
    #[inline(always)]
    pub fn rdy(&self) -> RDY_R {
        RDY_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - LCD frame control register synchronization flag This bit is set by hardware each time the LCD_FCR register is updated in the LCDCLK domain. It is cleared by hardware when writing to the LCD_FCR register.
    #[inline(always)]
    pub fn fcrsf(&self) -> FCRSF_R {
        FCRSF_R::new(((self.bits >> 5) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("LCD_SR")
            .field("ens", &self.ens())
            .field("sof", &self.sof())
            .field("udr", &self.udr())
            .field("udd", &self.udd())
            .field("rdy", &self.rdy())
            .field("fcrsf", &self.fcrsf())
            .finish()
    }
}
impl W {
    ///Bit 2 - Update display request
    #[inline(always)]
    pub fn udr(&mut self) -> UDR_W<'_, LCD_SRrs> {
        UDR_W::new(self, 2)
    }
}
/**LCD status register

You can [`read`](crate::Reg::read) this register and get [`lcd_sr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lcd_sr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L471.html#LCD:LCD_SR)*/
pub struct LCD_SRrs;
impl crate::RegisterSpec for LCD_SRrs {
    type Ux = u32;
}
///`read()` method returns [`lcd_sr::R`](R) reader structure
impl crate::Readable for LCD_SRrs {}
///`write(|w| ..)` method takes [`lcd_sr::W`](W) writer structure
impl crate::Writable for LCD_SRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets LCD_SR to value 0x20
impl crate::Resettable for LCD_SRrs {
    const RESET_VALUE: u32 = 0x20;
}
