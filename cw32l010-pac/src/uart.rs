/*
MIT License

Copyright (c) 2026 cw32l010-rs contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

*/
// Generated from SVD 1.2, with svd2pac 0.8.0 on Tue, 10 Nov 2026 17:28:20 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common;
#[allow(unused_imports)]
use crate::common::{
    AsPtr as _, NoBitfieldReg as _, Read as _, Reg as _, RegisterValue as _, ResetValue as _,
    Write as _,
};
#[doc = r"desc UART1"]
unsafe impl ::core::marker::Send for super::Uart {}
unsafe impl ::core::marker::Sync for super::Uart {}
impl super::Uart {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Control register1"]
    #[inline(always)]
    pub fn cr1(&self) -> &'static self::Cr1T {
        unsafe { self::Cr1T::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "Control register2"]
    #[inline(always)]
    pub fn cr2(&self) -> &'static self::Cr2T {
        unsafe { self::Cr2T::from_ptr(self._svd2pac_as_ptr().add(4usize)) }
    }

    #[doc = "Control register3"]
    #[inline(always)]
    pub fn cr3(&self) -> &'static self::Cr3T {
        unsafe { self::Cr3T::from_ptr(self._svd2pac_as_ptr().add(56usize)) }
    }

    #[doc = "desc BRRI"]
    #[inline(always)]
    pub fn brri(&self) -> &'static self::BrriT {
        unsafe { self::BrriT::from_ptr(self._svd2pac_as_ptr().add(12usize)) }
    }

    #[doc = "desc BRRF"]
    #[inline(always)]
    pub fn brrf(&self) -> &'static self::BrrfT {
        unsafe { self::BrrfT::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }

    #[doc = "desc TIMARR"]
    #[inline(always)]
    pub fn timarr(&self) -> &'static self::TimarrT {
        unsafe { self::TimarrT::from_ptr(self._svd2pac_as_ptr().add(20usize)) }
    }

    #[doc = "desc TIMCNT"]
    #[inline(always)]
    pub fn timcnt(&self) -> &'static self::TimcntT {
        unsafe { self::TimcntT::from_ptr(self._svd2pac_as_ptr().add(24usize)) }
    }

    #[doc = "Data reg for read"]
    #[inline(always)]
    pub fn rdr(&self) -> &'static self::RdrT {
        unsafe { self::RdrT::from_ptr(self._svd2pac_as_ptr().add(36usize)) }
    }

    #[doc = "Data reg for write"]
    #[inline(always)]
    pub fn tdr(&self) -> &'static self::TdrT {
        unsafe { self::TdrT::from_ptr(self._svd2pac_as_ptr().add(40usize)) }
    }

    #[doc = "Slave addr"]
    #[inline(always)]
    pub fn addr(&self) -> &'static self::AddrT {
        unsafe { self::AddrT::from_ptr(self._svd2pac_as_ptr().add(48usize)) }
    }

    #[doc = "Slave addr mask"]
    #[inline(always)]
    pub fn mask(&self) -> &'static self::MaskT {
        unsafe { self::MaskT::from_ptr(self._svd2pac_as_ptr().add(52usize)) }
    }

    #[doc = "Interrupt enable register"]
    #[inline(always)]
    pub fn ier(&self) -> &'static self::IerT {
        unsafe { self::IerT::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "Interrupt status register"]
    #[inline(always)]
    pub fn isr(&self) -> &'static self::IsrT {
        unsafe { self::IsrT::from_ptr(self._svd2pac_as_ptr().add(28usize)) }
    }

    #[doc = "Interrupt flag clear register"]
    #[inline(always)]
    pub fn icr(&self) -> &'static self::IcrT {
        unsafe { self::IcrT::from_ptr(self._svd2pac_as_ptr().add(32usize)) }
    }

    #[doc = "desc RXMATCH"]
    #[inline(always)]
    pub fn rxmatch(&self) -> &'static self::RxmatchT {
        unsafe { self::RxmatchT::from_ptr(self._svd2pac_as_ptr().add(60usize)) }
    }
}

