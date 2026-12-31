///Register `APB1LLPENR` reader
pub type R = crate::R<APB1LLPENRrs>;
///Register `APB1LLPENR` writer
pub type W = crate::W<APB1LLPENRrs>;
///Field `TIM2LPEN` reader - TIM2 clock enable during Sleep mode
pub type TIM2LPEN_R = crate::BitReader;
///Field `TIM2LPEN` writer - TIM2 clock enable during Sleep mode
pub type TIM2LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIM3LPEN` reader - TIM3 clock enable during Sleep mode
pub type TIM3LPEN_R = crate::BitReader;
///Field `TIM3LPEN` writer - TIM3 clock enable during Sleep mode
pub type TIM3LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIM4LPEN` reader - TIM4 clock enable during Sleep mode
pub type TIM4LPEN_R = crate::BitReader;
///Field `TIM4LPEN` writer - TIM4 clock enable during Sleep mode
pub type TIM4LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIM5LPEN` reader - TIM5 clock enable during Sleep mode
pub type TIM5LPEN_R = crate::BitReader;
///Field `TIM5LPEN` writer - TIM5 clock enable during Sleep mode
pub type TIM5LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIM6LPEN` reader - TIM6 clock enable during Sleep mode
pub type TIM6LPEN_R = crate::BitReader;
///Field `TIM6LPEN` writer - TIM6 clock enable during Sleep mode
pub type TIM6LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIM7LPEN` reader - TIM7 clock enable during Sleep mode
pub type TIM7LPEN_R = crate::BitReader;
///Field `TIM7LPEN` writer - TIM7 clock enable during Sleep mode
pub type TIM7LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIM12LPEN` reader - TIM12 clock enable during Sleep mode
pub type TIM12LPEN_R = crate::BitReader;
///Field `TIM12LPEN` writer - TIM12 clock enable during Sleep mode
pub type TIM12LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WWDGLPEN` reader - WWDG clock enable during Sleep mode
pub type WWDGLPEN_R = crate::BitReader;
///Field `WWDGLPEN` writer - WWDG clock enable during Sleep mode
pub type WWDGLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SPI2LPEN` reader - SPI2 clock enable during Sleep mode
pub type SPI2LPEN_R = crate::BitReader;
///Field `SPI2LPEN` writer - SPI2 clock enable during Sleep mode
pub type SPI2LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SPI3LPEN` reader - SPI3 clock enable during Sleep mode
pub type SPI3LPEN_R = crate::BitReader;
///Field `SPI3LPEN` writer - SPI3 clock enable during Sleep mode
pub type SPI3LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `USART2LPEN` reader - USART2 clock enable during Sleep mode
pub type USART2LPEN_R = crate::BitReader;
///Field `USART2LPEN` writer - USART2 clock enable during Sleep mode
pub type USART2LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `USART3LPEN` reader - USART3 clock enable during Sleep mode
pub type USART3LPEN_R = crate::BitReader;
///Field `USART3LPEN` writer - USART3 clock enable during Sleep mode
pub type USART3LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `UART4LPEN` reader - UART4 clock enable during Sleep mode
pub type UART4LPEN_R = crate::BitReader;
///Field `UART4LPEN` writer - UART4 clock enable during Sleep mode
pub type UART4LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `UART5LPEN` reader - UART5 clock enable during Sleep mode
pub type UART5LPEN_R = crate::BitReader;
///Field `UART5LPEN` writer - UART5 clock enable during Sleep mode
pub type UART5LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `I2C1LPEN` reader - I2C1 clock enable during Sleep mode
pub type I2C1LPEN_R = crate::BitReader;
///Field `I2C1LPEN` writer - I2C1 clock enable during Sleep mode
pub type I2C1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `I2C2LPEN` reader - I2C2 clock enable during Sleep mode
pub type I2C2LPEN_R = crate::BitReader;
///Field `I2C2LPEN` writer - I2C2 clock enable during Sleep mode
pub type I2C2LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `I3C1LPEN` reader - I3C1 clock enable during Sleep mode
pub type I3C1LPEN_R = crate::BitReader;
///Field `I3C1LPEN` writer - I3C1 clock enable during Sleep mode
pub type I3C1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CRSLPEN` reader - CRS clock enable during Sleep mode
pub type CRSLPEN_R = crate::BitReader;
///Field `CRSLPEN` writer - CRS clock enable during Sleep mode
pub type CRSLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `USART6LPEN` reader - USART6 clock enable during Sleep mode
pub type USART6LPEN_R = crate::BitReader;
///Field `USART6LPEN` writer - USART6 clock enable during Sleep mode
pub type USART6LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `UART7LPEN` reader - UART7 clock enable during Sleep mode
pub type UART7LPEN_R = crate::BitReader;
///Field `UART7LPEN` writer - UART7 clock enable during Sleep mode
pub type UART7LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 0 - TIM2 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim2lpen(&self) -> TIM2LPEN_R {
        TIM2LPEN_R::new((self.bits & 1) != 0)
    }
    ///Bit 1 - TIM3 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim3lpen(&self) -> TIM3LPEN_R {
        TIM3LPEN_R::new(((self.bits >> 1) & 1) != 0)
    }
    ///Bit 2 - TIM4 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim4lpen(&self) -> TIM4LPEN_R {
        TIM4LPEN_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - TIM5 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim5lpen(&self) -> TIM5LPEN_R {
        TIM5LPEN_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - TIM6 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim6lpen(&self) -> TIM6LPEN_R {
        TIM6LPEN_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - TIM7 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim7lpen(&self) -> TIM7LPEN_R {
        TIM7LPEN_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 6 - TIM12 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim12lpen(&self) -> TIM12LPEN_R {
        TIM12LPEN_R::new(((self.bits >> 6) & 1) != 0)
    }
    ///Bit 11 - WWDG clock enable during Sleep mode
    #[inline(always)]
    pub fn wwdglpen(&self) -> WWDGLPEN_R {
        WWDGLPEN_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 14 - SPI2 clock enable during Sleep mode
    #[inline(always)]
    pub fn spi2lpen(&self) -> SPI2LPEN_R {
        SPI2LPEN_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 15 - SPI3 clock enable during Sleep mode
    #[inline(always)]
    pub fn spi3lpen(&self) -> SPI3LPEN_R {
        SPI3LPEN_R::new(((self.bits >> 15) & 1) != 0)
    }
    ///Bit 17 - USART2 clock enable during Sleep mode
    #[inline(always)]
    pub fn usart2lpen(&self) -> USART2LPEN_R {
        USART2LPEN_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 18 - USART3 clock enable during Sleep mode
    #[inline(always)]
    pub fn usart3lpen(&self) -> USART3LPEN_R {
        USART3LPEN_R::new(((self.bits >> 18) & 1) != 0)
    }
    ///Bit 19 - UART4 clock enable during Sleep mode
    #[inline(always)]
    pub fn uart4lpen(&self) -> UART4LPEN_R {
        UART4LPEN_R::new(((self.bits >> 19) & 1) != 0)
    }
    ///Bit 20 - UART5 clock enable during Sleep mode
    #[inline(always)]
    pub fn uart5lpen(&self) -> UART5LPEN_R {
        UART5LPEN_R::new(((self.bits >> 20) & 1) != 0)
    }
    ///Bit 21 - I2C1 clock enable during Sleep mode
    #[inline(always)]
    pub fn i2c1lpen(&self) -> I2C1LPEN_R {
        I2C1LPEN_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 22 - I2C2 clock enable during Sleep mode
    #[inline(always)]
    pub fn i2c2lpen(&self) -> I2C2LPEN_R {
        I2C2LPEN_R::new(((self.bits >> 22) & 1) != 0)
    }
    ///Bit 23 - I3C1 clock enable during Sleep mode
    #[inline(always)]
    pub fn i3c1lpen(&self) -> I3C1LPEN_R {
        I3C1LPEN_R::new(((self.bits >> 23) & 1) != 0)
    }
    ///Bit 24 - CRS clock enable during Sleep mode
    #[inline(always)]
    pub fn crslpen(&self) -> CRSLPEN_R {
        CRSLPEN_R::new(((self.bits >> 24) & 1) != 0)
    }
    ///Bit 25 - USART6 clock enable during Sleep mode
    #[inline(always)]
    pub fn usart6lpen(&self) -> USART6LPEN_R {
        USART6LPEN_R::new(((self.bits >> 25) & 1) != 0)
    }
    ///Bit 30 - UART7 clock enable during Sleep mode
    #[inline(always)]
    pub fn uart7lpen(&self) -> UART7LPEN_R {
        UART7LPEN_R::new(((self.bits >> 30) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("APB1LLPENR")
            .field("tim2lpen", &self.tim2lpen())
            .field("tim3lpen", &self.tim3lpen())
            .field("tim4lpen", &self.tim4lpen())
            .field("tim5lpen", &self.tim5lpen())
            .field("tim6lpen", &self.tim6lpen())
            .field("tim7lpen", &self.tim7lpen())
            .field("tim12lpen", &self.tim12lpen())
            .field("wwdglpen", &self.wwdglpen())
            .field("spi2lpen", &self.spi2lpen())
            .field("spi3lpen", &self.spi3lpen())
            .field("usart2lpen", &self.usart2lpen())
            .field("usart3lpen", &self.usart3lpen())
            .field("uart4lpen", &self.uart4lpen())
            .field("uart5lpen", &self.uart5lpen())
            .field("i2c1lpen", &self.i2c1lpen())
            .field("i2c2lpen", &self.i2c2lpen())
            .field("i3c1lpen", &self.i3c1lpen())
            .field("crslpen", &self.crslpen())
            .field("usart6lpen", &self.usart6lpen())
            .field("uart7lpen", &self.uart7lpen())
            .finish()
    }
}
impl W {
    ///Bit 0 - TIM2 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim2lpen(&mut self) -> TIM2LPEN_W<'_, APB1LLPENRrs> {
        TIM2LPEN_W::new(self, 0)
    }
    ///Bit 1 - TIM3 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim3lpen(&mut self) -> TIM3LPEN_W<'_, APB1LLPENRrs> {
        TIM3LPEN_W::new(self, 1)
    }
    ///Bit 2 - TIM4 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim4lpen(&mut self) -> TIM4LPEN_W<'_, APB1LLPENRrs> {
        TIM4LPEN_W::new(self, 2)
    }
    ///Bit 3 - TIM5 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim5lpen(&mut self) -> TIM5LPEN_W<'_, APB1LLPENRrs> {
        TIM5LPEN_W::new(self, 3)
    }
    ///Bit 4 - TIM6 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim6lpen(&mut self) -> TIM6LPEN_W<'_, APB1LLPENRrs> {
        TIM6LPEN_W::new(self, 4)
    }
    ///Bit 5 - TIM7 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim7lpen(&mut self) -> TIM7LPEN_W<'_, APB1LLPENRrs> {
        TIM7LPEN_W::new(self, 5)
    }
    ///Bit 6 - TIM12 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim12lpen(&mut self) -> TIM12LPEN_W<'_, APB1LLPENRrs> {
        TIM12LPEN_W::new(self, 6)
    }
    ///Bit 11 - WWDG clock enable during Sleep mode
    #[inline(always)]
    pub fn wwdglpen(&mut self) -> WWDGLPEN_W<'_, APB1LLPENRrs> {
        WWDGLPEN_W::new(self, 11)
    }
    ///Bit 14 - SPI2 clock enable during Sleep mode
    #[inline(always)]
    pub fn spi2lpen(&mut self) -> SPI2LPEN_W<'_, APB1LLPENRrs> {
        SPI2LPEN_W::new(self, 14)
    }
    ///Bit 15 - SPI3 clock enable during Sleep mode
    #[inline(always)]
    pub fn spi3lpen(&mut self) -> SPI3LPEN_W<'_, APB1LLPENRrs> {
        SPI3LPEN_W::new(self, 15)
    }
    ///Bit 17 - USART2 clock enable during Sleep mode
    #[inline(always)]
    pub fn usart2lpen(&mut self) -> USART2LPEN_W<'_, APB1LLPENRrs> {
        USART2LPEN_W::new(self, 17)
    }
    ///Bit 18 - USART3 clock enable during Sleep mode
    #[inline(always)]
    pub fn usart3lpen(&mut self) -> USART3LPEN_W<'_, APB1LLPENRrs> {
        USART3LPEN_W::new(self, 18)
    }
    ///Bit 19 - UART4 clock enable during Sleep mode
    #[inline(always)]
    pub fn uart4lpen(&mut self) -> UART4LPEN_W<'_, APB1LLPENRrs> {
        UART4LPEN_W::new(self, 19)
    }
    ///Bit 20 - UART5 clock enable during Sleep mode
    #[inline(always)]
    pub fn uart5lpen(&mut self) -> UART5LPEN_W<'_, APB1LLPENRrs> {
        UART5LPEN_W::new(self, 20)
    }
    ///Bit 21 - I2C1 clock enable during Sleep mode
    #[inline(always)]
    pub fn i2c1lpen(&mut self) -> I2C1LPEN_W<'_, APB1LLPENRrs> {
        I2C1LPEN_W::new(self, 21)
    }
    ///Bit 22 - I2C2 clock enable during Sleep mode
    #[inline(always)]
    pub fn i2c2lpen(&mut self) -> I2C2LPEN_W<'_, APB1LLPENRrs> {
        I2C2LPEN_W::new(self, 22)
    }
    ///Bit 23 - I3C1 clock enable during Sleep mode
    #[inline(always)]
    pub fn i3c1lpen(&mut self) -> I3C1LPEN_W<'_, APB1LLPENRrs> {
        I3C1LPEN_W::new(self, 23)
    }
    ///Bit 24 - CRS clock enable during Sleep mode
    #[inline(always)]
    pub fn crslpen(&mut self) -> CRSLPEN_W<'_, APB1LLPENRrs> {
        CRSLPEN_W::new(self, 24)
    }
    ///Bit 25 - USART6 clock enable during Sleep mode
    #[inline(always)]
    pub fn usart6lpen(&mut self) -> USART6LPEN_W<'_, APB1LLPENRrs> {
        USART6LPEN_W::new(self, 25)
    }
    ///Bit 30 - UART7 clock enable during Sleep mode
    #[inline(always)]
    pub fn uart7lpen(&mut self) -> UART7LPEN_W<'_, APB1LLPENRrs> {
        UART7LPEN_W::new(self, 30)
    }
}
/**RCC APB1 sleep clock register

You can [`read`](crate::Reg::read) this register and get [`apb1llpenr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb1llpenr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#RCC:APB1LLPENR)*/
pub struct APB1LLPENRrs;
impl crate::RegisterSpec for APB1LLPENRrs {
    type Ux = u32;
}
///`read()` method returns [`apb1llpenr::R`](R) reader structure
impl crate::Readable for APB1LLPENRrs {}
///`write(|w| ..)` method takes [`apb1llpenr::W`](W) writer structure
impl crate::Writable for APB1LLPENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets APB1LLPENR to value 0x43fe_c87f
impl crate::Resettable for APB1LLPENRrs {
    const RESET_VALUE: u32 = 0x43fe_c87f;
}
