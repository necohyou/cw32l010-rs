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
#[doc = r"System Ctrl"]
unsafe impl ::core::marker::Send for super::Sysctrl {}
unsafe impl ::core::marker::Sync for super::Sysctrl {}
impl super::Sysctrl {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Control Reg0"]
    #[inline(always)]
    pub fn cr0(&self) -> &'static self::Cr0T {
        unsafe { self::Cr0T::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "Control Reg1"]
    #[inline(always)]
    pub fn cr1(&self) -> &'static self::Cr1T {
        unsafe { self::Cr1T::from_ptr(self._svd2pac_as_ptr().add(4usize)) }
    }

    #[doc = "Control Reg2"]
    #[inline(always)]
    pub fn cr2(&self) -> &'static self::Cr2T {
        unsafe { self::Cr2T::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "Interupt Enable Reg"]
    #[inline(always)]
    pub fn ier(&self) -> &'static self::IerT {
        unsafe { self::IerT::from_ptr(self._svd2pac_as_ptr().add(12usize)) }
    }

    #[doc = "Interupt Status Reg"]
    #[inline(always)]
    pub fn isr(&self) -> &'static self::IsrT {
        unsafe { self::IsrT::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }

    #[doc = "Interupt Clear Reg"]
    #[inline(always)]
    pub fn icr(&self) -> &'static self::IcrT {
        unsafe { self::IcrT::from_ptr(self._svd2pac_as_ptr().add(20usize)) }
    }

    #[doc = "HSI Control Reg"]
    #[inline(always)]
    pub fn hsi(&self) -> &'static self::HsiT {
        unsafe { self::HsiT::from_ptr(self._svd2pac_as_ptr().add(24usize)) }
    }

    #[doc = "HEX Control Reg"]
    #[inline(always)]
    pub fn hse(&self) -> &'static self::HseT {
        unsafe { self::HseT::from_ptr(self._svd2pac_as_ptr().add(28usize)) }
    }

    #[doc = "LSI Control Reg"]
    #[inline(always)]
    pub fn lsi(&self) -> &'static self::LsiT {
        unsafe { self::LsiT::from_ptr(self._svd2pac_as_ptr().add(32usize)) }
    }

    #[doc = "LSE Control Reg"]
    #[inline(always)]
    pub fn lse(&self) -> &'static self::LseT {
        unsafe { self::LseT::from_ptr(self._svd2pac_as_ptr().add(36usize)) }
    }

    #[doc = "Debug Control Reg"]
    #[inline(always)]
    pub fn debug(&self) -> &'static self::DebugT {
        unsafe { self::DebugT::from_ptr(self._svd2pac_as_ptr().add(44usize)) }
    }

    #[doc = "AHB Clock Control Reg"]
    #[inline(always)]
    pub fn ahben(&self) -> &'static self::AhbenT {
        unsafe { self::AhbenT::from_ptr(self._svd2pac_as_ptr().add(48usize)) }
    }

    #[doc = "APB Clock Control Reg2"]
    #[inline(always)]
    pub fn apben2(&self) -> &'static self::Apben2T {
        unsafe { self::Apben2T::from_ptr(self._svd2pac_as_ptr().add(52usize)) }
    }

    #[doc = "APB Clock Control Reg1"]
    #[inline(always)]
    pub fn apben1(&self) -> &'static self::Apben1T {
        unsafe { self::Apben1T::from_ptr(self._svd2pac_as_ptr().add(56usize)) }
    }

    #[doc = "AHB Reset Control Reg"]
    #[inline(always)]
    pub fn ahbrst(&self) -> &'static self::AhbrstT {
        unsafe { self::AhbrstT::from_ptr(self._svd2pac_as_ptr().add(64usize)) }
    }

    #[doc = "APB Reset Control Reg2"]
    #[inline(always)]
    pub fn apbrst2(&self) -> &'static self::Apbrst2T {
        unsafe { self::Apbrst2T::from_ptr(self._svd2pac_as_ptr().add(68usize)) }
    }

    #[doc = "APB Reset Control Reg1"]
    #[inline(always)]
    pub fn apbrst1(&self) -> &'static self::Apbrst1T {
        unsafe { self::Apbrst1T::from_ptr(self._svd2pac_as_ptr().add(72usize)) }
    }

    #[doc = "Reset Status Reg"]
    #[inline(always)]
    pub fn resetflag(&self) -> &'static self::ResetflagT {
        unsafe { self::ResetflagT::from_ptr(self._svd2pac_as_ptr().add(76usize)) }
    }

    #[doc = "Master Clock Output Control Reg"]
    #[inline(always)]
    pub fn mco(&self) -> &'static self::McoT {
        unsafe { self::McoT::from_ptr(self._svd2pac_as_ptr().add(112usize)) }
    }
}

