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
#[doc = r"desc VC1"]
unsafe impl ::core::marker::Send for super::Vc {}
unsafe impl ::core::marker::Sync for super::Vc {}
impl super::Vc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "VC Control register0"]
    #[inline(always)]
    pub fn cr0(&self) -> &'static self::Cr0T {
        unsafe { self::Cr0T::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "VC Control register1"]
    #[inline(always)]
    pub fn cr1(&self) -> &'static self::Cr1T {
        unsafe { self::Cr1T::from_ptr(self._svd2pac_as_ptr().add(4usize)) }
    }

    #[doc = "VC State REG"]
    #[inline(always)]
    pub fn sr(&self) -> &'static self::SrT {
        unsafe { self::SrT::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }
}

#[doc = "VC Control register0"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cr0 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Cr0 {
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
pub struct Cr0T;
unsafe impl crate::common::AsPtr for Cr0T {}
impl crate::common::Reg<Cr0> for Cr0T {}

unsafe impl crate::common::Read<Cr0> for Cr0T {}
unsafe impl crate::common::Write<Cr0> for Cr0T {}
impl Cr0 {
    #[doc = "desc NCHANNEL"]
    #[inline(always)]
    pub fn inn(self) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Cr0, common::RW> {
        crate::common::RegisterField::<8, 0x3, 1, 0, u8, u8, Cr0, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc PCHANNEL"]
    #[inline(always)]
    pub fn inp(self) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Cr0, common::RW> {
        crate::common::RegisterField::<6, 0x3, 1, 0, u8, u8, Cr0, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc WINDOW"]
    #[inline(always)]
    pub fn window(self) -> crate::common::RegisterFieldBool<5, 1, 0, Cr0, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Cr0, common::RW>::from_register(self, 0)
    }

    #[doc = "desc POL"]
    #[inline(always)]
    pub fn pol(self) -> crate::common::RegisterFieldBool<4, 1, 0, Cr0, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cr0, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IE"]
    #[inline(always)]
    pub fn ie(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr0, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr0, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HYS"]
    #[inline(always)]
    pub fn hys(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr0, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr0, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RESP"]
    #[inline(always)]
    pub fn resp(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr0, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cr0, common::RW>::from_register(self, 0)
    }

    #[doc = "desc EN"]
    #[inline(always)]
    pub fn en(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr0, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr0, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr0> for Cr0T {
    #[inline(always)]
    fn reset_value(&self) -> Cr0 {
        Cr0::new(0)
    }
}

#[doc = "VC Control register1"]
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
    #[doc = "desc BLANKLVL"]
    #[inline(always)]
    pub fn blanklvl(self) -> crate::common::RegisterFieldBool<17, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BLANKTIME"]
    #[inline(always)]
    pub fn blanktime(self) -> crate::common::RegisterField<14, 0x7, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<14, 0x7, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc BLANKATCH6"]
    #[inline(always)]
    pub fn blankatch6(self) -> crate::common::RegisterFieldBool<13, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BLANKATCH5"]
    #[inline(always)]
    pub fn blankatch5(self) -> crate::common::RegisterFieldBool<12, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BLANKATCH4"]
    #[inline(always)]
    pub fn blankatch4(self) -> crate::common::RegisterFieldBool<11, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BLANKATCH3"]
    #[inline(always)]
    pub fn blankatch3(self) -> crate::common::RegisterFieldBool<10, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BLANKATCH2"]
    #[inline(always)]
    pub fn blankatch2(self) -> crate::common::RegisterFieldBool<9, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BLANKATCH1"]
    #[inline(always)]
    pub fn blankatch1(self) -> crate::common::RegisterFieldBool<8, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HIGHIE"]
    #[inline(always)]
    pub fn highie(self) -> crate::common::RegisterFieldBool<7, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RISEIE"]
    #[inline(always)]
    pub fn riseie(self) -> crate::common::RegisterFieldBool<6, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FALLIE"]
    #[inline(always)]
    pub fn fallie(self) -> crate::common::RegisterFieldBool<5, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FLTCLK"]
    #[inline(always)]
    pub fn fltclk(self) -> crate::common::RegisterFieldBool<4, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FLTTIME"]
    #[inline(always)]
    pub fn flttime(self) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<0, 0xf, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Cr1> for Cr1T {
    #[inline(always)]
    fn reset_value(&self) -> Cr1 {
        Cr1::new(0)
    }
}

#[doc = "VC State REG"]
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
    #[doc = "desc FLTV"]
    #[inline(always)]
    pub fn fltv(self) -> crate::common::RegisterFieldBool<1, 1, 0, Sr, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Sr, common::R>::from_register(self, 0)
    }

    #[doc = "desc INTF"]
    #[inline(always)]
    pub fn intf(self) -> crate::common::RegisterFieldBool<0, 1, 0, Sr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Sr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Sr> for SrT {
    #[inline(always)]
    fn reset_value(&self) -> Sr {
        Sr::new(0)
    }
}
