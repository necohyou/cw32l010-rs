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
#[doc = r"Base Timer 1"]
unsafe impl ::core::marker::Send for super::Btim {}
unsafe impl ::core::marker::Sync for super::Btim {}
impl super::Btim {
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

    #[doc = "Slave Mode Control register"]
    #[inline(always)]
    pub fn smcr(&self) -> &'static self::SmcrT {
        unsafe { self::SmcrT::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "Interrupt enable register"]
    #[inline(always)]
    pub fn ier(&self) -> &'static self::IerT {
        unsafe { self::IerT::from_ptr(self._svd2pac_as_ptr().add(12usize)) }
    }

    #[doc = "Interrupt status register"]
    #[inline(always)]
    pub fn isr(&self) -> &'static self::IsrT {
        unsafe { self::IsrT::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }

    #[doc = "Event Generate register"]
    #[inline(always)]
    pub fn egr(&self) -> &'static self::EgrT {
        unsafe { self::EgrT::from_ptr(self._svd2pac_as_ptr().add(20usize)) }
    }

    #[doc = "Interrupt flag clear register"]
    #[inline(always)]
    pub fn icr(&self) -> &'static self::IcrT {
        unsafe { self::IcrT::from_ptr(self._svd2pac_as_ptr().add(24usize)) }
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
    #[doc = "desc TOGEN"]
    #[inline(always)]
    pub fn togen(self) -> crate::common::RegisterFieldBool<15, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UIFREMAP"]
    #[inline(always)]
    pub fn uifremap(self) -> crate::common::RegisterFieldBool<11, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ONESHOT"]
    #[inline(always)]
    pub fn oneshot(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr1, common::RW> {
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

    #[doc = "desc EN"]
    #[inline(always)]
    pub fn en(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr1, common::RW> {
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

#[doc = "Slave Mode Control register"]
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
    #[doc = "desc TRGIPOL"]
    #[inline(always)]
    pub fn trgipol(self) -> crate::common::RegisterFieldBool<17, 1, 0, Smcr, common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Smcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RSTIPOL"]
    #[inline(always)]
    pub fn rstipol(self) -> crate::common::RegisterFieldBool<16, 1, 0, Smcr, common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Smcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TRGIFLT"]
    #[inline(always)]
    pub fn trgiflt(self) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, Smcr, common::RW> {
        crate::common::RegisterField::<12, 0x7, 1, 0, u8, u8, Smcr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc MSM"]
    #[inline(always)]
    pub fn msm(self) -> crate::common::RegisterFieldBool<11, 1, 0, Smcr, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Smcr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TRGISRC"]
    #[inline(always)]
    pub fn trgisrc(self) -> crate::common::RegisterField<7, 0xf, 1, 0, u8, u8, Smcr, common::RW> {
        crate::common::RegisterField::<7, 0xf, 1, 0, u8, u8, Smcr, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc RSTISRC"]
    #[inline(always)]
    pub fn rstisrc(self) -> crate::common::RegisterField<3, 0xf, 1, 0, u8, u8, Smcr, common::RW> {
        crate::common::RegisterField::<3, 0xf, 1, 0, u8, u8, Smcr, common::RW>::from_register(
            self, 0,
        )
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
    #[doc = "desc TIE"]
    #[inline(always)]
    pub fn tie(self) -> crate::common::RegisterFieldBool<6, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Ier, common::RW>::from_register(self, 0)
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
    #[doc = "desc TIF"]
    #[inline(always)]
    pub fn tif(self) -> crate::common::RegisterFieldBool<6, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, Isr, common::R>::from_register(self, 0)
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

unsafe impl crate::common::Write<Egr> for EgrT {}
impl Egr {
    #[doc = "desc TG"]
    #[inline(always)]
    pub fn tg(self) -> crate::common::RegisterFieldBool<6, 1, 0, Egr, common::W> {
        crate::common::RegisterFieldBool::<6, 1, 0, Egr, common::W>::from_register(self, 0)
    }

    #[doc = "desc UG"]
    #[inline(always)]
    pub fn ug(self) -> crate::common::RegisterFieldBool<0, 1, 0, Egr, common::W> {
        crate::common::RegisterFieldBool::<0, 1, 0, Egr, common::W>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Egr> for EgrT {
    #[inline(always)]
    fn reset_value(&self) -> Egr {
        Egr::new(0)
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
    #[doc = "desc TIF"]
    #[inline(always)]
    pub fn tif(self) -> crate::common::RegisterFieldBool<6, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Icr, common::RW>::from_register(self, 0)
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
