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
#[doc = r"desc LPTIM"]
unsafe impl ::core::marker::Send for super::Lptim {}
unsafe impl ::core::marker::Sync for super::Lptim {}
impl super::Lptim {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "desc ISR"]
    #[inline(always)]
    pub fn isr(&self) -> &'static self::IsrT {
        unsafe { self::IsrT::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "desc ICR"]
    #[inline(always)]
    pub fn icr(&self) -> &'static self::IcrT {
        unsafe { self::IcrT::from_ptr(self._svd2pac_as_ptr().add(4usize)) }
    }

    #[doc = "desc IER"]
    #[inline(always)]
    pub fn ier(&self) -> &'static self::IerT {
        unsafe { self::IerT::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "desc CFGR"]
    #[inline(always)]
    pub fn cfgr(&self) -> &'static self::CfgrT {
        unsafe { self::CfgrT::from_ptr(self._svd2pac_as_ptr().add(12usize)) }
    }

    #[doc = "desc CR"]
    #[inline(always)]
    pub fn cr(&self) -> &'static self::CrT {
        unsafe { self::CrT::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }

    #[doc = "desc CMP"]
    #[inline(always)]
    pub fn cmp(&self) -> &'static self::CmpT {
        unsafe { self::CmpT::from_ptr(self._svd2pac_as_ptr().add(20usize)) }
    }

    #[doc = "desc ARR"]
    #[inline(always)]
    pub fn arr(&self) -> &'static self::ArrT {
        unsafe { self::ArrT::from_ptr(self._svd2pac_as_ptr().add(24usize)) }
    }

    #[doc = "desc CNT"]
    #[inline(always)]
    pub fn cnt(&self) -> &'static self::CntT {
        unsafe { self::CntT::from_ptr(self._svd2pac_as_ptr().add(28usize)) }
    }
}

