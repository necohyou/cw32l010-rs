# svd2pac 生成 API 速查

## adc.rs
  REG cr               -> Cr
  REG start            -> Start
  REG sqrcfr           -> Sqrcfr
  REG awdtr            -> Awdtr
  REG awdcr            -> Awdcr
  REG sample           -> Sample
  REG trigger          -> Trigger
  REG ier              -> Ier
  REG isr              -> Isr
  REG icr              -> Icr
  REG result0          -> Result0
  REG result1          -> Result1
  REG result2          -> Result2
  REG result3          -> Result3
  REG result4          -> Result4
  REG result5          -> Result5
  REG result6          -> Result6
  REG result7          -> Result7
    Cr: ens(num), clk(num), cont(bool), tsen(bool), bgren(bool), en(bool)
    Start: start(bool)
    Sqrcfr: sqrch7(num), sqrch6(num), sqrch5(num), sqrch4(num), sqrch3(num), sqrch2(num), sqrch1(num), sqrch0(num)
    Awdtr: vth(num), vtl(num)
    Awdcr: in15(bool), in14(bool), in13(bool), in12(bool), in11(bool), in10(bool), in9(bool), in8(bool), in7(bool), in6(bool), in5(bool), in4(bool), in3(bool), in2(bool), in1(bool), in0(bool)
    Sample: sqrch7(num), sqrch6(num), sqrch5(num), sqrch4(num), sqrch3(num), sqrch2(num), sqrch1(num), sqrch0(num)
    Trigger: uart2(bool), uart1(bool), spi1(bool), btim3trgo(bool), btim2trgo(bool), btim1trgo(bool), gtim1cc4(bool), gtim1cc3(bool), gtim1cc2(bool), gtim1cc1(bool), gtim1trgo(bool), atimcc6(bool), atimcc5(bool), atimcc4(bool), atimcc3(bool), atimcc2(bool), atimcc1(bool), atimtrgo2(bool), atimtrgo(bool)
    Ier: awdh(bool), awdl(bool), eos(bool), eoc(bool)
    Isr: awdh(bool), awdl(bool), eos(bool), eoc(bool)
    Icr: awdh(bool), awdl(bool), eos(bool), eoc(bool)