#[doc = "Control register1"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cr1 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Cr1 {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct Cr1T;
unsafe impl crate::common::AsPtr for Cr1T {}
impl crate::common::Reg<Cr1> for Cr1T {}

unsafe impl crate::common::Read<Cr1> for Cr1T {}
unsafe impl crate::common::Write<Cr1> for Cr1T {}
impl Cr1 {
    #[doc = "desc SYNC"]
    #[inline(always)]
    pub fn sync(self) -> crate::common::RegisterFieldBool<14, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SOURCE"]
    #[inline(always)]
    pub fn source(self) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<12, 0x3, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SIGNAL"]
    #[inline(always)]
    pub fn signal(self) -> crate::common::RegisterFieldBool<11, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OVER"]
    #[inline(always)]
    pub fn over(self) -> crate::common::RegisterField<9, 0x3, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<9, 0x3, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc START"]
    #[inline(always)]
    pub fn start(self) -> crate::common::RegisterFieldBool<8, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc MSBF"]
    #[inline(always)]
    pub fn msbf(self) -> crate::common::RegisterFieldBool<7, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CHLEN"]
    #[inline(always)]
    pub fn chlen(self) -> crate::common::RegisterFieldBool<6, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc STOP"]
    #[inline(always)]
    pub fn stop(self) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<4, 0x3, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc PARITYEN"]
    #[inline(always)]
    pub fn parityen(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PARITY"]
    #[inline(always)]
    pub fn parity(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RXEN"]
    #[inline(always)]
    pub fn rxen(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TXEN"]
    #[inline(always)]
    pub fn txen(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr1> for Cr1T {
    #[inline(always)]
    fn reset_value(&self) -> Cr1 {
        Cr1::new(0)
    }
}

#[doc = "Control register2"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cr2 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Cr2 {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct Cr2T;
unsafe impl crate::common::AsPtr for Cr2T {}
impl crate::common::Reg<Cr2> for Cr2T {}

unsafe impl crate::common::Read<Cr2> for Cr2T {}
unsafe impl crate::common::Write<Cr2> for Cr2T {}
impl Cr2 {
    #[doc = "desc RXSRC"]
    #[inline(always)]
    pub fn rxsrc(self) -> crate::common::RegisterField<15, 0x7, 1, 0, u8, u8, Cr2, common::RW> {
        crate::common::RegisterField::<15, 0x7, 1, 0, u8, u8, Cr2, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc LOOP"]
    #[inline(always)]
    pub fn r#loop(self) -> crate::common::RegisterFieldBool<14, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ADCTX"]
    #[inline(always)]
    pub fn adctx(self) -> crate::common::RegisterFieldBool<13, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ADCRX"]
    #[inline(always)]
    pub fn adcrx(self) -> crate::common::RegisterFieldBool<12, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SWAP"]
    #[inline(always)]
    pub fn swap(self) -> crate::common::RegisterFieldBool<11, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TIMCR"]
    #[inline(always)]
    pub fn timcr(self) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Cr2, common::RW> {
        crate::common::RegisterField::<8, 0x7, 1, 0, u8, u8, Cr2, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc TXINV"]
    #[inline(always)]
    pub fn txinv(self) -> crate::common::RegisterFieldBool<5, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RXINV"]
    #[inline(always)]
    pub fn rxinv(self) -> crate::common::RegisterFieldBool<4, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RTSEN"]
    #[inline(always)]
    pub fn rtsen(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CTSEN"]
    #[inline(always)]
    pub fn ctsen(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RXMATCHEN"]
    #[inline(always)]
    pub fn rxmatchen(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ADDREN"]
    #[inline(always)]
    pub fn addren(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr2> for Cr2T {
    #[inline(always)]
    fn reset_value(&self) -> Cr2 {
        Cr2::new(0)
    }
}

#[doc = "Control register3"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cr3 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Cr3 {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct Cr3T;
unsafe impl crate::common::AsPtr for Cr3T {}
impl crate::common::Reg<Cr3> for Cr3T {}

unsafe impl crate::common::Read<Cr3> for Cr3T {}
unsafe impl crate::common::Write<Cr3> for Cr3T {}
impl Cr3 {
    #[doc = "desc BRKL"]
    #[inline(always)]
    pub fn brkl(self) -> crate::common::RegisterFieldBool<8, 1, 0, Cr3, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Cr3, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LIN"]
    #[inline(always)]
    pub fn lin(self) -> crate::common::RegisterFieldBool<7, 1, 0, Cr3, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Cr3, common::RW>::from_register(self, 0)
    }

    #[doc = "desc DETIME"]
    #[inline(always)]
    pub fn detime(self) -> crate::common::RegisterField<2, 0x1f, 1, 0, u8, u8, Cr3, common::RW> {
        crate::common::RegisterField::<2, 0x1f, 1, 0, u8, u8, Cr3, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc DEP"]
    #[inline(always)]
    pub fn dep(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr3, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cr3, common::RW>::from_register(self, 0)
    }

    #[doc = "desc DEM"]
    #[inline(always)]
    pub fn dem(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr3, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr3, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr3> for Cr3T {
    #[inline(always)]
    fn reset_value(&self) -> Cr3 {
        Cr3::new(0)
    }
}

#[doc = "desc BRRI"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Brri {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Brri {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct BrriT;
unsafe impl crate::common::AsPtr for BrriT {}
impl crate::common::Reg<Brri> for BrriT {}

unsafe impl crate::common::Read<Brri> for BrriT {}
unsafe impl crate::common::Write<Brri> for BrriT {}
impl Brri {
    #[doc = "desc BRRI"]
    #[inline(always)]
    pub fn brri(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Brri, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Brri, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Brri> for BrriT {
    #[inline(always)]
    fn reset_value(&self) -> Brri {
        Brri::new(0)
    }
}

#[doc = "desc BRRF"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Brrf {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Brrf {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct BrrfT;
unsafe impl crate::common::AsPtr for BrrfT {}
impl crate::common::Reg<Brrf> for BrrfT {}

unsafe impl crate::common::Read<Brrf> for BrrfT {}
unsafe impl crate::common::Write<Brrf> for BrrfT {}
impl Brrf {
    #[doc = "desc BRRF"]
    #[inline(always)]
    pub fn brrf(self) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Brrf, common::RW> {
        crate::common::RegisterField::<0, 0xf, 1, 0, u8, u8, Brrf, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Brrf> for BrrfT {
    #[inline(always)]
    fn reset_value(&self) -> Brrf {
        Brrf::new(0)
    }
}

#[doc = "desc TIMARR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Timarr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Timarr {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct TimarrT;
unsafe impl crate::common::AsPtr for TimarrT {}
impl crate::common::Reg<Timarr> for TimarrT {}

unsafe impl crate::common::Read<Timarr> for TimarrT {}
unsafe impl crate::common::Write<Timarr> for TimarrT {}
impl Timarr {
    #[doc = "desc TIMARR"]
    #[inline(always)]
    pub fn timarr(
        self,
    ) -> crate::common::RegisterField<0, 0xffffff, 1, 0, u32, u32, Timarr, common::RW> {
        crate::common::RegisterField::<0,0xffffff,1,0,u32,u32,Timarr,common::RW>::from_register(self,0)
    }
}
impl crate::common::ResetValue<Timarr> for TimarrT {
    #[inline(always)]
    fn reset_value(&self) -> Timarr {
        Timarr::new(0)
    }
}

#[doc = "desc TIMCNT"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Timcnt {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Timcnt {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct TimcntT;
unsafe impl crate::common::AsPtr for TimcntT {}
impl crate::common::Reg<Timcnt> for TimcntT {}

unsafe impl crate::common::Read<Timcnt> for TimcntT {}
impl Timcnt {
    #[doc = "desc TIMCNT"]
    #[inline(always)]
    pub fn timcnt(
        self,
    ) -> crate::common::RegisterField<0, 0xffffff, 1, 0, u32, u32, Timcnt, common::R> {
        crate::common::RegisterField::<0,0xffffff,1,0,u32,u32,Timcnt,common::R>::from_register(self,0)
    }
}
impl crate::common::ResetValue<Timcnt> for TimcntT {
    #[inline(always)]
    fn reset_value(&self) -> Timcnt {
        Timcnt::new(0)
    }
}

#[doc = "Data reg for read"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rdr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Rdr {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct RdrT;
unsafe impl crate::common::AsPtr for RdrT {}
impl crate::common::Reg<Rdr> for RdrT {}

unsafe impl crate::common::Read<Rdr> for RdrT {}
impl Rdr {
    #[doc = "desc RDR"]
    #[inline(always)]
    pub fn rdr(self) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, Rdr, common::R> {
        crate::common::RegisterField::<0, 0x1ff, 1, 0, u16, u16, Rdr, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Rdr> for RdrT {
    #[inline(always)]
    fn reset_value(&self) -> Rdr {
        Rdr::new(0)
    }
}

#[doc = "Data reg for write"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tdr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Tdr {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct TdrT;
unsafe impl crate::common::AsPtr for TdrT {}
impl crate::common::Reg<Tdr> for TdrT {}

unsafe impl crate::common::Write<Tdr> for TdrT {}
impl Tdr {
    #[doc = "desc BREAK"]
    #[inline(always)]
    pub fn r#break(self) -> crate::common::RegisterFieldBool<10, 1, 0, Tdr, common::W> {
        crate::common::RegisterFieldBool::<10, 1, 0, Tdr, common::W>::from_register(self, 0)
    }

    #[doc = "desc IDLE"]
    #[inline(always)]
    pub fn idle(self) -> crate::common::RegisterFieldBool<9, 1, 0, Tdr, common::W> {
        crate::common::RegisterFieldBool::<9, 1, 0, Tdr, common::W>::from_register(self, 0)
    }

    #[doc = "desc TDR"]
    #[inline(always)]
    pub fn tdr(self) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, Tdr, common::W> {
        crate::common::RegisterField::<0, 0x1ff, 1, 0, u16, u16, Tdr, common::W>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Tdr> for TdrT {
    #[inline(always)]
    fn reset_value(&self) -> Tdr {
        Tdr::new(0)
    }
}

#[doc = "Slave addr"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Addr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Addr {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct AddrT;
unsafe impl crate::common::AsPtr for AddrT {}
impl crate::common::Reg<Addr> for AddrT {}

unsafe impl crate::common::Read<Addr> for AddrT {}
unsafe impl crate::common::Write<Addr> for AddrT {}
impl Addr {
    #[doc = "desc ADDR"]
    #[inline(always)]
    pub fn addr(self) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Addr, common::RW> {
        crate::common::RegisterField::<0, 0xff, 1, 0, u8, u8, Addr, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Addr> for AddrT {
    #[inline(always)]
    fn reset_value(&self) -> Addr {
        Addr::new(0)
    }
}

#[doc = "Slave addr mask"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mask {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Mask {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct MaskT;
unsafe impl crate::common::AsPtr for MaskT {}
impl crate::common::Reg<Mask> for MaskT {}

unsafe impl crate::common::Read<Mask> for MaskT {}
unsafe impl crate::common::Write<Mask> for MaskT {}
impl Mask {
    #[doc = "desc MASK"]
    #[inline(always)]
    pub fn mask(self) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Mask, common::RW> {
        crate::common::RegisterField::<0, 0xff, 1, 0, u8, u8, Mask, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Mask> for MaskT {
    #[inline(always)]
    fn reset_value(&self) -> Mask {
        Mask::new(0)
    }
}

#[doc = "Interrupt enable register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ier {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ier {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct IerT;
unsafe impl crate::common::AsPtr for IerT {}
impl crate::common::Reg<Ier> for IerT {}

unsafe impl crate::common::Read<Ier> for IerT {}
unsafe impl crate::common::Write<Ier> for IerT {}
impl Ier {
    #[doc = "desc RXMATCH"]
    #[inline(always)]
    pub fn rxmatch(self) -> crate::common::RegisterFieldBool<12, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ORE"]
    #[inline(always)]
    pub fn ore(self) -> crate::common::RegisterFieldBool<11, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc NE"]
    #[inline(always)]
    pub fn ne(self) -> crate::common::RegisterFieldBool<10, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PE"]
    #[inline(always)]
    pub fn pe(self) -> crate::common::RegisterFieldBool<9, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FE"]
    #[inline(always)]
    pub fn fe(self) -> crate::common::RegisterFieldBool<8, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CTS"]
    #[inline(always)]
    pub fn cts(self) -> crate::common::RegisterFieldBool<7, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TIMOV"]
    #[inline(always)]
    pub fn timov(self) -> crate::common::RegisterFieldBool<6, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BAUD"]
    #[inline(always)]
    pub fn baud(self) -> crate::common::RegisterFieldBool<5, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RXBRK"]
    #[inline(always)]
    pub fn rxbrk(self) -> crate::common::RegisterFieldBool<4, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RXIDLE"]
    #[inline(always)]
    pub fn rxidle(self) -> crate::common::RegisterFieldBool<3, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RC"]
    #[inline(always)]
    pub fn rc(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TC"]
    #[inline(always)]
    pub fn tc(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TXE"]
    #[inline(always)]
    pub fn txe(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ier, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Ier> for IerT {
    #[inline(always)]
    fn reset_value(&self) -> Ier {
        Ier::new(0)
    }
}

#[doc = "Interrupt status register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Isr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Isr {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct IsrT;
unsafe impl crate::common::AsPtr for IsrT {}
impl crate::common::Reg<Isr> for IsrT {}

unsafe impl crate::common::Read<Isr> for IsrT {}
impl Isr {
    #[doc = "desc CTSLV"]
    #[inline(always)]
    pub fn ctslv(self) -> crate::common::RegisterFieldBool<15, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<15, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc TXBUSY"]
    #[inline(always)]
    pub fn txbusy(self) -> crate::common::RegisterFieldBool<14, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<14, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc SLVMATCH"]
    #[inline(always)]
    pub fn slvmatch(self) -> crate::common::RegisterFieldBool<13, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<13, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc RXMATCH"]
    #[inline(always)]
    pub fn rxmatch(self) -> crate::common::RegisterFieldBool<12, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<12, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc ORE"]
    #[inline(always)]
    pub fn ore(self) -> crate::common::RegisterFieldBool<11, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<11, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc NE"]
    #[inline(always)]
    pub fn ne(self) -> crate::common::RegisterFieldBool<10, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<10, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc PE"]
    #[inline(always)]
    pub fn pe(self) -> crate::common::RegisterFieldBool<9, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<9, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc FE"]
    #[inline(always)]
    pub fn fe(self) -> crate::common::RegisterFieldBool<8, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<8, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CTS"]
    #[inline(always)]
    pub fn cts(self) -> crate::common::RegisterFieldBool<7, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<7, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc TIMOV"]
    #[inline(always)]
    pub fn timov(self) -> crate::common::RegisterFieldBool<6, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc BAUD"]
    #[inline(always)]
    pub fn baud(self) -> crate::common::RegisterFieldBool<5, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc RXBRK"]
    #[inline(always)]
    pub fn rxbrk(self) -> crate::common::RegisterFieldBool<4, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc RXIDLE"]
    #[inline(always)]
    pub fn rxidle(self) -> crate::common::RegisterFieldBool<3, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc RC"]
    #[inline(always)]
    pub fn rc(self) -> crate::common::RegisterFieldBool<2, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc TC"]
    #[inline(always)]
    pub fn tc(self) -> crate::common::RegisterFieldBool<1, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc TXE"]
    #[inline(always)]
    pub fn txe(self) -> crate::common::RegisterFieldBool<0, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Isr, common::R>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Isr> for IsrT {
    #[inline(always)]
    fn reset_value(&self) -> Isr {
        Isr::new(0)
    }
}

#[doc = "Interrupt flag clear register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Icr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Icr {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct IcrT;
unsafe impl crate::common::AsPtr for IcrT {}
impl crate::common::Reg<Icr> for IcrT {}

unsafe impl crate::common::Read<Icr> for IcrT {}
unsafe impl crate::common::Write<Icr> for IcrT {}
impl Icr {
    #[doc = "desc RXMATCH"]
    #[inline(always)]
    pub fn rxmatch(self) -> crate::common::RegisterFieldBool<12, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ORE"]
    #[inline(always)]
    pub fn ore(self) -> crate::common::RegisterFieldBool<11, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc NE"]
    #[inline(always)]
    pub fn ne(self) -> crate::common::RegisterFieldBool<10, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PE"]
    #[inline(always)]
    pub fn pe(self) -> crate::common::RegisterFieldBool<9, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FE"]
    #[inline(always)]
    pub fn fe(self) -> crate::common::RegisterFieldBool<8, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CTS"]
    #[inline(always)]
    pub fn cts(self) -> crate::common::RegisterFieldBool<7, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TIMOV"]
    #[inline(always)]
    pub fn timov(self) -> crate::common::RegisterFieldBool<6, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BAUD"]
    #[inline(always)]
    pub fn baud(self) -> crate::common::RegisterFieldBool<5, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RXBRK"]
    #[inline(always)]
    pub fn rxbrk(self) -> crate::common::RegisterFieldBool<4, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RXIDLE"]
    #[inline(always)]
    pub fn rxidle(self) -> crate::common::RegisterFieldBool<3, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RC"]
    #[inline(always)]
    pub fn rc(self) -> crate::common::RegisterFieldBool<2, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TC"]
    #[inline(always)]
    pub fn tc(self) -> crate::common::RegisterFieldBool<1, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Icr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Icr> for IcrT {
    #[inline(always)]
    fn reset_value(&self) -> Icr {
        Icr::new(0)
    }
}

#[doc = "desc RXMATCH"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rxmatch {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Rxmatch {
    type DataType = u32;

    fn inner_mut(&mut self) -> (&mut Self::DataType, &mut Self::DataType) {
        (&mut self.data, &mut self.mask)
    }

    fn inner(&self) -> (Self::DataType, Self::DataType) {
        (self.data, self.mask)
    }

    fn new(data: Self::DataType) -> Self {
        Self { data, mask: 0x0 }
    }
}

#[doc(hidden)]
pub struct RxmatchT;
unsafe impl crate::common::AsPtr for RxmatchT {}
impl crate::common::Reg<Rxmatch> for RxmatchT {}

unsafe impl crate::common::Read<Rxmatch> for RxmatchT {}
unsafe impl crate::common::Write<Rxmatch> for RxmatchT {}
impl Rxmatch {
    #[doc = "desc RXMATCH"]
    #[inline(always)]
    pub fn rxmatch(
        self,
    ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, Rxmatch, common::RW> {
        crate::common::RegisterField::<0, 0x1ff, 1, 0, u16, u16, Rxmatch, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Rxmatch> for RxmatchT {
    #[inline(always)]
    fn reset_value(&self) -> Rxmatch {
        Rxmatch::new(0)
    }
}
