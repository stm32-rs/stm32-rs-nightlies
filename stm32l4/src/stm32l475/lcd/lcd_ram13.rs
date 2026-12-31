///Register `LCD_RAM13` reader
pub type R = crate::R<LCD_RAM13rs>;
///Register `LCD_RAM13` writer
pub type W = crate::W<LCD_RAM13rs>;
/**Each bit corresponds to one pixel of the LCD display.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SEGMENT_DATA {
    ///0: Pixel inactive
    B0x0 = 0,
    ///1: Pixel active
    B0x1 = 1,
}
impl From<SEGMENT_DATA> for u8 {
    #[inline(always)]
    fn from(variant: SEGMENT_DATA) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SEGMENT_DATA {
    type Ux = u8;
}
impl crate::IsEnum for SEGMENT_DATA {}
///Field `SEGMENT_DATA` reader - Each bit corresponds to one pixel of the LCD display.
pub type SEGMENT_DATA_R = crate::FieldReader<SEGMENT_DATA>;
impl SEGMENT_DATA_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<SEGMENT_DATA> {
        match self.bits {
            0 => Some(SEGMENT_DATA::B0x0),
            1 => Some(SEGMENT_DATA::B0x1),
            _ => None,
        }
    }
    ///Pixel inactive
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == SEGMENT_DATA::B0x0
    }
    ///Pixel active
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == SEGMENT_DATA::B0x1
    }
}
///Field `SEGMENT_DATA` writer - Each bit corresponds to one pixel of the LCD display.
pub type SEGMENT_DATA_W<'a, REG> = crate::FieldWriter<'a, REG, 8, SEGMENT_DATA>;
impl<'a, REG> SEGMENT_DATA_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///Pixel inactive
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(SEGMENT_DATA::B0x0)
    }
    ///Pixel active
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(SEGMENT_DATA::B0x1)
    }
}
impl R {
    ///Bits 0:7 - Each bit corresponds to one pixel of the LCD display.
    #[inline(always)]
    pub fn segment_data(&self) -> SEGMENT_DATA_R {
        SEGMENT_DATA_R::new((self.bits & 0xff) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("LCD_RAM13")
            .field("segment_data", &self.segment_data())
            .finish()
    }
}
impl W {
    ///Bits 0:7 - Each bit corresponds to one pixel of the LCD display.
    #[inline(always)]
    pub fn segment_data(&mut self) -> SEGMENT_DATA_W<'_, LCD_RAM13rs> {
        SEGMENT_DATA_W::new(self, 0)
    }
}
/**LCD display memory

You can [`read`](crate::Reg::read) this register and get [`lcd_ram13::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lcd_ram13::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L475.html#LCD:LCD_RAM13)*/
pub struct LCD_RAM13rs;
impl crate::RegisterSpec for LCD_RAM13rs {
    type Ux = u32;
}
///`read()` method returns [`lcd_ram13::R`](R) reader structure
impl crate::Readable for LCD_RAM13rs {}
///`write(|w| ..)` method takes [`lcd_ram13::W`](W) writer structure
impl crate::Writable for LCD_RAM13rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets LCD_RAM13 to value 0
impl crate::Resettable for LCD_RAM13rs {}