## atim.rs
  REG cr1              -> Cr1
  REG cr2              -> Cr2
  REG smcr             -> Smcr
  REG ier              -> Ier
  REG isr              -> Isr
  REG egr              -> Egr
  REG ccmr1cap         -> Ccmr1Cap
  REG ccmr1cmp         -> Ccmr1Cmp
  REG ccmr2cap         -> Ccmr2Cap
  REG ccmr2cmp         -> Ccmr2Cmp
  REG ccmr3cap         -> Ccmr3Cap
  REG ccmr3cmp         -> Ccmr3Cmp
  REG ccer             -> Ccer
  REG cnt              -> Cnt
  REG psc              -> Psc
  REG arr              -> Arr
  REG rcr              -> Rcr
  REG ccr1             -> Ccr1
  REG ccr2             -> Ccr2
  REG ccr3             -> Ccr3
  REG ccr4             -> Ccr4
  REG ccr5             -> Ccr5
  REG ccr6             -> Ccr6
  REG bdtr             -> Bdtr
  REG dtr2             -> Dtr2
  REG ecr              -> Ecr
  REG tisel1           -> Tisel1
  REG tisel2           -> Tisel2
  REG af1              -> Af1
  REG af2              -> Af2
  REG icr              -> Icr
    Cr1: uifremap(bool), ckd(num), arpe(bool), cms(num), dir(bool), opm(bool), urs(bool), udis(bool), cen(bool)
    Cr2: mmsh(num), mms2(num), ois6n(bool), ois6(bool), ois5n(bool), ois5(bool), ois4n(bool), ois4(bool), ois3n(bool), ois3(bool), ois2n(bool), ois2(bool), ois1n(bool), ois1(bool), ti1s(bool), mms(num), ccus(bool), ccpc(bool)
    Smcr: smsps(bool), smspe(bool), tsh(num), smsh(bool), etp(bool), ece(bool), etps(num), etf(num), msm(bool), ts(num), occs(bool), sms(num)
    Ier: terrie(bool), ierrie(bool), dirie(bool), idxie(bool), cc6ie(bool), cc5ie(bool), bie(bool), tie(bool), comie(bool), cc4ie(bool), cc3ie(bool), cc2ie(bool), cc1ie(bool), uie(bool)
    Isr: terrf(bool), ierrf(bool), dirf(bool), idxf(bool), cc6of(bool), cc5of(bool), cc6if(bool), cc5if(bool), sbif(bool), cc4of(bool), cc3of(bool), cc2of(bool), cc1of(bool), b2if(bool), bif(bool), tif(bool), comif(bool), cc4if(bool), cc3if(bool), cc2if(bool), cc1if(bool), uif(bool)
    Egr: cc6g(bool), cc5g(bool), b2g(bool), bg(bool), tg(bool), comg(bool), cc4g(bool), cc3g(bool), cc2g(bool), cc1g(bool), ug(bool)
    Ccmr1Cap: ic2f(num), cc2s(num), ic1f(num), cc1s(num)
    Ccmr1Cmp: oc2mh(bool), oc1mh(bool), oc2ce(bool), oc2m(num), oc2pe(bool), oc2fe(bool), cc2s(num), oc1ce(bool), oc1m(num), oc1pe(bool), oc1fe(bool), cc1s(num)
    Ccmr2Cap: ic4f(num), cc4s(num), ic3f(num), cc3s(num)
    Ccmr2Cmp: oc4mh(bool), oc3mh(bool), oc4ce(bool), oc4m(num), oc4pe(bool), oc4fe(bool), cc4s(num), oc3ce(bool), oc3m(num), oc3pe(bool), oc3fe(bool), cc3s(num)
    Ccmr3Cap: ic6f(num), cc6s(num), ic5f(num), cc5s(num)
    Ccmr3Cmp: oc6mh(bool), oc5mh(bool), oc6ce(bool), oc6m(num), oc6pe(bool), oc6fe(bool), cc6s(num), oc5ce(bool), oc5m(num), oc5pe(bool), oc5fe(bool), cc5s(num)
    Ccer: cc6np(bool), cc6ne(bool), cc6p(bool), cc6e(bool), cc5np(bool), cc5ne(bool), cc5p(bool), cc5e(bool), cc4np(bool), cc4ne(bool), cc4p(bool), cc4e(bool), cc3np(bool), cc3ne(bool), cc3p(bool), cc3e(bool), cc2np(bool), cc2ne(bool), cc2p(bool), cc2e(bool), cc1np(bool), cc1ne(bool), cc1p(bool), cc1e(bool)
    Cnt: uifcpy(bool), cnt(num)
    Psc: psc(num)
    Arr: arr(num)
    Rcr: rep(num)
    Ccr1: ccr1(num)
    Ccr2: ccr2(num)
    Ccr3: ccr3(num)
    Ccr4: ccr4(num)
    Ccr5: gc5c6(bool), gc5c5(bool), gc5c4(bool), gc5c3(bool), gc5c2(bool), gc5c1(bool), ccr5(num)
    Ccr6: gc6c6(bool), gc6c5(bool), gc6c4(bool), gc6c3(bool), gc6c2(bool), gc6c1(bool), ccr6(num)
    Bdtr: bk2p(bool), bk2e(bool), bk2f(num), bkf(num), moe(bool), aoe(bool), bkp(bool), bke(bool), ossr(bool), ossi(bool), lock(num), dtg(num)
    Dtr2: dtpe(bool), dtae(bool), dtgf(num)
    Ecr: ipos(num), fidx(bool), idir(num), ie(bool)
    Tisel1: ti4sel(num), ti3sel(num), ti2sel(num), ti1sel(num)
    Tisel2: ti6sel(num), ti5sel(num)
    Af1: etrsel(num), bkvc2p(bool), bkvc1p(bool), bkinp(bool), bkvc2e(bool), bkvc1e(bool), bkine(bool)
    Af2: ocrsel(num), bk2vc2p(bool), bk2vc1p(bool), bk2inp(bool), bk2vc2e(bool), bk2vc1e(bool), bk2ine(bool)
    Icr: terrf(bool), ierrf(bool), dirf(bool), idxf(bool), cc6of(bool), cc5of(bool), cc6if(bool), cc5if(bool), sbif(bool), cc4of(bool), cc3of(bool), cc2of(bool), cc1of(bool), b2if(bool), bif(bool), tif(bool), comif(bool), cc4if(bool), cc3if(bool), cc2if(bool), cc1if(bool), uif(bool)

