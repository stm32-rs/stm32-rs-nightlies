///Register `CFGR2` reader
pub type R = crate::R<CFGR2rs>;
///Register `CFGR2` writer
pub type W = crate::W<CFGR2rs>;
/**LPTIM input 1 selection The IN1SEL bits control the LPTIM Input 1 multiplexer, which connects LPTIM Input 1 to one of the available inputs. For connection details refer to .

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IN1SEL {
    ///0: lptim_in1_mux0
    Mux0 = 0,
    ///1: lptim_in1_mux1
    Mux1 = 1,
    ///2: lptim_in1_mux2
    Mux2 = 2,
    ///3: lptim_in1_mux3
    Mux3 = 3,
}
impl From<IN1SEL> for u8 {
    #[inline(always)]
    fn from(variant: IN1SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for IN1SEL {
    type Ux = u8;
}
impl crate::IsEnum for IN1SEL {}
///Field `IN1SEL` reader - LPTIM input 1 selection The IN1SEL bits control the LPTIM Input 1 multiplexer, which connects LPTIM Input 1 to one of the available inputs. For connection details refer to .
pub type IN1SEL_R = crate::FieldReader<IN1SEL>;
impl IN1SEL_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> IN1SEL {
        match self.bits {
            0 => IN1SEL::Mux0,
            1 => IN1SEL::Mux1,
            2 => IN1SEL::Mux2,
            3 => IN1SEL::Mux3,
            _ => unreachable!(),
        }
    }
    ///lptim_in1_mux0
    #[inline(always)]
    pub fn is_mux0(&self) -> bool {
        *self == IN1SEL::Mux0
    }
    ///lptim_in1_mux1
    #[inline(always)]
    pub fn is_mux1(&self) -> bool {
        *self == IN1SEL::Mux1
    }
    ///lptim_in1_mux2
    #[inline(always)]
    pub fn is_mux2(&self) -> bool {
        *self == IN1SEL::Mux2
    }
    ///lptim_in1_mux3
    #[inline(always)]
    pub fn is_mux3(&self) -> bool {
        *self == IN1SEL::Mux3
    }
}
///Field `IN1SEL` writer - LPTIM input 1 selection The IN1SEL bits control the LPTIM Input 1 multiplexer, which connects LPTIM Input 1 to one of the available inputs. For connection details refer to .
pub type IN1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2, IN1SEL, crate::Safe>;
impl<'a, REG> IN1SEL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///lptim_in1_mux0
    #[inline(always)]
    pub fn mux0(self) -> &'a mut crate::W<REG> {
        self.variant(IN1SEL::Mux0)
    }
    ///lptim_in1_mux1
    #[inline(always)]
    pub fn mux1(self) -> &'a mut crate::W<REG> {
        self.variant(IN1SEL::Mux1)
    }
    ///lptim_in1_mux2
    #[inline(always)]
    pub fn mux2(self) -> &'a mut crate::W<REG> {
        self.variant(IN1SEL::Mux2)
    }
    ///lptim_in1_mux3
    #[inline(always)]
    pub fn mux3(self) -> &'a mut crate::W<REG> {
        self.variant(IN1SEL::Mux3)
    }
}
/**LPTIM input 2 selection The IN2SEL bits control the LPTIM Input 2 multiplexer, which connect LPTIM Input 2 to one of the available inputs. For connection details refer to . Note: If the LPTIM does not support encoder mode feature, these bits are reserved. Please refer to .

Value on reset: 0*/
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IN2SEL {
    ///0: lptim_in2_mux0
    Mux0 = 0,
    ///1: lptim_in2_mux1
    Mux1 = 1,
    ///2: lptim_in2_mux2
    Mux2 = 2,
    ///3: lptim_in2_mux3
    Mux3 = 3,
}
impl From<IN2SEL> for u8 {
    #[inline(always)]
    fn from(variant: IN2SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for IN2SEL {
    type Ux = u8;
}
impl crate::IsEnum for IN2SEL {}
///Field `IN2SEL` reader - LPTIM input 2 selection The IN2SEL bits control the LPTIM Input 2 multiplexer, which connect LPTIM Input 2 to one of the available inputs. For connection details refer to . Note: If the LPTIM does not support encoder mode feature, these bits are reserved. Please refer to .
pub type IN2SEL_R = crate::FieldReader<IN2SEL>;
impl IN2SEL_R {
    ///Get enumerated values variant
    #[inline(always)]
    pub const fn variant(&self) -> IN2SEL {
        match self.bits {
            0 => IN2SEL::Mux0,
            1 => IN2SEL::Mux1,
            2 => IN2SEL::Mux2,
            3 => IN2SEL::Mux3,
            _ => unreachable!(),
        }
    }
    ///lptim_in2_mux0
    #[inline(always)]
    pub fn is_mux0(&self) -> bool {
        *self == IN2SEL::Mux0
    }
    ///lptim_in2_mux1
    #[inline(always)]
    pub fn is_mux1(&self) -> bool {
        *self == IN2SEL::Mux1
    }
    ///lptim_in2_mux2
    #[inline(always)]
    pub fn is_mux2(&self) -> bool {
        *self == IN2SEL::Mux2
    }
    ///lptim_in2_mux3
    #[inline(always)]
    pub fn is_mux3(&self) -> bool {
        *self == IN2SEL::Mux3
    }
}
///Field `IN2SEL` writer - LPTIM input 2 selection The IN2SEL bits control the LPTIM Input 2 multiplexer, which connect LPTIM Input 2 to one of the available inputs. For connection details refer to . Note: If the LPTIM does not support encoder mode feature, these bits are reserved. Please refer to .
pub type IN2SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2, IN2SEL, crate::Safe>;
impl<'a, REG> IN2SEL_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    ///lptim_in2_mux0
    #[inline(always)]
    pub fn mux0(self) -> &'a mut crate::W<REG> {
        self.variant(IN2SEL::Mux0)
    }
    ///lptim_in2_mux1
    #[inline(always)]
    pub fn mux1(self) -> &'a mut crate::W<REG> {
        self.variant(IN2SEL::Mux1)
    }
    ///lptim_in2_mux2
    #[inline(always)]
    pub fn mux2(self) -> &'a mut crate::W<REG> {
        self.variant(IN2SEL::Mux2)
    }
    ///lptim_in2_mux3
    #[inline(always)]
    pub fn mux3(self) -> &'a mut crate::W<REG> {
        self.variant(IN2SEL::Mux3)
    }
}
impl R {
    ///Bits 0:1 - LPTIM input 1 selection The IN1SEL bits control the LPTIM Input 1 multiplexer, which connects LPTIM Input 1 to one of the available inputs. For connection details refer to .
    #[inline(always)]
    pub fn in1sel(&self) -> IN1SEL_R {
        IN1SEL_R::new((self.bits & 3) as u8)
    }
    ///Bits 4:5 - LPTIM input 2 selection The IN2SEL bits control the LPTIM Input 2 multiplexer, which connect LPTIM Input 2 to one of the available inputs. For connection details refer to . Note: If the LPTIM does not support encoder mode feature, these bits are reserved. Please refer to .
    #[inline(always)]
    pub fn in2sel(&self) -> IN2SEL_R {
        IN2SEL_R::new(((self.bits >> 4) & 3) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CFGR2")
            .field("in1sel", &self.in1sel())
            .field("in2sel", &self.in2sel())
            .finish()
    }
}
impl W {
    ///Bits 0:1 - LPTIM input 1 selection The IN1SEL bits control the LPTIM Input 1 multiplexer, which connects LPTIM Input 1 to one of the available inputs. For connection details refer to .
    #[inline(always)]
    pub fn in1sel(&mut self) -> IN1SEL_W<'_, CFGR2rs> {
        IN1SEL_W::new(self, 0)
    }
    ///Bits 4:5 - LPTIM input 2 selection The IN2SEL bits control the LPTIM Input 2 multiplexer, which connect LPTIM Input 2 to one of the available inputs. For connection details refer to . Note: If the LPTIM does not support encoder mode feature, these bits are reserved. Please refer to .
    #[inline(always)]
    pub fn in2sel(&mut self) -> IN2SEL_W<'_, CFGR2rs> {
        IN2SEL_W::new(self, 4)
    }
}
/**LPTIM configuration register 2

You can [`read`](crate::Reg::read) this register and get [`cfgr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfgr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32G0C1.html#LPTIM1:CFGR2)*/
pub struct CFGR2rs;
impl crate::RegisterSpec for CFGR2rs {
    type Ux = u32;
}
///`read()` method returns [`cfgr2::R`](R) reader structure
impl crate::Readable for CFGR2rs {}
///`write(|w| ..)` method takes [`cfgr2::W`](W) writer structure
impl crate::Writable for CFGR2rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CFGR2 to value 0
impl crate::Resettable for CFGR2rs {}
