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
#[doc = r"desc RTC"]
unsafe impl ::core::marker::Send for super::Rtc {}
unsafe impl ::core::marker::Sync for super::Rtc {}
impl super::Rtc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "desc KEY"]
    #[inline(always)]
    pub fn key(&self) -> &'static self::KeyT {
        unsafe { self::KeyT::from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "desc CR0"]
    #[inline(always)]
    pub fn cr0(&self) -> &'static self::Cr0T {
        unsafe { self::Cr0T::from_ptr(self._svd2pac_as_ptr().add(4usize)) }
    }

    #[doc = "desc CR1"]
    #[inline(always)]
    pub fn cr1(&self) -> &'static self::Cr1T {
        unsafe { self::Cr1T::from_ptr(self._svd2pac_as_ptr().add(8usize)) }
    }

    #[doc = "desc CR2"]
    #[inline(always)]
    pub fn cr2(&self) -> &'static self::Cr2T {
        unsafe { self::Cr2T::from_ptr(self._svd2pac_as_ptr().add(12usize)) }
    }

    #[doc = "desc PSC"]
    #[inline(always)]
    pub fn psc(&self) -> &'static self::PscT {
        unsafe { self::PscT::from_ptr(self._svd2pac_as_ptr().add(64usize)) }
    }

    #[doc = "desc DATE"]
    #[inline(always)]
    pub fn date(&self) -> &'static self::DateT {
        unsafe { self::DateT::from_ptr(self._svd2pac_as_ptr().add(20usize)) }
    }

    #[doc = "desc TIME"]
    #[inline(always)]
    pub fn time(&self) -> &'static self::TimeT {
        unsafe { self::TimeT::from_ptr(self._svd2pac_as_ptr().add(24usize)) }
    }

    #[doc = "desc SSCNT"]
    #[inline(always)]
    pub fn sscnt(&self) -> &'static self::SscntT {
        unsafe { self::SscntT::from_ptr(self._svd2pac_as_ptr().add(68usize)) }
    }

    #[doc = "desc ALARMA"]
    #[inline(always)]
    pub fn alarma(&self) -> &'static self::AlarmaT {
        unsafe { self::AlarmaT::from_ptr(self._svd2pac_as_ptr().add(28usize)) }
    }

    #[doc = "desc ALARMB"]
    #[inline(always)]
    pub fn alarmb(&self) -> &'static self::AlarmbT {
        unsafe { self::AlarmbT::from_ptr(self._svd2pac_as_ptr().add(32usize)) }
    }

    #[doc = "desc TAMPDATE"]
    #[inline(always)]
    pub fn tampdate(&self) -> &'static self::TampdateT {
        unsafe { self::TampdateT::from_ptr(self._svd2pac_as_ptr().add(36usize)) }
    }

    #[doc = "desc TAMPTIME"]
    #[inline(always)]
    pub fn tamptime(&self) -> &'static self::TamptimeT {
        unsafe { self::TamptimeT::from_ptr(self._svd2pac_as_ptr().add(40usize)) }
    }

    #[doc = "desc IER"]
    #[inline(always)]
    pub fn ier(&self) -> &'static self::IerT {
        unsafe { self::IerT::from_ptr(self._svd2pac_as_ptr().add(48usize)) }
    }

    #[doc = "desc ISR"]
    #[inline(always)]
    pub fn isr(&self) -> &'static self::IsrT {
        unsafe { self::IsrT::from_ptr(self._svd2pac_as_ptr().add(52usize)) }
    }

    #[doc = "desc ICR"]
    #[inline(always)]
    pub fn icr(&self) -> &'static self::IcrT {
        unsafe { self::IcrT::from_ptr(self._svd2pac_as_ptr().add(56usize)) }
    }

    #[doc = "desc AWTARR"]
    #[inline(always)]
    pub fn awtarr(&self) -> &'static self::AwtarrT {
        unsafe { self::AwtarrT::from_ptr(self._svd2pac_as_ptr().add(44usize)) }
    }

    #[doc = "desc AWTCNT"]
    #[inline(always)]
    pub fn awtcnt(&self) -> &'static self::AwtcntT {
        unsafe { self::AwtcntT::from_ptr(self._svd2pac_as_ptr().add(60usize)) }
    }

    #[doc = "desc COMPCFR1"]
    #[inline(always)]
    pub fn compcfr1(&self) -> &'static self::Compcfr1T {
        unsafe { self::Compcfr1T::from_ptr(self._svd2pac_as_ptr().add(16usize)) }
    }
}

