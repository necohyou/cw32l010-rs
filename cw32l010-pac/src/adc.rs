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
#[doc = r"desc ADC"]
unsafe impl ::core::marker::Send for super::Adc {}
unsafe impl ::core::marker::Sync for super::Adc {}
impl super::Adc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "desc CR"]
    #[inline(always)]
    pub fn cr(&self) -> &'static self::CrT {
        unsafe { self::CrT::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "desc START"]
    #[inline(always)]
    pub fn start(&self) -> &'static self::StartT {
        unsafe { self::StartT::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "desc SQRCFR"]
    #[inline(always)]
    pub fn sqrcfr(&self) -> &'static self::SqrcfrT {
        unsafe { self::SqrcfrT::from_ptr(self._svd2pac_as_ptr().add(44usize)) }
    }

    #[doc = "desc AWDTR"]
    #[inline(always)]
    pub fn awdtr(&self) -> &'static self::AwdtrT {
        unsafe { self::AwdtrT::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }

    #[doc = "desc AWDCR"]
    #[inline(always)]
    pub fn awdcr(&self) -> &'static self::AwdcrT {
        unsafe { self::AwdcrT::from_ptr(self._svd2pac_as_ptr().add(32usize)) }
    }

    #[doc = "desc SAMPLE"]
    #[inline(always)]
    pub fn sample(&self) -> &'static self::SampleT {
        unsafe { self::SampleT::from_ptr(self._svd2pac_as_ptr().add(40usize)) }
    }

    #[doc = "desc TRIGGER"]
    #[inline(always)]
    pub fn trigger(&self) -> &'static self::TriggerT {
        unsafe { self::TriggerT::from_ptr(self._svd2pac_as_ptr().add(24usize)) }
    }

    #[doc = "desc IER"]
    #[inline(always)]
    pub fn ier(&self) -> &'static self::IerT {
        unsafe { self::IerT::from_ptr(self._svd2pac_as_ptr().add(116usize)) }
    }

    #[doc = "desc ISR"]
    #[inline(always)]
    pub fn isr(&self) -> &'static self::IsrT {
        unsafe { self::IsrT::from_ptr(self._svd2pac_as_ptr().add(124usize)) }
    }

    #[doc = "desc ICR"]
    #[inline(always)]
    pub fn icr(&self) -> &'static self::IcrT {
        unsafe { self::IcrT::from_ptr(self._svd2pac_as_ptr().add(120usize)) }
    }

    #[doc = "desc RESULT0"]
    #[inline(always)]
    pub fn result0(&self) -> &'static self::Result0T {
        unsafe { self::Result0T::from_ptr(self._svd2pac_as_ptr().add(64usize)) }
    }

    #[doc = "desc RESULT1"]
    #[inline(always)]
    pub fn result1(&self) -> &'static self::Result1T {
        unsafe { self::Result1T::from_ptr(self._svd2pac_as_ptr().add(68usize)) }
    }

    #[doc = "desc RESULT2"]
    #[inline(always)]
    pub fn result2(&self) -> &'static self::Result2T {
        unsafe { self::Result2T::from_ptr(self._svd2pac_as_ptr().add(72usize)) }
    }

    #[doc = "desc RESULT3"]
    #[inline(always)]
    pub fn result3(&self) -> &'static self::Result3T {
        unsafe { self::Result3T::from_ptr(self._svd2pac_as_ptr().add(76usize)) }
    }

    #[doc = "desc RESULT4"]
    #[inline(always)]
    pub fn result4(&self) -> &'static self::Result4T {
        unsafe { self::Result4T::from_ptr(self._svd2pac_as_ptr().add(80usize)) }
    }

    #[doc = "desc RESULT5"]
    #[inline(always)]
    pub fn result5(&self) -> &'static self::Result5T {
        unsafe { self::Result5T::from_ptr(self._svd2pac_as_ptr().add(84usize)) }
    }

    #[doc = "desc RESULT6"]
    #[inline(always)]
    pub fn result6(&self) -> &'static self::Result6T {
        unsafe { self::Result6T::from_ptr(self._svd2pac_as_ptr().add(88usize)) }
    }

    #[doc = "desc RESULT7"]
    #[inline(always)]
    pub fn result7(&self) -> &'static self::Result7T {
        unsafe { self::Result7T::from_ptr(self._svd2pac_as_ptr().add(92usize)) }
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
    #[doc = "desc ENS"]
    #[inline(always)]
    pub fn ens(self) -> crate::common::RegisterField<6, 0x7, 1, 0, u8, u8, Cr, common::RW> {
        crate::common::RegisterField::<6, 0x7, 1, 0, u8, u8, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CLKSRC"]
    #[inline(always)]
    pub fn clk(self) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Cr, common::RW> {
        crate::common::RegisterField::<4, 0x3, 1, 0, u8, u8, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CONT"]
    #[inline(always)]
    pub fn cont(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TSEN"]
    #[inline(always)]
    pub fn tsen(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BGREN"]
    #[inline(always)]
    pub fn bgren(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr, common::RW> {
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

#[doc = "desc START"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Start {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Start {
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
pub struct StartT;
unsafe impl crate::common::AsPtr for StartT {}
impl crate::common::Reg<Start> for StartT {}

unsafe impl crate::common::Read<Start> for StartT {}
unsafe impl crate::common::Write<Start> for StartT {}
impl Start {
    #[doc = "desc START"]
    #[inline(always)]
    pub fn start(self) -> crate::common::RegisterFieldBool<0, 1, 0, Start, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Start, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Start> for StartT {
    #[inline(always)]
    fn reset_value(&self) -> Start {
        Start::new(0)
    }
}

#[doc = "desc SQRCFR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sqrcfr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Sqrcfr {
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
pub struct SqrcfrT;
unsafe impl crate::common::AsPtr for SqrcfrT {}
impl crate::common::Reg<Sqrcfr> for SqrcfrT {}

unsafe impl crate::common::Read<Sqrcfr> for SqrcfrT {}
unsafe impl crate::common::Write<Sqrcfr> for SqrcfrT {}
impl Sqrcfr {
    #[doc = "desc SQRCH7"]
    #[inline(always)]
    pub fn sqrch7(self) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW> {
        crate::common::RegisterField::<28, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH6"]
    #[inline(always)]
    pub fn sqrch6(self) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW> {
        crate::common::RegisterField::<24, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH5"]
    #[inline(always)]
    pub fn sqrch5(self) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW> {
        crate::common::RegisterField::<20, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH4"]
    #[inline(always)]
    pub fn sqrch4(self) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW> {
        crate::common::RegisterField::<16, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH3"]
    #[inline(always)]
    pub fn sqrch3(self) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW> {
        crate::common::RegisterField::<12, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH2"]
    #[inline(always)]
    pub fn sqrch2(self) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW> {
        crate::common::RegisterField::<8, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH1"]
    #[inline(always)]
    pub fn sqrch1(self) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW> {
        crate::common::RegisterField::<4, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH0"]
    #[inline(always)]
    pub fn sqrch0(self) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW> {
        crate::common::RegisterField::<0, 0xf, 1, 0, u8, u8, Sqrcfr, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Sqrcfr> for SqrcfrT {
    #[inline(always)]
    fn reset_value(&self) -> Sqrcfr {
        Sqrcfr::new(0)
    }
}

#[doc = "desc AWDTR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Awdtr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Awdtr {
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
pub struct AwdtrT;
unsafe impl crate::common::AsPtr for AwdtrT {}
impl crate::common::Reg<Awdtr> for AwdtrT {}

unsafe impl crate::common::Read<Awdtr> for AwdtrT {}
unsafe impl crate::common::Write<Awdtr> for AwdtrT {}
impl Awdtr {
    #[doc = "desc VTH"]
    #[inline(always)]
    pub fn vth(self) -> crate::common::RegisterField<16, 0xfff, 1, 0, u16, u16, Awdtr, common::RW> {
        crate::common::RegisterField::<16, 0xfff, 1, 0, u16, u16, Awdtr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc VTL"]
    #[inline(always)]
    pub fn vtl(self) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, Awdtr, common::RW> {
        crate::common::RegisterField::<0, 0xfff, 1, 0, u16, u16, Awdtr, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Awdtr> for AwdtrT {
    #[inline(always)]
    fn reset_value(&self) -> Awdtr {
        Awdtr::new(0)
    }
}

#[doc = "desc AWDCR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Awdcr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Awdcr {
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
pub struct AwdcrT;
unsafe impl crate::common::AsPtr for AwdcrT {}
impl crate::common::Reg<Awdcr> for AwdcrT {}

unsafe impl crate::common::Read<Awdcr> for AwdcrT {}
unsafe impl crate::common::Write<Awdcr> for AwdcrT {}
impl Awdcr {
    #[doc = "desc IN15"]
    #[inline(always)]
    pub fn in15(self) -> crate::common::RegisterFieldBool<15, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN14"]
    #[inline(always)]
    pub fn in14(self) -> crate::common::RegisterFieldBool<14, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN13"]
    #[inline(always)]
    pub fn in13(self) -> crate::common::RegisterFieldBool<13, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN12"]
    #[inline(always)]
    pub fn in12(self) -> crate::common::RegisterFieldBool<12, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN11"]
    #[inline(always)]
    pub fn in11(self) -> crate::common::RegisterFieldBool<11, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN10"]
    #[inline(always)]
    pub fn in10(self) -> crate::common::RegisterFieldBool<10, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN9"]
    #[inline(always)]
    pub fn in9(self) -> crate::common::RegisterFieldBool<9, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN8"]
    #[inline(always)]
    pub fn in8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN7"]
    #[inline(always)]
    pub fn in7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN6"]
    #[inline(always)]
    pub fn in6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN5"]
    #[inline(always)]
    pub fn in5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN4"]
    #[inline(always)]
    pub fn in4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN3"]
    #[inline(always)]
    pub fn in3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN2"]
    #[inline(always)]
    pub fn in2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN1"]
    #[inline(always)]
    pub fn in1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IN0"]
    #[inline(always)]
    pub fn in0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Awdcr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Awdcr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Awdcr> for AwdcrT {
    #[inline(always)]
    fn reset_value(&self) -> Awdcr {
        Awdcr::new(0)
    }
}

#[doc = "desc SAMPLE"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sample {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Sample {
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
pub struct SampleT;
unsafe impl crate::common::AsPtr for SampleT {}
impl crate::common::Reg<Sample> for SampleT {}

unsafe impl crate::common::Read<Sample> for SampleT {}
unsafe impl crate::common::Write<Sample> for SampleT {}
impl Sample {
    #[doc = "desc SQRCH7"]
    #[inline(always)]
    pub fn sqrch7(self) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, Sample, common::RW> {
        crate::common::RegisterField::<28, 0xf, 1, 0, u8, u8, Sample, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH6"]
    #[inline(always)]
    pub fn sqrch6(self) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, Sample, common::RW> {
        crate::common::RegisterField::<24, 0xf, 1, 0, u8, u8, Sample, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH5"]
    #[inline(always)]
    pub fn sqrch5(self) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, Sample, common::RW> {
        crate::common::RegisterField::<20, 0xf, 1, 0, u8, u8, Sample, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH4"]
    #[inline(always)]
    pub fn sqrch4(self) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Sample, common::RW> {
        crate::common::RegisterField::<16, 0xf, 1, 0, u8, u8, Sample, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH3"]
    #[inline(always)]
    pub fn sqrch3(self) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Sample, common::RW> {
        crate::common::RegisterField::<12, 0xf, 1, 0, u8, u8, Sample, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH2"]
    #[inline(always)]
    pub fn sqrch2(self) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Sample, common::RW> {
        crate::common::RegisterField::<8, 0xf, 1, 0, u8, u8, Sample, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH1"]
    #[inline(always)]
    pub fn sqrch1(self) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Sample, common::RW> {
        crate::common::RegisterField::<4, 0xf, 1, 0, u8, u8, Sample, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SQRCH0"]
    #[inline(always)]
    pub fn sqrch0(self) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Sample, common::RW> {
        crate::common::RegisterField::<0, 0xf, 1, 0, u8, u8, Sample, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Sample> for SampleT {
    #[inline(always)]
    fn reset_value(&self) -> Sample {
        Sample::new(0)
    }
}

#[doc = "desc TRIGGER"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trigger {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Trigger {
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
pub struct TriggerT;
unsafe impl crate::common::AsPtr for TriggerT {}
impl crate::common::Reg<Trigger> for TriggerT {}

unsafe impl crate::common::Read<Trigger> for TriggerT {}
unsafe impl crate::common::Write<Trigger> for TriggerT {}
impl Trigger {
    #[doc = "desc UART2"]
    #[inline(always)]
    pub fn uart2(self) -> crate::common::RegisterFieldBool<18, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<18, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UART1"]
    #[inline(always)]
    pub fn uart1(self) -> crate::common::RegisterFieldBool<17, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SPI1"]
    #[inline(always)]
    pub fn spi1(self) -> crate::common::RegisterFieldBool<16, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BTIM3TRGO"]
    #[inline(always)]
    pub fn btim3trgo(self) -> crate::common::RegisterFieldBool<15, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BTIM2TRGO"]
    #[inline(always)]
    pub fn btim2trgo(self) -> crate::common::RegisterFieldBool<14, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BTIM1TRGO"]
    #[inline(always)]
    pub fn btim1trgo(self) -> crate::common::RegisterFieldBool<13, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc GTIM1CC4"]
    #[inline(always)]
    pub fn gtim1cc4(self) -> crate::common::RegisterFieldBool<12, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc GTIM1CC3"]
    #[inline(always)]
    pub fn gtim1cc3(self) -> crate::common::RegisterFieldBool<11, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc GTIM1CC2"]
    #[inline(always)]
    pub fn gtim1cc2(self) -> crate::common::RegisterFieldBool<10, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc GTIM1CC1"]
    #[inline(always)]
    pub fn gtim1cc1(self) -> crate::common::RegisterFieldBool<9, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc GTIM1TRGO"]
    #[inline(always)]
    pub fn gtim1trgo(self) -> crate::common::RegisterFieldBool<8, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIMCC6"]
    #[inline(always)]
    pub fn atimcc6(self) -> crate::common::RegisterFieldBool<7, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIMCC5"]
    #[inline(always)]
    pub fn atimcc5(self) -> crate::common::RegisterFieldBool<6, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIMCC4"]
    #[inline(always)]
    pub fn atimcc4(self) -> crate::common::RegisterFieldBool<5, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIMCC3"]
    #[inline(always)]
    pub fn atimcc3(self) -> crate::common::RegisterFieldBool<4, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIMCC2"]
    #[inline(always)]
    pub fn atimcc2(self) -> crate::common::RegisterFieldBool<3, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIMCC1"]
    #[inline(always)]
    pub fn atimcc1(self) -> crate::common::RegisterFieldBool<2, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIMTRGO2"]
    #[inline(always)]
    pub fn atimtrgo2(self) -> crate::common::RegisterFieldBool<1, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIMTRGO"]
    #[inline(always)]
    pub fn atimtrgo(self) -> crate::common::RegisterFieldBool<0, 1, 0, Trigger, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Trigger, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Trigger> for TriggerT {
    #[inline(always)]
    fn reset_value(&self) -> Trigger {
        Trigger::new(0)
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
    #[doc = "desc AWDH"]
    #[inline(always)]
    pub fn awdh(self) -> crate::common::RegisterFieldBool<3, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc AWDL"]
    #[inline(always)]
    pub fn awdl(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc EOS"]
    #[inline(always)]
    pub fn eos(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc EOC"]
    #[inline(always)]
    pub fn eoc(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ier, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Ier> for IerT {
    #[inline(always)]
    fn reset_value(&self) -> Ier {
        Ier::new(0)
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
    #[doc = "desc AWDH"]
    #[inline(always)]
    pub fn awdh(self) -> crate::common::RegisterFieldBool<3, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc AWDL"]
    #[inline(always)]
    pub fn awdl(self) -> crate::common::RegisterFieldBool<2, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc EOS"]
    #[inline(always)]
    pub fn eos(self) -> crate::common::RegisterFieldBool<1, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc EOC"]
    #[inline(always)]
    pub fn eoc(self) -> crate::common::RegisterFieldBool<0, 1, 0, Isr, common::R> {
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
    #[doc = "desc AWDH"]
    #[inline(always)]
    pub fn awdh(self) -> crate::common::RegisterFieldBool<3, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc AWDL"]
    #[inline(always)]
    pub fn awdl(self) -> crate::common::RegisterFieldBool<2, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc EOS"]
    #[inline(always)]
    pub fn eos(self) -> crate::common::RegisterFieldBool<1, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc EOC"]
    #[inline(always)]
    pub fn eoc(self) -> crate::common::RegisterFieldBool<0, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Icr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Icr> for IcrT {
    #[inline(always)]
    fn reset_value(&self) -> Icr {
        Icr::new(0)
    }
}

#[doc = "desc RESULT0"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Result0 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Result0 {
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
pub struct Result0T;
unsafe impl crate::common::AsPtr for Result0T {}
impl crate::common::Reg<Result0> for Result0T {}

unsafe impl crate::common::Read<Result0> for Result0T {}
impl Result0 {
    #[doc = "desc RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Result0, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Result0, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Result0> for Result0T {
    #[inline(always)]
    fn reset_value(&self) -> Result0 {
        Result0::new(0)
    }
}

#[doc = "desc RESULT1"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Result1 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Result1 {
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
pub struct Result1T;
unsafe impl crate::common::AsPtr for Result1T {}
impl crate::common::Reg<Result1> for Result1T {}

unsafe impl crate::common::Read<Result1> for Result1T {}
impl Result1 {
    #[doc = "desc RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Result1, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Result1, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Result1> for Result1T {
    #[inline(always)]
    fn reset_value(&self) -> Result1 {
        Result1::new(0)
    }
}

#[doc = "desc RESULT2"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Result2 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Result2 {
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
pub struct Result2T;
unsafe impl crate::common::AsPtr for Result2T {}
impl crate::common::Reg<Result2> for Result2T {}

unsafe impl crate::common::Read<Result2> for Result2T {}
impl Result2 {
    #[doc = "desc RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Result2, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Result2, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Result2> for Result2T {
    #[inline(always)]
    fn reset_value(&self) -> Result2 {
        Result2::new(0)
    }
}

#[doc = "desc RESULT3"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Result3 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Result3 {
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
pub struct Result3T;
unsafe impl crate::common::AsPtr for Result3T {}
impl crate::common::Reg<Result3> for Result3T {}

unsafe impl crate::common::Read<Result3> for Result3T {}
impl Result3 {
    #[doc = "desc RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Result3, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Result3, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Result3> for Result3T {
    #[inline(always)]
    fn reset_value(&self) -> Result3 {
        Result3::new(0)
    }
}

#[doc = "desc RESULT4"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Result4 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Result4 {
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
pub struct Result4T;
unsafe impl crate::common::AsPtr for Result4T {}
impl crate::common::Reg<Result4> for Result4T {}

unsafe impl crate::common::Read<Result4> for Result4T {}
impl Result4 {
    #[doc = "desc RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Result4, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Result4, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Result4> for Result4T {
    #[inline(always)]
    fn reset_value(&self) -> Result4 {
        Result4::new(0)
    }
}

#[doc = "desc RESULT5"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Result5 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Result5 {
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
pub struct Result5T;
unsafe impl crate::common::AsPtr for Result5T {}
impl crate::common::Reg<Result5> for Result5T {}

unsafe impl crate::common::Read<Result5> for Result5T {}
impl Result5 {
    #[doc = "desc RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Result5, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Result5, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Result5> for Result5T {
    #[inline(always)]
    fn reset_value(&self) -> Result5 {
        Result5::new(0)
    }
}

#[doc = "desc RESULT6"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Result6 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Result6 {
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
pub struct Result6T;
unsafe impl crate::common::AsPtr for Result6T {}
impl crate::common::Reg<Result6> for Result6T {}

unsafe impl crate::common::Read<Result6> for Result6T {}
impl Result6 {
    #[doc = "desc RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Result6, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Result6, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Result6> for Result6T {
    #[inline(always)]
    fn reset_value(&self) -> Result6 {
        Result6::new(0)
    }
}

#[doc = "desc RESULT7"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Result7 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Result7 {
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
pub struct Result7T;
unsafe impl crate::common::AsPtr for Result7T {}
impl crate::common::Reg<Result7> for Result7T {}

unsafe impl crate::common::Read<Result7> for Result7T {}
impl Result7 {
    #[doc = "desc RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Result7, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Result7, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Result7> for Result7T {
    #[inline(always)]
    fn reset_value(&self) -> Result7 {
        Result7::new(0)
    }
}
