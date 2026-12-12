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
#[doc = r"General Timer 1"]
unsafe impl ::core::marker::Send for super::Gtim {}
unsafe impl ::core::marker::Sync for super::Gtim {}
impl super::Gtim {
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

    #[doc = "Slave Mode control register"]
    #[inline(always)]
    pub fn smcr(&self) -> &'static self::SmcrT {
        unsafe { self::SmcrT::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "Interrupt control register"]
    #[inline(always)]
    pub fn ier(&self) -> &'static self::IerT {
        unsafe { self::IerT::from_ptr(self._svd2pac_as_ptr().add(12usize)) }
    }

    #[doc = "Interrupt status register"]
    #[inline(always)]
    pub fn isr(&self) -> &'static self::IsrT {
        unsafe { self::IsrT::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }

    #[doc = "Interrupt flag clear register"]
    #[inline(always)]
    pub fn icr(&self) -> &'static self::IcrT {
        unsafe { self::IcrT::from_ptr(self._svd2pac_as_ptr().add(112usize)) }
    }

    #[doc = "Event Generate register"]
    #[inline(always)]
    pub fn egr(&self) -> &'static self::EgrT {
        unsafe { self::EgrT::from_ptr(self._svd2pac_as_ptr().add(20usize)) }
    }

    #[doc = "Capture control Register1"]
    #[inline(always)]
    pub fn ccmr1cap(&self) -> &'static self::Ccmr1CapT {
        unsafe { self::Ccmr1CapT::from_ptr(self._svd2pac_as_ptr().add(24usize)) }
    }

    #[doc = "Compare control Register1"]
    #[inline(always)]
    pub fn ccmr1cmp(&self) -> &'static self::Ccmr1CmpT {
        unsafe { self::Ccmr1CmpT::from_ptr(self._svd2pac_as_ptr().add(24usize)) }
    }

    #[doc = "Capture control Register2"]
    #[inline(always)]
    pub fn ccmr2cap(&self) -> &'static self::Ccmr2CapT {
        unsafe { self::Ccmr2CapT::from_ptr(self._svd2pac_as_ptr().add(28usize)) }
    }

    #[doc = "Compare control Register2"]
    #[inline(always)]
    pub fn ccmr2cmp(&self) -> &'static self::Ccmr2CmpT {
        unsafe { self::Ccmr2CmpT::from_ptr(self._svd2pac_as_ptr().add(28usize)) }
    }

    #[doc = "Capture compare Enable Register"]
    #[inline(always)]
    pub fn ccer(&self) -> &'static self::CcerT {
        unsafe { self::CcerT::from_ptr(self._svd2pac_as_ptr().add(32usize)) }
    }

    #[doc = "Counter Register"]
    #[inline(always)]
    pub fn cnt(&self) -> &'static self::CntT {
        unsafe { self::CntT::from_ptr(self._svd2pac_as_ptr().add(36usize)) }
    }

    #[doc = "Prescaler Control Register"]
    #[inline(always)]
    pub fn psc(&self) -> &'static self::PscT {
        unsafe { self::PscT::from_ptr(self._svd2pac_as_ptr().add(40usize)) }
    }

    #[doc = "Auto Reload Register"]
    #[inline(always)]
    pub fn arr(&self) -> &'static self::ArrT {
        unsafe { self::ArrT::from_ptr(self._svd2pac_as_ptr().add(44usize)) }
    }

    #[doc = "Capture control Register1"]
    #[inline(always)]
    pub fn ccr1(&self) -> &'static self::Ccr1T {
        unsafe { self::Ccr1T::from_ptr(self._svd2pac_as_ptr().add(52usize)) }
    }

    #[doc = "Capture control Register2"]
    #[inline(always)]
    pub fn ccr2(&self) -> &'static self::Ccr2T {
        unsafe { self::Ccr2T::from_ptr(self._svd2pac_as_ptr().add(56usize)) }
    }

    #[doc = "Capture control Register3"]
    #[inline(always)]
    pub fn ccr3(&self) -> &'static self::Ccr3T {
        unsafe { self::Ccr3T::from_ptr(self._svd2pac_as_ptr().add(60usize)) }
    }

    #[doc = "Capture control Register4"]
    #[inline(always)]
    pub fn ccr4(&self) -> &'static self::Ccr4T {
        unsafe { self::Ccr4T::from_ptr(self._svd2pac_as_ptr().add(64usize)) }
    }

    #[doc = "Encoder control Register"]
    #[inline(always)]
    pub fn ecr(&self) -> &'static self::EcrT {
        unsafe { self::EcrT::from_ptr(self._svd2pac_as_ptr().add(88usize)) }
    }

    #[doc = "Timer Input Select Register"]
    #[inline(always)]
    pub fn tisel(&self) -> &'static self::TiselT {
        unsafe { self::TiselT::from_ptr(self._svd2pac_as_ptr().add(92usize)) }
    }

    #[doc = "Alternate function Register1"]
    #[inline(always)]
    pub fn af1(&self) -> &'static self::Af1T {
        unsafe { self::Af1T::from_ptr(self._svd2pac_as_ptr().add(96usize)) }
    }

    #[doc = "Alternate function Register2"]
    #[inline(always)]
    pub fn af2(&self) -> &'static self::Af2T {
        unsafe { self::Af2T::from_ptr(self._svd2pac_as_ptr().add(100usize)) }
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
    #[doc = "desc UIFREMAP"]
    #[inline(always)]
    pub fn uifremap(self) -> crate::common::RegisterFieldBool<11, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CKD"]
    #[inline(always)]
    pub fn ckd(self) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<8, 0x3, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc ARPE"]
    #[inline(always)]
    pub fn arpe(self) -> crate::common::RegisterFieldBool<7, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CMS"]
    #[inline(always)]
    pub fn cms(self) -> crate::common::RegisterField<5, 0x3, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<5, 0x3, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc DIR"]
    #[inline(always)]
    pub fn dir(self) -> crate::common::RegisterFieldBool<4, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OPM"]
    #[inline(always)]
    pub fn opm(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc URS"]
    #[inline(always)]
    pub fn urs(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UDIS"]
    #[inline(always)]
    pub fn udis(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CEN"]
    #[inline(always)]
    pub fn cen(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr1, common::RW> {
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
    #[doc = "desc MMSH"]
    #[inline(always)]
    pub fn mmsh(self) -> crate::common::RegisterField<25, 0x3, 1, 0, u8, u8, Cr2, common::RW> {
        crate::common::RegisterField::<25, 0x3, 1, 0, u8, u8, Cr2, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc TI1S"]
    #[inline(always)]
    pub fn ti1s(self) -> crate::common::RegisterFieldBool<7, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc MMS"]
    #[inline(always)]
    pub fn mms(self) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Cr2, common::RW> {
        crate::common::RegisterField::<4, 0x7, 1, 0, u8, u8, Cr2, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Cr2> for Cr2T {
    #[inline(always)]
    fn reset_value(&self) -> Cr2 {
        Cr2::new(0)
    }
}

#[doc = "Slave Mode control register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Smcr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Smcr {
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
pub struct SmcrT;
unsafe impl crate::common::AsPtr for SmcrT {}
impl crate::common::Reg<Smcr> for SmcrT {}

unsafe impl crate::common::Read<Smcr> for SmcrT {}
unsafe impl crate::common::Write<Smcr> for SmcrT {}
impl Smcr {
    #[doc = "desc SMSPS"]
    #[inline(always)]
    pub fn smsps(self) -> crate::common::RegisterFieldBool<25, 1, 0, Smcr, common::RW> {
        crate::common::RegisterFieldBool::<25, 1, 0, Smcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SMSPE"]
    #[inline(always)]
    pub fn smspe(self) -> crate::common::RegisterFieldBool<24, 1, 0, Smcr, common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Smcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TSH"]
    #[inline(always)]
    pub fn tsh(self) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, Smcr, common::RW> {
        crate::common::RegisterField::<20, 0x3, 1, 0, u8, u8, Smcr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SMSH"]
    #[inline(always)]
    pub fn smsh(self) -> crate::common::RegisterFieldBool<16, 1, 0, Smcr, common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Smcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ETP"]
    #[inline(always)]
    pub fn etp(self) -> crate::common::RegisterFieldBool<15, 1, 0, Smcr, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Smcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ECE"]
    #[inline(always)]
    pub fn ece(self) -> crate::common::RegisterFieldBool<14, 1, 0, Smcr, common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, Smcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ETPS"]
    #[inline(always)]
    pub fn etps(self) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, Smcr, common::RW> {
        crate::common::RegisterField::<12, 0x3, 1, 0, u8, u8, Smcr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc ETF"]
    #[inline(always)]
    pub fn etf(self) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Smcr, common::RW> {
        crate::common::RegisterField::<8, 0xf, 1, 0, u8, u8, Smcr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc MSM"]
    #[inline(always)]
    pub fn msm(self) -> crate::common::RegisterFieldBool<7, 1, 0, Smcr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Smcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TS"]
    #[inline(always)]
    pub fn ts(self) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Smcr, common::RW> {
        crate::common::RegisterField::<4, 0x7, 1, 0, u8, u8, Smcr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc OCCS"]
    #[inline(always)]
    pub fn occs(self) -> crate::common::RegisterFieldBool<3, 1, 0, Smcr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Smcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SMS"]
    #[inline(always)]
    pub fn sms(self) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Smcr, common::RW> {
        crate::common::RegisterField::<0, 0x7, 1, 0, u8, u8, Smcr, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Smcr> for SmcrT {
    #[inline(always)]
    fn reset_value(&self) -> Smcr {
        Smcr::new(0)
    }
}

#[doc = "Interrupt control register"]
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
    #[doc = "desc TERRIE"]
    #[inline(always)]
    pub fn terrie(self) -> crate::common::RegisterFieldBool<23, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<23, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IERRIE"]
    #[inline(always)]
    pub fn ierrie(self) -> crate::common::RegisterFieldBool<22, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<22, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc DIRIE"]
    #[inline(always)]
    pub fn dirie(self) -> crate::common::RegisterFieldBool<21, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<21, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IDXIE"]
    #[inline(always)]
    pub fn idxie(self) -> crate::common::RegisterFieldBool<20, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TIE"]
    #[inline(always)]
    pub fn tie(self) -> crate::common::RegisterFieldBool<6, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC4IE"]
    #[inline(always)]
    pub fn cc4ie(self) -> crate::common::RegisterFieldBool<4, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC3IE"]
    #[inline(always)]
    pub fn cc3ie(self) -> crate::common::RegisterFieldBool<3, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC2IE"]
    #[inline(always)]
    pub fn cc2ie(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC1IE"]
    #[inline(always)]
    pub fn cc1ie(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UIE"]
    #[inline(always)]
    pub fn uie(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ier, common::RW> {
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
    #[doc = "desc TERRF"]
    #[inline(always)]
    pub fn terrf(self) -> crate::common::RegisterFieldBool<23, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<23, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc IERRF"]
    #[inline(always)]
    pub fn ierrf(self) -> crate::common::RegisterFieldBool<22, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<22, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc DIRF"]
    #[inline(always)]
    pub fn dirf(self) -> crate::common::RegisterFieldBool<21, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<21, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc IDXF"]
    #[inline(always)]
    pub fn idxf(self) -> crate::common::RegisterFieldBool<20, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<20, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CC4OF"]
    #[inline(always)]
    pub fn cc4of(self) -> crate::common::RegisterFieldBool<12, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<12, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CC3OF"]
    #[inline(always)]
    pub fn cc3of(self) -> crate::common::RegisterFieldBool<11, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<11, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CC2OF"]
    #[inline(always)]
    pub fn cc2of(self) -> crate::common::RegisterFieldBool<10, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<10, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CC1OF"]
    #[inline(always)]
    pub fn cc1of(self) -> crate::common::RegisterFieldBool<9, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<9, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc TIF"]
    #[inline(always)]
    pub fn tif(self) -> crate::common::RegisterFieldBool<6, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CC4IF"]
    #[inline(always)]
    pub fn cc4if(self) -> crate::common::RegisterFieldBool<4, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CC3IF"]
    #[inline(always)]
    pub fn cc3if(self) -> crate::common::RegisterFieldBool<3, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CC2IF"]
    #[inline(always)]
    pub fn cc2if(self) -> crate::common::RegisterFieldBool<2, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc CC1IF"]
    #[inline(always)]
    pub fn cc1if(self) -> crate::common::RegisterFieldBool<1, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc UIF"]
    #[inline(always)]
    pub fn uif(self) -> crate::common::RegisterFieldBool<0, 1, 0, Isr, common::R> {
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
    #[doc = "desc TERRF"]
    #[inline(always)]
    pub fn terrf(self) -> crate::common::RegisterFieldBool<23, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<23, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IERRF"]
    #[inline(always)]
    pub fn ierrf(self) -> crate::common::RegisterFieldBool<22, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<22, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc DIRF"]
    #[inline(always)]
    pub fn dirf(self) -> crate::common::RegisterFieldBool<21, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<21, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IDXF"]
    #[inline(always)]
    pub fn idxf(self) -> crate::common::RegisterFieldBool<20, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC4OF"]
    #[inline(always)]
    pub fn cc4of(self) -> crate::common::RegisterFieldBool<12, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC3OF"]
    #[inline(always)]
    pub fn cc3of(self) -> crate::common::RegisterFieldBool<11, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC2OF"]
    #[inline(always)]
    pub fn cc2of(self) -> crate::common::RegisterFieldBool<10, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC1OF"]
    #[inline(always)]
    pub fn cc1of(self) -> crate::common::RegisterFieldBool<9, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TIF"]
    #[inline(always)]
    pub fn tif(self) -> crate::common::RegisterFieldBool<6, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC4IF"]
    #[inline(always)]
    pub fn cc4if(self) -> crate::common::RegisterFieldBool<4, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC3IF"]
    #[inline(always)]
    pub fn cc3if(self) -> crate::common::RegisterFieldBool<3, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC2IF"]
    #[inline(always)]
    pub fn cc2if(self) -> crate::common::RegisterFieldBool<2, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC1IF"]
    #[inline(always)]
    pub fn cc1if(self) -> crate::common::RegisterFieldBool<1, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UIF"]
    #[inline(always)]
    pub fn uif(self) -> crate::common::RegisterFieldBool<0, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Icr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Icr> for IcrT {
    #[inline(always)]
    fn reset_value(&self) -> Icr {
        Icr::new(0)
    }
}

#[doc = "Event Generate register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Egr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Egr {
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
pub struct EgrT;
unsafe impl crate::common::AsPtr for EgrT {}
impl crate::common::Reg<Egr> for EgrT {}

unsafe impl crate::common::Read<Egr> for EgrT {}
unsafe impl crate::common::Write<Egr> for EgrT {}
impl Egr {
    #[doc = "desc TG"]
    #[inline(always)]
    pub fn tg(self) -> crate::common::RegisterFieldBool<6, 1, 0, Egr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Egr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC4G"]
    #[inline(always)]
    pub fn cc4g(self) -> crate::common::RegisterFieldBool<4, 1, 0, Egr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Egr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC3G"]
    #[inline(always)]
    pub fn cc3g(self) -> crate::common::RegisterFieldBool<3, 1, 0, Egr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Egr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC2G"]
    #[inline(always)]
    pub fn cc2g(self) -> crate::common::RegisterFieldBool<2, 1, 0, Egr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Egr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC1G"]
    #[inline(always)]
    pub fn cc1g(self) -> crate::common::RegisterFieldBool<1, 1, 0, Egr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Egr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UG"]
    #[inline(always)]
    pub fn ug(self) -> crate::common::RegisterFieldBool<0, 1, 0, Egr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Egr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Egr> for EgrT {
    #[inline(always)]
    fn reset_value(&self) -> Egr {
        Egr::new(0)
    }
}

#[doc = "Capture control Register1"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccmr1Cap {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ccmr1Cap {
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
pub struct Ccmr1CapT;
unsafe impl crate::common::AsPtr for Ccmr1CapT {}
impl crate::common::Reg<Ccmr1Cap> for Ccmr1CapT {}

unsafe impl crate::common::Read<Ccmr1Cap> for Ccmr1CapT {}
unsafe impl crate::common::Write<Ccmr1Cap> for Ccmr1CapT {}
impl Ccmr1Cap {
    #[doc = "desc IC2F"]
    #[inline(always)]
    pub fn ic2f(self) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Ccmr1Cap, common::RW> {
        crate::common::RegisterField::<12, 0xf, 1, 0, u8, u8, Ccmr1Cap, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc IC2PSC"]
    #[inline(always)]
    pub fn ic2psc(
        self,
    ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, Ccmr1Cap, common::RW> {
        crate::common::RegisterField::<10, 0x3, 1, 0, u8, u8, Ccmr1Cap, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc CC2S"]
    #[inline(always)]
    pub fn cc2s(self) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Ccmr1Cap, common::RW> {
        crate::common::RegisterField::<8, 0x3, 1, 0, u8, u8, Ccmr1Cap, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc IC1F"]
    #[inline(always)]
    pub fn ic1f(self) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Ccmr1Cap, common::RW> {
        crate::common::RegisterField::<4, 0xf, 1, 0, u8, u8, Ccmr1Cap, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc IC1PSC"]
    #[inline(always)]
    pub fn ic1psc(
        self,
    ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, Ccmr1Cap, common::RW> {
        crate::common::RegisterField::<2, 0x3, 1, 0, u8, u8, Ccmr1Cap, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc CC1S"]
    #[inline(always)]
    pub fn cc1s(self) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Ccmr1Cap, common::RW> {
        crate::common::RegisterField::<0, 0x3, 1, 0, u8, u8, Ccmr1Cap, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Ccmr1Cap> for Ccmr1CapT {
    #[inline(always)]
    fn reset_value(&self) -> Ccmr1Cap {
        Ccmr1Cap::new(0)
    }
}

#[doc = "Compare control Register1"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccmr1Cmp {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ccmr1Cmp {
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
pub struct Ccmr1CmpT;
unsafe impl crate::common::AsPtr for Ccmr1CmpT {}
impl crate::common::Reg<Ccmr1Cmp> for Ccmr1CmpT {}

unsafe impl crate::common::Read<Ccmr1Cmp> for Ccmr1CmpT {}
unsafe impl crate::common::Write<Ccmr1Cmp> for Ccmr1CmpT {}
impl Ccmr1Cmp {
    #[doc = "desc OC2MH"]
    #[inline(always)]
    pub fn oc2mh(self) -> crate::common::RegisterFieldBool<24, 1, 0, Ccmr1Cmp, common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Ccmr1Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC1MH"]
    #[inline(always)]
    pub fn oc1mh(self) -> crate::common::RegisterFieldBool<16, 1, 0, Ccmr1Cmp, common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Ccmr1Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC2CE"]
    #[inline(always)]
    pub fn oc2ce(self) -> crate::common::RegisterFieldBool<15, 1, 0, Ccmr1Cmp, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Ccmr1Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC2M"]
    #[inline(always)]
    pub fn oc2m(self) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, Ccmr1Cmp, common::RW> {
        crate::common::RegisterField::<12, 0x7, 1, 0, u8, u8, Ccmr1Cmp, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc OC2PE"]
    #[inline(always)]
    pub fn oc2pe(self) -> crate::common::RegisterFieldBool<11, 1, 0, Ccmr1Cmp, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Ccmr1Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC2FE"]
    #[inline(always)]
    pub fn oc2fe(self) -> crate::common::RegisterFieldBool<10, 1, 0, Ccmr1Cmp, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Ccmr1Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC2S"]
    #[inline(always)]
    pub fn cc2s(self) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Ccmr1Cmp, common::RW> {
        crate::common::RegisterField::<8, 0x3, 1, 0, u8, u8, Ccmr1Cmp, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc OC1CE"]
    #[inline(always)]
    pub fn oc1ce(self) -> crate::common::RegisterFieldBool<7, 1, 0, Ccmr1Cmp, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Ccmr1Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC1M"]
    #[inline(always)]
    pub fn oc1m(self) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Ccmr1Cmp, common::RW> {
        crate::common::RegisterField::<4, 0x7, 1, 0, u8, u8, Ccmr1Cmp, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc OC1PE"]
    #[inline(always)]
    pub fn oc1pe(self) -> crate::common::RegisterFieldBool<3, 1, 0, Ccmr1Cmp, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Ccmr1Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC1FE"]
    #[inline(always)]
    pub fn oc1fe(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ccmr1Cmp, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ccmr1Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC1S"]
    #[inline(always)]
    pub fn cc1s(self) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Ccmr1Cmp, common::RW> {
        crate::common::RegisterField::<0, 0x3, 1, 0, u8, u8, Ccmr1Cmp, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Ccmr1Cmp> for Ccmr1CmpT {
    #[inline(always)]
    fn reset_value(&self) -> Ccmr1Cmp {
        Ccmr1Cmp::new(0)
    }
}

#[doc = "Capture control Register2"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccmr2Cap {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ccmr2Cap {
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
pub struct Ccmr2CapT;
unsafe impl crate::common::AsPtr for Ccmr2CapT {}
impl crate::common::Reg<Ccmr2Cap> for Ccmr2CapT {}

unsafe impl crate::common::Read<Ccmr2Cap> for Ccmr2CapT {}
unsafe impl crate::common::Write<Ccmr2Cap> for Ccmr2CapT {}
impl Ccmr2Cap {
    #[doc = "desc IC4F"]
    #[inline(always)]
    pub fn ic4f(self) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Ccmr2Cap, common::RW> {
        crate::common::RegisterField::<12, 0xf, 1, 0, u8, u8, Ccmr2Cap, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc IC4PSC"]
    #[inline(always)]
    pub fn ic4psc(
        self,
    ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, Ccmr2Cap, common::RW> {
        crate::common::RegisterField::<10, 0x3, 1, 0, u8, u8, Ccmr2Cap, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc CC4S"]
    #[inline(always)]
    pub fn cc4s(self) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Ccmr2Cap, common::RW> {
        crate::common::RegisterField::<8, 0x3, 1, 0, u8, u8, Ccmr2Cap, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc IC3F"]
    #[inline(always)]
    pub fn ic3f(self) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Ccmr2Cap, common::RW> {
        crate::common::RegisterField::<4, 0xf, 1, 0, u8, u8, Ccmr2Cap, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc IC3PSC"]
    #[inline(always)]
    pub fn ic3psc(
        self,
    ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, Ccmr2Cap, common::RW> {
        crate::common::RegisterField::<2, 0x3, 1, 0, u8, u8, Ccmr2Cap, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc CC3S"]
    #[inline(always)]
    pub fn cc3s(self) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Ccmr2Cap, common::RW> {
        crate::common::RegisterField::<0, 0x3, 1, 0, u8, u8, Ccmr2Cap, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Ccmr2Cap> for Ccmr2CapT {
    #[inline(always)]
    fn reset_value(&self) -> Ccmr2Cap {
        Ccmr2Cap::new(0)
    }
}

#[doc = "Compare control Register2"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccmr2Cmp {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ccmr2Cmp {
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
pub struct Ccmr2CmpT;
unsafe impl crate::common::AsPtr for Ccmr2CmpT {}
impl crate::common::Reg<Ccmr2Cmp> for Ccmr2CmpT {}

unsafe impl crate::common::Read<Ccmr2Cmp> for Ccmr2CmpT {}
unsafe impl crate::common::Write<Ccmr2Cmp> for Ccmr2CmpT {}
impl Ccmr2Cmp {
    #[doc = "desc OC4MH"]
    #[inline(always)]
    pub fn oc4mh(self) -> crate::common::RegisterFieldBool<24, 1, 0, Ccmr2Cmp, common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Ccmr2Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC3MH"]
    #[inline(always)]
    pub fn oc3mh(self) -> crate::common::RegisterFieldBool<16, 1, 0, Ccmr2Cmp, common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Ccmr2Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC4CE"]
    #[inline(always)]
    pub fn oc4ce(self) -> crate::common::RegisterFieldBool<15, 1, 0, Ccmr2Cmp, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Ccmr2Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC4M"]
    #[inline(always)]
    pub fn oc4m(self) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, Ccmr2Cmp, common::RW> {
        crate::common::RegisterField::<12, 0x7, 1, 0, u8, u8, Ccmr2Cmp, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc OC4PE"]
    #[inline(always)]
    pub fn oc4pe(self) -> crate::common::RegisterFieldBool<11, 1, 0, Ccmr2Cmp, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Ccmr2Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC4FE"]
    #[inline(always)]
    pub fn oc4fe(self) -> crate::common::RegisterFieldBool<10, 1, 0, Ccmr2Cmp, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Ccmr2Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC4S"]
    #[inline(always)]
    pub fn cc4s(self) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Ccmr2Cmp, common::RW> {
        crate::common::RegisterField::<8, 0x3, 1, 0, u8, u8, Ccmr2Cmp, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc OC3CE"]
    #[inline(always)]
    pub fn oc3ce(self) -> crate::common::RegisterFieldBool<7, 1, 0, Ccmr2Cmp, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Ccmr2Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC3M"]
    #[inline(always)]
    pub fn oc3m(self) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Ccmr2Cmp, common::RW> {
        crate::common::RegisterField::<4, 0x7, 1, 0, u8, u8, Ccmr2Cmp, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc OC3PE"]
    #[inline(always)]
    pub fn oc3pe(self) -> crate::common::RegisterFieldBool<3, 1, 0, Ccmr2Cmp, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Ccmr2Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc OC3FE"]
    #[inline(always)]
    pub fn oc3fe(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ccmr2Cmp, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ccmr2Cmp, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC3S"]
    #[inline(always)]
    pub fn cc3s(self) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Ccmr2Cmp, common::RW> {
        crate::common::RegisterField::<0, 0x3, 1, 0, u8, u8, Ccmr2Cmp, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Ccmr2Cmp> for Ccmr2CmpT {
    #[inline(always)]
    fn reset_value(&self) -> Ccmr2Cmp {
        Ccmr2Cmp::new(0)
    }
}

#[doc = "Capture compare Enable Register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccer {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ccer {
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
pub struct CcerT;
unsafe impl crate::common::AsPtr for CcerT {}
impl crate::common::Reg<Ccer> for CcerT {}

unsafe impl crate::common::Read<Ccer> for CcerT {}
unsafe impl crate::common::Write<Ccer> for CcerT {}
impl Ccer {
    #[doc = "desc CC4NP"]
    #[inline(always)]
    pub fn cc4np(self) -> crate::common::RegisterFieldBool<15, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC4P"]
    #[inline(always)]
    pub fn cc4p(self) -> crate::common::RegisterFieldBool<13, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC4E"]
    #[inline(always)]
    pub fn cc4e(self) -> crate::common::RegisterFieldBool<12, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC3NP"]
    #[inline(always)]
    pub fn cc3np(self) -> crate::common::RegisterFieldBool<11, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC3P"]
    #[inline(always)]
    pub fn cc3p(self) -> crate::common::RegisterFieldBool<9, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC3E"]
    #[inline(always)]
    pub fn cc3e(self) -> crate::common::RegisterFieldBool<8, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC2NP"]
    #[inline(always)]
    pub fn cc2np(self) -> crate::common::RegisterFieldBool<7, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC2P"]
    #[inline(always)]
    pub fn cc2p(self) -> crate::common::RegisterFieldBool<5, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC2E"]
    #[inline(always)]
    pub fn cc2e(self) -> crate::common::RegisterFieldBool<4, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC1NP"]
    #[inline(always)]
    pub fn cc1np(self) -> crate::common::RegisterFieldBool<3, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC1P"]
    #[inline(always)]
    pub fn cc1p(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CC1E"]
    #[inline(always)]
    pub fn cc1e(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ccer, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ccer, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Ccer> for CcerT {
    #[inline(always)]
    fn reset_value(&self) -> Ccer {
        Ccer::new(0)
    }
}

#[doc = "Counter Register"]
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
unsafe impl crate::common::Write<Cnt> for CntT {}
impl Cnt {
    #[doc = "desc UIFCPY"]
    #[inline(always)]
    pub fn uifcpy(self) -> crate::common::RegisterFieldBool<31, 1, 0, Cnt, common::R> {
        crate::common::RegisterFieldBool::<31, 1, 0, Cnt, common::R>::from_register(self, 0)
    }

    #[doc = "desc CNT"]
    #[inline(always)]
    pub fn cnt(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Cnt, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Cnt, common::RW>::from_register(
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

#[doc = "Prescaler Control Register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Psc {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Psc {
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
pub struct PscT;
unsafe impl crate::common::AsPtr for PscT {}
impl crate::common::Reg<Psc> for PscT {}

unsafe impl crate::common::Read<Psc> for PscT {}
unsafe impl crate::common::Write<Psc> for PscT {}
impl Psc {
    #[doc = "desc PSC"]
    #[inline(always)]
    pub fn psc(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Psc, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Psc, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Psc> for PscT {
    #[inline(always)]
    fn reset_value(&self) -> Psc {
        Psc::new(0)
    }
}

#[doc = "Auto Reload Register"]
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

#[doc = "Capture control Register1"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccr1 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ccr1 {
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
pub struct Ccr1T;
unsafe impl crate::common::AsPtr for Ccr1T {}
impl crate::common::Reg<Ccr1> for Ccr1T {}

unsafe impl crate::common::Read<Ccr1> for Ccr1T {}
unsafe impl crate::common::Write<Ccr1> for Ccr1T {}
impl Ccr1 {
    #[doc = "desc CCR1"]
    #[inline(always)]
    pub fn ccr1(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Ccr1, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Ccr1, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Ccr1> for Ccr1T {
    #[inline(always)]
    fn reset_value(&self) -> Ccr1 {
        Ccr1::new(0)
    }
}

#[doc = "Capture control Register2"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccr2 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ccr2 {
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
pub struct Ccr2T;
unsafe impl crate::common::AsPtr for Ccr2T {}
impl crate::common::Reg<Ccr2> for Ccr2T {}

unsafe impl crate::common::Read<Ccr2> for Ccr2T {}
unsafe impl crate::common::Write<Ccr2> for Ccr2T {}
impl Ccr2 {
    #[doc = "desc CCR2"]
    #[inline(always)]
    pub fn ccr2(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Ccr2, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Ccr2, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Ccr2> for Ccr2T {
    #[inline(always)]
    fn reset_value(&self) -> Ccr2 {
        Ccr2::new(0)
    }
}

#[doc = "Capture control Register3"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccr3 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ccr3 {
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
pub struct Ccr3T;
unsafe impl crate::common::AsPtr for Ccr3T {}
impl crate::common::Reg<Ccr3> for Ccr3T {}

unsafe impl crate::common::Read<Ccr3> for Ccr3T {}
unsafe impl crate::common::Write<Ccr3> for Ccr3T {}
impl Ccr3 {
    #[doc = "desc CCR3"]
    #[inline(always)]
    pub fn ccr3(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Ccr3, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Ccr3, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Ccr3> for Ccr3T {
    #[inline(always)]
    fn reset_value(&self) -> Ccr3 {
        Ccr3::new(0)
    }
}

#[doc = "Capture control Register4"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccr4 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ccr4 {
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
pub struct Ccr4T;
unsafe impl crate::common::AsPtr for Ccr4T {}
impl crate::common::Reg<Ccr4> for Ccr4T {}

unsafe impl crate::common::Read<Ccr4> for Ccr4T {}
unsafe impl crate::common::Write<Ccr4> for Ccr4T {}
impl Ccr4 {
    #[doc = "desc CCR4"]
    #[inline(always)]
    pub fn ccr4(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Ccr4, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Ccr4, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Ccr4> for Ccr4T {
    #[inline(always)]
    fn reset_value(&self) -> Ccr4 {
        Ccr4::new(0)
    }
}

#[doc = "Encoder control Register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ecr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ecr {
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
pub struct EcrT;
unsafe impl crate::common::AsPtr for EcrT {}
impl crate::common::Reg<Ecr> for EcrT {}

unsafe impl crate::common::Read<Ecr> for EcrT {}
unsafe impl crate::common::Write<Ecr> for EcrT {}
impl Ecr {
    #[doc = "desc IPOS"]
    #[inline(always)]
    pub fn ipos(self) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Ecr, common::RW> {
        crate::common::RegisterField::<6, 0x3, 1, 0, u8, u8, Ecr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc FIDX"]
    #[inline(always)]
    pub fn fidx(self) -> crate::common::RegisterFieldBool<5, 1, 0, Ecr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Ecr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IDIR"]
    #[inline(always)]
    pub fn idir(self) -> crate::common::RegisterField<1, 0x3, 1, 0, u8, u8, Ecr, common::RW> {
        crate::common::RegisterField::<1, 0x3, 1, 0, u8, u8, Ecr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc IE"]
    #[inline(always)]
    pub fn ie(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ecr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ecr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Ecr> for EcrT {
    #[inline(always)]
    fn reset_value(&self) -> Ecr {
        Ecr::new(0)
    }
}

#[doc = "Timer Input Select Register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tisel {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Tisel {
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
pub struct TiselT;
unsafe impl crate::common::AsPtr for TiselT {}
impl crate::common::Reg<Tisel> for TiselT {}

unsafe impl crate::common::Read<Tisel> for TiselT {}
unsafe impl crate::common::Write<Tisel> for TiselT {}
impl Tisel {
    #[doc = "desc TI4SEL"]
    #[inline(always)]
    pub fn ti4sel(self) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, Tisel, common::RW> {
        crate::common::RegisterField::<24, 0xf, 1, 0, u8, u8, Tisel, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc TI3SEL"]
    #[inline(always)]
    pub fn ti3sel(self) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Tisel, common::RW> {
        crate::common::RegisterField::<16, 0xf, 1, 0, u8, u8, Tisel, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc TI2SEL"]
    #[inline(always)]
    pub fn ti2sel(self) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Tisel, common::RW> {
        crate::common::RegisterField::<8, 0xf, 1, 0, u8, u8, Tisel, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc TI1SEL"]
    #[inline(always)]
    pub fn ti1sel(self) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Tisel, common::RW> {
        crate::common::RegisterField::<0, 0xf, 1, 0, u8, u8, Tisel, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Tisel> for TiselT {
    #[inline(always)]
    fn reset_value(&self) -> Tisel {
        Tisel::new(0)
    }
}

#[doc = "Alternate function Register1"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Af1 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Af1 {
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
pub struct Af1T;
unsafe impl crate::common::AsPtr for Af1T {}
impl crate::common::Reg<Af1> for Af1T {}

unsafe impl crate::common::Read<Af1> for Af1T {}
unsafe impl crate::common::Write<Af1> for Af1T {}
impl Af1 {
    #[doc = "desc ETRSEL"]
    #[inline(always)]
    pub fn etrsel(self) -> crate::common::RegisterField<14, 0xf, 1, 0, u8, u8, Af1, common::RW> {
        crate::common::RegisterField::<14, 0xf, 1, 0, u8, u8, Af1, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Af1> for Af1T {
    #[inline(always)]
    fn reset_value(&self) -> Af1 {
        Af1::new(0)
    }
}

#[doc = "Alternate function Register2"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Af2 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Af2 {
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
pub struct Af2T;
unsafe impl crate::common::AsPtr for Af2T {}
impl crate::common::Reg<Af2> for Af2T {}

unsafe impl crate::common::Read<Af2> for Af2T {}
unsafe impl crate::common::Write<Af2> for Af2T {}
impl Af2 {
    #[doc = "desc OCRSEL"]
    #[inline(always)]
    pub fn ocrsel(self) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, Af2, common::RW> {
        crate::common::RegisterField::<16, 0x7, 1, 0, u8, u8, Af2, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Af2> for Af2T {
    #[inline(always)]
    fn reset_value(&self) -> Af2 {
        Af2::new(0)
    }
}
