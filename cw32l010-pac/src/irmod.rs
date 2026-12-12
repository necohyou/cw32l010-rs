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
#[doc = r"desc IRMOD"]
unsafe impl ::core::marker::Send for super::Irmod {}
unsafe impl ::core::marker::Sync for super::Irmod {}
impl super::Irmod {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Input selection register"]
    #[inline(always)]
    pub fn cr(&self) -> &'static self::CrT {
        unsafe { self::CrT::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }
}

#[doc = "Input selection register"]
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
    #[doc = "desc INV"]
    #[inline(always)]
    pub fn inv(self) -> crate::common::RegisterFieldBool<5, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IRSW"]
    #[inline(always)]
    pub fn irsw(self) -> crate::common::RegisterFieldBool<4, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc MOD"]
    #[inline(always)]
    pub fn r#mod(self) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Cr, common::RW> {
        crate::common::RegisterField::<0, 0xf, 1, 0, u8, u8, Cr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr> for CrT {
    #[inline(always)]
    fn reset_value(&self) -> Cr {
        Cr::new(0)
    }
}
