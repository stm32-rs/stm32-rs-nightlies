///Register `DMACTXCR` reader
pub type R = crate::R<DMACTXCRrs>;
///Register `DMACTXCR` writer
pub type W = crate::W<DMACTXCRrs>;
///Field `ST` reader - Start or Stop Transmission Command
pub type ST_R = crate::BitReader;
///Field `ST` writer - Start or Stop Transmission Command
pub type ST_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `OSF` reader - Operate on Second Packet
pub type OSF_R = crate::BitReader;
///Field `OSF` writer - Operate on Second Packet
pub type OSF_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TSE` reader - TCP Segmentation Enabled
pub type TSE_R = crate::BitReader;
///Field `TSE` writer - TCP Segmentation Enabled
pub type TSE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TXPBL` reader - Transmit Programmable Burst Length
pub type TXPBL_R = crate::FieldReader;
///Field `TXPBL` writer - Transmit Programmable Burst Length
pub type TXPBL_W<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    ///Bit 0 - Start or Stop Transmission Command
    #[inline(always)]
    pub fn st(&self) -> ST_R {
        ST_R::new((self.bits & 1) != 0)
    }
    ///Bit 4 - Operate on Second Packet
    #[inline(always)]
    pub fn osf(&self) -> OSF_R {
        OSF_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 12 - TCP Segmentation Enabled
    #[inline(always)]
    pub fn tse(&self) -> TSE_R {
        TSE_R::new(((self.bits >> 12) & 1) != 0)
    }
    ///Bits 16:21 - Transmit Programmable Burst Length
    #[inline(always)]
    pub fn txpbl(&self) -> TXPBL_R {
        TXPBL_R::new(((self.bits >> 16) & 0x3f) as u8)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTXCR")
            .field("st", &self.st())
            .field("osf", &self.osf())
            .field("tse", &self.tse())
            .field("txpbl", &self.txpbl())
            .finish()
    }
}
impl W {
    ///Bit 0 - Start or Stop Transmission Command
    #[inline(always)]
    pub fn st(&mut self) -> ST_W<'_, DMACTXCRrs> {
        ST_W::new(self, 0)
    }
    ///Bit 4 - Operate on Second Packet
    #[inline(always)]
    pub fn osf(&mut self) -> OSF_W<'_, DMACTXCRrs> {
        OSF_W::new(self, 4)
    }
    ///Bit 12 - TCP Segmentation Enabled
    #[inline(always)]
    pub fn tse(&mut self) -> TSE_W<'_, DMACTXCRrs> {
        TSE_W::new(self, 12)
    }
    ///Bits 16:21 - Transmit Programmable Burst Length
    #[inline(always)]
    pub fn txpbl(&mut self) -> TXPBL_W<'_, DMACTXCRrs> {
        TXPBL_W::new(self, 16)
    }
}
/**Channel transmit control register

You can [`read`](crate::Reg::read) this register and get [`dmactxcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactxcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C5A3.html#ETH:DMACTXCR)*/
pub struct DMACTXCRrs;
impl crate::RegisterSpec for DMACTXCRrs {
    type Ux = u32;
}
///`read()` method returns [`dmactxcr::R`](R) reader structure
impl crate::Readable for DMACTXCRrs {}
///`write(|w| ..)` method takes [`dmactxcr::W`](W) writer structure
impl crate::Writable for DMACTXCRrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets DMACTXCR to value 0
impl crate::Resettable for DMACTXCRrs {}
