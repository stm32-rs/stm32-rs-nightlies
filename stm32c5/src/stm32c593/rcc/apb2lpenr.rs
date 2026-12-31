///Register `APB2LPENR` reader
pub type R = crate::R<APB2LPENRrs>;
///Register `APB2LPENR` writer
pub type W = crate::W<APB2LPENRrs>;
///Field `TIM1LPEN` reader - TIM1 clock enable during Sleep mode
pub type TIM1LPEN_R = crate::BitReader;
///Field `TIM1LPEN` writer - TIM1 clock enable during Sleep mode
pub type TIM1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SPI1LPEN` reader - SPI1 clock enable during Sleep mode
pub type SPI1LPEN_R = crate::BitReader;
///Field `SPI1LPEN` writer - SPI1 clock enable during Sleep mode
pub type SPI1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIM8LPEN` reader - TIM8 clock enable during Sleep mode
pub type TIM8LPEN_R = crate::BitReader;
///Field `TIM8LPEN` writer - TIM8 clock enable during Sleep mode
pub type TIM8LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `USART1LPEN` reader - USART1 clock enable during Sleep mode
pub type USART1LPEN_R = crate::BitReader;
///Field `USART1LPEN` writer - USART1 clock enable during Sleep mode
pub type USART1LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIM15LPEN` reader - TIM15 clock enable during Sleep mode
pub type TIM15LPEN_R = crate::BitReader;
///Field `TIM15LPEN` writer - TIM15 clock enable during Sleep mode
pub type TIM15LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIM16LPEN` reader - TIM16 clock enable during Sleep mode
pub type TIM16LPEN_R = crate::BitReader;
///Field `TIM16LPEN` writer - TIM16 clock enable during Sleep mode
pub type TIM16LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TIM17LPEN` reader - TIM17 clock enable during Sleep mode
pub type TIM17LPEN_R = crate::BitReader;
///Field `TIM17LPEN` writer - TIM17 clock enable during Sleep mode
pub type TIM17LPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `USBLPEN` reader - USB clock enable during Sleep mode
pub type USBLPEN_R = crate::BitReader;
///Field `USBLPEN` writer - USB clock enable during Sleep mode
pub type USBLPEN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 11 - TIM1 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim1lpen(&self) -> TIM1LPEN_R {
        TIM1LPEN_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 12 - SPI1 clock enable during Sleep mode
    #[inline(always)]
    pub fn spi1lpen(&self) -> SPI1LPEN_R {
        SPI1LPEN_R::new(((self.bits >> 12) & 1) != 0)
    }
    ///Bit 13 - TIM8 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim8lpen(&self) -> TIM8LPEN_R {
        TIM8LPEN_R::new(((self.bits >> 13) & 1) != 0)
    }
    ///Bit 14 - USART1 clock enable during Sleep mode
    #[inline(always)]
    pub fn usart1lpen(&self) -> USART1LPEN_R {
        USART1LPEN_R::new(((self.bits >> 14) & 1) != 0)
    }
    ///Bit 16 - TIM15 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim15lpen(&self) -> TIM15LPEN_R {
        TIM15LPEN_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bit 17 - TIM16 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim16lpen(&self) -> TIM16LPEN_R {
        TIM16LPEN_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 18 - TIM17 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim17lpen(&self) -> TIM17LPEN_R {
        TIM17LPEN_R::new(((self.bits >> 18) & 1) != 0)
    }
    ///Bit 24 - USB clock enable during Sleep mode
    #[inline(always)]
    pub fn usblpen(&self) -> USBLPEN_R {
        USBLPEN_R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("APB2LPENR")
            .field("tim1lpen", &self.tim1lpen())
            .field("spi1lpen", &self.spi1lpen())
            .field("tim8lpen", &self.tim8lpen())
            .field("usart1lpen", &self.usart1lpen())
            .field("tim15lpen", &self.tim15lpen())
            .field("tim16lpen", &self.tim16lpen())
            .field("tim17lpen", &self.tim17lpen())
            .field("usblpen", &self.usblpen())
            .finish()
    }
}
impl W {
    ///Bit 11 - TIM1 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim1lpen(&mut self) -> TIM1LPEN_W<'_, APB2LPENRrs> {
        TIM1LPEN_W::new(self, 11)
    }
    ///Bit 12 - SPI1 clock enable during Sleep mode
    #[inline(always)]
    pub fn spi1lpen(&mut self) -> SPI1LPEN_W<'_, APB2LPENRrs> {
        SPI1LPEN_W::new(self, 12)
    }
    ///Bit 13 - TIM8 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim8lpen(&mut self) -> TIM8LPEN_W<'_, APB2LPENRrs> {
        TIM8LPEN_W::new(self, 13)
    }
    ///Bit 14 - USART1 clock enable during Sleep mode
    #[inline(always)]
    pub fn usart1lpen(&mut self) -> USART1LPEN_W<'_, APB2LPENRrs> {
        USART1LPEN_W::new(self, 14)
    }
    ///Bit 16 - TIM15 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim15lpen(&mut self) -> TIM15LPEN_W<'_, APB2LPENRrs> {
        TIM15LPEN_W::new(self, 16)
    }
    ///Bit 17 - TIM16 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim16lpen(&mut self) -> TIM16LPEN_W<'_, APB2LPENRrs> {
        TIM16LPEN_W::new(self, 17)
    }
    ///Bit 18 - TIM17 clock enable during Sleep mode
    #[inline(always)]
    pub fn tim17lpen(&mut self) -> TIM17LPEN_W<'_, APB2LPENRrs> {
        TIM17LPEN_W::new(self, 18)
    }
    ///Bit 24 - USB clock enable during Sleep mode
    #[inline(always)]
    pub fn usblpen(&mut self) -> USBLPEN_W<'_, APB2LPENRrs> {
        USBLPEN_W::new(self, 24)
    }
}
/**RCC APB2 sleep clock register

You can [`read`](crate::Reg::read) this register and get [`apb2lpenr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb2lpenr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C593.html#RCC:APB2LPENR)*/
pub struct APB2LPENRrs;
impl crate::RegisterSpec for APB2LPENRrs {
    type Ux = u32;
}
///`read()` method returns [`apb2lpenr::R`](R) reader structure
impl crate::Readable for APB2LPENRrs {}
///`write(|w| ..)` method takes [`apb2lpenr::W`](W) writer structure
impl crate::Writable for APB2LPENRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets APB2LPENR to value 0x0107_7800
impl crate::Resettable for APB2LPENRrs {
    const RESET_VALUE: u32 = 0x0107_7800;
}