#[doc = "desc ISR"]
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
    #[doc = "desc DIR"]
    #[inline(always)]
    pub fn dir(self) -> crate::common::RegisterField<7, 0x3, 1, 0, u8, u8, Isr, common::R> {
        crate::common::RegisterField::<7, 0x3, 1, 0, u8, u8, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc DOWN"]
    #[inline(always)]
    pub fn down(self) -> crate::common::RegisterFieldBool<6, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc UP"]
    #[inline(always)]
    pub fn up(self) -> crate::common::RegisterFieldBool<5, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc ARROK"]
    #[inline(always)]
    pub fn arrok(self) -> crate::common::RegisterFieldBool<4, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CMPOK"]
    #[inline(always)]
    pub fn cmpok(self) -> crate::common::RegisterFieldBool<3, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc EXTTRIG"]
    #[inline(always)]
    pub fn exttrig(self) -> crate::common::RegisterFieldBool<2, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc ARRM"]
    #[inline(always)]
    pub fn arrm(self) -> crate::common::RegisterFieldBool<1, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CMPM"]
    #[inline(always)]
    pub fn cmpm(self) -> crate::common::RegisterFieldBool<0, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Isr, common::R>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Isr> for IsrT {
    #[inline(always)]
    fn reset_value(&self) -> Isr {
        Isr::new(0)
    }
}

#[doc = "desc ICR"]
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
    #[doc = "desc DOWN"]
    #[inline(always)]
    pub fn down(self) -> crate::common::RegisterFieldBool<6, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UP"]
    #[inline(always)]
    pub fn up(self) -> crate::common::RegisterFieldBool<5, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ARROK"]
    #[inline(always)]
    pub fn arrok(self) -> crate::common::RegisterFieldBool<4, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CMPOK"]
    #[inline(always)]
    pub fn cmpok(self) -> crate::common::RegisterFieldBool<3, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc EXTTRIG"]
    #[inline(always)]
    pub fn exttrig(self) -> crate::common::RegisterFieldBool<2, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ARRM"]
    #[inline(always)]
    pub fn arrm(self) -> crate::common::RegisterFieldBool<1, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CMPM"]
    #[inline(always)]
    pub fn cmpm(self) -> crate::common::RegisterFieldBool<0, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Icr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Icr> for IcrT {
    #[inline(always)]
    fn reset_value(&self) -> Icr {
        Icr::new(0)
    }
}

#[doc = "desc IER"]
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
    #[doc = "desc DOWN"]
    #[inline(always)]
    pub fn down(self) -> crate::common::RegisterFieldBool<6, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UP"]
    #[inline(always)]
    pub fn up(self) -> crate::common::RegisterFieldBool<5, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ARROK"]
    #[inline(always)]
    pub fn arrok(self) -> crate::common::RegisterFieldBool<4, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CMPOK"]
    #[inline(always)]
    pub fn cmpok(self) -> crate::common::RegisterFieldBool<3, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc EXTTRIG"]
    #[inline(always)]
    pub fn exttrig(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ARRM"]
    #[inline(always)]
    pub fn arrm(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CMPM"]
    #[inline(always)]
    pub fn cmpm(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ier, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Ier> for IerT {
    #[inline(always)]
    fn reset_value(&self) -> Ier {
        Ier::new(0)
    }
}

#[doc = "desc CFGR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cfgr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Cfgr {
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
pub struct CfgrT;
unsafe impl crate::common::AsPtr for CfgrT {}
impl crate::common::Reg<Cfgr> for CfgrT {}

unsafe impl crate::common::Read<Cfgr> for CfgrT {}
unsafe impl crate::common::Write<Cfgr> for CfgrT {}
impl Cfgr {
    #[doc = "desc ICLKSRC"]
    #[inline(always)]
    pub fn iclksrc(self) -> crate::common::RegisterField<25, 0x3, 1, 0, u8, u8, Cfgr, common::RW> {
        crate::common::RegisterField::<25, 0x3, 1, 0, u8, u8, Cfgr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc ENC"]
    #[inline(always)]
    pub fn enc(self) -> crate::common::RegisterFieldBool<24, 1, 0, Cfgr, common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Cfgr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc COUNTMD"]
    #[inline(always)]
    pub fn countmd(self) -> crate::common::RegisterFieldBool<23, 1, 0, Cfgr, common::RW> {
        crate::common::RegisterFieldBool::<23, 1, 0, Cfgr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PRELOAD"]
    #[inline(always)]
    pub fn preload(self) -> crate::common::RegisterFieldBool<22, 1, 0, Cfgr, common::RW> {
        crate::common::RegisterFieldBool::<22, 1, 0, Cfgr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc WAVPOL"]
    #[inline(always)]
    pub fn wavpol(self) -> crate::common::RegisterFieldBool<21, 1, 0, Cfgr, common::RW> {
        crate::common::RegisterFieldBool::<21, 1, 0, Cfgr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc WAVE"]
    #[inline(always)]
    pub fn wave(self) -> crate::common::RegisterFieldBool<20, 1, 0, Cfgr, common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, Cfgr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TIMOUT"]
    #[inline(always)]
    pub fn timout(self) -> crate::common::RegisterFieldBool<19, 1, 0, Cfgr, common::RW> {
        crate::common::RegisterFieldBool::<19, 1, 0, Cfgr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TRIGEN"]
    #[inline(always)]
    pub fn trigen(self) -> crate::common::RegisterField<17, 0x3, 1, 0, u8, u8, Cfgr, common::RW> {
        crate::common::RegisterField::<17, 0x3, 1, 0, u8, u8, Cfgr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc TRIGSEL"]
    #[inline(always)]
    pub fn trigsel(self) -> crate::common::RegisterField<13, 0x7, 1, 0, u8, u8, Cfgr, common::RW> {
        crate::common::RegisterField::<13, 0x7, 1, 0, u8, u8, Cfgr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc PRS"]
    #[inline(always)]
    pub fn prs(self) -> crate::common::RegisterField<9, 0x7, 1, 0, u8, u8, Cfgr, common::RW> {
        crate::common::RegisterField::<9, 0x7, 1, 0, u8, u8, Cfgr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc TRIGFLT"]
    #[inline(always)]
    pub fn trigflt(self) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Cfgr, common::RW> {
        crate::common::RegisterField::<6, 0x3, 1, 0, u8, u8, Cfgr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc CHFLT"]
    #[inline(always)]
    pub fn chflt(self) -> crate::common::RegisterField<3, 0x3, 1, 0, u8, u8, Cfgr, common::RW> {
        crate::common::RegisterField::<3, 0x3, 1, 0, u8, u8, Cfgr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc ENCMD_CKPOL"]
    #[inline(always)]
    pub fn encmd_ckpol(
        self,
    ) -> crate::common::RegisterField<1, 0x3, 1, 0, u8, u8, Cfgr, common::RW> {
        crate::common::RegisterField::<1, 0x3, 1, 0, u8, u8, Cfgr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc CKSEL"]
    #[inline(always)]
    pub fn cksel(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cfgr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cfgr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cfgr> for CfgrT {
    #[inline(always)]
    fn reset_value(&self) -> Cfgr {
        Cfgr::new(0)
    }
}

#[doc = "desc CR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Cr {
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
pub struct CrT;
unsafe impl crate::common::AsPtr for CrT {}
impl crate::common::Reg<Cr> for CrT {}

unsafe impl crate::common::Read<Cr> for CrT {}
unsafe impl crate::common::Write<Cr> for CrT {}
impl Cr {
    #[doc = "desc ARST"]
    #[inline(always)]
    pub fn arst(self) -> crate::common::RegisterFieldBool<4, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SRST"]
    #[inline(always)]
    pub fn srst(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CNTSTART"]
    #[inline(always)]
    pub fn cntstart(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SNGSTART"]
    #[inline(always)]
    pub fn sngstart(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc EN"]
    #[inline(always)]
    pub fn en(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr> for CrT {
    #[inline(always)]
    fn reset_value(&self) -> Cr {
        Cr::new(0)
    }
}

#[doc = "desc CMP"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmp {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Cmp {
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
pub struct CmpT;
unsafe impl crate::common::AsPtr for CmpT {}
impl crate::common::Reg<Cmp> for CmpT {}

unsafe impl crate::common::Read<Cmp> for CmpT {}
unsafe impl crate::common::Write<Cmp> for CmpT {}
impl Cmp {
    #[doc = "desc CMP"]
    #[inline(always)]
    pub fn cmp(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Cmp, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Cmp, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Cmp> for CmpT {
    #[inline(always)]
    fn reset_value(&self) -> Cmp {
        Cmp::new(0)
    }
}

#[doc = "desc ARR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Arr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Arr {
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
pub struct ArrT;
unsafe impl crate::common::AsPtr for ArrT {}
impl crate::common::Reg<Arr> for ArrT {}

unsafe impl crate::common::Read<Arr> for ArrT {}
unsafe impl crate::common::Write<Arr> for ArrT {}
impl Arr {
    #[doc = "desc ARR"]
    #[inline(always)]
    pub fn arr(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Arr, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Arr, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Arr> for ArrT {
    #[inline(always)]
    fn reset_value(&self) -> Arr {
        Arr::new(0)
    }
}

#[doc = "desc CNT"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cnt {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Cnt {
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
pub struct CntT;
unsafe impl crate::common::AsPtr for CntT {}
impl crate::common::Reg<Cnt> for CntT {}

unsafe impl crate::common::Read<Cnt> for CntT {}
impl Cnt {
    #[doc = "desc CNT"]
    #[inline(always)]
    pub fn cnt(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Cnt, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Cnt, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Cnt> for CntT {
    #[inline(always)]
    fn reset_value(&self) -> Cnt {
        Cnt::new(0)
    }
}
