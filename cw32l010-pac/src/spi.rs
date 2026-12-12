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
#[doc = r"desc SPI"]
unsafe impl ::core::marker::Send for super::Spi {}
unsafe impl ::core::marker::Sync for super::Spi {}
impl super::Spi {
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

    #[doc = "desc CR3"]
    #[inline(always)]
    pub fn cr3(&self) -> &'static self::Cr3T {
        unsafe { self::Cr3T::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "Slave slect register"]
    #[inline(always)]
    pub fn ssi(&self) -> &'static self::SsiT {
        unsafe { self::SsiT::from_ptr(self._svd2pac_as_ptr().add(12usize)) }
    }

    #[doc = "Interrupt enable register"]
    #[inline(always)]
    pub fn ier(&self) -> &'static self::IerT {
        unsafe { self::IerT::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }

    #[doc = "Interrupt status register"]
    #[inline(always)]
    pub fn isr(&self) -> &'static self::IsrT {
        unsafe { self::IsrT::from_ptr(self._svd2pac_as_ptr().add(20usize)) }
    }

    #[doc = "Interrupt flag clear register"]
    #[inline(always)]
    pub fn icr(&self) -> &'static self::IcrT {
        unsafe { self::IcrT::from_ptr(self._svd2pac_as_ptr().add(24usize)) }
    }

    #[doc = "Data register"]
    #[inline(always)]
    pub fn dr(&self) -> &'static self::DrT {
        unsafe { self::DrT::from_ptr(self._svd2pac_as_ptr().add(28usize)) }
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
    #[doc = "desc SMP"]
    #[inline(always)]
    pub fn smp(self) -> crate::common::RegisterFieldBool<20, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc MISOHD"]
    #[inline(always)]
    pub fn misohd(self) -> crate::common::RegisterFieldBool<19, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<19, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FLTEN"]
    #[inline(always)]
    pub fn flten(self) -> crate::common::RegisterFieldBool<18, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<18, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc MODE"]
    #[inline(always)]
    pub fn mode(self) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<16, 0x3, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc GAP"]
    #[inline(always)]
    pub fn gap(self) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<12, 0xf, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc WIDTH"]
    #[inline(always)]
    pub fn width(self) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<8, 0xf, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc LSBF"]
    #[inline(always)]
    pub fn lsbf(self) -> crate::common::RegisterFieldBool<7, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BR"]
    #[inline(always)]
    pub fn br(self) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<4, 0x7, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc CPOL"]
    #[inline(always)]
    pub fn cpol(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CPHA"]
    #[inline(always)]
    pub fn cpha(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SSM"]
    #[inline(always)]
    pub fn ssm(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc MSTR"]
    #[inline(always)]
    pub fn mstr(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr1, common::RW> {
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
    #[doc = "desc ADCTX"]
    #[inline(always)]
    pub fn adctx(self) -> crate::common::RegisterFieldBool<4, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ADCRX"]
    #[inline(always)]
    pub fn adcrx(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc EN"]
    #[inline(always)]
    pub fn en(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr2> for Cr2T {
    #[inline(always)]
    fn reset_value(&self) -> Cr2 {
        Cr2::new(0)
    }
}

#[doc = "desc CR3"]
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
    #[doc = "desc HDOE"]
    #[inline(always)]
    pub fn hdoe(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr3, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr3, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr3> for Cr3T {
    #[inline(always)]
    fn reset_value(&self) -> Cr3 {
        Cr3::new(0)
    }
}

#[doc = "Slave slect register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ssi {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ssi {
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
pub struct SsiT;
unsafe impl crate::common::AsPtr for SsiT {}
impl crate::common::Reg<Ssi> for SsiT {}

unsafe impl crate::common::Read<Ssi> for SsiT {}
unsafe impl crate::common::Write<Ssi> for SsiT {}
impl Ssi {
    #[doc = "desc SSI"]
    #[inline(always)]
    pub fn ssi(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ssi, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ssi, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Ssi> for SsiT {
    #[inline(always)]
    fn reset_value(&self) -> Ssi {
        Ssi::new(0)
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
    #[doc = "desc MODF"]
    #[inline(always)]
    pub fn modf(self) -> crate::common::RegisterFieldBool<7, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SSERR"]
    #[inline(always)]
    pub fn sserr(self) -> crate::common::RegisterFieldBool<6, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OV"]
    #[inline(always)]
    pub fn ov(self) -> crate::common::RegisterFieldBool<5, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UD"]
    #[inline(always)]
    pub fn ud(self) -> crate::common::RegisterFieldBool<4, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SSR"]
    #[inline(always)]
    pub fn ssr(self) -> crate::common::RegisterFieldBool<3, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SSF"]
    #[inline(always)]
    pub fn ssf(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RXNE"]
    #[inline(always)]
    pub fn rxne(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ier, common::RW> {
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
    #[doc = "desc SSLVL"]
    #[inline(always)]
    pub fn sslvl(self) -> crate::common::RegisterFieldBool<9, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<9, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc BUSY"]
    #[inline(always)]
    pub fn busy(self) -> crate::common::RegisterFieldBool<8, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<8, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc MODF"]
    #[inline(always)]
    pub fn modf(self) -> crate::common::RegisterFieldBool<7, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<7, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc SSERR"]
    #[inline(always)]
    pub fn sserr(self) -> crate::common::RegisterFieldBool<6, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc OV"]
    #[inline(always)]
    pub fn ov(self) -> crate::common::RegisterFieldBool<5, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc UD"]
    #[inline(always)]
    pub fn ud(self) -> crate::common::RegisterFieldBool<4, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc SSR"]
    #[inline(always)]
    pub fn ssr(self) -> crate::common::RegisterFieldBool<3, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc SSF"]
    #[inline(always)]
    pub fn ssf(self) -> crate::common::RegisterFieldBool<2, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc RXNE"]
    #[inline(always)]
    pub fn rxne(self) -> crate::common::RegisterFieldBool<1, 1, 0, Isr, common::R> {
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
    #[doc = "desc MODF"]
    #[inline(always)]
    pub fn modf(self) -> crate::common::RegisterFieldBool<7, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SSERR"]
    #[inline(always)]
    pub fn sserr(self) -> crate::common::RegisterFieldBool<6, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OV"]
    #[inline(always)]
    pub fn ov(self) -> crate::common::RegisterFieldBool<5, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UD"]
    #[inline(always)]
    pub fn ud(self) -> crate::common::RegisterFieldBool<4, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SSR"]
    #[inline(always)]
    pub fn ssr(self) -> crate::common::RegisterFieldBool<3, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SSF"]
    #[inline(always)]
    pub fn ssf(self) -> crate::common::RegisterFieldBool<2, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RXNE"]
    #[inline(always)]
    pub fn rxne(self) -> crate::common::RegisterFieldBool<1, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FLUSH"]
    #[inline(always)]
    pub fn flush(self) -> crate::common::RegisterFieldBool<0, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Icr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Icr> for IcrT {
    #[inline(always)]
    fn reset_value(&self) -> Icr {
        Icr::new(0)
    }
}

#[doc = "Data register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Dr {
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
pub struct DrT;
unsafe impl crate::common::AsPtr for DrT {}
impl crate::common::Reg<Dr> for DrT {}

unsafe impl crate::common::Read<Dr> for DrT {}
unsafe impl crate::common::Write<Dr> for DrT {}
impl Dr {
    #[doc = "desc DR"]
    #[inline(always)]
    pub fn dr(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Dr, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Dr, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Dr> for DrT {
    #[inline(always)]
    fn reset_value(&self) -> Dr {
        Dr::new(0)
    }
}