## btim.rs
  REG cr1              -> Cr1
  REG cr2              -> Cr2
  REG smcr             -> Smcr
  REG ier              -> Ier
  REG isr              -> Isr
  REG egr              -> Egr
  REG icr              -> Icr
  REG cnt              -> Cnt
  REG psc              -> Psc
  REG arr              -> Arr
    Cr1: togen(bool), uifremap(bool), oneshot(bool), urs(bool), udis(bool), en(bool)
    Cr2: mms(num)
    Smcr: trgipol(bool), rstipol(bool), trgiflt(num), msm(bool), trgisrc(num), rstisrc(num), sms(num)
    Ier: tie(bool), uie(bool)
    Isr: tif(bool), uif(bool)
    Egr: tg(bool), ug(bool)
    Icr: tif(bool), uif(bool)
    Cnt: uifcpy(bool), cnt(num)
    Psc: psc(num)
    Arr: arr(num)

## crc.rs
  REG cr               -> Cr
  REG dr               -> Dr
  REG result           -> Result
    Cr: mode(num)
    Dr: dr(num)

## flash.rs
  REG cr1              -> Cr1
  REG cr2              -> Cr2
  REG pagelock         -> Pagelock
  REG ier              -> Ier
  REG isr              -> Isr
  REG icr              -> Icr
  REG sdkcfr           -> Sdkcfr
    Cr1: key(num), security(num), mode(num)
    Cr2: key(num), wait(num)
    Pagelock: lock15(bool), lock14(bool), lock13(bool), lock12(bool), lock11(bool), lock10(bool), lock9(bool), lock8(bool), lock7(bool), lock6(bool), lock5(bool), lock4(bool), lock3(bool), lock2(bool), lock1(bool), lock0(bool)
    Ier: prog(bool), pagelock(bool), pc(bool)
    Isr: busy(bool), prog(bool), pagelock(bool), pc(bool)
    Icr: prog(bool), pagelock(bool), pc(bool)
    Sdkcfr: end(num), start(num)

## gpio.rs
  REG dir              -> Dir
  REG opendrain        -> Opendrain
  REG pur              -> Pur
  REG afrh             -> Afrh
  REG afrl             -> Afrl
  REG analog           -> Analog
  REG riseie           -> Riseie
  REG fallie           -> Fallie
  REG isr              -> Isr
  REG icr              -> Icr
  REG filter           -> Filter
  REG idr              -> Idr
  REG odr              -> Odr
  REG brr              -> Brr
  REG bsrr             -> Bsrr
  REG tog              -> Tog
    Dir: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Opendrain: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Pur: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Afrh: afr8(num)
    Afrl: afr7(num), afr6(num), afr5(num), afr4(num), afr3(num), afr2(num), afr1(num), afr0(num)
    Analog: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Riseie: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Fallie: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Isr: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Icr: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Filter: fltclk(num), pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Idr: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Odr: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Brr: brr8(bool), brr7(bool), brr6(bool), brr5(bool), brr4(bool), brr3(bool), brr2(bool), brr1(bool), brr0(bool)
    Bsrr: brr8(bool), brr7(bool), brr6(bool), brr5(bool), brr4(bool), brr3(bool), brr2(bool), brr1(bool), brr0(bool), bss8(bool), bss7(bool), bss6(bool), bss5(bool), bss4(bool), bss3(bool), bss2(bool), bss1(bool), bss0(bool)
    Tog: pin8(bool), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)

