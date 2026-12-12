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
#[doc = r"desc IWDT"]
unsafe impl ::core::marker::Send for super::Iwdt {}
unsafe impl ::core::marker::Sync for super::Iwdt {}
impl super::Iwdt {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Key register"]
    #[inline(always)]
    pub fn kr(&self) -> &'static self::KrT {
        unsafe { self::KrT::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "Control register"]
    #[inline(always)]
    pub fn cr(&self) -> &'static self::CrT {
        unsafe { self::CrT::from_ptr(self._svd2pac_as_ptr().add(4usize)) }
    }

    #[doc = "Auto reload register"]
    #[inline(always)]
    pub fn arr(&self) -> &'static self::ArrT {
        unsafe { self::ArrT::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "Status register"]
    #[inline(always)]
    pub fn sr(&self) -> &'static self::SrT {
        unsafe { self::SrT::from_ptr(self._svd2pac_as_ptr().add(12usize)) }
    }

    #[doc = "Window register"]
    #[inline(always)]
    pub fn winr(&self) -> &'static self::WinrT {
        unsafe { self::WinrT::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }

    #[doc = "counter"]
    #[inline(always)]
    pub fn cnt(&self) -> &'static self::CntT {
        unsafe { self::CntT::from_ptr(self._svd2pac_as_ptr().add(36usize)) }
    }
}

#[doc = "Key register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Kr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Kr {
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
pub struct KrT;
unsafe impl crate::common::AsPtr for KrT {}
impl crate::common::Reg<Kr> for KrT {}

unsafe impl crate::common::Write<Kr> for KrT {}
impl Kr {
    #[doc = "desc KR"]
    #[inline(always)]
    pub fn kr(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Kr, common::W> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Kr, common::W>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Kr> for KrT {
    #[inline(always)]
    fn reset_value(&self) -> Kr {
        Kr::new(0)
    }
}

#[doc = "Control register"]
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
    #[doc = "desc PAUSE"]
    #[inline(always)]
    pub fn pause(self) -> crate::common::RegisterFieldBool<5, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IE"]
    #[inline(always)]
    pub fn ie(self) -> crate::common::RegisterFieldBool<4, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ACTION"]
    #[inline(always)]
    pub fn action(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PRS"]
    #[inline(always)]
    pub fn prs(self) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Cr, common::RW> {
        crate::common::RegisterField::<0, 0x7, 1, 0, u8, u8, Cr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr> for CrT {
    #[inline(always)]
    fn reset_value(&self) -> Cr {
        Cr::new(0)
    }
}

#[doc = "Auto reload register"]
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
    pub fn arr(self) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, Arr, common::RW> {
        crate::common::RegisterField::<0, 0xfff, 1, 0, u16, u16, Arr, common::RW>::from_register(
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

#[doc = "Status register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Sr {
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
pub struct SrT;
unsafe impl crate::common::AsPtr for SrT {}
impl crate::common::Reg<Sr> for SrT {}

unsafe impl crate::common::Read<Sr> for SrT {}
unsafe impl crate::common::Write<Sr> for SrT {}
impl Sr {
    #[doc = "desc RELOAD"]
    #[inline(always)]
    pub fn reload(self) -> crate::common::RegisterFieldBool<5, 1, 0, Sr, common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, Sr, common::R>::from_register(self, 0)
    }

    #[doc = "desc RUN"]
    #[inline(always)]
    pub fn run(self) -> crate::common::RegisterFieldBool<4, 1, 0, Sr, common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Sr, common::R>::from_register(self, 0)
    }

    #[doc = "desc OV"]
    #[inline(always)]
    pub fn ov(self) -> crate::common::RegisterFieldBool<3, 1, 0, Sr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Sr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc WINRF"]
    #[inline(always)]
    pub fn winrf(self) -> crate::common::RegisterFieldBool<2, 1, 0, Sr, common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, Sr, common::R>::from_register(self, 0)
    }

    #[doc = "desc ARRF"]
    #[inline(always)]
    pub fn arrf(self) -> crate::common::RegisterFieldBool<1, 1, 0, Sr, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Sr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CRF"]
    #[inline(always)]
    pub fn crf(self) -> crate::common::RegisterFieldBool<0, 1, 0, Sr, common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Sr, common::R>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Sr> for SrT {
    #[inline(always)]
    fn reset_value(&self) -> Sr {
        Sr::new(0)
    }
}

#[doc = "Window register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Winr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Winr {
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
pub struct WinrT;
unsafe impl crate::common::AsPtr for WinrT {}
impl crate::common::Reg<Winr> for WinrT {}

unsafe impl crate::common::Read<Winr> for WinrT {}
unsafe impl crate::common::Write<Winr> for WinrT {}
impl Winr {
    #[doc = "desc WINR"]
    #[inline(always)]
    pub fn winr(self) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, Winr, common::RW> {
        crate::common::RegisterField::<0, 0xfff, 1, 0, u16, u16, Winr, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Winr> for WinrT {
    #[inline(always)]
    fn reset_value(&self) -> Winr {
        Winr::new(0)
    }
}

#[doc = "counter"]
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
    pub fn cnt(self) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, Cnt, common::R> {
        crate::common::RegisterField::<0, 0xfff, 1, 0, u16, u16, Cnt, common::R>::from_register(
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
