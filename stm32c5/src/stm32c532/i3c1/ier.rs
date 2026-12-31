///Register `IER` reader
pub type R = crate::R<IERrs>;
///Register `IER` writer
pub type W = crate::W<IERrs>;
///Field `CFNFIE` reader - C-FIFO not full interrupt enable when the I3C acts as controller
pub type CFNFIE_R = crate::BitReader;
///Field `CFNFIE` writer - C-FIFO not full interrupt enable when the I3C acts as controller
pub type CFNFIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `SFNEIE` reader - S-FIFO not empty interrupt enable when the I3C acts as controller
pub type SFNEIE_R = crate::BitReader;
///Field `SFNEIE` writer - S-FIFO not empty interrupt enable when the I3C acts as controller
pub type SFNEIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `TXFNFIE` reader - TX-FIFO not full interrupt enable (whatever the I3C acts as controller/target)
pub type TXFNFIE_R = crate::BitReader;
///Field `TXFNFIE` writer - TX-FIFO not full interrupt enable (whatever the I3C acts as controller/target)
pub type TXFNFIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RXFNEIE` reader - RX-FIFO not empty interrupt enable (whatever the I3C acts as controller/target)
pub type RXFNEIE_R = crate::BitReader;
///Field `RXFNEIE` writer - RX-FIFO not empty interrupt enable (whatever the I3C acts as controller/target)
pub type RXFNEIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `FCIE` reader - frame complete interrupt enable (whatever the I3C acts as controller/target)
pub type FCIE_R = crate::BitReader;
///Field `FCIE` writer - frame complete interrupt enable (whatever the I3C acts as controller/target)
pub type FCIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RXTGTENDIE` reader - target-initiated read end interrupt enable (when the I3C acts as controller)
pub type RXTGTENDIE_R = crate::BitReader;
///Field `RXTGTENDIE` writer - target-initiated read end interrupt enable (when the I3C acts as controller)
pub type RXTGTENDIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ERRIE` reader - error interrupt enable (whatever the I3C acts as controller/target)
pub type ERRIE_R = crate::BitReader;
///Field `ERRIE` writer - error interrupt enable (whatever the I3C acts as controller/target)
pub type ERRIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `IBIIE` reader - IBI request interrupt enable (when the I3C acts as controller)
pub type IBIIE_R = crate::BitReader;
///Field `IBIIE` writer - IBI request interrupt enable (when the I3C acts as controller)
pub type IBIIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `IBIENDIE` reader - IBI end interrupt enable (when the I3C acts as target)
pub type IBIENDIE_R = crate::BitReader;
///Field `IBIENDIE` writer - IBI end interrupt enable (when the I3C acts as target)
pub type IBIENDIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CRIE` reader - Controller-role request interrupt enable (when the I3C acts as controller)
pub type CRIE_R = crate::BitReader;
///Field `CRIE` writer - Controller-role request interrupt enable (when the I3C acts as controller)
pub type CRIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `CRUPDIE` reader - Controller-role update interrupt enable (when the I3C acts as target)
pub type CRUPDIE_R = crate::BitReader;
///Field `CRUPDIE` writer - Controller-role update interrupt enable (when the I3C acts as target)
pub type CRUPDIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `HJIE` reader - Hot-join interrupt enable (when the I3C acts as controller)
pub type HJIE_R = crate::BitReader;
///Field `HJIE` writer - Hot-join interrupt enable (when the I3C acts as controller)
pub type HJIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `WKPIE` reader - Wake-up interrupt enable (when the I3C acts as target)
pub type WKPIE_R = crate::BitReader;
///Field `WKPIE` writer - Wake-up interrupt enable (when the I3C acts as target)
pub type WKPIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GETIE` reader - GETxxx CCC interrupt enable (except GETSTATUS of format 1) (when the I3C acts as target)
pub type GETIE_R = crate::BitReader;
///Field `GETIE` writer - GETxxx CCC interrupt enable (except GETSTATUS of format 1) (when the I3C acts as target)
pub type GETIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `STAIE` reader - format 1 GETSTATUS CCC interrupt enable (when the I3C acts as target)
pub type STAIE_R = crate::BitReader;
///Field `STAIE` writer - format 1 GETSTATUS CCC interrupt enable (when the I3C acts as target)
pub type STAIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `DAUPDIE` reader - ENTDAA/RSTDAA/SETNEWDA CCC interrupt enable (when the I3C acts as target)
pub type DAUPDIE_R = crate::BitReader;
///Field `DAUPDIE` writer - ENTDAA/RSTDAA/SETNEWDA CCC interrupt enable (when the I3C acts as target)
pub type DAUPDIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MWLUPDIE` reader - SETMWL CCC interrupt enable (when the I3C acts as target)
pub type MWLUPDIE_R = crate::BitReader;
///Field `MWLUPDIE` writer - SETMWL CCC interrupt enable (when the I3C acts as target)
pub type MWLUPDIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `MRLUPDIE` reader - SETMRL CCC interrupt enable (when the I3C acts as target)
pub type MRLUPDIE_R = crate::BitReader;
///Field `MRLUPDIE` writer - SETMRL CCC interrupt enable (when the I3C acts as target)
pub type MRLUPDIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `RSTIE` reader - reset pattern interrupt enable (when the I3C acts as target)
pub type RSTIE_R = crate::BitReader;
///Field `RSTIE` writer - reset pattern interrupt enable (when the I3C acts as target)
pub type RSTIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `ASUPDIE` reader - ENTASx CCC interrupt enable (when the I3C acts as target)
pub type ASUPDIE_R = crate::BitReader;
///Field `ASUPDIE` writer - ENTASx CCC interrupt enable (when the I3C acts as target)
pub type ASUPDIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `INTUPDIE` reader - ENEC/DISEC CCC interrupt enable (when the I3C acts as target)
pub type INTUPDIE_R = crate::BitReader;
///Field `INTUPDIE` writer - ENEC/DISEC CCC interrupt enable (when the I3C acts as target)
pub type INTUPDIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `DEFIE` reader - DEFTGTS CCC interrupt enable (when the I3C acts as target)
pub type DEFIE_R = crate::BitReader;
///Field `DEFIE` writer - DEFTGTS CCC interrupt enable (when the I3C acts as target)
pub type DEFIE_W<'a, REG> = crate::BitWriter<'a, REG>;
///Field `GRPIE` reader - DEFGRPA CCC interrupt enable (when the I3C acts as target)
pub type GRPIE_R = crate::BitReader;
///Field `GRPIE` writer - DEFGRPA CCC interrupt enable (when the I3C acts as target)
pub type GRPIE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    ///Bit 2 - C-FIFO not full interrupt enable when the I3C acts as controller
    #[inline(always)]
    pub fn cfnfie(&self) -> CFNFIE_R {
        CFNFIE_R::new(((self.bits >> 2) & 1) != 0)
    }
    ///Bit 3 - S-FIFO not empty interrupt enable when the I3C acts as controller
    #[inline(always)]
    pub fn sfneie(&self) -> SFNEIE_R {
        SFNEIE_R::new(((self.bits >> 3) & 1) != 0)
    }
    ///Bit 4 - TX-FIFO not full interrupt enable (whatever the I3C acts as controller/target)
    #[inline(always)]
    pub fn txfnfie(&self) -> TXFNFIE_R {
        TXFNFIE_R::new(((self.bits >> 4) & 1) != 0)
    }
    ///Bit 5 - RX-FIFO not empty interrupt enable (whatever the I3C acts as controller/target)
    #[inline(always)]
    pub fn rxfneie(&self) -> RXFNEIE_R {
        RXFNEIE_R::new(((self.bits >> 5) & 1) != 0)
    }
    ///Bit 9 - frame complete interrupt enable (whatever the I3C acts as controller/target)
    #[inline(always)]
    pub fn fcie(&self) -> FCIE_R {
        FCIE_R::new(((self.bits >> 9) & 1) != 0)
    }
    ///Bit 10 - target-initiated read end interrupt enable (when the I3C acts as controller)
    #[inline(always)]
    pub fn rxtgtendie(&self) -> RXTGTENDIE_R {
        RXTGTENDIE_R::new(((self.bits >> 10) & 1) != 0)
    }
    ///Bit 11 - error interrupt enable (whatever the I3C acts as controller/target)
    #[inline(always)]
    pub fn errie(&self) -> ERRIE_R {
        ERRIE_R::new(((self.bits >> 11) & 1) != 0)
    }
    ///Bit 15 - IBI request interrupt enable (when the I3C acts as controller)
    #[inline(always)]
    pub fn ibiie(&self) -> IBIIE_R {
        IBIIE_R::new(((self.bits >> 15) & 1) != 0)
    }
    ///Bit 16 - IBI end interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn ibiendie(&self) -> IBIENDIE_R {
        IBIENDIE_R::new(((self.bits >> 16) & 1) != 0)
    }
    ///Bit 17 - Controller-role request interrupt enable (when the I3C acts as controller)
    #[inline(always)]
    pub fn crie(&self) -> CRIE_R {
        CRIE_R::new(((self.bits >> 17) & 1) != 0)
    }
    ///Bit 18 - Controller-role update interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn crupdie(&self) -> CRUPDIE_R {
        CRUPDIE_R::new(((self.bits >> 18) & 1) != 0)
    }
    ///Bit 19 - Hot-join interrupt enable (when the I3C acts as controller)
    #[inline(always)]
    pub fn hjie(&self) -> HJIE_R {
        HJIE_R::new(((self.bits >> 19) & 1) != 0)
    }
    ///Bit 21 - Wake-up interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn wkpie(&self) -> WKPIE_R {
        WKPIE_R::new(((self.bits >> 21) & 1) != 0)
    }
    ///Bit 22 - GETxxx CCC interrupt enable (except GETSTATUS of format 1) (when the I3C acts as target)
    #[inline(always)]
    pub fn getie(&self) -> GETIE_R {
        GETIE_R::new(((self.bits >> 22) & 1) != 0)
    }
    ///Bit 23 - format 1 GETSTATUS CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn staie(&self) -> STAIE_R {
        STAIE_R::new(((self.bits >> 23) & 1) != 0)
    }
    ///Bit 24 - ENTDAA/RSTDAA/SETNEWDA CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn daupdie(&self) -> DAUPDIE_R {
        DAUPDIE_R::new(((self.bits >> 24) & 1) != 0)
    }
    ///Bit 25 - SETMWL CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn mwlupdie(&self) -> MWLUPDIE_R {
        MWLUPDIE_R::new(((self.bits >> 25) & 1) != 0)
    }
    ///Bit 26 - SETMRL CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn mrlupdie(&self) -> MRLUPDIE_R {
        MRLUPDIE_R::new(((self.bits >> 26) & 1) != 0)
    }
    ///Bit 27 - reset pattern interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn rstie(&self) -> RSTIE_R {
        RSTIE_R::new(((self.bits >> 27) & 1) != 0)
    }
    ///Bit 28 - ENTASx CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn asupdie(&self) -> ASUPDIE_R {
        ASUPDIE_R::new(((self.bits >> 28) & 1) != 0)
    }
    ///Bit 29 - ENEC/DISEC CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn intupdie(&self) -> INTUPDIE_R {
        INTUPDIE_R::new(((self.bits >> 29) & 1) != 0)
    }
    ///Bit 30 - DEFTGTS CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn defie(&self) -> DEFIE_R {
        DEFIE_R::new(((self.bits >> 30) & 1) != 0)
    }
    ///Bit 31 - DEFGRPA CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn grpie(&self) -> GRPIE_R {
        GRPIE_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IER")
            .field("cfnfie", &self.cfnfie())
            .field("sfneie", &self.sfneie())
            .field("txfnfie", &self.txfnfie())
            .field("rxfneie", &self.rxfneie())
            .field("fcie", &self.fcie())
            .field("rxtgtendie", &self.rxtgtendie())
            .field("errie", &self.errie())
            .field("ibiie", &self.ibiie())
            .field("ibiendie", &self.ibiendie())
            .field("crie", &self.crie())
            .field("crupdie", &self.crupdie())
            .field("hjie", &self.hjie())
            .field("wkpie", &self.wkpie())
            .field("getie", &self.getie())
            .field("staie", &self.staie())
            .field("daupdie", &self.daupdie())
            .field("mwlupdie", &self.mwlupdie())
            .field("mrlupdie", &self.mrlupdie())
            .field("rstie", &self.rstie())
            .field("asupdie", &self.asupdie())
            .field("intupdie", &self.intupdie())
            .field("defie", &self.defie())
            .field("grpie", &self.grpie())
            .finish()
    }
}
impl W {
    ///Bit 2 - C-FIFO not full interrupt enable when the I3C acts as controller
    #[inline(always)]
    pub fn cfnfie(&mut self) -> CFNFIE_W<'_, IERrs> {
        CFNFIE_W::new(self, 2)
    }
    ///Bit 3 - S-FIFO not empty interrupt enable when the I3C acts as controller
    #[inline(always)]
    pub fn sfneie(&mut self) -> SFNEIE_W<'_, IERrs> {
        SFNEIE_W::new(self, 3)
    }
    ///Bit 4 - TX-FIFO not full interrupt enable (whatever the I3C acts as controller/target)
    #[inline(always)]
    pub fn txfnfie(&mut self) -> TXFNFIE_W<'_, IERrs> {
        TXFNFIE_W::new(self, 4)
    }
    ///Bit 5 - RX-FIFO not empty interrupt enable (whatever the I3C acts as controller/target)
    #[inline(always)]
    pub fn rxfneie(&mut self) -> RXFNEIE_W<'_, IERrs> {
        RXFNEIE_W::new(self, 5)
    }
    ///Bit 9 - frame complete interrupt enable (whatever the I3C acts as controller/target)
    #[inline(always)]
    pub fn fcie(&mut self) -> FCIE_W<'_, IERrs> {
        FCIE_W::new(self, 9)
    }
    ///Bit 10 - target-initiated read end interrupt enable (when the I3C acts as controller)
    #[inline(always)]
    pub fn rxtgtendie(&mut self) -> RXTGTENDIE_W<'_, IERrs> {
        RXTGTENDIE_W::new(self, 10)
    }
    ///Bit 11 - error interrupt enable (whatever the I3C acts as controller/target)
    #[inline(always)]
    pub fn errie(&mut self) -> ERRIE_W<'_, IERrs> {
        ERRIE_W::new(self, 11)
    }
    ///Bit 15 - IBI request interrupt enable (when the I3C acts as controller)
    #[inline(always)]
    pub fn ibiie(&mut self) -> IBIIE_W<'_, IERrs> {
        IBIIE_W::new(self, 15)
    }
    ///Bit 16 - IBI end interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn ibiendie(&mut self) -> IBIENDIE_W<'_, IERrs> {
        IBIENDIE_W::new(self, 16)
    }
    ///Bit 17 - Controller-role request interrupt enable (when the I3C acts as controller)
    #[inline(always)]
    pub fn crie(&mut self) -> CRIE_W<'_, IERrs> {
        CRIE_W::new(self, 17)
    }
    ///Bit 18 - Controller-role update interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn crupdie(&mut self) -> CRUPDIE_W<'_, IERrs> {
        CRUPDIE_W::new(self, 18)
    }
    ///Bit 19 - Hot-join interrupt enable (when the I3C acts as controller)
    #[inline(always)]
    pub fn hjie(&mut self) -> HJIE_W<'_, IERrs> {
        HJIE_W::new(self, 19)
    }
    ///Bit 21 - Wake-up interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn wkpie(&mut self) -> WKPIE_W<'_, IERrs> {
        WKPIE_W::new(self, 21)
    }
    ///Bit 22 - GETxxx CCC interrupt enable (except GETSTATUS of format 1) (when the I3C acts as target)
    #[inline(always)]
    pub fn getie(&mut self) -> GETIE_W<'_, IERrs> {
        GETIE_W::new(self, 22)
    }
    ///Bit 23 - format 1 GETSTATUS CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn staie(&mut self) -> STAIE_W<'_, IERrs> {
        STAIE_W::new(self, 23)
    }
    ///Bit 24 - ENTDAA/RSTDAA/SETNEWDA CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn daupdie(&mut self) -> DAUPDIE_W<'_, IERrs> {
        DAUPDIE_W::new(self, 24)
    }
    ///Bit 25 - SETMWL CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn mwlupdie(&mut self) -> MWLUPDIE_W<'_, IERrs> {
        MWLUPDIE_W::new(self, 25)
    }
    ///Bit 26 - SETMRL CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn mrlupdie(&mut self) -> MRLUPDIE_W<'_, IERrs> {
        MRLUPDIE_W::new(self, 26)
    }
    ///Bit 27 - reset pattern interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn rstie(&mut self) -> RSTIE_W<'_, IERrs> {
        RSTIE_W::new(self, 27)
    }
    ///Bit 28 - ENTASx CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn asupdie(&mut self) -> ASUPDIE_W<'_, IERrs> {
        ASUPDIE_W::new(self, 28)
    }
    ///Bit 29 - ENEC/DISEC CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn intupdie(&mut self) -> INTUPDIE_W<'_, IERrs> {
        INTUPDIE_W::new(self, 29)
    }
    ///Bit 30 - DEFTGTS CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn defie(&mut self) -> DEFIE_W<'_, IERrs> {
        DEFIE_W::new(self, 30)
    }
    ///Bit 31 - DEFGRPA CCC interrupt enable (when the I3C acts as target)
    #[inline(always)]
    pub fn grpie(&mut self) -> GRPIE_W<'_, IERrs> {
        GRPIE_W::new(self, 31)
    }
}
/**I3C interrupt enable register

You can [`read`](crate::Reg::read) this register and get [`ier::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ier::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).

See register [structure](https://stm32-rs.github.io/stm32-rs/STM32C532.html#I3C1:IER)*/
pub struct IERrs;
impl crate::RegisterSpec for IERrs {
    type Ux = u32;
}
///`read()` method returns [`ier::R`](R) reader structure
impl crate::Readable for IERrs {}
///`write(|w| ..)` method takes [`ier::W`](W) writer structure
impl crate::Writable for IERrs {
    type Safety = crate::Unsafe;
}
///`reset()` method sets IER to value 0
impl crate::Resettable for IERrs {}