## gpiob.rs
  REG dir              -> Dir
  REG opendrain        -> Opendrain
  REG pdr              -> Pdr
  REG pur              -> Pur
  REG afrl             -> Afrl
  REG analog           -> Analog
  REG riseie           -> Riseie
  REG fallie           -> Fallie
  REG isr              -> Isr
  REG icr              -> Icr
  REG filter           -> Filter
  REG idr              -> Idr
  REG odr              -> Odr
  REG brr              -> Brr
  REG bsrr             -> Bsrr
  REG tog              -> Tog
    Dir: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Opendrain: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Pdr: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Pur: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Afrl: afr7(num), afr6(num), afr5(num), afr4(num), afr3(num), afr2(num), afr1(num), afr0(num)
    Analog: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Riseie: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Fallie: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Isr: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Icr: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Filter: fltclk(num), pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Idr: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Odr: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Brr: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)
    Bsrr: brr7(bool), brr6(bool), brr5(bool), brr4(bool), brr3(bool), brr2(bool), brr1(bool), brr0(bool), bss7(bool), bss6(bool), bss5(bool), bss4(bool), bss3(bool), bss2(bool), bss1(bool), bss0(bool)
    Tog: pin7(bool), pin6(bool), pin5(bool), pin4(bool), pin3(bool), pin2(bool), pin1(bool), pin0(bool)

## gtim.rs
  REG cr1              -> Cr1
  REG cr2              -> Cr2
  REG smcr             -> Smcr
  REG ier              -> Ier
  REG isr              -> Isr
  REG icr              -> Icr
  REG egr              -> Egr
  REG ccmr1cap         -> Ccmr1Cap
  REG ccmr1cmp         -> Ccmr1Cmp
  REG ccmr2cap         -> Ccmr2Cap
  REG ccmr2cmp         -> Ccmr2Cmp
  REG ccer             -> Ccer
  REG cnt              -> Cnt
  REG psc              -> Psc
  REG arr              -> Arr
  REG ccr1             -> Ccr1
  REG ccr2             -> Ccr2
  REG ccr3             -> Ccr3
  REG ccr4             -> Ccr4
  REG ecr              -> Ecr
  REG tisel            -> Tisel
  REG af1              -> Af1
  REG af2              -> Af2
    Cr1: uifremap(bool), ckd(num), arpe(bool), cms(num), dir(bool), opm(bool), urs(bool), udis(bool), cen(bool)
    Cr2: mmsh(num), ti1s(bool), mms(num)
    Smcr: smsps(bool), smspe(bool), tsh(num), smsh(bool), etp(bool), ece(bool), etps(num), etf(num), msm(bool), ts(num), occs(bool), sms(num)
    Ier: terrie(bool), ierrie(bool), dirie(bool), idxie(bool), tie(bool), cc4ie(bool), cc3ie(bool), cc2ie(bool), cc1ie(bool), uie(bool)
    Isr: terrf(bool), ierrf(bool), dirf(bool), idxf(bool), cc4of(bool), cc3of(bool), cc2of(bool), cc1of(bool), tif(bool), cc4if(bool), cc3if(bool), cc2if(bool), cc1if(bool), uif(bool)
    Icr: terrf(bool), ierrf(bool), dirf(bool), idxf(bool), cc4of(bool), cc3of(bool), cc2of(bool), cc1of(bool), tif(bool), cc4if(bool), cc3if(bool), cc2if(bool), cc1if(bool), uif(bool)
    Egr: tg(bool), cc4g(bool), cc3g(bool), cc2g(bool), cc1g(bool), ug(bool)
    Ccmr1Cap: ic2f(num), cc2s(num), ic1f(num), cc1s(num)
    Ccmr1Cmp: oc2mh(bool), oc1mh(bool), oc2ce(bool), oc2m(num), oc2pe(bool), oc2fe(bool), cc2s(num), oc1ce(bool), oc1m(num), oc1pe(bool), oc1fe(bool), cc1s(num)
    Ccmr2Cap: ic4f(num), cc4s(num), ic3f(num), cc3s(num)
    Ccmr2Cmp: oc4mh(bool), oc3mh(bool), oc4ce(bool), oc4m(num), oc4pe(bool), oc4fe(bool), cc4s(num), oc3ce(bool), oc3m(num), oc3pe(bool), oc3fe(bool), cc3s(num)
    Ccer: cc4np(bool), cc4p(bool), cc4e(bool), cc3np(bool), cc3p(bool), cc3e(bool), cc2np(bool), cc2p(bool), cc2e(bool), cc1np(bool), cc1p(bool), cc1e(bool)
    Cnt: uifcpy(bool), cnt(num)
    Psc: psc(num)
    Arr: arr(num)
    Ccr1: ccr1(num)
    Ccr2: ccr2(num)
    Ccr3: ccr3(num)
    Ccr4: ccr4(num)
    Ecr: ipos(num), fidx(bool), idir(num), ie(bool)
    Tisel: ti4sel(num), ti3sel(num), ti2sel(num), ti1sel(num)
    Af1: etrsel(num)
    Af2: ocrsel(num)

