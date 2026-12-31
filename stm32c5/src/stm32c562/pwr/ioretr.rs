///Register `IORETR` reader
pub type R = crate::R<IORETRrs>;
///Register `IORETR` writer
pub type W = crate::W<IORETRrs>;
///Field `IORETEN` reader - IO retention enable
pub type IORETEN_R = crate::BitReader;
///Field `IORETEN` writer - IO retention enable
pub type IORETEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `JTAGIORETEN` reader - IO retention enable for JTAG I/Os
pub type JTAGIORETEN_R = crate::BitReader;
///Field `JTAGIORETEN` writer - IO retention enable for JTAG I/Os
pub type JTAGIORETEN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - IO retention enable
    #[inline(always)]
    pub fn ioreten(&self) -> IORETEN_R {
        IORETEN_R::new((self.bits & 1) != 0)
    }
    ///Bit 16 - IO retention enable for JTAG I/Os
    #[inline(always)]
    pub fn jtagioreten(&self) -> JTAGIORETEN_R {
        JTAGIORETEN_R::new(((self.bits >> 16) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IORETR")
            .field("ioreten", &self.ioreten())
            .field("jtagioreten", &self.jtagioreten())
            .finish()
    }
}
impl W {
    ///Bit 0 - IO retention enable
    #[inline(always)]
    pub fn ioreten(&mut self) -> IORETEN_W<'_, IORETRrs> {
        IORETEN_W::new(self, 0)
    }
    ///Bit 16 - IO retention enable for JTAG I/Os
    #[inline(always)]
    pub fn jtagioreten(&mut self) -> JTAGIORETEN_W<'_, IORETRrs> {
        JTAGIORETEN_W::new(self, 16)
    }
}
/**PWR I/O retention register

You can [`read`](crate::Reg::read) this register and get [`ioretr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ioretr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C562.html#PWR:IORETR)*/
pub struct IORETRrs;
impl crate::RegisterSpec for IORETRrs {
    type Ux = u32;
}
///`read()` method returns [`ioretr::R`](R) reader structure
impl crate::Readable for IORETRrs {}
///`write(|w| ..)` method takes [`ioretr::W`](W) writer structure
impl crate::Writable for IORETRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets IORETR to value 0
impl crate::Resettable for IORETRrs {}