#[doc = "Control Reg0"]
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
    #[doc = "desc KEY"]
    #[inline(always)]
    pub fn key(self) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Cr0, common::W> {
        crate::common::RegisterField::<16, 0xffff, 1, 0, u16, u16, Cr0, common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "desc HCLKPRS"]
    #[inline(always)]
    pub fn hclkprs(self) -> crate::common::RegisterField<5, 0x7, 1, 0, u8, u8, Cr0, common::RW> {
        crate::common::RegisterField::<5, 0x7, 1, 0, u8, u8, Cr0, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc PCLKPRS"]
    #[inline(always)]
    pub fn pclkprs(self) -> crate::common::RegisterField<3, 0x3, 1, 0, u8, u8, Cr0, common::RW> {
        crate::common::RegisterField::<3, 0x3, 1, 0, u8, u8, Cr0, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SYSCLK"]
    #[inline(always)]
    pub fn sysclk(self) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Cr0, common::RW> {
        crate::common::RegisterField::<0, 0x7, 1, 0, u8, u8, Cr0, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Cr0> for Cr0T {
    #[inline(always)]
    fn reset_value(&self) -> Cr0 {
        Cr0::new(0)
    }
}

#[doc = "Control Reg1"]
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

    #[doc = "desc CLKCCS"]
    #[inline(always)]
    pub fn clkccs(self) -> crate::common::RegisterFieldBool<8, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HSECCS"]
    #[inline(always)]
    pub fn hseccs(self) -> crate::common::RegisterFieldBool<7, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSECCS"]
    #[inline(always)]
    pub fn lseccs(self) -> crate::common::RegisterFieldBool<6, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSELOCK"]
    #[inline(always)]
    pub fn lselock(self) -> crate::common::RegisterFieldBool<5, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSEEN"]
    #[inline(always)]
    pub fn lseen(self) -> crate::common::RegisterFieldBool<4, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSIEN"]
    #[inline(always)]
    pub fn lsien(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HSEEN"]
    #[inline(always)]
    pub fn hseen(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HSIEN"]
    #[inline(always)]
    pub fn hsien(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr1> for Cr1T {
    #[inline(always)]
    fn reset_value(&self) -> Cr1 {
        Cr1::new(0)
    }
}

#[doc = "Control Reg2"]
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

    #[doc = "desc RAMBRKEN"]
    #[inline(always)]
    pub fn rambrken(self) -> crate::common::RegisterFieldBool<15, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LVDBRKEN"]
    #[inline(always)]
    pub fn lvdbrken(self) -> crate::common::RegisterFieldBool<14, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc DSBRKEN"]
    #[inline(always)]
    pub fn dsbrken(self) -> crate::common::RegisterFieldBool<13, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CLLBRKEN"]
    #[inline(always)]
    pub fn cllbrken(self) -> crate::common::RegisterFieldBool<12, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSEBRKEN"]
    #[inline(always)]
    pub fn lsebrken(self) -> crate::common::RegisterFieldBool<11, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HSEBRKEN"]
    #[inline(always)]
    pub fn hsebrken(self) -> crate::common::RegisterFieldBool<10, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RTCLPM"]
    #[inline(always)]
    pub fn rtclpm(self) -> crate::common::RegisterFieldBool<7, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FLASHWAIT"]
    #[inline(always)]
    pub fn flashwait(self) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Cr2, common::RW> {
        crate::common::RegisterField::<4, 0x7, 1, 0, u8, u8, Cr2, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc WAKEUPCLK"]
    #[inline(always)]
    pub fn wakeupclk(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LOCKUP"]
    #[inline(always)]
    pub fn lockup(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SWDIO"]
    #[inline(always)]
    pub fn swdio(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RSTIO"]
    #[inline(always)]
    pub fn rstio(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr2> for Cr2T {
    #[inline(always)]
    fn reset_value(&self) -> Cr2 {
        Cr2::new(0)
    }
}

#[doc = "Interupt Enable Reg"]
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
    #[doc = "desc KEY"]
    #[inline(always)]
    pub fn key(self) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Ier, common::W> {
        crate::common::RegisterField::<16, 0xffff, 1, 0, u16, u16, Ier, common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "desc HSEFAULT"]
    #[inline(always)]
    pub fn hsefault(self) -> crate::common::RegisterFieldBool<8, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSEFAULT"]
    #[inline(always)]
    pub fn lsefault(self) -> crate::common::RegisterFieldBool<7, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HSEFAIL"]
    #[inline(always)]
    pub fn hsefail(self) -> crate::common::RegisterFieldBool<6, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSEFAIL"]
    #[inline(always)]
    pub fn lsefail(self) -> crate::common::RegisterFieldBool<5, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSERDY"]
    #[inline(always)]
    pub fn lserdy(self) -> crate::common::RegisterFieldBool<4, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSIRDY"]
    #[inline(always)]
    pub fn lsirdy(self) -> crate::common::RegisterFieldBool<3, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HSERDY"]
    #[inline(always)]
    pub fn hserdy(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HSIRDY"]
    #[inline(always)]
    pub fn hsirdy(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ier, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Ier> for IerT {
    #[inline(always)]
    fn reset_value(&self) -> Ier {
        Ier::new(0)
    }
}

#[doc = "Interupt Status Reg"]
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
    #[doc = "desc LSESTABLE"]
    #[inline(always)]
    pub fn lsestable(self) -> crate::common::RegisterFieldBool<15, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<15, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc LSISTABLE"]
    #[inline(always)]
    pub fn lsistable(self) -> crate::common::RegisterFieldBool<14, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<14, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc HSESTABLE"]
    #[inline(always)]
    pub fn hsestable(self) -> crate::common::RegisterFieldBool<12, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<12, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc HSISTABLE"]
    #[inline(always)]
    pub fn hsistable(self) -> crate::common::RegisterFieldBool<11, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<11, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc HSEFAULT"]
    #[inline(always)]
    pub fn hsefault(self) -> crate::common::RegisterFieldBool<8, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<8, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc LSEFAULT"]
    #[inline(always)]
    pub fn lsefault(self) -> crate::common::RegisterFieldBool<7, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<7, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc HSEFAIL"]
    #[inline(always)]
    pub fn hsefail(self) -> crate::common::RegisterFieldBool<6, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc LSEFAIL"]
    #[inline(always)]
    pub fn lsefail(self) -> crate::common::RegisterFieldBool<5, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc LSERDY"]
    #[inline(always)]
    pub fn lserdy(self) -> crate::common::RegisterFieldBool<4, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc LSIRDY"]
    #[inline(always)]
    pub fn lsirdy(self) -> crate::common::RegisterFieldBool<3, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc HSERDY"]
    #[inline(always)]
    pub fn hserdy(self) -> crate::common::RegisterFieldBool<1, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc HSIRDY"]
    #[inline(always)]
    pub fn hsirdy(self) -> crate::common::RegisterFieldBool<0, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Isr, common::R>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Isr> for IsrT {
    #[inline(always)]
    fn reset_value(&self) -> Isr {
        Isr::new(0)
    }
}

#[doc = "Interupt Clear Reg"]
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
    #[doc = "desc HSEFAULT"]
    #[inline(always)]
    pub fn hsefault(self) -> crate::common::RegisterFieldBool<8, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSEFAULT"]
    #[inline(always)]
    pub fn lsefault(self) -> crate::common::RegisterFieldBool<7, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HSEFAIL"]
    #[inline(always)]
    pub fn hsefail(self) -> crate::common::RegisterFieldBool<6, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSEFAIL"]
    #[inline(always)]
    pub fn lsefail(self) -> crate::common::RegisterFieldBool<5, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSERDY"]
    #[inline(always)]
    pub fn lserdy(self) -> crate::common::RegisterFieldBool<4, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LSIRDY"]
    #[inline(always)]
    pub fn lsirdy(self) -> crate::common::RegisterFieldBool<3, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HSERDY"]
    #[inline(always)]
    pub fn hserdy(self) -> crate::common::RegisterFieldBool<1, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HSIRDY"]
    #[inline(always)]
    pub fn hsirdy(self) -> crate::common::RegisterFieldBool<0, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Icr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Icr> for IcrT {
    #[inline(always)]
    fn reset_value(&self) -> Icr {
        Icr::new(0)
    }
}

#[doc = "HSI Control Reg"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hsi {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Hsi {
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
pub struct HsiT;
unsafe impl crate::common::AsPtr for HsiT {}
impl crate::common::Reg<Hsi> for HsiT {}

unsafe impl crate::common::Read<Hsi> for HsiT {}
unsafe impl crate::common::Write<Hsi> for HsiT {}
impl Hsi {
    #[doc = "desc STABLE"]
    #[inline(always)]
    pub fn stable(self) -> crate::common::RegisterFieldBool<15, 1, 0, Hsi, common::R> {
        crate::common::RegisterFieldBool::<15, 1, 0, Hsi, common::R>::from_register(self, 0)
    }

    #[doc = "desc DIV"]
    #[inline(always)]
    pub fn div(self) -> crate::common::RegisterField<11, 0xf, 1, 0, u8, u8, Hsi, common::RW> {
        crate::common::RegisterField::<11, 0xf, 1, 0, u8, u8, Hsi, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc TRIM"]
    #[inline(always)]
    pub fn trim(self) -> crate::common::RegisterField<0, 0x7ff, 1, 0, u16, u16, Hsi, common::RW> {
        crate::common::RegisterField::<0, 0x7ff, 1, 0, u16, u16, Hsi, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Hsi> for HsiT {
    #[inline(always)]
    fn reset_value(&self) -> Hsi {
        Hsi::new(0)
    }
}

#[doc = "HEX Control Reg"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hse {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Hse {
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
pub struct HseT;
unsafe impl crate::common::AsPtr for HseT {}
impl crate::common::Reg<Hse> for HseT {}

unsafe impl crate::common::Read<Hse> for HseT {}
unsafe impl crate::common::Write<Hse> for HseT {}
impl Hse {
    #[doc = "desc DIGFLT"]
    #[inline(always)]
    pub fn digflt(self) -> crate::common::RegisterFieldBool<24, 1, 0, Hse, common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Hse, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PDRIVER"]
    #[inline(always)]
    pub fn pdriver(self) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, Hse, common::RW> {
        crate::common::RegisterField::<20, 0xf, 1, 0, u8, u8, Hse, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc STABLE"]
    #[inline(always)]
    pub fn stable(self) -> crate::common::RegisterFieldBool<19, 1, 0, Hse, common::R> {
        crate::common::RegisterFieldBool::<19, 1, 0, Hse, common::R>::from_register(self, 0)
    }

    #[doc = "desc DETCNT"]
    #[inline(always)]
    pub fn detcnt(self) -> crate::common::RegisterField<8, 0x7ff, 1, 0, u16, u16, Hse, common::RW> {
        crate::common::RegisterField::<8, 0x7ff, 1, 0, u16, u16, Hse, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc HEXENPOL"]
    #[inline(always)]
    pub fn hexenpol(self) -> crate::common::RegisterFieldBool<7, 1, 0, Hse, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Hse, common::RW>::from_register(self, 0)
    }

    #[doc = "desc MODE"]
    #[inline(always)]
    pub fn mode(self) -> crate::common::RegisterFieldBool<6, 1, 0, Hse, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Hse, common::RW>::from_register(self, 0)
    }

    #[doc = "desc WAITCYCLE"]
    #[inline(always)]
    pub fn waitcycle(self) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Hse, common::RW> {
        crate::common::RegisterField::<4, 0x3, 1, 0, u8, u8, Hse, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc DRIVER"]
    #[inline(always)]
    pub fn driver(self) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Hse, common::RW> {
        crate::common::RegisterField::<0, 0xf, 1, 0, u8, u8, Hse, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Hse> for HseT {
    #[inline(always)]
    fn reset_value(&self) -> Hse {
        Hse::new(0)
    }
}

#[doc = "LSI Control Reg"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lsi {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Lsi {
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
pub struct LsiT;
unsafe impl crate::common::AsPtr for LsiT {}
impl crate::common::Reg<Lsi> for LsiT {}

unsafe impl crate::common::Read<Lsi> for LsiT {}
unsafe impl crate::common::Write<Lsi> for LsiT {}
impl Lsi {
    #[doc = "desc STABLE"]
    #[inline(always)]
    pub fn stable(self) -> crate::common::RegisterFieldBool<15, 1, 0, Lsi, common::R> {
        crate::common::RegisterFieldBool::<15, 1, 0, Lsi, common::R>::from_register(self, 0)
    }

    #[doc = "desc WAITCYCLE"]
    #[inline(always)]
    pub fn waitcycle(self) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, Lsi, common::RW> {
        crate::common::RegisterField::<10, 0x3, 1, 0, u8, u8, Lsi, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc TRIM"]
    #[inline(always)]
    pub fn trim(self) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Lsi, common::RW> {
        crate::common::RegisterField::<0, 0x3ff, 1, 0, u16, u16, Lsi, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Lsi> for LsiT {
    #[inline(always)]
    fn reset_value(&self) -> Lsi {
        Lsi::new(0)
    }
}

#[doc = "LSE Control Reg"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lse {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Lse {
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
pub struct LseT;
unsafe impl crate::common::AsPtr for LseT {}
impl crate::common::Reg<Lse> for LseT {}

unsafe impl crate::common::Read<Lse> for LseT {}
unsafe impl crate::common::Write<Lse> for LseT {}
impl Lse {
    #[doc = "desc STABLE"]
    #[inline(always)]
    pub fn stable(self) -> crate::common::RegisterFieldBool<18, 1, 0, Lse, common::R> {
        crate::common::RegisterFieldBool::<18, 1, 0, Lse, common::R>::from_register(self, 0)
    }

    #[doc = "desc PINLOCK"]
    #[inline(always)]
    pub fn pinlock(self) -> crate::common::RegisterFieldBool<17, 1, 0, Lse, common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Lse, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PDRIVER"]
    #[inline(always)]
    pub fn pdriver(self) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Lse, common::RW> {
        crate::common::RegisterField::<8, 0xf, 1, 0, u8, u8, Lse, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc MODE"]
    #[inline(always)]
    pub fn mode(self) -> crate::common::RegisterFieldBool<6, 1, 0, Lse, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Lse, common::RW>::from_register(self, 0)
    }

    #[doc = "desc WAITCYCLE"]
    #[inline(always)]
    pub fn waitcycle(self) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Lse, common::RW> {
        crate::common::RegisterField::<4, 0x3, 1, 0, u8, u8, Lse, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc DRIVER"]
    #[inline(always)]
    pub fn driver(self) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Lse, common::RW> {
        crate::common::RegisterField::<0, 0xf, 1, 0, u8, u8, Lse, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Lse> for LseT {
    #[inline(always)]
    fn reset_value(&self) -> Lse {
        Lse::new(0)
    }
}

#[doc = "Debug Control Reg"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Debug {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Debug {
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
pub struct DebugT;
unsafe impl crate::common::AsPtr for DebugT {}
impl crate::common::Reg<Debug> for DebugT {}

unsafe impl crate::common::Read<Debug> for DebugT {}
unsafe impl crate::common::Write<Debug> for DebugT {}
impl Debug {
    #[doc = "desc IWDT"]
    #[inline(always)]
    pub fn iwdt(self) -> crate::common::RegisterFieldBool<9, 1, 0, Debug, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Debug, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RTC"]
    #[inline(always)]
    pub fn rtc(self) -> crate::common::RegisterFieldBool<8, 1, 0, Debug, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Debug, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LPTIM"]
    #[inline(always)]
    pub fn lptim(self) -> crate::common::RegisterFieldBool<6, 1, 0, Debug, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Debug, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BTIM123"]
    #[inline(always)]
    pub fn btim123(self) -> crate::common::RegisterFieldBool<5, 1, 0, Debug, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Debug, common::RW>::from_register(self, 0)
    }

    #[doc = "desc GTIM1"]
    #[inline(always)]
    pub fn gtim1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Debug, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Debug, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIM"]
    #[inline(always)]
    pub fn atim(self) -> crate::common::RegisterFieldBool<0, 1, 0, Debug, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Debug, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Debug> for DebugT {
    #[inline(always)]
    fn reset_value(&self) -> Debug {
        Debug::new(0)
    }
}

#[doc = "AHB Clock Control Reg"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ahben {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ahben {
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
pub struct AhbenT;
unsafe impl crate::common::AsPtr for AhbenT {}
impl crate::common::Reg<Ahben> for AhbenT {}

unsafe impl crate::common::Read<Ahben> for AhbenT {}
unsafe impl crate::common::Write<Ahben> for AhbenT {}
impl Ahben {
    #[doc = "desc KEY"]
    #[inline(always)]
    pub fn key(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Ahben, common::RW> {
        crate::common::RegisterField::<16, 0xffff, 1, 0, u16, u16, Ahben, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc GPIOB"]
    #[inline(always)]
    pub fn gpiob(self) -> crate::common::RegisterFieldBool<5, 1, 0, Ahben, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Ahben, common::RW>::from_register(self, 0)
    }

    #[doc = "desc GPIOA"]
    #[inline(always)]
    pub fn gpioa(self) -> crate::common::RegisterFieldBool<4, 1, 0, Ahben, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Ahben, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CRC"]
    #[inline(always)]
    pub fn crc(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ahben, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ahben, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FLASH"]
    #[inline(always)]
    pub fn flash(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ahben, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ahben, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Ahben> for AhbenT {
    #[inline(always)]
    fn reset_value(&self) -> Ahben {
        Ahben::new(0)
    }
}

#[doc = "APB Clock Control Reg2"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Apben2 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Apben2 {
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
pub struct Apben2T;
unsafe impl crate::common::AsPtr for Apben2T {}
impl crate::common::Reg<Apben2> for Apben2T {}

unsafe impl crate::common::Read<Apben2> for Apben2T {}
unsafe impl crate::common::Write<Apben2> for Apben2T {}
impl Apben2 {
    #[doc = "desc KEY"]
    #[inline(always)]
    pub fn key(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Apben2, common::W> {
        crate::common::RegisterField::<16, 0xffff, 1, 0, u16, u16, Apben2, common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "desc LPTIM"]
    #[inline(always)]
    pub fn lptim(self) -> crate::common::RegisterFieldBool<7, 1, 0, Apben2, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Apben2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc I2C1"]
    #[inline(always)]
    pub fn i2c1(self) -> crate::common::RegisterFieldBool<6, 1, 0, Apben2, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Apben2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IWDT"]
    #[inline(always)]
    pub fn iwdt(self) -> crate::common::RegisterFieldBool<4, 1, 0, Apben2, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Apben2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BTIM123"]
    #[inline(always)]
    pub fn btim123(self) -> crate::common::RegisterFieldBool<2, 1, 0, Apben2, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Apben2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RTC"]
    #[inline(always)]
    pub fn rtc(self) -> crate::common::RegisterFieldBool<1, 1, 0, Apben2, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Apben2, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Apben2> for Apben2T {
    #[inline(always)]
    fn reset_value(&self) -> Apben2 {
        Apben2::new(0)
    }
}

#[doc = "APB Clock Control Reg1"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Apben1 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Apben1 {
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
pub struct Apben1T;
unsafe impl crate::common::AsPtr for Apben1T {}
impl crate::common::Reg<Apben1> for Apben1T {}

unsafe impl crate::common::Read<Apben1> for Apben1T {}
unsafe impl crate::common::Write<Apben1> for Apben1T {}
impl Apben1 {
    #[doc = "desc KEY"]
    #[inline(always)]
    pub fn key(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Apben1, common::W> {
        crate::common::RegisterField::<16, 0xffff, 1, 0, u16, u16, Apben1, common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "desc GTIM1"]
    #[inline(always)]
    pub fn gtim1(self) -> crate::common::RegisterFieldBool<6, 1, 0, Apben1, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Apben1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIM"]
    #[inline(always)]
    pub fn atim(self) -> crate::common::RegisterFieldBool<5, 1, 0, Apben1, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Apben1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UART2"]
    #[inline(always)]
    pub fn uart2(self) -> crate::common::RegisterFieldBool<4, 1, 0, Apben1, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Apben1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UART1"]
    #[inline(always)]
    pub fn uart1(self) -> crate::common::RegisterFieldBool<3, 1, 0, Apben1, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Apben1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SPI1"]
    #[inline(always)]
    pub fn spi1(self) -> crate::common::RegisterFieldBool<2, 1, 0, Apben1, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Apben1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc VC"]
    #[inline(always)]
    pub fn vc(self) -> crate::common::RegisterFieldBool<1, 1, 0, Apben1, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Apben1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ADC"]
    #[inline(always)]
    pub fn adc(self) -> crate::common::RegisterFieldBool<0, 1, 0, Apben1, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Apben1, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Apben1> for Apben1T {
    #[inline(always)]
    fn reset_value(&self) -> Apben1 {
        Apben1::new(0)
    }
}

#[doc = "AHB Reset Control Reg"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ahbrst {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Ahbrst {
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
pub struct AhbrstT;
unsafe impl crate::common::AsPtr for AhbrstT {}
impl crate::common::Reg<Ahbrst> for AhbrstT {}

unsafe impl crate::common::Read<Ahbrst> for AhbrstT {}
unsafe impl crate::common::Write<Ahbrst> for AhbrstT {}
impl Ahbrst {
    #[doc = "desc GPIOB"]
    #[inline(always)]
    pub fn gpiob(self) -> crate::common::RegisterFieldBool<5, 1, 0, Ahbrst, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Ahbrst, common::RW>::from_register(self, 0)
    }

    #[doc = "desc GPIOA"]
    #[inline(always)]
    pub fn gpioa(self) -> crate::common::RegisterFieldBool<4, 1, 0, Ahbrst, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Ahbrst, common::RW>::from_register(self, 0)
    }

    #[doc = "desc CRC"]
    #[inline(always)]
    pub fn crc(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ahbrst, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ahbrst, common::RW>::from_register(self, 0)
    }

    #[doc = "desc FLASH"]
    #[inline(always)]
    pub fn flash(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ahbrst, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ahbrst, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Ahbrst> for AhbrstT {
    #[inline(always)]
    fn reset_value(&self) -> Ahbrst {
        Ahbrst::new(0)
    }
}

#[doc = "APB Reset Control Reg2"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Apbrst2 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Apbrst2 {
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
pub struct Apbrst2T;
unsafe impl crate::common::AsPtr for Apbrst2T {}
impl crate::common::Reg<Apbrst2> for Apbrst2T {}

unsafe impl crate::common::Read<Apbrst2> for Apbrst2T {}
unsafe impl crate::common::Write<Apbrst2> for Apbrst2T {}
impl Apbrst2 {
    #[doc = "desc LPTIM"]
    #[inline(always)]
    pub fn lptim(self) -> crate::common::RegisterFieldBool<7, 1, 0, Apbrst2, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Apbrst2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc I2C1"]
    #[inline(always)]
    pub fn i2c1(self) -> crate::common::RegisterFieldBool<6, 1, 0, Apbrst2, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Apbrst2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IWDT"]
    #[inline(always)]
    pub fn iwdt(self) -> crate::common::RegisterFieldBool<4, 1, 0, Apbrst2, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Apbrst2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BTIM123"]
    #[inline(always)]
    pub fn btim123(self) -> crate::common::RegisterFieldBool<2, 1, 0, Apbrst2, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Apbrst2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RTC"]
    #[inline(always)]
    pub fn rtc(self) -> crate::common::RegisterFieldBool<1, 1, 0, Apbrst2, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Apbrst2, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Apbrst2> for Apbrst2T {
    #[inline(always)]
    fn reset_value(&self) -> Apbrst2 {
        Apbrst2::new(0)
    }
}

#[doc = "APB Reset Control Reg1"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Apbrst1 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Apbrst1 {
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
pub struct Apbrst1T;
unsafe impl crate::common::AsPtr for Apbrst1T {}
impl crate::common::Reg<Apbrst1> for Apbrst1T {}

unsafe impl crate::common::Read<Apbrst1> for Apbrst1T {}
unsafe impl crate::common::Write<Apbrst1> for Apbrst1T {}
impl Apbrst1 {
    #[doc = "desc GTIM1"]
    #[inline(always)]
    pub fn gtim1(self) -> crate::common::RegisterFieldBool<6, 1, 0, Apbrst1, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Apbrst1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ATIM"]
    #[inline(always)]
    pub fn atim(self) -> crate::common::RegisterFieldBool<5, 1, 0, Apbrst1, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Apbrst1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UART2"]
    #[inline(always)]
    pub fn uart2(self) -> crate::common::RegisterFieldBool<4, 1, 0, Apbrst1, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Apbrst1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc UART1"]
    #[inline(always)]
    pub fn uart1(self) -> crate::common::RegisterFieldBool<3, 1, 0, Apbrst1, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Apbrst1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SPI1"]
    #[inline(always)]
    pub fn spi1(self) -> crate::common::RegisterFieldBool<2, 1, 0, Apbrst1, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Apbrst1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc VC"]
    #[inline(always)]
    pub fn vc(self) -> crate::common::RegisterFieldBool<1, 1, 0, Apbrst1, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Apbrst1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ADC"]
    #[inline(always)]
    pub fn adc(self) -> crate::common::RegisterFieldBool<0, 1, 0, Apbrst1, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Apbrst1, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Apbrst1> for Apbrst1T {
    #[inline(always)]
    fn reset_value(&self) -> Apbrst1 {
        Apbrst1::new(0)
    }
}

#[doc = "Reset Status Reg"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Resetflag {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Resetflag {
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
pub struct ResetflagT;
unsafe impl crate::common::AsPtr for ResetflagT {}
impl crate::common::Reg<Resetflag> for ResetflagT {}

unsafe impl crate::common::Read<Resetflag> for ResetflagT {}
unsafe impl crate::common::Write<Resetflag> for ResetflagT {}
impl Resetflag {
    #[doc = "desc SYSRESETREQ"]
    #[inline(always)]
    pub fn sysresetreq(self) -> crate::common::RegisterFieldBool<9, 1, 0, Resetflag, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Resetflag, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LOCKUP"]
    #[inline(always)]
    pub fn lockup(self) -> crate::common::RegisterFieldBool<8, 1, 0, Resetflag, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Resetflag, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RSTB"]
    #[inline(always)]
    pub fn rstb(self) -> crate::common::RegisterFieldBool<6, 1, 0, Resetflag, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Resetflag, common::RW>::from_register(self, 0)
    }

    #[doc = "desc IWDT"]
    #[inline(always)]
    pub fn iwdt(self) -> crate::common::RegisterFieldBool<4, 1, 0, Resetflag, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Resetflag, common::RW>::from_register(self, 0)
    }

    #[doc = "desc LVD"]
    #[inline(always)]
    pub fn lvd(self) -> crate::common::RegisterFieldBool<3, 1, 0, Resetflag, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Resetflag, common::RW>::from_register(self, 0)
    }

    #[doc = "desc POR"]
    #[inline(always)]
    pub fn por(self) -> crate::common::RegisterFieldBool<0, 1, 0, Resetflag, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Resetflag, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Resetflag> for ResetflagT {
    #[inline(always)]
    fn reset_value(&self) -> Resetflag {
        Resetflag::new(0)
    }
}

#[doc = "Master Clock Output Control Reg"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mco {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Mco {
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
pub struct McoT;
unsafe impl crate::common::AsPtr for McoT {}
impl crate::common::Reg<Mco> for McoT {}

unsafe impl crate::common::Read<Mco> for McoT {}
unsafe impl crate::common::Write<Mco> for McoT {}
impl Mco {
    #[doc = "desc DIV"]
    #[inline(always)]
    pub fn div(self) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Mco, common::RW> {
        crate::common::RegisterField::<4, 0x7, 1, 0, u8, u8, Mco, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SOURCE"]
    #[inline(always)]
    pub fn source(self) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Mco, common::RW> {
        crate::common::RegisterField::<0, 0xf, 1, 0, u8, u8, Mco, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Mco> for McoT {
    #[inline(always)]
    fn reset_value(&self) -> Mco {
        Mco::new(0)
    }
}