## i2c.rs
  REG brren            -> Brren
  REG brr              -> Brr
  REG cr               -> Cr
  REG dr               -> Dr
  REG addr0            -> Addr0
  REG stat             -> Stat
  REG addr1            -> Addr1
  REG addr2            -> Addr2
    Brren: en(bool)
    Brr: brr(num)
    Cr: sdainsrc(num), sclinsrc(num), en(bool), sta(bool), sto(bool), si(bool), aa(bool), flt(bool)
    Dr: dr(num)
    Addr0: addr0(num), gc(bool)
    Stat: stat(num)
    Addr1: addr1(num)
    Addr2: addr2(num)
    Match: addr2(bool), addr1(bool), addr0(bool)

## irmod.rs
  REG cr               -> Cr
    Cr: inv(bool), irsw(bool)

## iwdt.rs
  REG kr               -> Kr
  REG cr               -> Cr
  REG arr              -> Arr
  REG sr               -> Sr
  REG winr             -> Winr
  REG cnt              -> Cnt
    Kr: kr(num)
    Cr: pause(bool), ie(bool), action(bool), prs(num)
    Arr: arr(num)
    Sr: reload(bool), run(bool), ov(bool), winrf(bool), arrf(bool), crf(bool)
    Winr: winr(num)
    Cnt: cnt(num)

## lptim.rs
  REG isr              -> Isr
  REG icr              -> Icr
  REG ier              -> Ier
  REG cfgr             -> Cfgr
  REG cr               -> Cr
  REG cmp              -> Cmp
  REG arr              -> Arr
  REG cnt              -> Cnt
    Isr: dir(num), down(bool), up(bool), arrok(bool), cmpok(bool), exttrig(bool), arrm(bool), cmpm(bool)
    Icr: down(bool), up(bool), arrok(bool), cmpok(bool), exttrig(bool), arrm(bool), cmpm(bool)
    Ier: down(bool), up(bool), arrok(bool), cmpok(bool), exttrig(bool), arrm(bool), cmpm(bool)
    Cfgr: iclksrc(num), enc(bool), countmd(bool), preload(bool), wavpol(bool), wave(bool), timout(bool), trigen(num), trigsel(num), prs(num), trigflt(num), chflt(num), cksel(bool)
    Cr: arst(bool), srst(bool), cntstart(bool), sngstart(bool), en(bool)
    Cmp: cmp(num)
    Arr: arr(num)
    Cnt: cnt(num)

## lvd.rs
  REG cr0              -> Cr0
  REG cr1              -> Cr1
  REG sr               -> Sr
    Cr0: fltclk(bool), vth(num), source(bool), action(bool), en(bool)
    Cr1: flttime(num), fall(bool), rise(bool), level(bool), ie(bool)
    Sr: fltv(bool), intf(bool)

## ram.rs
  REG ier              -> Ier
  REG addr             -> Addr
  REG isr              -> Isr
  REG icr              -> Icr
    Ier: parity(bool)
    Isr: parity(bool)
    Icr: parity(bool)

