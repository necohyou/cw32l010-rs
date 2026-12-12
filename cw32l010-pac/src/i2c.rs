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
#[doc = r"desc I2C1"]
unsafe impl ::core::marker::Send for super::I2C {}
unsafe impl ::core::marker::Sync for super::I2C {}
impl super::I2C {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "desc BRREN"]
    #[inline(always)]
    pub fn brren(&self) -> &'static self::BrrenT {
        unsafe { self::BrrenT::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "desc BRR"]
    #[inline(always)]
    pub fn brr(&self) -> &'static self::BrrT {
        unsafe { self::BrrT::from_ptr(self._svd2pac_as_ptr().add(4usize)) }
    }

    #[doc = "Control register"]
    #[inline(always)]
    pub fn cr(&self) -> &'static self::CrT {
        unsafe { self::CrT::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "Data register"]
    #[inline(always)]
    pub fn dr(&self) -> &'static self::DrT {
        unsafe { self::DrT::from_ptr(self._svd2pac_as_ptr().add(12usize)) }
    }

    #[doc = "Slave Addrress0"]
    #[inline(always)]
    pub fn addr0(&self) -> &'static self::Addr0T {
        unsafe { self::Addr0T::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }

    #[doc = "Status register"]
    #[inline(always)]
    pub fn stat(&self) -> &'static self::StatT {
        unsafe { self::StatT::from_ptr(self._svd2pac_as_ptr().add(20usize)) }
    }

    #[doc = "Slave Addrress1"]
    #[inline(always)]
    pub fn addr1(&self) -> &'static self::Addr1T {
        unsafe { self::Addr1T::from_ptr(self._svd2pac_as_ptr().add(32usize)) }
    }

    #[doc = "Slave Addrress2"]
    #[inline(always)]
    pub fn addr2(&self) -> &'static self::Addr2T {
        unsafe { self::Addr2T::from_ptr(self._svd2pac_as_ptr().add(36usize)) }
    }

    #[doc = "Slave Addrress match flag"]
    #[inline(always)]
    pub fn r#match(&self) -> &'static self::MatchT {
        unsafe { self::MatchT::from_ptr(self._svd2pac_as_ptr().add(40usize)) }
    }
}

#[doc = "desc BRREN"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Brren {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Brren {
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
pub struct BrrenT;
unsafe impl crate::common::AsPtr for BrrenT {}
impl crate::common::Reg<Brren> for BrrenT {}

