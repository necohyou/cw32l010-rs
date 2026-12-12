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
#[doc = r"desc GPIOA"]
unsafe impl ::core::marker::Send for super::Gpio {}
unsafe impl ::core::marker::Sync for super::Gpio {}
impl super::Gpio {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "desc DIR"]
    #[inline(always)]
    pub fn dir(&self) -> &'static self::DirT {
        unsafe { self::DirT::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "desc OPENDRAIN"]
    #[inline(always)]
    pub fn opendrain(&self) -> &'static self::OpendrainT {
        unsafe { self::OpendrainT::from_ptr(self._svd2pac_as_ptr().add(4usize)) }
    }

    #[doc = "desc PUR"]
    #[inline(always)]
    pub fn pur(&self) -> &'static self::PurT {
        unsafe { self::PurT::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }

    #[doc = "desc AFRH"]
    #[inline(always)]
    pub fn afrh(&self) -> &'static self::AfrhT {
        unsafe { self::AfrhT::from_ptr(self._svd2pac_as_ptr().add(20usize)) }
    }

    #[doc = "desc AFRL"]
    #[inline(always)]
    pub fn afrl(&self) -> &'static self::AfrlT {
        unsafe { self::AfrlT::from_ptr(self._svd2pac_as_ptr().add(24usize)) }
    }

    #[doc = "desc ANALOG"]
    #[inline(always)]
    pub fn analog(&self) -> &'static self::AnalogT {
        unsafe { self::AnalogT::from_ptr(self._svd2pac_as_ptr().add(28usize)) }
    }

    #[doc = "Interrupt enable register"]
    #[inline(always)]
    pub fn riseie(&self) -> &'static self::RiseieT {
        unsafe { self::RiseieT::from_ptr(self._svd2pac_as_ptr().add(36usize)) }
    }

    #[doc = "Interrupt enable register"]
    #[inline(always)]
    pub fn fallie(&self) -> &'static self::FallieT {
        unsafe { self::FallieT::from_ptr(self._svd2pac_as_ptr().add(40usize)) }
    }

    #[doc = "Interrupt status register"]
    #[inline(always)]
    pub fn isr(&self) -> &'static self::IsrT {
        unsafe { self::IsrT::from_ptr(self._svd2pac_as_ptr().add(52usize)) }
    }

    #[doc = "Interrupt flag clear register"]
    #[inline(always)]
    pub fn icr(&self) -> &'static self::IcrT {
        unsafe { self::IcrT::from_ptr(self._svd2pac_as_ptr().add(56usize)) }
    }

    #[doc = "desc FILTER"]
    #[inline(always)]
    pub fn filter(&self) -> &'static self::FilterT {
        unsafe { self::FilterT::from_ptr(self._svd2pac_as_ptr().add(64usize)) }
    }

    #[doc = "desc IDR"]
    #[inline(always)]
    pub fn idr(&self) -> &'static self::IdrT {
        unsafe { self::IdrT::from_ptr(self._svd2pac_as_ptr().add(80usize)) }
    }

    #[doc = "desc ODR"]
    #[inline(always)]
    pub fn odr(&self) -> &'static self::OdrT {
        unsafe { self::OdrT::from_ptr(self._svd2pac_as_ptr().add(84usize)) }
    }

    #[doc = "desc BRR"]
    #[inline(always)]
    pub fn brr(&self) -> &'static self::BrrT {
        unsafe { self::BrrT::from_ptr(self._svd2pac_as_ptr().add(88usize)) }
    }

    #[doc = "desc BSRR"]
    #[inline(always)]
    pub fn bsrr(&self) -> &'static self::BsrrT {
        unsafe { self::BsrrT::from_ptr(self._svd2pac_as_ptr().add(92usize)) }
    }

    #[doc = "desc TOG"]
    #[inline(always)]
    pub fn tog(&self) -> &'static self::TogT {
        unsafe { self::TogT::from_ptr(self._svd2pac_as_ptr().add(96usize)) }
    }
}

#[doc = "desc DIR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dir {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Dir {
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
pub struct DirT;
unsafe impl crate::common::AsPtr for DirT {}
impl crate::common::Reg<Dir> for DirT {}

