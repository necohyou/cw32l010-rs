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
#[doc = r"desc CRC"]
unsafe impl ::core::marker::Send for super::Crc {}
unsafe impl ::core::marker::Sync for super::Crc {}
impl super::Crc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Control register"]
    #[inline(always)]
    pub fn cr(&self) -> &'static self::CrT {
        unsafe { self::CrT::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "Data register"]
    #[inline(always)]
    pub fn dr(&self) -> &'static self::DrT {
        unsafe { self::DrT::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "Result register"]
    #[inline(always)]
    pub fn result(&self) -> &'static self::ResultT {
        unsafe { self::ResultT::from_ptr(self._svd2pac_as_ptr().add(12usize)) }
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
    #[doc = "desc MODE"]
    #[inline(always)]
    pub fn mode(self) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Cr, common::RW> {
        crate::common::RegisterField::<0, 0xf, 1, 0, u8, u8, Cr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr> for CrT {
    #[inline(always)]
    fn reset_value(&self) -> Cr {
        Cr::new(0)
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
    pub fn dr(self) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Dr, common::RW> {
        crate::common::RegisterField::<0, 0xff, 1, 0, u8, u8, Dr, common::RW>::from_register(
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

#[doc = "Result register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Result {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Result {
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
pub struct ResultT;
unsafe impl crate::common::AsPtr for ResultT {}
impl crate::common::Reg<Result> for ResultT {}

unsafe impl crate::common::Read<Result> for ResultT {}
impl Result {
    #[doc = "desc RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Result, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Result, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Result> for ResultT {
    #[inline(always)]
    fn reset_value(&self) -> Result {
        Result::new(0)
    }
}