unsafe impl crate::common::Read<Brren> for BrrenT {}
unsafe impl crate::common::Write<Brren> for BrrenT {}
impl Brren {
    #[doc = "desc EN"]
    #[inline(always)]
    pub fn en(self) -> crate::common::RegisterFieldBool<0, 1, 0, Brren, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Brren, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Brren> for BrrenT {
    #[inline(always)]
    fn reset_value(&self) -> Brren {
        Brren::new(0)
    }
}

#[doc = "desc BRR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Brr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Brr {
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
pub struct BrrT;
unsafe impl crate::common::AsPtr for BrrT {}
impl crate::common::Reg<Brr> for BrrT {}

unsafe impl crate::common::Read<Brr> for BrrT {}
unsafe impl crate::common::Write<Brr> for BrrT {}
impl Brr {
    #[doc = "desc BRR"]
    #[inline(always)]
    pub fn brr(self) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Brr, common::RW> {
        crate::common::RegisterField::<0, 0xff, 1, 0, u8, u8, Brr, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Brr> for BrrT {
    #[inline(always)]
    fn reset_value(&self) -> Brr {
        Brr::new(0)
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
    #[doc = "desc SDAINSRC"]
    #[inline(always)]
    pub fn sdainsrc(self) -> crate::common::RegisterField<11, 0x7, 1, 0, u8, u8, Cr, common::RW> {
        crate::common::RegisterField::<11, 0x7, 1, 0, u8, u8, Cr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SCLINSRC"]
    #[inline(always)]
    pub fn sclinsrc(self) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Cr, common::RW> {
        crate::common::RegisterField::<8, 0x7, 1, 0, u8, u8, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc EN"]
    #[inline(always)]
    pub fn en(self) -> crate::common::RegisterFieldBool<6, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc STA"]
    #[inline(always)]
    pub fn sta(self) -> crate::common::RegisterFieldBool<5, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc STO"]
    #[inline(always)]
    pub fn sto(self) -> crate::common::RegisterFieldBool<4, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SI"]
    #[inline(always)]
    pub fn si(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc AA"]
    #[inline(always)]
    pub fn aa(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FLT"]
    #[inline(always)]
    pub fn flt(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr, common::RW>::from_register(self, 0)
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

#[doc = "Slave Addrress0"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Addr0 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Addr0 {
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
pub struct Addr0T;
unsafe impl crate::common::AsPtr for Addr0T {}
impl crate::common::Reg<Addr0> for Addr0T {}

unsafe impl crate::common::Read<Addr0> for Addr0T {}
unsafe impl crate::common::Write<Addr0> for Addr0T {}
impl Addr0 {
    #[doc = "desc ADDR0"]
    #[inline(always)]
    pub fn addr0(self) -> crate::common::RegisterField<1, 0x7f, 1, 0, u8, u8, Addr0, common::RW> {
        crate::common::RegisterField::<1, 0x7f, 1, 0, u8, u8, Addr0, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc GC"]
    #[inline(always)]
    pub fn gc(self) -> crate::common::RegisterFieldBool<0, 1, 0, Addr0, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Addr0, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Addr0> for Addr0T {
    #[inline(always)]
    fn reset_value(&self) -> Addr0 {
        Addr0::new(0)
    }
}

#[doc = "Status register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stat {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Stat {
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
pub struct StatT;
unsafe impl crate::common::AsPtr for StatT {}
impl crate::common::Reg<Stat> for StatT {}

unsafe impl crate::common::Read<Stat> for StatT {}
impl Stat {
    #[doc = "desc STAT"]
    #[inline(always)]
    pub fn stat(self) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Stat, common::R> {
        crate::common::RegisterField::<0, 0xff, 1, 0, u8, u8, Stat, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Stat> for StatT {
    #[inline(always)]
    fn reset_value(&self) -> Stat {
        Stat::new(0)
    }
}

#[doc = "Slave Addrress1"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Addr1 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Addr1 {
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
pub struct Addr1T;
unsafe impl crate::common::AsPtr for Addr1T {}
impl crate::common::Reg<Addr1> for Addr1T {}

unsafe impl crate::common::Read<Addr1> for Addr1T {}
unsafe impl crate::common::Write<Addr1> for Addr1T {}
impl Addr1 {
    #[doc = "desc ADDR1"]
    #[inline(always)]
    pub fn addr1(self) -> crate::common::RegisterField<1, 0x7f, 1, 0, u8, u8, Addr1, common::RW> {
        crate::common::RegisterField::<1, 0x7f, 1, 0, u8, u8, Addr1, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Addr1> for Addr1T {
    #[inline(always)]
    fn reset_value(&self) -> Addr1 {
        Addr1::new(0)
    }
}

#[doc = "Slave Addrress2"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Addr2 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Addr2 {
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
pub struct Addr2T;
unsafe impl crate::common::AsPtr for Addr2T {}
impl crate::common::Reg<Addr2> for Addr2T {}

unsafe impl crate::common::Read<Addr2> for Addr2T {}
unsafe impl crate::common::Write<Addr2> for Addr2T {}
impl Addr2 {
    #[doc = "desc ADDR2"]
    #[inline(always)]
    pub fn addr2(self) -> crate::common::RegisterField<1, 0x7f, 1, 0, u8, u8, Addr2, common::RW> {
        crate::common::RegisterField::<1, 0x7f, 1, 0, u8, u8, Addr2, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Addr2> for Addr2T {
    #[inline(always)]
    fn reset_value(&self) -> Addr2 {
        Addr2::new(0)
    }
}

#[doc = "Slave Addrress match flag"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Match {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Match {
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
pub struct MatchT;
unsafe impl crate::common::AsPtr for MatchT {}
impl crate::common::Reg<Match> for MatchT {}

unsafe impl crate::common::Read<Match> for MatchT {}
impl Match {
    #[doc = "desc ADDR2"]
    #[inline(always)]
    pub fn addr2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Match, common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, Match, common::R>::from_register(self, 0)
    }

    #[doc = "desc ADDR1"]
    #[inline(always)]
    pub fn addr1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Match, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Match, common::R>::from_register(self, 0)
    }

    #[doc = "desc ADDR0"]
    #[inline(always)]
    pub fn addr0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Match, common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Match, common::R>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Match> for MatchT {
    #[inline(always)]
    fn reset_value(&self) -> Match {
        Match::new(0)
    }
}