#[doc = "desc KEY"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Key {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Key {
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
pub struct KeyT;
unsafe impl crate::common::AsPtr for KeyT {}
impl crate::common::Reg<Key> for KeyT {}

unsafe impl crate::common::Write<Key> for KeyT {}
impl Key {
    #[doc = "desc KEY"]
    #[inline(always)]
    pub fn key(self) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Key, common::W> {
        crate::common::RegisterField::<0, 0xff, 1, 0, u8, u8, Key, common::W>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Key> for KeyT {
    #[inline(always)]
    fn reset_value(&self) -> Key {
        Key::new(0)
    }
}

#[doc = "desc CR0"]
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
    #[doc = "desc START"]
    #[inline(always)]
    pub fn start(self) -> crate::common::RegisterFieldBool<7, 1, 0, Cr0, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Cr0, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RTC1HZ"]
    #[inline(always)]
    pub fn rtc1hz(self) -> crate::common::RegisterField<5, 0x3, 1, 0, u8, u8, Cr0, common::RW> {
        crate::common::RegisterField::<5, 0x3, 1, 0, u8, u8, Cr0, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc H24"]
    #[inline(always)]
    pub fn h24(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr0, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr0, common::RW>::from_register(self, 0)
    }

    #[doc = "desc INTERVAL"]
    #[inline(always)]
    pub fn interval(self) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Cr0, common::RW> {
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

#[doc = "desc CR1"]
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
    #[doc = "desc SOURCE"]
    #[inline(always)]
    pub fn source(self) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Cr1, common::RW> {
        crate::common::RegisterField::<8, 0x7, 1, 0, u8, u8, Cr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc WAIT"]
    #[inline(always)]
    pub fn wait(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr1, common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr1, common::R>::from_register(self, 0)
    }

    #[doc = "desc WINDOW"]
    #[inline(always)]
    pub fn window(self) -> crate::common::RegisterFieldBool<1, 1, 0, Cr1, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cr1, common::R>::from_register(self, 0)
    }

    #[doc = "desc ACCESS"]
    #[inline(always)]
    pub fn access(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cr1, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cr1, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Cr1> for Cr1T {
    #[inline(always)]
    fn reset_value(&self) -> Cr1 {
        Cr1::new(0)
    }
}

#[doc = "desc CR2"]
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
    #[doc = "desc ALARMBEN"]
    #[inline(always)]
    pub fn alarmben(self) -> crate::common::RegisterFieldBool<10, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ALARMAEN"]
    #[inline(always)]
    pub fn alarmaen(self) -> crate::common::RegisterFieldBool<9, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc AWTEN"]
    #[inline(always)]
    pub fn awten(self) -> crate::common::RegisterFieldBool<7, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TAMPEN"]
    #[inline(always)]
    pub fn tampen(self) -> crate::common::RegisterFieldBool<6, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc RTCOUT"]
    #[inline(always)]
    pub fn rtcout(self) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Cr2, common::RW> {
        crate::common::RegisterField::<4, 0x3, 1, 0, u8, u8, Cr2, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc TAMPEDGE"]
    #[inline(always)]
    pub fn tampedge(self) -> crate::common::RegisterFieldBool<3, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc AWTSRC"]
    #[inline(always)]
    pub fn awtsrc(self) -> crate::common::RegisterFieldBool<2, 1, 0, Cr2, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Cr2, common::RW>::from_register(self, 0)
    }

    #[doc = "desc AWTPRS"]
    #[inline(always)]
    pub fn awtprs(self) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Cr2, common::RW> {
        crate::common::RegisterField::<0, 0x3, 1, 0, u8, u8, Cr2, common::RW>::from_register(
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

#[doc = "desc PSC"]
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
    #[doc = "desc PSC1"]
    #[inline(always)]
    pub fn psc1(self) -> crate::common::RegisterField<20, 0xff, 1, 0, u8, u8, Psc, common::RW> {
        crate::common::RegisterField::<20, 0xff, 1, 0, u8, u8, Psc, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc PSC2"]
    #[inline(always)]
    pub fn psc2(self) -> crate::common::RegisterField<0, 0xfffff, 1, 0, u32, u32, Psc, common::RW> {
        crate::common::RegisterField::<0, 0xfffff, 1, 0, u32, u32, Psc, common::RW>::from_register(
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

#[doc = "desc DATE"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Date {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Date {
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
pub struct DateT;
unsafe impl crate::common::AsPtr for DateT {}
impl crate::common::Reg<Date> for DateT {}

unsafe impl crate::common::Read<Date> for DateT {}
unsafe impl crate::common::Write<Date> for DateT {}
impl Date {
    #[doc = "desc WEEK"]
    #[inline(always)]
    pub fn week(self) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, Date, common::RW> {
        crate::common::RegisterField::<24, 0x7, 1, 0, u8, u8, Date, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc YEAR"]
    #[inline(always)]
    pub fn year(self) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Date, common::RW> {
        crate::common::RegisterField::<16, 0xff, 1, 0, u8, u8, Date, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc MONTH"]
    #[inline(always)]
    pub fn month(self) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Date, common::RW> {
        crate::common::RegisterField::<8, 0xff, 1, 0, u8, u8, Date, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc DAY"]
    #[inline(always)]
    pub fn day(self) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Date, common::RW> {
        crate::common::RegisterField::<0, 0xff, 1, 0, u8, u8, Date, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Date> for DateT {
    #[inline(always)]
    fn reset_value(&self) -> Date {
        Date::new(0)
    }
}

#[doc = "desc TIME"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Time {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Time {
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
pub struct TimeT;
unsafe impl crate::common::AsPtr for TimeT {}
impl crate::common::Reg<Time> for TimeT {}

unsafe impl crate::common::Read<Time> for TimeT {}
unsafe impl crate::common::Write<Time> for TimeT {}
impl Time {
    #[doc = "desc HOUR"]
    #[inline(always)]
    pub fn hour(self) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, Time, common::RW> {
        crate::common::RegisterField::<16, 0x3f, 1, 0, u8, u8, Time, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc MINUTE"]
    #[inline(always)]
    pub fn minute(self) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Time, common::RW> {
        crate::common::RegisterField::<8, 0x7f, 1, 0, u8, u8, Time, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SECOND"]
    #[inline(always)]
    pub fn second(self) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Time, common::RW> {
        crate::common::RegisterField::<0, 0x7f, 1, 0, u8, u8, Time, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Time> for TimeT {
    #[inline(always)]
    fn reset_value(&self) -> Time {
        Time::new(0)
    }
}

#[doc = "desc SSCNT"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sscnt {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Sscnt {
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
pub struct SscntT;
unsafe impl crate::common::AsPtr for SscntT {}
impl crate::common::Reg<Sscnt> for SscntT {}

unsafe impl crate::common::Read<Sscnt> for SscntT {}
impl Sscnt {
    #[doc = "desc SSCNT1"]
    #[inline(always)]
    pub fn sscnt1(self) -> crate::common::RegisterFieldBool<20, 1, 0, Sscnt, common::R> {
        crate::common::RegisterFieldBool::<20, 1, 0, Sscnt, common::R>::from_register(self, 0)
    }

    #[doc = "desc SSCNT0"]
    #[inline(always)]
    pub fn sscnt0(
        self,
    ) -> crate::common::RegisterField<0, 0xfffff, 1, 0, u32, u32, Sscnt, common::R> {
        crate::common::RegisterField::<0, 0xfffff, 1, 0, u32, u32, Sscnt, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Sscnt> for SscntT {
    #[inline(always)]
    fn reset_value(&self) -> Sscnt {
        Sscnt::new(0)
    }
}

#[doc = "desc ALARMA"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Alarma {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Alarma {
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
pub struct AlarmaT;
unsafe impl crate::common::AsPtr for AlarmaT {}
impl crate::common::Reg<Alarma> for AlarmaT {}

unsafe impl crate::common::Read<Alarma> for AlarmaT {}
unsafe impl crate::common::Write<Alarma> for AlarmaT {}
impl Alarma {
    #[doc = "desc WEEKMASK"]
    #[inline(always)]
    pub fn weekmask(
        self,
    ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, Alarma, common::RW> {
        crate::common::RegisterField::<24, 0x7f, 1, 0, u8, u8, Alarma, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc HOUREN"]
    #[inline(always)]
    pub fn houren(self) -> crate::common::RegisterFieldBool<23, 1, 0, Alarma, common::RW> {
        crate::common::RegisterFieldBool::<23, 1, 0, Alarma, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HOUR"]
    #[inline(always)]
    pub fn hour(self) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, Alarma, common::RW> {
        crate::common::RegisterField::<16, 0x3f, 1, 0, u8, u8, Alarma, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc MINUTEEN"]
    #[inline(always)]
    pub fn minuteen(self) -> crate::common::RegisterFieldBool<15, 1, 0, Alarma, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Alarma, common::RW>::from_register(self, 0)
    }

    #[doc = "desc MINUTE"]
    #[inline(always)]
    pub fn minute(self) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Alarma, common::RW> {
        crate::common::RegisterField::<8, 0x7f, 1, 0, u8, u8, Alarma, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SECONDEN"]
    #[inline(always)]
    pub fn seconden(self) -> crate::common::RegisterFieldBool<7, 1, 0, Alarma, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Alarma, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SECOND"]
    #[inline(always)]
    pub fn second(self) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Alarma, common::RW> {
        crate::common::RegisterField::<0, 0x7f, 1, 0, u8, u8, Alarma, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Alarma> for AlarmaT {
    #[inline(always)]
    fn reset_value(&self) -> Alarma {
        Alarma::new(0)
    }
}

#[doc = "desc ALARMB"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Alarmb {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Alarmb {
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
pub struct AlarmbT;
unsafe impl crate::common::AsPtr for AlarmbT {}
impl crate::common::Reg<Alarmb> for AlarmbT {}

unsafe impl crate::common::Read<Alarmb> for AlarmbT {}
unsafe impl crate::common::Write<Alarmb> for AlarmbT {}
impl Alarmb {
    #[doc = "desc WEEKMASK"]
    #[inline(always)]
    pub fn weekmask(
        self,
    ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, Alarmb, common::RW> {
        crate::common::RegisterField::<24, 0x7f, 1, 0, u8, u8, Alarmb, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc HOUREN"]
    #[inline(always)]
    pub fn houren(self) -> crate::common::RegisterFieldBool<23, 1, 0, Alarmb, common::RW> {
        crate::common::RegisterFieldBool::<23, 1, 0, Alarmb, common::RW>::from_register(self, 0)
    }

    #[doc = "desc HOUR"]
    #[inline(always)]
    pub fn hour(self) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, Alarmb, common::RW> {
        crate::common::RegisterField::<16, 0x3f, 1, 0, u8, u8, Alarmb, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc MINUTEEN"]
    #[inline(always)]
    pub fn minuteen(self) -> crate::common::RegisterFieldBool<15, 1, 0, Alarmb, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Alarmb, common::RW>::from_register(self, 0)
    }

    #[doc = "desc MINUTE"]
    #[inline(always)]
    pub fn minute(self) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Alarmb, common::RW> {
        crate::common::RegisterField::<8, 0x7f, 1, 0, u8, u8, Alarmb, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SECONDEN"]
    #[inline(always)]
    pub fn seconden(self) -> crate::common::RegisterFieldBool<7, 1, 0, Alarmb, common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Alarmb, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SECOND"]
    #[inline(always)]
    pub fn second(self) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Alarmb, common::RW> {
        crate::common::RegisterField::<0, 0x7f, 1, 0, u8, u8, Alarmb, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Alarmb> for AlarmbT {
    #[inline(always)]
    fn reset_value(&self) -> Alarmb {
        Alarmb::new(0)
    }
}

#[doc = "desc TAMPDATE"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tampdate {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Tampdate {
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
pub struct TampdateT;
unsafe impl crate::common::AsPtr for TampdateT {}
impl crate::common::Reg<Tampdate> for TampdateT {}

unsafe impl crate::common::Read<Tampdate> for TampdateT {}
impl Tampdate {
    #[doc = "desc WEEK"]
    #[inline(always)]
    pub fn week(self) -> crate::common::RegisterField<13, 0x7, 1, 0, u8, u8, Tampdate, common::R> {
        crate::common::RegisterField::<13, 0x7, 1, 0, u8, u8, Tampdate, common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "desc MONTH"]
    #[inline(always)]
    pub fn month(self) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, Tampdate, common::R> {
        crate::common::RegisterField::<8, 0x1f, 1, 0, u8, u8, Tampdate, common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "desc DAY"]
    #[inline(always)]
    pub fn day(self) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Tampdate, common::R> {
        crate::common::RegisterField::<0, 0x3f, 1, 0, u8, u8, Tampdate, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Tampdate> for TampdateT {
    #[inline(always)]
    fn reset_value(&self) -> Tampdate {
        Tampdate::new(0)
    }
}

#[doc = "desc TAMPTIME"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tamptime {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Tamptime {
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
pub struct TamptimeT;
unsafe impl crate::common::AsPtr for TamptimeT {}
impl crate::common::Reg<Tamptime> for TamptimeT {}

unsafe impl crate::common::Read<Tamptime> for TamptimeT {}
impl Tamptime {
    #[doc = "desc HOUR"]
    #[inline(always)]
    pub fn hour(self) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, Tamptime, common::R> {
        crate::common::RegisterField::<16, 0x3f, 1, 0, u8, u8, Tamptime, common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "desc MINUTE"]
    #[inline(always)]
    pub fn minute(
        self,
    ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Tamptime, common::R> {
        crate::common::RegisterField::<8, 0x7f, 1, 0, u8, u8, Tamptime, common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "desc SECOND"]
    #[inline(always)]
    pub fn second(
        self,
    ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Tamptime, common::R> {
        crate::common::RegisterField::<0, 0x7f, 1, 0, u8, u8, Tamptime, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Tamptime> for TamptimeT {
    #[inline(always)]
    fn reset_value(&self) -> Tamptime {
        Tamptime::new(0)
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
    #[doc = "desc INTERVAL"]
    #[inline(always)]
    pub fn interval(self) -> crate::common::RegisterFieldBool<6, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TAMPOV"]
    #[inline(always)]
    pub fn tampov(self) -> crate::common::RegisterFieldBool<4, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TAMP"]
    #[inline(always)]
    pub fn tamp(self) -> crate::common::RegisterFieldBool<3, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc AWTIMER"]
    #[inline(always)]
    pub fn awtimer(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ALARMB"]
    #[inline(always)]
    pub fn alarmb(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ier, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ier, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ALARMA"]
    #[inline(always)]
    pub fn alarma(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ier, common::RW> {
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
    #[doc = "desc INTERVAL"]
    #[inline(always)]
    pub fn interval(self) -> crate::common::RegisterFieldBool<6, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc TAMPOV"]
    #[inline(always)]
    pub fn tampov(self) -> crate::common::RegisterFieldBool<4, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc TAMP"]
    #[inline(always)]
    pub fn tamp(self) -> crate::common::RegisterFieldBool<3, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc AWTIMER"]
    #[inline(always)]
    pub fn awtimer(self) -> crate::common::RegisterFieldBool<2, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc ALARMB"]
    #[inline(always)]
    pub fn alarmb(self) -> crate::common::RegisterFieldBool<1, 1, 0, Isr, common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Isr, common::R>::from_register(self, 0)
    }

    #[doc = "desc ALARMA"]
    #[inline(always)]
    pub fn alarma(self) -> crate::common::RegisterFieldBool<0, 1, 0, Isr, common::R> {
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
    #[doc = "desc INTERVAL"]
    #[inline(always)]
    pub fn interval(self) -> crate::common::RegisterFieldBool<6, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TAMPOV"]
    #[inline(always)]
    pub fn tampov(self) -> crate::common::RegisterFieldBool<4, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc TAMP"]
    #[inline(always)]
    pub fn tamp(self) -> crate::common::RegisterFieldBool<3, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc AWTIMER"]
    #[inline(always)]
    pub fn awtimer(self) -> crate::common::RegisterFieldBool<2, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ALARMB"]
    #[inline(always)]
    pub fn alarmb(self) -> crate::common::RegisterFieldBool<1, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Icr, common::RW>::from_register(self, 0)
    }

    #[doc = "desc ALARMA"]
    #[inline(always)]
    pub fn alarma(self) -> crate::common::RegisterFieldBool<0, 1, 0, Icr, common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Icr, common::RW>::from_register(self, 0)
    }
}
impl crate::common::ResetValue<Icr> for IcrT {
    #[inline(always)]
    fn reset_value(&self) -> Icr {
        Icr::new(0)
    }
}

#[doc = "desc AWTARR"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Awtarr {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Awtarr {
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
pub struct AwtarrT;
unsafe impl crate::common::AsPtr for AwtarrT {}
impl crate::common::Reg<Awtarr> for AwtarrT {}

unsafe impl crate::common::Read<Awtarr> for AwtarrT {}
unsafe impl crate::common::Write<Awtarr> for AwtarrT {}
impl Awtarr {
    #[doc = "desc ARR"]
    #[inline(always)]
    pub fn arr(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Awtarr, common::RW> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Awtarr, common::RW>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Awtarr> for AwtarrT {
    #[inline(always)]
    fn reset_value(&self) -> Awtarr {
        Awtarr::new(0)
    }
}

#[doc = "desc AWTCNT"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Awtcnt {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Awtcnt {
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
pub struct AwtcntT;
unsafe impl crate::common::AsPtr for AwtcntT {}
impl crate::common::Reg<Awtcnt> for AwtcntT {}

unsafe impl crate::common::Read<Awtcnt> for AwtcntT {}
impl Awtcnt {
    #[doc = "desc CNT"]
    #[inline(always)]
    pub fn cnt(self) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Awtcnt, common::R> {
        crate::common::RegisterField::<0, 0xffff, 1, 0, u16, u16, Awtcnt, common::R>::from_register(
            self, 0,
        )
    }
}
impl crate::common::ResetValue<Awtcnt> for AwtcntT {
    #[inline(always)]
    fn reset_value(&self) -> Awtcnt {
        Awtcnt::new(0)
    }
}

#[doc = "desc COMPCFR1"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Compcfr1 {
    pub(crate) data: u32,
    pub(crate) mask: u32,
}

impl crate::common::RegisterValue for Compcfr1 {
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
pub struct Compcfr1T;
unsafe impl crate::common::AsPtr for Compcfr1T {}
impl crate::common::Reg<Compcfr1> for Compcfr1T {}

unsafe impl crate::common::Read<Compcfr1> for Compcfr1T {}
unsafe impl crate::common::Write<Compcfr1> for Compcfr1T {}
impl Compcfr1 {
    #[doc = "desc EN"]
    #[inline(always)]
    pub fn en(self) -> crate::common::RegisterFieldBool<15, 1, 0, Compcfr1, common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Compcfr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc SIGN"]
    #[inline(always)]
    pub fn sign(self) -> crate::common::RegisterFieldBool<14, 1, 0, Compcfr1, common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, Compcfr1, common::RW>::from_register(self, 0)
    }

    #[doc = "desc PERIOD"]
    #[inline(always)]
    pub fn period(
        self,
    ) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, Compcfr1, common::RW> {
        crate::common::RegisterField::<12, 0x3, 1, 0, u8, u8, Compcfr1, common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "desc COMP"]
    #[inline(always)]
    pub fn comp(
        self,
    ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, Compcfr1, common::RW> {
        crate::common::RegisterField::<0,0xfff,1,0,u16,u16,Compcfr1,common::RW>::from_register(self,0)
    }
}
impl crate::common::ResetValue<Compcfr1> for Compcfr1T {
    #[inline(always)]
    fn reset_value(&self) -> Compcfr1 {
        Compcfr1::new(0)
    }
}