## rtc.rs
  REG key              -> Key
  REG cr0              -> Cr0
  REG cr1              -> Cr1
  REG cr2              -> Cr2
  REG psc              -> Psc
  REG date             -> Date
  REG time             -> Time
  REG sscnt            -> Sscnt
  REG alarma           -> Alarma
  REG alarmb           -> Alarmb
  REG tampdate         -> Tampdate
  REG tamptime         -> Tamptime
  REG ier              -> Ier
  REG isr              -> Isr
  REG icr              -> Icr
  REG awtarr           -> Awtarr
  REG awtcnt           -> Awtcnt
  REG compcfr1         -> Compcfr1
    Key: key(num)
    Cr0: start(bool), rtc1hz(num), h24(bool), interval(num)
    Cr1: source(num), wait(bool), window(bool), access(bool)
    Cr2: alarmben(bool), alarmaen(bool), awten(bool), tampen(bool), rtcout(num), tampedge(bool), awtsrc(bool), awtprs(num)
    Psc: psc1(num), psc2(num)
    Date: week(num), year(num), month(num), day(num)
    Time: hour(num), minute(num), second(num)
    Sscnt: sscnt1(bool)
    Alarma: houren(bool), hour(num), minuteen(bool), minute(num), seconden(bool), second(num)
    Alarmb: houren(bool), hour(num), minuteen(bool), minute(num), seconden(bool), second(num)
    Tampdate: week(num), month(num), day(num)
    Tamptime: hour(num)
    Ier: interval(bool), tampov(bool), tamp(bool), awtimer(bool), alarmb(bool), alarma(bool)
    Isr: interval(bool), tampov(bool), tamp(bool), awtimer(bool), alarmb(bool), alarma(bool)
    Icr: interval(bool), tampov(bool), tamp(bool), awtimer(bool), alarmb(bool), alarma(bool)
    Awtcnt: cnt(num)
    Compcfr1: en(bool), sign(bool)

## spi.rs
  REG cr1              -> Cr1
  REG cr2              -> Cr2
  REG cr3              -> Cr3
  REG ssi              -> Ssi
  REG ier              -> Ier
  REG isr              -> Isr
  REG icr              -> Icr
  REG dr               -> Dr
    Cr1: smp(bool), misohd(bool), flten(bool), mode(num), gap(num), width(num), lsbf(bool), br(num), cpol(bool), cpha(bool), ssm(bool), mstr(bool)
    Cr2: adctx(bool), adcrx(bool), en(bool)
    Cr3: hdoe(bool)
    Ssi: ssi(bool)
    Ier: modf(bool), sserr(bool), ov(bool), ud(bool), ssr(bool), ssf(bool), rxne(bool), txe(bool)
    Isr: sslvl(bool), busy(bool), modf(bool), sserr(bool), ov(bool), ud(bool), ssr(bool), ssf(bool), rxne(bool), txe(bool)
    Icr: modf(bool), sserr(bool), ov(bool), ud(bool), ssr(bool), ssf(bool), rxne(bool), flush(bool)
    Dr: dr(num)

## sysctrl.rs
  REG cr0              -> Cr0
  REG cr1              -> Cr1
  REG cr2              -> Cr2
  REG ier              -> Ier
  REG isr              -> Isr
  REG icr              -> Icr
  REG hsi              -> Hsi
  REG hse              -> Hse
  REG lsi              -> Lsi
  REG lse              -> Lse
  REG debug            -> Debug
  REG ahben            -> Ahben
  REG apben2           -> Apben2
  REG apben1           -> Apben1
  REG ahbrst           -> Ahbrst
  REG apbrst2          -> Apbrst2
  REG apbrst1          -> Apbrst1
  REG resetflag        -> Resetflag
  REG mco              -> Mco
    Cr0: key(num), hclkprs(num), pclkprs(num), sysclk(num)
    Cr1: key(num), clkccs(bool), hseccs(bool), lseccs(bool), lselock(bool), lseen(bool), lsien(bool), hseen(bool), hsien(bool)
    Cr2: key(num), rambrken(bool), lvdbrken(bool), dsbrken(bool), cllbrken(bool), lsebrken(bool), hsebrken(bool), rtclpm(bool), flashwait(num), wakeupclk(bool), lockup(bool), swdio(bool), rstio(bool)
    Ier: key(num), hsefault(bool), lsefault(bool), hsefail(bool), lsefail(bool), lserdy(bool), lsirdy(bool), hserdy(bool), hsirdy(bool)
    Isr: lsestable(bool), lsistable(bool), hsestable(bool), hsistable(bool), hsefault(bool), lsefault(bool), hsefail(bool), lsefail(bool), lserdy(bool), lsirdy(bool), hserdy(bool), hsirdy(bool)
    Icr: hsefault(bool), lsefault(bool), hsefail(bool), lsefail(bool), lserdy(bool), lsirdy(bool), hserdy(bool), hsirdy(bool)
    Hsi: stable(bool), div(num), trim(num)
    Hse: digflt(bool), pdriver(num), stable(bool), detcnt(num), hexenpol(bool), mode(bool), waitcycle(num), driver(num)
    Lsi: stable(bool), waitcycle(num), trim(num)
    Lse: stable(bool), pinlock(bool), pdriver(num), mode(bool), waitcycle(num), driver(num)
    Debug: iwdt(bool), rtc(bool), lptim(bool), btim123(bool), gtim1(bool), atim(bool)
    Ahben: gpiob(bool), gpioa(bool), crc(bool), flash(bool)
    Apben2: lptim(bool), i2c1(bool), iwdt(bool), btim123(bool), rtc(bool)
    Apben1: gtim1(bool), atim(bool), uart2(bool), uart1(bool), spi1(bool), vc(bool), adc(bool)
    Ahbrst: gpiob(bool), gpioa(bool), crc(bool), flash(bool)
    Apbrst2: lptim(bool), i2c1(bool), iwdt(bool), btim123(bool), rtc(bool)
    Apbrst1: gtim1(bool), atim(bool), uart2(bool), uart1(bool), spi1(bool), vc(bool), adc(bool)
    Resetflag: sysresetreq(bool), lockup(bool), rstb(bool), iwdt(bool), lvd(bool), por(bool)
    Mco: div(num), source(num)

