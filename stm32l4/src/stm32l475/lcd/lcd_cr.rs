///Register `LCD_CR` reader
pub type R = crate::R<LCD_CRrs>;
///Register `LCD_CR` writer
pub type W = crate::W<LCD_CRrs>;
/**LCD controller enable This bit is set by software to enable the LCD Controller/Driver. It is cleared by software to turn off the LCD at the beginning of the next frame. When the LCD is disabled all COM and SEG pins are driven to V<sub>SS</sub>.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LCDEN {
    ///0: LCD controller disabled
    B0x0 = 0,
    ///1: LCD controller enabled
    B0x1 = 1,
}
impl From<LCDEN> for bool {
    #[inline(always)]
    fn from(variant: LCDEN) -> Self {
        variant as u8 != 0
    }
}
///Field `LCDEN` reader - LCD controller enable This bit is set by software to enable the LCD Controller/Driver. It is cleared by software to turn off the LCD at the beginning of the next frame. When the LCD is disabled all COM and SEG pins are driven to V<sub>SS</sub>.
pub type LCDEN_R = crate::BitReader<LCDEN>;
impl LCDEN_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> LCDEN {
        match self.bits {
            false => LCDEN::B0x0,
            true => LCDEN::B0x1,
        }
    }
    ///LCD controller disabled
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == LCDEN::B0x0
    }
    ///LCD controller enabled
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == LCDEN::B0x1
    }
}
///Field `LCDEN` writer - LCD controller enable This bit is set by software to enable the LCD Controller/Driver. It is cleared by software to turn off the LCD at the beginning of the next frame. When the LCD is disabled all COM and SEG pins are driven to V<sub>SS</sub>.
pub type LCDEN_W<'a, REG> = crate::BitWriter<'a, REG, LCDEN>;
impl<'a, REG> LCDEN_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///LCD controller disabled
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(LCDEN::B0x0)
    }
    ///LCD controller enabled
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(LCDEN::B0x1)
    }
}
/**Voltage source selection The VSEL bit determines the voltage source for the LCD.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VSEL {
    ///0: Internal source (voltage step-up converter)
    B0x0 = 0,
    ///1: External source (VLCD pin)
    B0x1 = 1,
}
impl From<VSEL> for bool {
    #[inline(always)]
    fn from(variant: VSEL) -> Self {
        variant as u8 != 0
    }
}
///Field `VSEL` reader - Voltage source selection The VSEL bit determines the voltage source for the LCD.
pub type VSEL_R = crate::BitReader<VSEL>;
impl VSEL_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> VSEL {
        match self.bits {
            false => VSEL::B0x0,
            true => VSEL::B0x1,
        }
    }
    ///Internal source (voltage step-up converter)
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == VSEL::B0x0
    }
    ///External source (VLCD pin)
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == VSEL::B0x1
    }
}
///Field `VSEL` writer - Voltage source selection The VSEL bit determines the voltage source for the LCD.
pub type VSEL_W<'a, REG> = crate::BitWriter<'a, REG, VSEL>;
impl<'a, REG> VSEL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Internal source (voltage step-up converter)
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(VSEL::B0x0)
    }
    ///External source (VLCD pin)
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(VSEL::B0x1)
    }
}
/**Duty selection These bits determine the duty cycle.Unused COM pins can serve as general purpose input pins if COMIN is set. Values 101, 110 and 111 are forbidden. Others: Reserved

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DUTY {
    ///0: Static duty
    B0x0 = 0,
    ///1: 1/2 duty
    B0x1 = 1,
    ///2: 1/3 duty
    B0x2 = 2,
    ///3: 1/4 duty
    B0x3 = 3,
    ///4: 1/8 duty
    B0x4 = 4,
}
impl From<DUTY> for u8 {
    #[inline(always)]
    fn from(variant: DUTY) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DUTY {
    type Ux = u8;
}
impl crate::IsEnum for DUTY {}
///Field `DUTY` reader - Duty selection These bits determine the duty cycle.Unused COM pins can serve as general purpose input pins if COMIN is set. Values 101, 110 and 111 are forbidden. Others: Reserved
pub type DUTY_R = crate::FieldReader<DUTY>;
impl DUTY_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<DUTY> {
        match self.bits {
            0 => Some(DUTY::B0x0),
            1 => Some(DUTY::B0x1),
            2 => Some(DUTY::B0x2),
            3 => Some(DUTY::B0x3),
            4 => Some(DUTY::B0x4),
            _ => None,
        }
    }
    ///Static duty
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == DUTY::B0x0
    }
    ///1/2 duty
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == DUTY::B0x1
    }
    ///1/3 duty
    #[inline(always)]
    pub fn is_b_0x2(&self) -> bool {
        *self == DUTY::B0x2
    }
    ///1/4 duty
    #[inline(always)]
    pub fn is_b_0x3(&self) -> bool {
        *self == DUTY::B0x3
    }
    ///1/8 duty
    #[inline(always)]
    pub fn is_b_0x4(&self) -> bool {
        *self == DUTY::B0x4
    }
}
///Field `DUTY` writer - Duty selection These bits determine the duty cycle.Unused COM pins can serve as general purpose input pins if COMIN is set. Values 101, 110 and 111 are forbidden. Others: Reserved
pub type DUTY_W<'a, REG> = crate::FieldWriter<'a, REG, 3, DUTY>;
impl<'a, REG> DUTY_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///Static duty
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(DUTY::B0x0)
    }
    ///1/2 duty
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(DUTY::B0x1)
    }
    ///1/3 duty
    #[inline(always)]
    pub fn b_0x2(self) -> &'a mut crate::W<REG> {
        self.variant(DUTY::B0x2)
    }
    ///1/4 duty
    #[inline(always)]
    pub fn b_0x3(self) -> &'a mut crate::W<REG> {
        self.variant(DUTY::B0x3)
    }
    ///1/8 duty
    #[inline(always)]
    pub fn b_0x4(self) -> &'a mut crate::W<REG> {
        self.variant(DUTY::B0x4)
    }
}
/**Bias selector These bits determine the bias used. Value 11 is forbidden.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BIAS {
    ///0: Bias 1/4
    B0x0 = 0,
    ///1: Bias 1/2
    B0x1 = 1,
    ///2: Bias 1/3
    B0x2 = 2,
}
impl From<BIAS> for u8 {
    #[inline(always)]
    fn from(variant: BIAS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BIAS {
    type Ux = u8;
}
impl crate::IsEnum for BIAS {}
///Field `BIAS` reader - Bias selector These bits determine the bias used. Value 11 is forbidden.
pub type BIAS_R = crate::FieldReader<BIAS>;
impl BIAS_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<BIAS> {
        match self.bits {
            0 => Some(BIAS::B0x0),
            1 => Some(BIAS::B0x1),
            2 => Some(BIAS::B0x2),
            _ => None,
        }
    }
    ///Bias 1/4
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == BIAS::B0x0
    }
    ///Bias 1/2
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == BIAS::B0x1
    }
    ///Bias 1/3
    #[inline(always)]
    pub fn is_b_0x2(&self) -> bool {
        *self == BIAS::B0x2
    }
}
///Field `BIAS` writer - Bias selector These bits determine the bias used. Value 11 is forbidden.
pub type BIAS_W<'a, REG> = crate::FieldWriter<'a, REG, 2, BIAS>;
impl<'a, REG> BIAS_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///Bias 1/4
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(BIAS::B0x0)
    }
    ///Bias 1/2
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(BIAS::B0x1)
    }
    ///Bias 1/3
    #[inline(always)]
    pub fn b_0x2(self) -> &'a mut crate::W<REG> {
        self.variant(BIAS::B0x2)
    }
}
/**Mux segment enable This bit is used to enable SEG pin remapping. Four SEG pins can be multiplexed with SEG\[31:28\] or SEG\[15:12\]. See Sectionm19.3.7.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MUX_SEG {
    ///0: SEG pin multiplexing disabled
    B0x0 = 0,
    ///1: SEG\[31:28\] are multiplexed with SEG\[43:40\]
    B0x1 = 1,
}
impl From<MUX_SEG> for bool {
    #[inline(always)]
    fn from(variant: MUX_SEG) -> Self {
        variant as u8 != 0
    }
}
///Field `MUX_SEG` reader - Mux segment enable This bit is used to enable SEG pin remapping. Four SEG pins can be multiplexed with SEG\[31:28\] or SEG\[15:12\]. See Sectionm19.3.7.
pub type MUX_SEG_R = crate::BitReader<MUX_SEG>;
impl MUX_SEG_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> MUX_SEG {
        match self.bits {
            false => MUX_SEG::B0x0,
            true => MUX_SEG::B0x1,
        }
    }
    ///SEG pin multiplexing disabled
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == MUX_SEG::B0x0
    }
    ///SEG\[31:28\] are multiplexed with SEG\[43:40\]
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == MUX_SEG::B0x1
    }
}
///Field `MUX_SEG` writer - Mux segment enable This bit is used to enable SEG pin remapping. Four SEG pins can be multiplexed with SEG\[31:28\] or SEG\[15:12\]. See Sectionm19.3.7.
pub type MUX_SEG_W<'a, REG> = crate::BitWriter<'a, REG, MUX_SEG>;
impl<'a, REG> MUX_SEG_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///SEG pin multiplexing disabled
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(MUX_SEG::B0x0)
    }
    ///SEG\[31:28\] are multiplexed with SEG\[43:40\]
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(MUX_SEG::B0x1)
    }
}
/**Voltage output buffer enable This bit is used to enable/disable the voltage output buffer for higher driving capability.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BUFEN {
    ///0: Output buffer disabled
    B0x0 = 0,
    ///1: Output buffer enabled
    B0x1 = 1,
}
impl From<BUFEN> for bool {
    #[inline(always)]
    fn from(variant: BUFEN) -> Self {
        variant as u8 != 0
    }
}
///Field `BUFEN` reader - Voltage output buffer enable This bit is used to enable/disable the voltage output buffer for higher driving capability.
pub type BUFEN_R = crate::BitReader<BUFEN>;
impl BUFEN_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> BUFEN {
        match self.bits {
            false => BUFEN::B0x0,
            true => BUFEN::B0x1,
        }
    }
    ///Output buffer disabled
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == BUFEN::B0x0
    }
    ///Output buffer enabled
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == BUFEN::B0x1
    }
}
///Field `BUFEN` writer - Voltage output buffer enable This bit is used to enable/disable the voltage output buffer for higher driving capability.
pub type BUFEN_W<'a, REG> = crate::BitWriter<'a, REG, BUFEN>;
impl<'a, REG> BUFEN_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Output buffer disabled
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(BUFEN::B0x0)
    }
    ///Output buffer enabled
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(BUFEN::B0x1)
    }
}
impl R {
    ///Bit 0 - LCD controller enable This bit is set by software to enable the LCD Controller/Driver. It is cleared by software to turn off the LCD at the beginning of the next frame. When the LCD is disabled all COM and SEG pins are driven to V<sub>SS</sub>.
    #[inline(always)]
    pub fn lcden(&self) -> LCDEN_R {
        LCDEN_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Voltage source selection The VSEL bit determines the voltage source for the LCD.
    #[inline(always)]
    pub fn vsel(&self) -> VSEL_R {
        VSEL_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bits 2:4 - Duty selection These bits determine the duty cycle.Unused COM pins can serve as general purpose input pins if COMIN is set. Values 101, 110 and 111 are forbidden. Others: Reserved
    #[inline(always)]
    pub fn duty(&self) -> DUTY_R {
        DUTY_R::new(((self.bits >> 2) & 7) as u8)
    }
    ///Bits 5:6 - Bias selector These bits determine the bias used. Value 11 is forbidden.
    #[inline(always)]
    pub fn bias(&self) -> BIAS_R {
        BIAS_R::new(((self.bits >> 5) & 3) as u8)
    }
    ///Bit 7 - Mux segment enable This bit is used to enable SEG pin remapping. Four SEG pins can be multiplexed with SEG\[31:28\] or SEG\[15:12\]. See Sectionm19.3.7.
    #[inline(always)]
    pub fn mux_seg(&self) -> MUX_SEG_R {
        MUX_SEG_R::new(((self.bits >> 7) & 1) != 0)
    }
    ///Bit 8 - Voltage output buffer enable This bit is used to enable/disable the voltage output buffer for higher driving capability.
    #[inline(always)]
    pub fn bufen(&self) -> BUFEN_R {
        BUFEN_R::new(((self.bits >> 8) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("LCD_CR")
            .field("lcden", &self.lcden())
            .field("vsel", &self.vsel())
            .field("duty", &self.duty())
            .field("bias", &self.bias())
            .field("mux_seg", &self.mux_seg())
            .field("bufen", &self.bufen())
            .finish()
    }
}
impl W {
    ///Bit 0 - LCD controller enable This bit is set by software to enable the LCD Controller/Driver. It is cleared by software to turn off the LCD at the beginning of the next frame. When the LCD is disabled all COM and SEG pins are driven to V<sub>SS</sub>.
    #[inline(always)]
    pub fn lcden(&mut self) -> LCDEN_W<'_, LCD_CRrs> {
        LCDEN_W::new(self, 0)
    }
    ///Bit 1 - Voltage source selection The VSEL bit determines the voltage source for the LCD.
    #[inline(always)]
    pub fn vsel(&mut self) -> VSEL_W<'_, LCD_CRrs> {
        VSEL_W::new(self, 1)
    }
    ///Bits 2:4 - Duty selection These bits determine the duty cycle.Unused COM pins can serve as general purpose input pins if COMIN is set. Values 101, 110 and 111 are forbidden. Others: Reserved
    #[inline(always)]
    pub fn duty(&mut self) -> DUTY_W<'_, LCD_CRrs> {
        DUTY_W::new(self, 2)
    }
    ///Bits 5:6 - Bias selector These bits determine the bias used. Value 11 is forbidden.
    #[inline(always)]
    pub fn bias(&mut self) -> BIAS_W<'_, LCD_CRrs> {
        BIAS_W::new(self, 5)
    }
    ///Bit 7 - Mux segment enable This bit is used to enable SEG pin remapping. Four SEG pins can be multiplexed with SEG\[31:28\] or SEG\[15:12\]. See Sectionm19.3.7.
    #[inline(always)]
    pub fn mux_seg(&mut self) -> MUX_SEG_W<'_, LCD_CRrs> {
        MUX_SEG_W::new(self, 7)
    }
    ///Bit 8 - Voltage output buffer enable This bit is used to enable/disable the voltage output buffer for higher driving capability.
    #[inline(always)]
    pub fn bufen(&mut self) -> BUFEN_W<'_, LCD_CRrs> {
        BUFEN_W::new(self, 8)
    }
}
/**LCD control register

You can [`read`](crate::Reg::read) this register and get [`lcd_cr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lcd_cr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L475.html#LCD:LCD_CR)*/
pub struct LCD_CRrs;
impl crate::RegisterSpec for LCD_CRrs {
    type Ux = u32;
}
///`read()` method returns [`lcd_cr::R`](R) reader structure
impl crate::Readable for LCD_CRrs {}
///`write(|w| ..)` method takes [`lcd_cr::W`](W) writer structure
impl crate::Writable for LCD_CRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets LCD_CR to value 0
impl crate::Resettable for LCD_CRrs {}
