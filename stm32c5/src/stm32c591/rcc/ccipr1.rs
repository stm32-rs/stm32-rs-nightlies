///Register `CCIPR1` reader
pub type R = crate::R<CCIPR1rs>;
///Register `CCIPR1` writer
pub type W = crate::W<CCIPR1rs>;
///Field `USART1SEL` reader - USART1 kernel clock source selection
pub type USART1SEL_R = crate::FieldReader;
///Field `USART1SEL` writer - USART1 kernel clock source selection
pub type USART1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `USART2SEL` reader - USART2 kernel clock source selection
pub type USART2SEL_R = crate::FieldReader;
///Field `USART2SEL` writer - USART2 kernel clock source selection
pub type USART2SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `USART3SEL` reader - UART3 kernel clock source selection
pub type USART3SEL_R = crate::FieldReader;
///Field `USART3SEL` writer - UART3 kernel clock source selection
pub type USART3SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `UART4SEL` reader - UART4 kernel clock source selection
pub type UART4SEL_R = crate::FieldReader;
///Field `UART4SEL` writer - UART4 kernel clock source selection
pub type UART4SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `UART5SEL` reader - UART5 kernel clock source selection
pub type UART5SEL_R = crate::FieldReader;
///Field `UART5SEL` writer - UART5 kernel clock source selection
pub type UART5SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `USART6SEL` reader - USART6 kernel clock source selection
pub type USART6SEL_R = crate::FieldReader;
///Field `USART6SEL` writer - USART6 kernel clock source selection
pub type USART6SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `UART7SEL` reader - UART7 kernel clock source selection
pub type UART7SEL_R = crate::FieldReader;
///Field `UART7SEL` writer - UART7 kernel clock source selection
pub type UART7SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `LPUART1SEL` reader - LPUART1 kernel clock source selection
pub type LPUART1SEL_R = crate::FieldReader;
///Field `LPUART1SEL` writer - LPUART1 kernel clock source selection
pub type LPUART1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `SPI1SEL` reader - SPI1 kernel clock source selection
pub type SPI1SEL_R = crate::FieldReader;
///Field `SPI1SEL` writer - SPI1 kernel clock source selection
pub type SPI1SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `SPI2SEL` reader - SPI2 kernel clock source selection
pub type SPI2SEL_R = crate::FieldReader;
///Field `SPI2SEL` writer - SPI2 kernel clock source selection
pub type SPI2SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `SPI3SEL` reader - SPI3 kernel clock source selection
pub type SPI3SEL_R = crate::FieldReader;
///Field `SPI3SEL` writer - SPI3 kernel clock source selection
pub type SPI3SEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
///Field `FDCANSEL` reader - FDCAN1 and FDCAN2 kernel clock source selection
pub type FDCANSEL_R = crate::FieldReader;
///Field `FDCANSEL` writer - FDCAN1 and FDCAN2 kernel clock source selection
pub type FDCANSEL_W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    ///Bits 0:1 - USART1 kernel clock source selection
    #[inline(always)]
    pub fn usart1sel(&self) -> USART1SEL_R {
        USART1SEL_R::new((self.bits & 3) as u8)
    }
    ///Bits 2:3 - USART2 kernel clock source selection
    #[inline(always)]
    pub fn usart2sel(&self) -> USART2SEL_R {
        USART2SEL_R::new(((self.bits >> 2) & 3) as u8)
    }
    ///Bits 4:5 - UART3 kernel clock source selection
    #[inline(always)]
    pub fn usart3sel(&self) -> USART3SEL_R {
        USART3SEL_R::new(((self.bits >> 4) & 3) as u8)
    }
    ///Bits 6:7 - UART4 kernel clock source selection
    #[inline(always)]
    pub fn uart4sel(&self) -> UART4SEL_R {
        UART4SEL_R::new(((self.bits >> 6) & 3) as u8)
    }
    ///Bits 8:9 - UART5 kernel clock source selection
    #[inline(always)]
    pub fn uart5sel(&self) -> UART5SEL_R {
        UART5SEL_R::new(((self.bits >> 8) & 3) as u8)
    }
    ///Bits 10:11 - USART6 kernel clock source selection
    #[inline(always)]
    pub fn usart6sel(&self) -> USART6SEL_R {
        USART6SEL_R::new(((self.bits >> 10) & 3) as u8)
    }
    ///Bits 12:13 - UART7 kernel clock source selection
    #[inline(always)]
    pub fn uart7sel(&self) -> UART7SEL_R {
        UART7SEL_R::new(((self.bits >> 12) & 3) as u8)
    }
    ///Bits 14:15 - LPUART1 kernel clock source selection
    #[inline(always)]
    pub fn lpuart1sel(&self) -> LPUART1SEL_R {
        LPUART1SEL_R::new(((self.bits >> 14) & 3) as u8)
    }
    ///Bits 16:17 - SPI1 kernel clock source selection
    #[inline(always)]
    pub fn spi1sel(&self) -> SPI1SEL_R {
        SPI1SEL_R::new(((self.bits >> 16) & 3) as u8)
    }
    ///Bits 18:19 - SPI2 kernel clock source selection
    #[inline(always)]
    pub fn spi2sel(&self) -> SPI2SEL_R {
        SPI2SEL_R::new(((self.bits >> 18) & 3) as u8)
    }
    ///Bits 20:21 - SPI3 kernel clock source selection
    #[inline(always)]
    pub fn spi3sel(&self) -> SPI3SEL_R {
        SPI3SEL_R::new(((self.bits >> 20) & 3) as u8)
    }
    ///Bits 26:27 - FDCAN1 and FDCAN2 kernel clock source selection
    #[inline(always)]
    pub fn fdcansel(&self) -> FDCANSEL_R {
        FDCANSEL_R::new(((self.bits >> 26) & 3) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCIPR1")
            .field("usart1sel", &self.usart1sel())
            .field("usart2sel", &self.usart2sel())
            .field("usart3sel", &self.usart3sel())
            .field("uart4sel", &self.uart4sel())
            .field("uart5sel", &self.uart5sel())
            .field("usart6sel", &self.usart6sel())
            .field("uart7sel", &self.uart7sel())
            .field("lpuart1sel", &self.lpuart1sel())
            .field("spi1sel", &self.spi1sel())
            .field("spi2sel", &self.spi2sel())
            .field("spi3sel", &self.spi3sel())
            .field("fdcansel", &self.fdcansel())
            .finish()
    }
}
impl W {
    ///Bits 0:1 - USART1 kernel clock source selection
    #[inline(always)]
    pub fn usart1sel(&mut self) -> USART1SEL_W<'_, CCIPR1rs> {
        USART1SEL_W::new(self, 0)
    }
    ///Bits 2:3 - USART2 kernel clock source selection
    #[inline(always)]
    pub fn usart2sel(&mut self) -> USART2SEL_W<'_, CCIPR1rs> {
        USART2SEL_W::new(self, 2)
    }
    ///Bits 4:5 - UART3 kernel clock source selection
    #[inline(always)]
    pub fn usart3sel(&mut self) -> USART3SEL_W<'_, CCIPR1rs> {
        USART3SEL_W::new(self, 4)
    }
    ///Bits 6:7 - UART4 kernel clock source selection
    #[inline(always)]
    pub fn uart4sel(&mut self) -> UART4SEL_W<'_, CCIPR1rs> {
        UART4SEL_W::new(self, 6)
    }
    ///Bits 8:9 - UART5 kernel clock source selection
    #[inline(always)]
    pub fn uart5sel(&mut self) -> UART5SEL_W<'_, CCIPR1rs> {
        UART5SEL_W::new(self, 8)
    }
    ///Bits 10:11 - USART6 kernel clock source selection
    #[inline(always)]
    pub fn usart6sel(&mut self) -> USART6SEL_W<'_, CCIPR1rs> {
        USART6SEL_W::new(self, 10)
    }
    ///Bits 12:13 - UART7 kernel clock source selection
    #[inline(always)]
    pub fn uart7sel(&mut self) -> UART7SEL_W<'_, CCIPR1rs> {
        UART7SEL_W::new(self, 12)
    }
    ///Bits 14:15 - LPUART1 kernel clock source selection
    #[inline(always)]
    pub fn lpuart1sel(&mut self) -> LPUART1SEL_W<'_, CCIPR1rs> {
        LPUART1SEL_W::new(self, 14)
    }
    ///Bits 16:17 - SPI1 kernel clock source selection
    #[inline(always)]
    pub fn spi1sel(&mut self) -> SPI1SEL_W<'_, CCIPR1rs> {
        SPI1SEL_W::new(self, 16)
    }
    ///Bits 18:19 - SPI2 kernel clock source selection
    #[inline(always)]
    pub fn spi2sel(&mut self) -> SPI2SEL_W<'_, CCIPR1rs> {
        SPI2SEL_W::new(self, 18)
    }
    ///Bits 20:21 - SPI3 kernel clock source selection
    #[inline(always)]
    pub fn spi3sel(&mut self) -> SPI3SEL_W<'_, CCIPR1rs> {
        SPI3SEL_W::new(self, 20)
    }
    ///Bits 26:27 - FDCAN1 and FDCAN2 kernel clock source selection
    #[inline(always)]
    pub fn fdcansel(&mut self) -> FDCANSEL_W<'_, CCIPR1rs> {
        FDCANSEL_W::new(self, 26)
    }
}
/**RCC kernel clock configuration register

You can [`read`](crate::Reg::read) this register and get [`ccipr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccipr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C591.html#RCC:CCIPR1)*/
pub struct CCIPR1rs;
impl crate::RegisterSpec for CCIPR1rs {
    type Ux = u32;
}
///`read()` method returns [`ccipr1::R`](R) reader structure
impl crate::Readable for CCIPR1rs {}
///`write(|w| ..)` method takes [`ccipr1::W`](W) writer structure
impl crate::Writable for CCIPR1rs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets CCIPR1 to value 0
impl crate::Resettable for CCIPR1rs {}
