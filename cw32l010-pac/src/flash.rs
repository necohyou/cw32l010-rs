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
#[doc = r"desc FLASH"]
unsafe impl ::core::marker::Send for super::Flash {}
unsafe impl ::core::marker::Sync for super::Flash {}
impl super::Flash {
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

    #[doc = "Page Write Erase Lock"]
    #[inline(always)]
    pub fn pagelock(&self) -> &'static self::PagelockT {
        unsafe { self::PagelockT::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "Interrupt enable register"]
    #[inline(always)]
    pub fn ier(&self) -> &'static self::IerT {
        unsafe { self::IerT::from_ptr(self._svd2pac_as_ptr().add(32usize)) }
    }

    #[doc = "Interrupt status register"]
    #[inline(always)]
    pub fn isr(&self) -> &'static self::IsrT {
        unsafe { self::IsrT::from_ptr(self._svd2pac_as_ptr().add(36usize)) }
    }

    #[doc = "Interrupt flag clear register"]
    #[inline(always)]
    pub fn icr(&self) -> &'static self::IcrT {
        unsafe { self::IcrT::from_ptr(self._svd2pac_as_ptr().add(40usize)) }
    }

    #[doc = "SDK config register"]
    #[inline(always)]
    pub fn sdkcfr(&self) -> &'static self::SdkcfrT {
        unsafe { self::SdkcfrT::from_ptr(self._svd2pac_as_ptr().add(112usize)) }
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
    #[doc = "desc KEY"]
    #[inline(always)]
    pub fn key(self) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Cr1, common::W> {
        crate::common::RegisterField::<16, 0xffff, 1, 0, u16, u16, Cr1, common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SECURITY"]
    #[inline(always)]
    pub fn security(self) -> crate::common::RegisterField<5, 0x3, 1, 0, u8, u8, Cr1, common::R> {
        crate::common::RegisterField::<5, 0x3, 1, 0, u8, u8, Cr1, common::R>::from_register(self, 0)
    }

    #[doc = "desc MODE"]
    #[inline(always)]
    pub fn mode(self) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<0, 0x3, 1, 0, u8, u8, Cr1, common::RW>::from_register(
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
    #[doc = "desc KEY"]
    #[inline(always)]
    pub fn key(self) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Cr2, common::W> {
        crate::common::RegisterField::<16, 0xffff, 1, 0, u16, u16, Cr2, common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "desc WAIT"]
    #[inline(always)]
    pub fn wait(self) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Cr2, common::RW> {
        crate::common::RegisterField::<0, 0x7, 1, 0, u8, u8, Cr2, common::RW>::from_register(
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

#[doc = "Page Write Erase Lock"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pagelock {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Pagelock {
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
pub struct PagelockT;
unsafe impl crate::common::AsPtr for PagelockT {}
impl crate::common::Reg<Pagelock> for PagelockT {}

unsafe impl crate::common::Read<Pagelock> for PagelockT {}
unsafe impl crate::common::Write<Pagelock> for PagelockT {}
impl Pagelock {
    #[doc = "desc KEY"]
    #[inline(always)]
    pub fn key(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Pagelock, common::W> {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Pagelock,common::W>::from_register(self,0)
    }

    #[doc = "Page120 - 127"]
    #[inline(always)]
    pub fn lock15(self) -> crate::common::RegisterFieldBool<15, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page112 - 119"]
    #[inline(always)]
    pub fn lock14(self) -> crate::common::RegisterFieldBool<14, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page104 - 111"]
    #[inline(always)]
    pub fn lock13(self) -> crate::common::RegisterFieldBool<13, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page96 - 103"]
    #[inline(always)]
    pub fn lock12(self) -> crate::common::RegisterFieldBool<12, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page88 - 95"]
    #[inline(always)]
    pub fn lock11(self) -> crate::common::RegisterFieldBool<11, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page80 - 87"]
    #[inline(always)]
    pub fn lock10(self) -> crate::common::RegisterFieldBool<10, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page72 - 79"]
    #[inline(always)]
    pub fn lock9(self) -> crate::common::RegisterFieldBool<9, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page64 - 71"]
    #[inline(always)]
    pub fn lock8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page56 - 63"]
    #[inline(always)]
    pub fn lock7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page48 - 55"]
    #[inline(always)]
    pub fn lock6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page40 - 47"]
    #[inline(always)]
    pub fn lock5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page32 - 39"]
    #[inline(always)]
    pub fn lock4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page24 - 31"]
    #[inline(always)]
    pub fn lock3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page16 - 23"]
    #[inline(always)]
    pub fn lock2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page8 - 15"]
    #[inline(always)]
    pub fn lock1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }

    #[doc = "Page0 - 7"]
    #[inline(always)]
    pub fn lock0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Pagelock, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Pagelock, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Pagelock> for PagelockT {
    #[inline(always)]
    fn reset_value(&self) -> Pagelock {
        Pagelock::new(0)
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
    #[doc = "desc PROG"]
    #[inline(always)]
    pub fn prog(self) -> crate::common::RegisterFieldBool<4, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PAGELOCK"]
    #[inline(always)]
    pub fn pagelock(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PC"]
    #[inline(always)]
    pub fn pc(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ier, common::RW> {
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
    #[doc = "desc BUSY"]
    #[inline(always)]
    pub fn busy(self) -> crate::common::RegisterFieldBool<5, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc PROG"]
    #[inline(always)]
    pub fn prog(self) -> crate::common::RegisterFieldBool<4, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc PAGELOCK"]
    #[inline(always)]
    pub fn pagelock(self) -> crate::common::RegisterFieldBool<1, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc PC"]
    #[inline(always)]
    pub fn pc(self) -> crate::common::RegisterFieldBool<0, 1, 0, Isr, common::R> {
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
    #[doc = "desc PROG"]
    #[inline(always)]
    pub fn prog(self) -> crate::common::RegisterFieldBool<4, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PAGELOCK"]
    #[inline(always)]
    pub fn pagelock(self) -> crate::common::RegisterFieldBool<1, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PC"]
    #[inline(always)]
    pub fn pc(self) -> crate::common::RegisterFieldBool<0, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Icr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Icr> for IcrT {
    #[inline(always)]
    fn reset_value(&self) -> Icr {
        Icr::new(0)
    }
}

#[doc = "SDK config register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sdkcfr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Sdkcfr {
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
pub struct SdkcfrT;
unsafe impl crate::common::AsPtr for SdkcfrT {}
impl crate::common::Reg<Sdkcfr> for SdkcfrT {}

unsafe impl crate::common::Read<Sdkcfr> for SdkcfrT {}
impl Sdkcfr {
    #[doc = "desc END"]
    #[inline(always)]
    pub fn end(self) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Sdkcfr, common::R> {
        crate::common::RegisterField::<8, 0x7f, 1, 0, u8, u8, Sdkcfr, common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "desc START"]
    #[inline(always)]
    pub fn start(self) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Sdkcfr, common::R> {
        crate::common::RegisterField::<0, 0x7f, 1, 0, u8, u8, Sdkcfr, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Sdkcfr> for SdkcfrT {
    #[inline(always)]
    fn reset_value(&self) -> Sdkcfr {
        Sdkcfr::new(0)
    }
}
