///Register `LCD_FCR` reader
pub type R = crate::R<LCD_FCRrs>;
///Register `LCD_FCR` writer
pub type W = crate::W<LCD_FCRrs>;
/**High drive enable This bit is written by software to enable a low resistance divider. Displays with high internal resistance may need a longer drive time to achieve satisfactory contrast. This bit is useful in this case if some additional power consumption can be tolerated.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HD {
    ///0: Permanent high drive disabled
    B0x0 = 0,
    ///1: Permanent high drive enabled. When HD=1, then the PON bits have to be programmed tom001.
    B0x1 = 1,
}
impl From<HD> for bool {
    #[inline(always)]
    fn from(variant: HD) -> Self {
        variant as u8 != 0
    }
}
///Field `HD` reader - High drive enable This bit is written by software to enable a low resistance divider. Displays with high internal resistance may need a longer drive time to achieve satisfactory contrast. This bit is useful in this case if some additional power consumption can be tolerated.
pub type HD_R = crate::BitReader<HD>;
impl HD_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> HD {
        match self.bits {
            false => HD::B0x0,
            true => HD::B0x1,
        }
    }
    ///Permanent high drive disabled
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == HD::B0x0
    }
    ///Permanent high drive enabled. When HD=1, then the PON bits have to be programmed tom001.
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == HD::B0x1
    }
}
///Field `HD` writer - High drive enable This bit is written by software to enable a low resistance divider. Displays with high internal resistance may need a longer drive time to achieve satisfactory contrast. This bit is useful in this case if some additional power consumption can be tolerated.
pub type HD_W<'a, REG> = crate::BitWriter<'a, REG, HD>;
impl<'a, REG> HD_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///Permanent high drive disabled
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(HD::B0x0)
    }
    ///Permanent high drive enabled. When HD=1, then the PON bits have to be programmed tom001.
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(HD::B0x1)
    }
}
/**Start of frame interrupt enable This bit is set and cleared by software.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SOFIE {
    ///0: LCD start-of-frame interrupt disabled
    B0x0 = 0,
    ///1: LCD start-of-frame interrupt enabled
    B0x1 = 1,
}
impl From<SOFIE> for bool {
    #[inline(always)]
    fn from(variant: SOFIE) -> Self {
        variant as u8 != 0
    }
}
///Field `SOFIE` reader - Start of frame interrupt enable This bit is set and cleared by software.
pub type SOFIE_R = crate::BitReader<SOFIE>;
impl SOFIE_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> SOFIE {
        match self.bits {
            false => SOFIE::B0x0,
            true => SOFIE::B0x1,
        }
    }
    ///LCD start-of-frame interrupt disabled
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == SOFIE::B0x0
    }
    ///LCD start-of-frame interrupt enabled
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == SOFIE::B0x1
    }
}
///Field `SOFIE` writer - Start of frame interrupt enable This bit is set and cleared by software.
pub type SOFIE_W<'a, REG> = crate::BitWriter<'a, REG, SOFIE>;
impl<'a, REG> SOFIE_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///LCD start-of-frame interrupt disabled
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(SOFIE::B0x0)
    }
    ///LCD start-of-frame interrupt enabled
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(SOFIE::B0x1)
    }
}
/**Update display done interrupt enable This bit is set and cleared by software.

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UDDIE {
    ///0: LCD Update display done interrupt disabled
    B0x0 = 0,
    ///1: LCD Update display done interrupt enabled
    B0x1 = 1,
}
impl From<UDDIE> for bool {
    #[inline(always)]
    fn from(variant: UDDIE) -> Self {
        variant as u8 != 0
    }
}
///Field `UDDIE` reader - Update display done interrupt enable This bit is set and cleared by software.
pub type UDDIE_R = crate::BitReader<UDDIE>;
impl UDDIE_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> UDDIE {
        match self.bits {
            false => UDDIE::B0x0,
            true => UDDIE::B0x1,
        }
    }
    ///LCD Update display done interrupt disabled
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == UDDIE::B0x0
    }
    ///LCD Update display done interrupt enabled
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == UDDIE::B0x1
    }
}
///Field `UDDIE` writer - Update display done interrupt enable This bit is set and cleared by software.
pub type UDDIE_W<'a, REG> = crate::BitWriter<'a, REG, UDDIE>;
impl<'a, REG> UDDIE_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    ///LCD Update display done interrupt disabled
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(UDDIE::B0x0)
    }
    ///LCD Update display done interrupt enabled
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(UDDIE::B0x1)
    }
}
/**Pulse ON duration These bits are written by software to define the pulse duration in terms of ck_ps pulses. Amshort pulse leads to lower power consumption, but displays with high internal resistance may need a longer pulse to achieve satisfactory contrast. Note that the pulse is never longer than one half prescaled LCD clock period. PON duration example with LCDCLK = 32.768mkHz and PS=0x03:

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PON {
    ///0: 0 ms
    B0x0 = 0,
    ///1: 244 ms
    B0x1 = 1,
    ///2: 488 ms
    B0x2 = 2,
    ///3: 782 ms
    B0x3 = 3,
    ///4: 976 ms
    B0x4 = 4,
    ///5: 1.22 ms
    B0x5 = 5,
    ///6: 1.46 ms
    B0x6 = 6,
    ///7: 1.71 ms
    B0x7 = 7,
}
impl From<PON> for u8 {
    #[inline(always)]
    fn from(variant: PON) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PON {
    type Ux = u8;
}
impl crate::IsEnum for PON {}
///Field `PON` reader - Pulse ON duration These bits are written by software to define the pulse duration in terms of ck_ps pulses. Amshort pulse leads to lower power consumption, but displays with high internal resistance may need a longer pulse to achieve satisfactory contrast. Note that the pulse is never longer than one half prescaled LCD clock period. PON duration example with LCDCLK = 32.768mkHz and PS=0x03:
pub type PON_R = crate::FieldReader<PON>;
impl PON_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> PON {
        match self.bits {
            0 => PON::B0x0,
            1 => PON::B0x1,
            2 => PON::B0x2,
            3 => PON::B0x3,
            4 => PON::B0x4,
            5 => PON::B0x5,
            6 => PON::B0x6,
            7 => PON::B0x7,
            _ => unreachable!(),
        }
    }
    ///0 ms
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == PON::B0x0
    }
    ///244 ms
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == PON::B0x1
    }
    ///488 ms
    #[inline(always)]
    pub fn is_b_0x2(&self) -> bool {
        *self == PON::B0x2
    }
    ///782 ms
    #[inline(always)]
    pub fn is_b_0x3(&self) -> bool {
        *self == PON::B0x3
    }
    ///976 ms
    #[inline(always)]
    pub fn is_b_0x4(&self) -> bool {
        *self == PON::B0x4
    }
    ///1.22 ms
    #[inline(always)]
    pub fn is_b_0x5(&self) -> bool {
        *self == PON::B0x5
    }
    ///1.46 ms
    #[inline(always)]
    pub fn is_b_0x6(&self) -> bool {
        *self == PON::B0x6
    }
    ///1.71 ms
    #[inline(always)]
    pub fn is_b_0x7(&self) -> bool {
        *self == PON::B0x7
    }
}
///Field `PON` writer - Pulse ON duration These bits are written by software to define the pulse duration in terms of ck_ps pulses. Amshort pulse leads to lower power consumption, but displays with high internal resistance may need a longer pulse to achieve satisfactory contrast. Note that the pulse is never longer than one half prescaled LCD clock period. PON duration example with LCDCLK = 32.768mkHz and PS=0x03:
pub type PON_W<'a, REG> = crate::FieldWriter<'a, REG, 3, PON, crate::Safe>;
impl<'a, REG> PON_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///0 ms
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(PON::B0x0)
    }
    ///244 ms
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(PON::B0x1)
    }
    ///488 ms
    #[inline(always)]
    pub fn b_0x2(self) -> &'a mut crate::W<REG> {
        self.variant(PON::B0x2)
    }
    ///782 ms
    #[inline(always)]
    pub fn b_0x3(self) -> &'a mut crate::W<REG> {
        self.variant(PON::B0x3)
    }
    ///976 ms
    #[inline(always)]
    pub fn b_0x4(self) -> &'a mut crate::W<REG> {
        self.variant(PON::B0x4)
    }
    ///1.22 ms
    #[inline(always)]
    pub fn b_0x5(self) -> &'a mut crate::W<REG> {
        self.variant(PON::B0x5)
    }
    ///1.46 ms
    #[inline(always)]
    pub fn b_0x6(self) -> &'a mut crate::W<REG> {
        self.variant(PON::B0x6)
    }
    ///1.71 ms
    #[inline(always)]
    pub fn b_0x7(self) -> &'a mut crate::W<REG> {
        self.variant(PON::B0x7)
    }
}
/**Dead time duration These bits are written by software to configure the length of the dead time between frames. During the dead time the COM and SEG voltage levels are held at 0 V to reduce the contrast without modifying the frame rate. ......

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DEAD {
    ///0: No dead time
    B0x0 = 0,
    ///1: 1 phase period dead time
    B0x1 = 1,
    ///2: 2 phase period dead time
    B0x2 = 2,
    ///7: 7 phase period dead time
    B0x7 = 7,
}
impl From<DEAD> for u8 {
    #[inline(always)]
    fn from(variant: DEAD) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DEAD {
    type Ux = u8;
}
impl crate::IsEnum for DEAD {}
///Field `DEAD` reader - Dead time duration These bits are written by software to configure the length of the dead time between frames. During the dead time the COM and SEG voltage levels are held at 0 V to reduce the contrast without modifying the frame rate. ......
pub type DEAD_R = crate::FieldReader<DEAD>;
impl DEAD_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<DEAD> {
        match self.bits {
            0 => Some(DEAD::B0x0),
            1 => Some(DEAD::B0x1),
            2 => Some(DEAD::B0x2),
            7 => Some(DEAD::B0x7),
            _ => None,
        }
    }
    ///No dead time
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == DEAD::B0x0
    }
    ///1 phase period dead time
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == DEAD::B0x1
    }
    ///2 phase period dead time
    #[inline(always)]
    pub fn is_b_0x2(&self) -> bool {
        *self == DEAD::B0x2
    }
    ///7 phase period dead time
    #[inline(always)]
    pub fn is_b_0x7(&self) -> bool {
        *self == DEAD::B0x7
    }
}
///Field `DEAD` writer - Dead time duration These bits are written by software to configure the length of the dead time between frames. During the dead time the COM and SEG voltage levels are held at 0 V to reduce the contrast without modifying the frame rate. ......
pub type DEAD_W<'a, REG> = crate::FieldWriter<'a, REG, 3, DEAD>;
impl<'a, REG> DEAD_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///No dead time
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(DEAD::B0x0)
    }
    ///1 phase period dead time
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(DEAD::B0x1)
    }
    ///2 phase period dead time
    #[inline(always)]
    pub fn b_0x2(self) -> &'a mut crate::W<REG> {
        self.variant(DEAD::B0x2)
    }
    ///7 phase period dead time
    #[inline(always)]
    pub fn b_0x7(self) -> &'a mut crate::W<REG> {
        self.variant(DEAD::B0x7)
    }
}
/**Contrast control

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CC {
    ///0: V<sub>LCD0</sub>
    B0x0 = 0,
    ///1: V<sub>LCD1</sub>
    B0x1 = 1,
    ///2: V<sub>LCD2</sub>
    B0x2 = 2,
    ///3: V<sub>LCD3</sub>
    B0x3 = 3,
    ///4: V<sub>LCD4</sub>
    B0x4 = 4,
    ///5: V<sub>LCD5</sub>
    B0x5 = 5,
    ///6: V<sub>LCD6</sub>
    B0x6 = 6,
    ///7: V<sub>LCD7</sub>
    B0x7 = 7,
}
impl From<CC> for u8 {
    #[inline(always)]
    fn from(variant: CC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CC {
    type Ux = u8;
}
impl crate::IsEnum for CC {}
///Field `CC` reader - Contrast control
pub type CC_R = crate::FieldReader<CC>;
impl CC_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> CC {
        match self.bits {
            0 => CC::B0x0,
            1 => CC::B0x1,
            2 => CC::B0x2,
            3 => CC::B0x3,
            4 => CC::B0x4,
            5 => CC::B0x5,
            6 => CC::B0x6,
            7 => CC::B0x7,
            _ => unreachable!(),
        }
    }
    ///V<sub>LCD0</sub>
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == CC::B0x0
    }
    ///V<sub>LCD1</sub>
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == CC::B0x1
    }
    ///V<sub>LCD2</sub>
    #[inline(always)]
    pub fn is_b_0x2(&self) -> bool {
        *self == CC::B0x2
    }
    ///V<sub>LCD3</sub>
    #[inline(always)]
    pub fn is_b_0x3(&self) -> bool {
        *self == CC::B0x3
    }
    ///V<sub>LCD4</sub>
    #[inline(always)]
    pub fn is_b_0x4(&self) -> bool {
        *self == CC::B0x4
    }
    ///V<sub>LCD5</sub>
    #[inline(always)]
    pub fn is_b_0x5(&self) -> bool {
        *self == CC::B0x5
    }
    ///V<sub>LCD6</sub>
    #[inline(always)]
    pub fn is_b_0x6(&self) -> bool {
        *self == CC::B0x6
    }
    ///V<sub>LCD7</sub>
    #[inline(always)]
    pub fn is_b_0x7(&self) -> bool {
        *self == CC::B0x7
    }
}
///Field `CC` writer - Contrast control
pub type CC_W<'a, REG> = crate::FieldWriter<'a, REG, 3, CC, crate::Safe>;
impl<'a, REG> CC_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///V<sub>LCD0</sub>
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(CC::B0x0)
    }
    ///V<sub>LCD1</sub>
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(CC::B0x1)
    }
    ///V<sub>LCD2</sub>
    #[inline(always)]
    pub fn b_0x2(self) -> &'a mut crate::W<REG> {
        self.variant(CC::B0x2)
    }
    ///V<sub>LCD3</sub>
    #[inline(always)]
    pub fn b_0x3(self) -> &'a mut crate::W<REG> {
        self.variant(CC::B0x3)
    }
    ///V<sub>LCD4</sub>
    #[inline(always)]
    pub fn b_0x4(self) -> &'a mut crate::W<REG> {
        self.variant(CC::B0x4)
    }
    ///V<sub>LCD5</sub>
    #[inline(always)]
    pub fn b_0x5(self) -> &'a mut crate::W<REG> {
        self.variant(CC::B0x5)
    }
    ///V<sub>LCD6</sub>
    #[inline(always)]
    pub fn b_0x6(self) -> &'a mut crate::W<REG> {
        self.variant(CC::B0x6)
    }
    ///V<sub>LCD7</sub>
    #[inline(always)]
    pub fn b_0x7(self) -> &'a mut crate::W<REG> {
        self.variant(CC::B0x7)
    }
}
/**Blink frequency selection

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BLINKF {
    ///0: f<sub>LCD</sub>/8
    B0x0 = 0,
    ///1: f<sub>LCD</sub>/16
    B0x1 = 1,
    ///2: f<sub>LCD</sub>/32
    B0x2 = 2,
    ///3: f<sub>LCD</sub>/64
    B0x3 = 3,
    ///4: f<sub>LCD</sub>/128
    B0x4 = 4,
    ///5: f<sub>LCD</sub>/256
    B0x5 = 5,
    ///6: f<sub>LCD</sub>/512
    B0x6 = 6,
    ///7: f<sub>LCD</sub>/1024
    B0x7 = 7,
}
impl From<BLINKF> for u8 {
    #[inline(always)]
    fn from(variant: BLINKF) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BLINKF {
    type Ux = u8;
}
impl crate::IsEnum for BLINKF {}
///Field `BLINKF` reader - Blink frequency selection
pub type BLINKF_R = crate::FieldReader<BLINKF>;
impl BLINKF_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> BLINKF {
        match self.bits {
            0 => BLINKF::B0x0,
            1 => BLINKF::B0x1,
            2 => BLINKF::B0x2,
            3 => BLINKF::B0x3,
            4 => BLINKF::B0x4,
            5 => BLINKF::B0x5,
            6 => BLINKF::B0x6,
            7 => BLINKF::B0x7,
            _ => unreachable!(),
        }
    }
    ///f<sub>LCD</sub>/8
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == BLINKF::B0x0
    }
    ///f<sub>LCD</sub>/16
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == BLINKF::B0x1
    }
    ///f<sub>LCD</sub>/32
    #[inline(always)]
    pub fn is_b_0x2(&self) -> bool {
        *self == BLINKF::B0x2
    }
    ///f<sub>LCD</sub>/64
    #[inline(always)]
    pub fn is_b_0x3(&self) -> bool {
        *self == BLINKF::B0x3
    }
    ///f<sub>LCD</sub>/128
    #[inline(always)]
    pub fn is_b_0x4(&self) -> bool {
        *self == BLINKF::B0x4
    }
    ///f<sub>LCD</sub>/256
    #[inline(always)]
    pub fn is_b_0x5(&self) -> bool {
        *self == BLINKF::B0x5
    }
    ///f<sub>LCD</sub>/512
    #[inline(always)]
    pub fn is_b_0x6(&self) -> bool {
        *self == BLINKF::B0x6
    }
    ///f<sub>LCD</sub>/1024
    #[inline(always)]
    pub fn is_b_0x7(&self) -> bool {
        *self == BLINKF::B0x7
    }
}
///Field `BLINKF` writer - Blink frequency selection
pub type BLINKF_W<'a, REG> = crate::FieldWriter<'a, REG, 3, BLINKF, crate::Safe>;
impl<'a, REG> BLINKF_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///f<sub>LCD</sub>/8
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(BLINKF::B0x0)
    }
    ///f<sub>LCD</sub>/16
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(BLINKF::B0x1)
    }
    ///f<sub>LCD</sub>/32
    #[inline(always)]
    pub fn b_0x2(self) -> &'a mut crate::W<REG> {
        self.variant(BLINKF::B0x2)
    }
    ///f<sub>LCD</sub>/64
    #[inline(always)]
    pub fn b_0x3(self) -> &'a mut crate::W<REG> {
        self.variant(BLINKF::B0x3)
    }
    ///f<sub>LCD</sub>/128
    #[inline(always)]
    pub fn b_0x4(self) -> &'a mut crate::W<REG> {
        self.variant(BLINKF::B0x4)
    }
    ///f<sub>LCD</sub>/256
    #[inline(always)]
    pub fn b_0x5(self) -> &'a mut crate::W<REG> {
        self.variant(BLINKF::B0x5)
    }
    ///f<sub>LCD</sub>/512
    #[inline(always)]
    pub fn b_0x6(self) -> &'a mut crate::W<REG> {
        self.variant(BLINKF::B0x6)
    }
    ///f<sub>LCD</sub>/1024
    #[inline(always)]
    pub fn b_0x7(self) -> &'a mut crate::W<REG> {
        self.variant(BLINKF::B0x7)
    }
}
/**Blink mode selection

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BLINK {
    ///0: Blink disabled
    B0x0 = 0,
    ///1: Blink enabled on SEG\[0\], COM\[0\] (1 pixel)
    B0x1 = 1,
    ///2: Blink enabled on SEG\[0\], all COMs (up to 8 pixels depending on the programmed duty)
    B0x2 = 2,
    ///3: Blink enabled on all SEGs and all COMs (all pixels)
    B0x3 = 3,
}
impl From<BLINK> for u8 {
    #[inline(always)]
    fn from(variant: BLINK) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BLINK {
    type Ux = u8;
}
impl crate::IsEnum for BLINK {}
///Field `BLINK` reader - Blink mode selection
pub type BLINK_R = crate::FieldReader<BLINK>;
impl BLINK_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> BLINK {
        match self.bits {
            0 => BLINK::B0x0,
            1 => BLINK::B0x1,
            2 => BLINK::B0x2,
            3 => BLINK::B0x3,
            _ => unreachable!(),
        }
    }
    ///Blink disabled
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == BLINK::B0x0
    }
    ///Blink enabled on SEG\[0\], COM\[0\] (1 pixel)
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == BLINK::B0x1
    }
    ///Blink enabled on SEG\[0\], all COMs (up to 8 pixels depending on the programmed duty)
    #[inline(always)]
    pub fn is_b_0x2(&self) -> bool {
        *self == BLINK::B0x2
    }
    ///Blink enabled on all SEGs and all COMs (all pixels)
    #[inline(always)]
    pub fn is_b_0x3(&self) -> bool {
        *self == BLINK::B0x3
    }
}
///Field `BLINK` writer - Blink mode selection
pub type BLINK_W<'a, REG> = crate::FieldWriter<'a, REG, 2, BLINK, crate::Safe>;
impl<'a, REG> BLINK_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///Blink disabled
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(BLINK::B0x0)
    }
    ///Blink enabled on SEG\[0\], COM\[0\] (1 pixel)
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(BLINK::B0x1)
    }
    ///Blink enabled on SEG\[0\], all COMs (up to 8 pixels depending on the programmed duty)
    #[inline(always)]
    pub fn b_0x2(self) -> &'a mut crate::W<REG> {
        self.variant(BLINK::B0x2)
    }
    ///Blink enabled on all SEGs and all COMs (all pixels)
    #[inline(always)]
    pub fn b_0x3(self) -> &'a mut crate::W<REG> {
        self.variant(BLINK::B0x3)
    }
}
/**DIV clock divider

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DIV {
    ///0: ck_div = ck_ps/16
    B0x0 = 0,
    ///1: ck_div = ck_ps/17
    B0x1 = 1,
    ///15: ck_div = ck_ps/31
    B0xF = 15,
}
impl From<DIV> for u8 {
    #[inline(always)]
    fn from(variant: DIV) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DIV {
    type Ux = u8;
}
impl crate::IsEnum for DIV {}
///Field `DIV` reader - DIV clock divider
pub type DIV_R = crate::FieldReader<DIV>;
impl DIV_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<DIV> {
        match self.bits {
            0 => Some(DIV::B0x0),
            1 => Some(DIV::B0x1),
            15 => Some(DIV::B0xF),
            _ => None,
        }
    }
    ///ck_div = ck_ps/16
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == DIV::B0x0
    }
    ///ck_div = ck_ps/17
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == DIV::B0x1
    }
    ///ck_div = ck_ps/31
    #[inline(always)]
    pub fn is_b_0x_f(&self) -> bool {
        *self == DIV::B0xF
    }
}
///Field `DIV` writer - DIV clock divider
pub type DIV_W<'a, REG> = crate::FieldWriter<'a, REG, 4, DIV>;
impl<'a, REG> DIV_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///ck_div = ck_ps/16
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(DIV::B0x0)
    }
    ///ck_div = ck_ps/17
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(DIV::B0x1)
    }
    ///ck_div = ck_ps/31
    #[inline(always)]
    pub fn b_0x_f(self) -> &'a mut crate::W<REG> {
        self.variant(DIV::B0xF)
    }
}
/**PS 16-bit prescaler

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PS {
    ///0: ck_ps = LCDCLK
    B0x0 = 0,
    ///1: ck_ps = LCDCLK/2
    B0x1 = 1,
    ///15: ck_ps = LCDCLK/32768
    B0xF = 15,
}
impl From<PS> for u8 {
    #[inline(always)]
    fn from(variant: PS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PS {
    type Ux = u8;
}
impl crate::IsEnum for PS {}
///Field `PS` reader - PS 16-bit prescaler
pub type PS_R = crate::FieldReader<PS>;
impl PS_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> Option<PS> {
        match self.bits {
            0 => Some(PS::B0x0),
            1 => Some(PS::B0x1),
            15 => Some(PS::B0xF),
            _ => None,
        }
    }
    ///ck_ps = LCDCLK
    #[inline(always)]
    pub fn is_b_0x0(&self) -> bool {
        *self == PS::B0x0
    }
    ///ck_ps = LCDCLK/2
    #[inline(always)]
    pub fn is_b_0x1(&self) -> bool {
        *self == PS::B0x1
    }
    ///ck_ps = LCDCLK/32768
    #[inline(always)]
    pub fn is_b_0x_f(&self) -> bool {
        *self == PS::B0xF
    }
}
///Field `PS` writer - PS 16-bit prescaler
pub type PS_W<'a, REG> = crate::FieldWriter<'a, REG, 4, PS>;
impl<'a, REG> PS_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///ck_ps = LCDCLK
    #[inline(always)]
    pub fn b_0x0(self) -> &'a mut crate::W<REG> {
        self.variant(PS::B0x0)
    }
    ///ck_ps = LCDCLK/2
    #[inline(always)]
    pub fn b_0x1(self) -> &'a mut crate::W<REG> {
        self.variant(PS::B0x1)
    }
    ///ck_ps = LCDCLK/32768
    #[inline(always)]
    pub fn b_0x_f(self) -> &'a mut crate::W<REG> {
        self.variant(PS::B0xF)
    }
}
impl R {
    ///Bit 0 - High drive enable This bit is written by software to enable a low resistance divider. Displays with high internal resistance may need a longer drive time to achieve satisfactory contrast. This bit is useful in this case if some additional power consumption can be tolerated.
    #[inline(always)]
    pub fn hd(&self) -> HD_R {
        HD_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - Start of frame interrupt enable This bit is set and cleared by software.
    #[inline(always)]
    pub fn sofie(&self) -> SOFIE_R {
        SOFIE_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 3 - Update display done interrupt enable This bit is set and cleared by software.
    #[inline(always)]
    pub fn uddie(&self) -> UDDIE_R {
        UDDIE_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bits 4:6 - Pulse ON duration These bits are written by software to define the pulse duration in terms of ck_ps pulses. Amshort pulse leads to lower power consumption, but displays with high internal resistance may need a longer pulse to achieve satisfactory contrast. Note that the pulse is never longer than one half prescaled LCD clock period. PON duration example with LCDCLK = 32.768mkHz and PS=0x03:
    #[inline(always)]
    pub fn pon(&self) -> PON_R {
        PON_R::new(((self.bits >> 4) & 7) as u8)
    }
    ///Bits 7:9 - Dead time duration These bits are written by software to configure the length of the dead time between frames. During the dead time the COM and SEG voltage levels are held at 0 V to reduce the contrast without modifying the frame rate. ......
    #[inline(always)]
    pub fn dead(&self) -> DEAD_R {
        DEAD_R::new(((self.bits >> 7) & 7) as u8)
    }
    ///Bits 10:12 - Contrast control
    #[inline(always)]
    pub fn cc(&self) -> CC_R {
        CC_R::new(((self.bits >> 10) & 7) as u8)
    }
    ///Bits 13:15 - Blink frequency selection
    #[inline(always)]
    pub fn blinkf(&self) -> BLINKF_R {
        BLINKF_R::new(((self.bits >> 13) & 7) as u8)
    }
    ///Bits 16:17 - Blink mode selection
    #[inline(always)]
    pub fn blink(&self) -> BLINK_R {
        BLINK_R::new(((self.bits >> 16) & 3) as u8)
    }
    ///Bits 18:21 - DIV clock divider
    #[inline(always)]
    pub fn div(&self) -> DIV_R {
        DIV_R::new(((self.bits >> 18) & 0x0f) as u8)
    }
    ///Bits 22:25 - PS 16-bit prescaler
    #[inline(always)]
    pub fn ps(&self) -> PS_R {
        PS_R::new(((self.bits >> 22) & 0x0f) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("LCD_FCR")
            .field("hd", &self.hd())
            .field("sofie", &self.sofie())
            .field("uddie", &self.uddie())
            .field("pon", &self.pon())
            .field("dead", &self.dead())
            .field("cc", &self.cc())
            .field("blinkf", &self.blinkf())
            .field("blink", &self.blink())
            .field("div", &self.div())
            .field("ps", &self.ps())
            .finish()
    }
}
impl W {
    ///Bit 0 - High drive enable This bit is written by software to enable a low resistance divider. Displays with high internal resistance may need a longer drive time to achieve satisfactory contrast. This bit is useful in this case if some additional power consumption can be tolerated.
    #[inline(always)]
    pub fn hd(&mut self) -> HD_W<'_, LCD_FCRrs> {
        HD_W::new(self, 0)
    }
    ///Bit 1 - Start of frame interrupt enable This bit is set and cleared by software.
    #[inline(always)]
    pub fn sofie(&mut self) -> SOFIE_W<'_, LCD_FCRrs> {
        SOFIE_W::new(self, 1)
    }
    ///Bit 3 - Update display done interrupt enable This bit is set and cleared by software.
    #[inline(always)]
    pub fn uddie(&mut self) -> UDDIE_W<'_, LCD_FCRrs> {
        UDDIE_W::new(self, 3)
    }
    ///Bits 4:6 - Pulse ON duration These bits are written by software to define the pulse duration in terms of ck_ps pulses. Amshort pulse leads to lower power consumption, but displays with high internal resistance may need a longer pulse to achieve satisfactory contrast. Note that the pulse is never longer than one half prescaled LCD clock period. PON duration example with LCDCLK = 32.768mkHz and PS=0x03:
    #[inline(always)]
    pub fn pon(&mut self) -> PON_W<'_, LCD_FCRrs> {
        PON_W::new(self, 4)
    }
    ///Bits 7:9 - Dead time duration These bits are written by software to configure the length of the dead time between frames. During the dead time the COM and SEG voltage levels are held at 0 V to reduce the contrast without modifying the frame rate. ......
    #[inline(always)]
    pub fn dead(&mut self) -> DEAD_W<'_, LCD_FCRrs> {
        DEAD_W::new(self, 7)
    }
    ///Bits 10:12 - Contrast control
    #[inline(always)]
    pub fn cc(&mut self) -> CC_W<'_, LCD_FCRrs> {
        CC_W::new(self, 10)
    }
    ///Bits 13:15 - Blink frequency selection
    #[inline(always)]
    pub fn blinkf(&mut self) -> BLINKF_W<'_, LCD_FCRrs> {
        BLINKF_W::new(self, 13)
    }
    ///Bits 16:17 - Blink mode selection
    #[inline(always)]
    pub fn blink(&mut self) -> BLINK_W<'_, LCD_FCRrs> {
        BLINK_W::new(self, 16)
    }
    ///Bits 18:21 - DIV clock divider
    #[inline(always)]
    pub fn div(&mut self) -> DIV_W<'_, LCD_FCRrs> {
        DIV_W::new(self, 18)
    }
    ///Bits 22:25 - PS 16-bit prescaler
    #[inline(always)]
    pub fn ps(&mut self) -> PS_W<'_, LCD_FCRrs> {
        PS_W::new(self, 22)
    }
}
/**LCD frame control register

You can [`read`](crate::Reg::read) this register and get [`lcd_fcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lcd_fcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32L471.html#LCD:LCD_FCR)*/
pub struct LCD_FCRrs;
impl crate::RegisterSpec for LCD_FCRrs {
    type Ux = u32;
}
///`read()` method returns [`lcd_fcr::R`](R) reader structure
impl crate::Readable for LCD_FCRrs {}
///`write(|w| ..)` method takes [`lcd_fcr::W`](W) writer structure
impl crate::Writable for LCD_FCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets LCD_FCR to value 0
impl crate::Resettable for LCD_FCRrs {}