unsafe impl crate::common::Read<Dir> for DirT {}
unsafe impl crate::common::Write<Dir> for DirT {}
impl Dir {
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Dir, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Dir, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Dir, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Dir, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Dir, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Dir, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Dir, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Dir, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Dir, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Dir, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Dir, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Dir, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Dir, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Dir, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Dir, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Dir, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Dir, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Dir, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Dir> for DirT {
    #[inline(always)]
    fn reset_value(&self) -> Dir {
        Dir::new(0)
    }
}

#[doc = "desc OPENDRAIN"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Opendrain {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Opendrain {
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
pub struct OpendrainT;
unsafe impl crate::common::AsPtr for OpendrainT {}
impl crate::common::Reg<Opendrain> for OpendrainT {}

unsafe impl crate::common::Read<Opendrain> for OpendrainT {}
unsafe impl crate::common::Write<Opendrain> for OpendrainT {}
impl Opendrain {
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Opendrain, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Opendrain, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Opendrain, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Opendrain, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Opendrain, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Opendrain, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Opendrain, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Opendrain, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Opendrain, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Opendrain, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Opendrain, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Opendrain, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Opendrain, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Opendrain, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Opendrain, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Opendrain, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Opendrain, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Opendrain, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Opendrain> for OpendrainT {
    #[inline(always)]
    fn reset_value(&self) -> Opendrain {
        Opendrain::new(0)
    }
}

#[doc = "desc PUR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pur {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Pur {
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
pub struct PurT;
unsafe impl crate::common::AsPtr for PurT {}
impl crate::common::Reg<Pur> for PurT {}

unsafe impl crate::common::Read<Pur> for PurT {}
unsafe impl crate::common::Write<Pur> for PurT {}
impl Pur {
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Pur, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Pur, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Pur, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Pur, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Pur, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Pur, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Pur, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Pur, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Pur, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Pur, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Pur, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Pur, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Pur, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Pur, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Pur, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Pur, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Pur, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Pur, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Pur> for PurT {
    #[inline(always)]
    fn reset_value(&self) -> Pur {
        Pur::new(0)
    }
}

#[doc = "desc AFRH"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Afrh {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Afrh {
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
pub struct AfrhT;
unsafe impl crate::common::AsPtr for AfrhT {}
impl crate::common::Reg<Afrh> for AfrhT {}

unsafe impl crate::common::Read<Afrh> for AfrhT {}
unsafe impl crate::common::Write<Afrh> for AfrhT {}
impl Afrh {
    #[doc = "desc AFR8"]
    #[inline(always)]
    pub fn afr8(self) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Afrh, common::RW> {
        crate::common::RegisterField::<0, 0x7, 1, 0, u8, u8, Afrh, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Afrh> for AfrhT {
    #[inline(always)]
    fn reset_value(&self) -> Afrh {
        Afrh::new(0)
    }
}

#[doc = "desc AFRL"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Afrl {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Afrl {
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
pub struct AfrlT;
unsafe impl crate::common::AsPtr for AfrlT {}
impl crate::common::Reg<Afrl> for AfrlT {}

unsafe impl crate::common::Read<Afrl> for AfrlT {}
unsafe impl crate::common::Write<Afrl> for AfrlT {}
impl Afrl {
    #[doc = "desc AFR7"]
    #[inline(always)]
    pub fn afr7(self) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, Afrl, common::RW> {
        crate::common::RegisterField::<28, 0x7, 1, 0, u8, u8, Afrl, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc AFR6"]
    #[inline(always)]
    pub fn afr6(self) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, Afrl, common::RW> {
        crate::common::RegisterField::<24, 0x7, 1, 0, u8, u8, Afrl, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc AFR5"]
    #[inline(always)]
    pub fn afr5(self) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, Afrl, common::RW> {
        crate::common::RegisterField::<20, 0x7, 1, 0, u8, u8, Afrl, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc AFR4"]
    #[inline(always)]
    pub fn afr4(self) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, Afrl, common::RW> {
        crate::common::RegisterField::<16, 0x7, 1, 0, u8, u8, Afrl, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc AFR3"]
    #[inline(always)]
    pub fn afr3(self) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, Afrl, common::RW> {
        crate::common::RegisterField::<12, 0x7, 1, 0, u8, u8, Afrl, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc AFR2"]
    #[inline(always)]
    pub fn afr2(self) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Afrl, common::RW> {
        crate::common::RegisterField::<8, 0x7, 1, 0, u8, u8, Afrl, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc AFR1"]
    #[inline(always)]
    pub fn afr1(self) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Afrl, common::RW> {
        crate::common::RegisterField::<4, 0x7, 1, 0, u8, u8, Afrl, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc AFR0"]
    #[inline(always)]
    pub fn afr0(self) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Afrl, common::RW> {
        crate::common::RegisterField::<0, 0x7, 1, 0, u8, u8, Afrl, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Afrl> for AfrlT {
    #[inline(always)]
    fn reset_value(&self) -> Afrl {
        Afrl::new(0)
    }
}

#[doc = "desc ANALOG"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Analog {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Analog {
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
pub struct AnalogT;
unsafe impl crate::common::AsPtr for AnalogT {}
impl crate::common::Reg<Analog> for AnalogT {}

unsafe impl crate::common::Read<Analog> for AnalogT {}
unsafe impl crate::common::Write<Analog> for AnalogT {}
impl Analog {
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Analog, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Analog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Analog, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Analog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Analog, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Analog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Analog, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Analog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Analog, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Analog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Analog, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Analog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Analog, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Analog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Analog, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Analog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Analog, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Analog, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Analog> for AnalogT {
    #[inline(always)]
    fn reset_value(&self) -> Analog {
        Analog::new(0)
    }
}

#[doc = "Interrupt enable register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Riseie {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Riseie {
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
pub struct RiseieT;
unsafe impl crate::common::AsPtr for RiseieT {}
impl crate::common::Reg<Riseie> for RiseieT {}

unsafe impl crate::common::Read<Riseie> for RiseieT {}
unsafe impl crate::common::Write<Riseie> for RiseieT {}
impl Riseie {
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Riseie, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Riseie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Riseie, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Riseie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Riseie, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Riseie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Riseie, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Riseie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Riseie, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Riseie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Riseie, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Riseie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Riseie, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Riseie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Riseie, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Riseie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Riseie, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Riseie, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Riseie> for RiseieT {
    #[inline(always)]
    fn reset_value(&self) -> Riseie {
        Riseie::new(0)
    }
}

#[doc = "Interrupt enable register"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fallie {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Fallie {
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
pub struct FallieT;
unsafe impl crate::common::AsPtr for FallieT {}
impl crate::common::Reg<Fallie> for FallieT {}

unsafe impl crate::common::Read<Fallie> for FallieT {}
unsafe impl crate::common::Write<Fallie> for FallieT {}
impl Fallie {
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Fallie, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Fallie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Fallie, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Fallie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Fallie, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Fallie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Fallie, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Fallie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Fallie, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Fallie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Fallie, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Fallie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Fallie, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Fallie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Fallie, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Fallie, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Fallie, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Fallie, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Fallie> for FallieT {
    #[inline(always)]
    fn reset_value(&self) -> Fallie {
        Fallie::new(0)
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
unsafe impl crate::common::Write<Isr> for IsrT {}
impl Isr {
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Isr, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Isr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Isr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Isr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Isr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Isr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Isr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Isr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Isr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Isr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Isr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Isr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Isr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Isr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Isr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Isr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Isr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Isr, common::RW>::from_register(self, 0)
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
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Icr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Icr> for IcrT {
    #[inline(always)]
    fn reset_value(&self) -> Icr {
        Icr::new(0)
    }
}

#[doc = "desc FILTER"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Filter {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Filter {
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
pub struct FilterT;
unsafe impl crate::common::AsPtr for FilterT {}
impl crate::common::Reg<Filter> for FilterT {}

unsafe impl crate::common::Read<Filter> for FilterT {}
unsafe impl crate::common::Write<Filter> for FilterT {}
impl Filter {
    #[doc = "desc FLTCLK"]
    #[inline(always)]
    pub fn fltclk(self) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, Filter, common::RW> {
        crate::common::RegisterField::<16, 0x7, 1, 0, u8, u8, Filter, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Filter, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Filter, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Filter, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Filter, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Filter, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Filter, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Filter, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Filter, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Filter, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Filter, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Filter, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Filter, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Filter, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Filter, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Filter, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Filter, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Filter, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Filter, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Filter> for FilterT {
    #[inline(always)]
    fn reset_value(&self) -> Filter {
        Filter::new(0)
    }
}

#[doc = "desc IDR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Idr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Idr {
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
pub struct IdrT;
unsafe impl crate::common::AsPtr for IdrT {}
impl crate::common::Reg<Idr> for IdrT {}

unsafe impl crate::common::Read<Idr> for IdrT {}
unsafe impl crate::common::Write<Idr> for IdrT {}
impl Idr {
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Idr, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Idr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Idr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Idr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Idr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Idr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Idr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Idr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Idr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Idr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Idr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Idr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Idr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Idr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Idr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Idr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Idr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Idr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Idr> for IdrT {
    #[inline(always)]
    fn reset_value(&self) -> Idr {
        Idr::new(0)
    }
}

#[doc = "desc ODR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Odr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Odr {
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
pub struct OdrT;
unsafe impl crate::common::AsPtr for OdrT {}
impl crate::common::Reg<Odr> for OdrT {}

unsafe impl crate::common::Read<Odr> for OdrT {}
unsafe impl crate::common::Write<Odr> for OdrT {}
impl Odr {
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Odr, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Odr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Odr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Odr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Odr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Odr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Odr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Odr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Odr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Odr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Odr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Odr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Odr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Odr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Odr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Odr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Odr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Odr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Odr> for OdrT {
    #[inline(always)]
    fn reset_value(&self) -> Odr {
        Odr::new(0)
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
    #[doc = "desc BRR8"]
    #[inline(always)]
    pub fn brr8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Brr, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Brr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR7"]
    #[inline(always)]
    pub fn brr7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Brr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Brr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR6"]
    #[inline(always)]
    pub fn brr6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Brr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Brr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR5"]
    #[inline(always)]
    pub fn brr5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Brr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Brr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR4"]
    #[inline(always)]
    pub fn brr4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Brr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Brr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR3"]
    #[inline(always)]
    pub fn brr3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Brr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Brr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR2"]
    #[inline(always)]
    pub fn brr2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Brr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Brr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR1"]
    #[inline(always)]
    pub fn brr1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Brr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Brr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR0"]
    #[inline(always)]
    pub fn brr0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Brr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Brr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Brr> for BrrT {
    #[inline(always)]
    fn reset_value(&self) -> Brr {
        Brr::new(0)
    }
}

#[doc = "desc BSRR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Bsrr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Bsrr {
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
pub struct BsrrT;
unsafe impl crate::common::AsPtr for BsrrT {}
impl crate::common::Reg<Bsrr> for BsrrT {}

unsafe impl crate::common::Read<Bsrr> for BsrrT {}
unsafe impl crate::common::Write<Bsrr> for BsrrT {}
impl Bsrr {
    #[doc = "desc BRR8"]
    #[inline(always)]
    pub fn brr8(self) -> crate::common::RegisterFieldBool<24, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR7"]
    #[inline(always)]
    pub fn brr7(self) -> crate::common::RegisterFieldBool<23, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<23, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR6"]
    #[inline(always)]
    pub fn brr6(self) -> crate::common::RegisterFieldBool<22, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<22, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR5"]
    #[inline(always)]
    pub fn brr5(self) -> crate::common::RegisterFieldBool<21, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<21, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR4"]
    #[inline(always)]
    pub fn brr4(self) -> crate::common::RegisterFieldBool<20, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR3"]
    #[inline(always)]
    pub fn brr3(self) -> crate::common::RegisterFieldBool<19, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<19, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR2"]
    #[inline(always)]
    pub fn brr2(self) -> crate::common::RegisterFieldBool<18, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<18, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR1"]
    #[inline(always)]
    pub fn brr1(self) -> crate::common::RegisterFieldBool<17, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BRR0"]
    #[inline(always)]
    pub fn brr0(self) -> crate::common::RegisterFieldBool<16, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BSS8"]
    #[inline(always)]
    pub fn bss8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BSS7"]
    #[inline(always)]
    pub fn bss7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BSS6"]
    #[inline(always)]
    pub fn bss6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BSS5"]
    #[inline(always)]
    pub fn bss5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BSS4"]
    #[inline(always)]
    pub fn bss4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BSS3"]
    #[inline(always)]
    pub fn bss3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BSS2"]
    #[inline(always)]
    pub fn bss2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BSS1"]
    #[inline(always)]
    pub fn bss1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc BSS0"]
    #[inline(always)]
    pub fn bss0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Bsrr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Bsrr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Bsrr> for BsrrT {
    #[inline(always)]
    fn reset_value(&self) -> Bsrr {
        Bsrr::new(0)
    }
}

#[doc = "desc TOG"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tog {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Tog {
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
pub struct TogT;
unsafe impl crate::common::AsPtr for TogT {}
impl crate::common::Reg<Tog> for TogT {}

unsafe impl crate::common::Read<Tog> for TogT {}
unsafe impl crate::common::Write<Tog> for TogT {}
impl Tog {
    #[doc = "desc PIN8"]
    #[inline(always)]
    pub fn pin8(self) -> crate::common::RegisterFieldBool<8, 1, 0, Tog, common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Tog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN7"]
    #[inline(always)]
    pub fn pin7(self) -> crate::common::RegisterFieldBool<7, 1, 0, Tog, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Tog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN6"]
    #[inline(always)]
    pub fn pin6(self) -> crate::common::RegisterFieldBool<6, 1, 0, Tog, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Tog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN5"]
    #[inline(always)]
    pub fn pin5(self) -> crate::common::RegisterFieldBool<5, 1, 0, Tog, common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Tog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN4"]
    #[inline(always)]
    pub fn pin4(self) -> crate::common::RegisterFieldBool<4, 1, 0, Tog, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Tog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN3"]
    #[inline(always)]
    pub fn pin3(self) -> crate::common::RegisterFieldBool<3, 1, 0, Tog, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Tog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN2"]
    #[inline(always)]
    pub fn pin2(self) -> crate::common::RegisterFieldBool<2, 1, 0, Tog, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Tog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN1"]
    #[inline(always)]
    pub fn pin1(self) -> crate::common::RegisterFieldBool<1, 1, 0, Tog, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Tog, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PIN0"]
    #[inline(always)]
    pub fn pin0(self) -> crate::common::RegisterFieldBool<0, 1, 0, Tog, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Tog, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Tog> for TogT {
    #[inline(always)]
    fn reset_value(&self) -> Tog {
        Tog::new(0)
    }
}