## uart.rs
  REG cr1              -> Cr1
  REG cr2              -> Cr2
  REG cr3              -> Cr3
  REG brri             -> Brri
  REG brrf             -> Brrf
  REG timarr           -> Timarr
  REG timcnt           -> Timcnt
  REG rdr              -> Rdr
  REG tdr              -> Tdr
  REG addr             -> Addr
  REG mask             -> Mask
  REG ier              -> Ier
  REG isr              -> Isr
  REG icr              -> Icr
  REG rxmatch          -> Rxmatch
    Cr1: sync(bool), source(num), signal(bool), over(num), start(bool), msbf(bool), chlen(bool), stop(num), parityen(bool), parity(bool), rxen(bool), txen(bool)
    Cr2: rxsrc(num), adctx(bool), adcrx(bool), swap(bool), timcr(num), txinv(bool), rxinv(bool), rtsen(bool), ctsen(bool), rxmatchen(bool), addren(bool)
    Cr3: brkl(bool), lin(bool), detime(num), dep(bool), dem(bool)
    Brri: brri(num)
    Brrf: brrf(num)
    Rdr: rdr(num)
    Tdr: idle(bool), tdr(num)
    Addr: addr(num)
    Mask: mask(num)
    Ier: rxmatch(bool), ore(bool), ne(bool), pe(bool), fe(bool), cts(bool), timov(bool), baud(bool), rxbrk(bool), rxidle(bool), rc(bool), tc(bool), txe(bool)
    Isr: ctslv(bool), txbusy(bool), slvmatch(bool), rxmatch(bool), ore(bool), ne(bool), pe(bool), fe(bool), cts(bool), timov(bool), baud(bool), rxbrk(bool), rxidle(bool), rc(bool), tc(bool), txe(bool)
    Icr: rxmatch(bool), ore(bool), ne(bool), pe(bool), fe(bool), cts(bool), timov(bool), baud(bool), rxbrk(bool), rxidle(bool), rc(bool), tc(bool)

## vc.rs
  REG cr0              -> Cr0
  REG cr1              -> Cr1
  REG sr               -> Sr
    Cr0: inn(num), inp(num), window(bool), pol(bool), ie(bool), hys(bool), resp(bool), en(bool)
    Cr1: blanklvl(bool), blanktime(num), blankatch6(bool), blankatch5(bool), blankatch4(bool), blankatch3(bool), blankatch2(bool), blankatch1(bool), highie(bool), riseie(bool), fallie(bool), fltclk(bool), flttime(num)
    Sr: fltv(bool), intf(bool)

## vcdiv.rs
  REG div              -> Div
    Div: vin(bool), en(bool), div(num)