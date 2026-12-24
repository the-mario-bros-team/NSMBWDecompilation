const fs = require('fs');
const path = process.argv[2];
const addrs = process.argv.slice(3).map(s => parseInt(s, 16));
const buf = fs.readFileSync(path);
const phoff = buf.readUInt32BE(0x1c);
const phentsize = buf.readUInt16BE(0x2a);
const phnum = buf.readUInt16BE(0x2c);
const segs = [];
for (let i = 0; i < phnum; i++) {
  const o = phoff + i * phentsize;
  if (buf.readUInt32BE(o) !== 1) continue;
  segs.push({ off: buf.readUInt32BE(o + 4), vaddr: buf.readUInt32BE(o + 8), filesz: buf.readUInt32BE(o + 16) });
}
function readAt(vaddr, len) {
  for (const s of segs) {
    if (vaddr >= s.vaddr && vaddr + len <= s.vaddr + s.filesz) {
      return buf.subarray(s.off + (vaddr - s.vaddr), s.off + (vaddr - s.vaddr) + len);
    }
  }
  throw new Error('unmapped ' + vaddr.toString(16));
}
const rnames = ['r0','r1','r2','r3','r4','r5','r6','r7','r8','r9','r10','r11','r12','r13','r14','r15','r16','r17','r18','r19','r20','r21','r22','r23','r24','r25','r26','r27','r28','r29','r30','r31'];
const sprnames = {1:'xer',8:'lr',9:'ctr',18:'dsisr',19:'dar',22:'dec',25:'sdr1',26:'srr0',27:'srr1',272:'sprg0',273:'sprg1',274:'sprg2',275:'sprg3',282:'ear',284:'tb',285:'tbu',287:'pvr',512:'gqr0',513:'gqr1',514:'gqr2',515:'gqr3',516:'gqr4',517:'gqr5',518:'gqr6',519:'gqr7',912:'hid0',913:'hid1',914:'iabr',915:'dabr',920:'hid2',921:'dabrx',936:'mmcr0',937:'pmc1',938:'pmc2',939:'sia',940:'mmcr1',941:'pmc3',942:'pmc4',943:'sda',952:'mmcr2',956:'sprg4',957:'sprg5',958:'sprg6',959:'sprg7'};
const cond = {12:'ge',4:'lt',2:'gt',8:'le',0:'ne',1:'beq',2:'bne',3:'blt',4:'bge',5:'bgt',6:'ble',7:'bso',8:'bns',9:'bun',10:'bnu',11:'bs',12:'bns?',13:'bso?',14:'bnl',15:'bnl?',16:'bdnz',17:'bdz',18:'bdnzt',19:'bdnzf',20:'bdz',21:'bdzt',22:'bdzf'};
function sx(v, bits) { const m = 1 << (bits - 1); return (v & m) ? v - (1 << bits) : v; }
// Opcode-31 forms `dec`'s own table leaves out. `.` marks Rc (sets cr0), `o`
// marks OE (XO-form arithmetic, sets XER[OV]).
function dec31(w, xo) {
  const rt = (w >>> 21) & 31, ra = (w >>> 16) & 31, rb = (w >>> 11) & 31;
  const D = rnames[rt], A = rnames[ra], B = rnames[rb];
  const rc = w & 1 ? '.' : '';
  // X-form, rA is the result: `op rA,rS,rB` / `op rA,rS`.
  const logic = { 412: 'orc', 476: 'nand' };
  if (logic[xo]) return `${logic[xo]}${rc} ${A},${D},${B}`;
  if (xo === 922) return `extsh${rc} ${A},${D}`;
  if (xo === 954) return `extsb${rc} ${A},${D}`;
  // Loads and stores, indexed: `op rD,rA,rB` (FPR for the float ones).
  const lx = { 20: 'lwarx', 55: 'lwzux', 119: 'lbzux', 183: 'stwux', 247: 'stbux', 311: 'lhzux',
    343: 'lhax', 375: 'lhaux', 439: 'sthux', 533: 'lswx', 534: 'lwbrx', 661: 'stswx', 662: 'stwbrx',
    790: 'lhbrx', 918: 'sthbrx', 310: 'eciwx', 438: 'ecowx' };
  if (lx[xo]) return `${lx[xo]} ${D},${A},${B}`;
  if (xo === 150) return `stwcx. ${D},${A},${B}`;
  const fx = { 567: 'lfsux', 631: 'lfdux', 695: 'stfsux', 759: 'stfdux', 983: 'stfiwx' };
  if (fx[xo]) return `${fx[xo]} f${rt},${A},${B}`;
  if (xo === 597) return `lswi ${D},${A},${rb || 32}`;
  if (xo === 725) return `stswi ${D},${A},${rb || 32}`;
  // Cache ops: `op rA,rB`.
  const cache = { 54: 'dcbst', 86: 'dcbf', 246: 'dcbtst', 278: 'dcbt', 470: 'dcbi', 982: 'icbi', 1014: 'dcbz' };
  if (cache[xo]) return `${cache[xo]} ${A},${B}`;
  if (xo === 4) return `tw ${rt},${A},${B}`;
  if (xo === 83) return `mfmsr ${D}`;
  if (xo === 146) return `mtmsr ${D}`;
  if (xo === 210) return `mtsr ${ra & 15},${D}`;
  if (xo === 242) return `mtsrin ${D},${B}`;
  if (xo === 595) return `mfsr ${D},${ra & 15}`;
  if (xo === 659) return `mfsrin ${D},${B}`;
  if (xo === 371) {
    const tbr = (((w >>> 16) & 31) | (((w >>> 11) & 31) << 5)) >>> 0;
    return `mftb ${D},${tbr === 269 ? 'tbu' : 'tbl'}`;
  }
  if (xo === 512) return `mcrxr cr${(w >>> 23) & 7}`;
  if (xo === 566) return 'tlbsync';
  // XO-form arithmetic, `op rD,rA[,rB]`; bit 21 is OE.
  const xo9 = xo & 0x1ff, oe = xo & 0x200 ? 'o' : '';
  const arith3 = { 8: 'subfc', 10: 'addc', 11: 'mulhwu', 40: 'subf', 75: 'mulhw', 136: 'subfe', 138: 'adde',
    235: 'mullw', 266: 'add', 459: 'divwu', 491: 'divw' };
  const arith2 = { 104: 'neg', 200: 'subfze', 202: 'addze', 232: 'subfme', 234: 'addme' };
  if (arith3[xo9]) return `${arith3[xo9]}${oe}${rc} ${D},${A},${B}`;
  if (arith2[xo9]) return `${arith2[xo9]}${oe}${rc} ${D},${A}`;
  return `X31_${xo}`;
}
// Paired singles (opcode 4). A-form ops use a five-bit XO, the indexed
// quantized loads/stores a six-bit one, the rest a ten-bit one.
function dec4(w) {
  const fd = (w >>> 21) & 31, fa = (w >>> 16) & 31, fb = (w >>> 11) & 31, fc = (w >>> 6) & 31;
  const rc = w & 1 ? '.' : '';
  const xo5 = (w >>> 1) & 31, xo6 = (w >>> 1) & 63, xo10 = (w >>> 1) & 0x3ff;
  const two = { 18: 'ps_div', 20: 'ps_sub', 21: 'ps_add' };
  const mul = { 12: 'ps_muls0', 13: 'ps_muls1', 25: 'ps_mul' };
  const four = { 10: 'ps_sum0', 11: 'ps_sum1', 14: 'ps_madds0', 15: 'ps_madds1', 23: 'ps_sel',
    28: 'ps_msub', 29: 'ps_madd', 30: 'ps_nmsub', 31: 'ps_nmadd' };
  if (two[xo5]) return `${two[xo5]}${rc} f${fd},f${fa},f${fb}`;
  if (mul[xo5]) return `${mul[xo5]}${rc} f${fd},f${fa},f${fc}`;
  if (four[xo5]) return `${four[xo5]}${rc} f${fd},f${fa},f${fc},f${fb}`;
  if (xo5 === 24) return `ps_res${rc} f${fd},f${fb}`;
  if (xo5 === 26) return `ps_rsqrte${rc} f${fd},f${fb}`;
  const idx = { 6: 'psq_lx', 7: 'psq_stx', 38: 'psq_lux', 39: 'psq_stux' };
  if (idx[xo6]) return `${idx[xo6]} f${fd},${rnames[fa]},${rnames[fb]},${(w >>> 10) & 1},${(w >>> 7) & 7}`;
  const cmp = { 0: 'ps_cmpu0', 32: 'ps_cmpo0', 64: 'ps_cmpu1', 96: 'ps_cmpo1' };
  if (cmp[xo10] !== undefined) return `${cmp[xo10]} cr${(w >>> 23) & 7},f${fa},f${fb}`;
  const one = { 40: 'ps_neg', 72: 'ps_mr', 136: 'ps_nabs', 264: 'ps_abs' };
  if (one[xo10]) return `${one[xo10]}${rc} f${fd},f${fb}`;
  const merge = { 528: 'ps_merge00', 560: 'ps_merge01', 592: 'ps_merge10', 624: 'ps_merge11' };
  if (merge[xo10]) return `${merge[xo10]}${rc} f${fd},f${fa},f${fb}`;
  if (xo10 === 1014) return `dcbz_l ${rnames[fa]},${rnames[fb]}`;
  return `X4_${xo10}`;
}
function dec(w, addr) {
  const op = w >>> 26;
  const rt = (w >>> 21) & 31, ra = (w >>> 16) & 31, rb = (w >>> 11) & 31;
  const imm = sx(w & 0xffff, 16);
  const d = sx(w & 0xffff, 16);
  const ea = (ra === 0 ? '' : `+0x${(d >>> 0).toString(16)}`) ;
  const mem = ra === 0 ? `0x${(d >>> 0).toString(16)}` : `0x${(d >>> 0).toString(16)}(${rnames[ra]})`;
  switch (op) {
    case 3: return `twi 0x${((w>>>16)&31).toString(16)},${rnames[ra]},${imm}`;
    case 7: return `mulli ${rnames[rt]},${rnames[ra]},${imm}`;
    case 8: return `subfic ${rnames[rt]},${rnames[ra]},${imm}`;
    case 10: return `cmpli cr${(w>>>23)&7},${(w>>>16)&31},${rnames[ra]},0x${(w&0xffff).toString(16)}`;
    case 11: return `cmpi cr${(w>>>23)&7},${(w>>>16)&31},${rnames[ra]},${imm}`;
    case 12: return `addic ${rnames[rt]},${rnames[ra]},${imm}`;
    case 13: return `addic. ${rnames[rt]},${rnames[ra]},${imm}`;
    case 14: return ra === 0 ? `li ${rnames[rt]},${imm}` : `addi ${rnames[rt]},${rnames[ra]},${imm}`;
    case 15: return ra === 0 ? `lis ${rnames[rt]},0x${((w & 0xffff) >>> 0).toString(16)}` : `addis ${rnames[rt]},${rnames[ra]},0x${((w & 0xffff) >>> 0).toString(16)}`;
    case 16: {
      const bo = (w >>> 21) & 31, bi = (w >>> 16) & 31, bd = sx(w & 0xfffc, 16);
      return `bc ${bo},${bi},0x${(addr + bd).toString(16)}`;
    }
    case 18: {
      const li = sx(w & 0x3fffffc, 26); const aa = (w >>> 1) & 1; const lk = w & 1;
      return `${lk ? 'bl' : 'b'}${aa ? 'a' : ''} 0x${((aa ? 0 : addr) + li).toString(16)}`;
    }
    case 19: {
      const xo = (w >>> 1) & 0x3ff;
      if (xo === 16) return `bclr ${(w>>>21)&31},${(w>>>16)&31}`;
      if (xo === 528) return `bcctr ${(w>>>21)&31},${(w>>>16)&31}`;
      if (xo === 50) return 'rfi';
      if (xo === 0) return `mcrf cr${(w>>>23)&7},cr${(w>>>18)&7}`;
      if (xo === 150) return 'isync';
      // XL-form condition-register ops: BT,BA,BB are bits 21-25, 16-20,
      // 11-15 - same field slots as bclr's BO/BI.  No Rc bit in this form.
      {
        const bt = (w>>>21)&31, ba = (w>>>16)&31, bb = (w>>>11)&31;
        const crops = { 33: 'crnor', 129: 'crandc', 193: 'crxor', 225: 'crnand',
                        257: 'crand', 289: 'creqv', 417: 'crorc', 449: 'cror' };
        if (crops[xo]) return `${crops[xo]} ${bt},${ba},${bb}`;
      }
      return `xl${xo}`;
    }
    case 20: { const sh=(w>>>11)&31, mb=(w>>>6)&31, me=(w>>>1)&31; return `rlwimi ${rnames[ra]},${rnames[rt]},${sh},${mb},${me}`; }
    case 21: { const sh=(w>>>11)&31, mb=(w>>>6)&31, me=(w>>>1)&31; return `rlwinm${w&1?' rc':''} ${rnames[ra]},${rnames[rt]},${sh},${mb},${me}`; }
    case 23: return `rlwnm ${rnames[ra]},${rnames[rt]},${rnames[rb]},${(w>>>6)&31},${(w>>>1)&31}`;
    case 24: return `ori ${rnames[ra]},${rnames[rt]},0x${(w&0xffff).toString(16)}`;
    case 25: return `oris ${rnames[ra]},${rnames[rt]},0x${(w&0xffff).toString(16)}`;
    case 26: return `xori ${rnames[ra]},${rnames[rt]},0x${(w&0xffff).toString(16)}`;
    case 27: return `xoris ${rnames[ra]},${rnames[rt]},0x${(w&0xffff).toString(16)}`;
    case 28: return `andi. ${rnames[ra]},${rnames[rt]},0x${(w&0xffff).toString(16)}`;
    case 29: return `andis. ${rnames[ra]},${rnames[rt]},0x${(w&0xffff).toString(16)}`;
    case 31: {
      const xo = (w >>> 1) & 0x3ff;
      switch (xo) {
        case 0: return `cmp cr${(w>>>23)&7},${rnames[ra]},${rnames[rb]}`;
        case 32: return `cmpl cr${(w>>>23)&7},${rnames[ra]},${rnames[rb]}`;
        case 40: return `subf${w&1?'.':''} ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 266: return `add${w&1?' rc':''} ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 444: return rt === rb ? `mr${w&1?'.':''} ${rnames[ra]},${rnames[rt]}` : `or${w&1?'.':''} ${rnames[ra]},${rnames[rt]},${rnames[rb]}`;
        case 28: return `and${w&1?'.':''} ${rnames[ra]},${rnames[rt]},${rnames[rb]}`;
        case 60: return `andc${w&1?'.':''} ${rnames[ra]},${rnames[rt]},${rnames[rb]}`;
        case 124: return `nor${w&1?'.':''} ${rnames[ra]},${rnames[rt]},${rnames[rb]}`;
        // 284 is eqv (~(rS ^ rB)) and 316 is xor; they used to print as
        // `xor` and `xnor`.
        case 284: return `eqv ${rnames[ra]},${rnames[rt]},${rnames[rb]}`;
        case 316: return `xor${w&1?'.':''} ${rnames[ra]},${rnames[rt]},${rnames[rb]}`;
        case 235: return `mullw ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 491: return `divw ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 459: return `divwu ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 23: return `lwzx ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 151: return `stwx ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 87: return `lbzx ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 215: return `stbx ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 279: return `lhzx ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 407: return `sthx ${rnames[rt]},${rnames[ra]},${rnames[rb]}`;
        case 535: return `lfsx f${rt},${rnames[ra]},${rnames[rb]}`;
        case 599: return `lfdx f${rt},${rnames[ra]},${rnames[rb]}`;
        case 663: return `stfsx f${rt},${rnames[ra]},${rnames[rb]}`;
        case 727: return `stfdx f${rt},${rnames[ra]},${rnames[rb]}`;
        case 339: {
          const spr = ((w >>> 16) & 31) | (((w >>> 11) & 31) << 5);
          return `mfspr ${rnames[rt]},${sprnames[spr] || spr}`;
        }
        case 467: {
          const spr = ((w >>> 16) & 31) | (((w >>> 11) & 31) << 5);
          return `mtspr ${sprnames[spr] || spr},${rnames[rt]}`;
        }
        case 19: return `mfcr ${rnames[rt]}`;
        case 144: return `mtcrf 0x${(((w>>>12)&0xff)).toString(16)},${rnames[rt]}`;
        case 26: return `cntlzw ${rnames[ra]},${rnames[rt]}`;
        case 24: return `slw ${rnames[ra]},${rnames[rt]},${rnames[rb]}`;
        case 536: return `srw ${rnames[ra]},${rnames[rt]},${rnames[rb]}`;
        case 792: return `sraw ${rnames[ra]},${rnames[rt]},${rnames[rb]}`;
        case 824: return `srawi ${rnames[ra]},${rnames[rt]},${(w>>>11)&31}`;
        case 598: return 'sync';
        case 854: return 'eieio';
        case 306: return 'tlbie';
        default: return dec31(w, xo);
      }
    }
    case 4: return dec4(w);
    case 32: return `lwz ${rnames[rt]},${mem}`;
    case 33: return `lwzu ${rnames[rt]},${mem}`;
    case 34: return `lbz ${rnames[rt]},${mem}`;
    case 35: return `lbzu ${rnames[rt]},${mem}`;
    case 36: return `stw ${rnames[rt]},${mem}`;
    case 37: return `stwu ${rnames[rt]},${mem}`;
    case 38: return `stb ${rnames[rt]},${mem}`;
    case 39: return `stbu ${rnames[rt]},${mem}`;
    case 40: return `lhz ${rnames[rt]},${mem}`;
    case 41: return `lhzu ${rnames[rt]},${mem}`;
    case 42: return `lha ${rnames[rt]},${mem}`;
    case 43: return `lhau ${rnames[rt]},${mem}`;
    case 44: return `sth ${rnames[rt]},${mem}`;
    case 45: return `sthu ${rnames[rt]},${mem}`;
    case 46: return `lmw ${rnames[rt]},${mem}`;
    case 47: return `stmw ${rnames[rt]},${mem}`;
    case 48: return `lfs ${rnames[rt]},${mem}`;
    case 49: return `lfsu ${rnames[rt]},${mem}`;
    case 50: return `lfd ${rnames[rt]},${mem}`;
    case 51: return `lfdu ${rnames[rt]},${mem}`;
    case 52: return `stfs ${rnames[rt]},${mem}`;
    case 53: return `stfsu ${rnames[rt]},${mem}`;
    case 54: return `stfd ${rnames[rt]},${mem}`;
    case 55: return `stfdu ${rnames[rt]},${mem}`;
    case 56: case 57: { const fd=(w>>>21)&31, fa=(w>>>16)&31, dq=sx(w&0xfff,12), gqr=(w>>>12)&7, wbit=(w>>>15)&1; return `${op===56?'psq_l':'psq_lu'} f${fd},0x${(dq>>>0).toString(16)}(${rnames[fa]}),${wbit},${gqr}`; }
    case 60: case 61: { const fs=(w>>>21)&31, fa=(w>>>16)&31, dq=sx(w&0xfff,12), gqr=(w>>>12)&7, wbit=(w>>>15)&1; return `${op===60?'psq_st':'psq_stu'} f${fs},0x${(dq>>>0).toString(16)}(${rnames[fa]}),${wbit},${gqr}`; }
    case 17: return 'sc';
    case 59: {
      // A-form: two-operand arithmetic (fadds/fsubs/fdivs/...) uses FRB
      // (bits 16-20), but fmuls uses FRC (bits 21-25). Four-operand forms use
      // fD,fA,fC,fB.
      const xo = (w >>> 1) & 0x1f;
      const fd = (w >>> 21) & 31, fa = (w >>> 16) & 31, fb = (w >>> 11) & 31, fc = (w >>> 6) & 31;
      const two = { 18: 'fdivs', 20: 'fsubs', 21: 'fadds', 22: 'fsqrts' };
      const four = { 28: 'fmsubs', 29: 'fmadds', 30: 'fnmsubs', 31: 'fnmadds' };
      if (two[xo]) return `${two[xo]} f${fd},f${fa},f${fb}`;
      if (xo === 24) return `fres f${fd},f${fb}`;
      if (xo === 26) return `frsqrtes f${fd},f${fb}`;
      if (xo === 25) return `fmuls f${fd},f${fa},f${fc}`;
      if (four[xo]) return `${four[xo]} f${fd},f${fa},f${fc},f${fb}`;
      return `F59_${xo} f${fd},f${fa},f${fb}`;
    }
    case 63: {
      // Opcode 63 mixes A-form (5-bit XO) and X-form (10-bit XO: fmr, fneg,
      // fabs, fnabs, frsp, fctiwz, ...).
      const xo10 = (w >>> 1) & 0x3ff;
      const fd = (w >>> 21) & 31, fa = (w >>> 16) & 31, fb = (w >>> 11) & 31, fc = (w >>> 6) & 31;
      // X-form compares: crfD occupies bits 6-8 (the top three bits of the
      // "fd" field, so fd itself is garbage here), and the two compared FPRs
      // are FRA (bits 11-15) then FRB (bits 16-20) - i.e. fa then fb.  Do not
      // fall through to the arithmetic fallback, which has no crfD slot.
      if (xo10 === 0 || xo10 === 32) {
        return `${xo10 === 32 ? 'fcmpo' : 'fcmpu'} cr${(w >>> 23) & 7},f${fa},f${fb}`;
      }
      const xform = { 12: 'frsp', 14: 'fctiw', 15: 'fctiwz', 40: 'fneg', 72: 'fmr', 136: 'fnabs', 264: 'fabs' };
      if (xform[xo10]) return `${xform[xo10]} f${fd},f${fb}`;
      // A-form ops carry FRC in bits 21-25, so only the low five bits of the
      // X-form field are their XO (no X-form XO has low bits 18-31).
      const xo5 = xo10 & 31;
      const two = { 18: 'fdiv', 20: 'fsub', 21: 'fadd', 22: 'fsqrt' };
      const four = { 23: 'fsel', 28: 'fmsub', 29: 'fmadd', 30: 'fnmsub', 31: 'fnmadd' };
      if (two[xo5]) return `${two[xo5]} f${fd},f${fa},f${fb}`;
      if (xo5 === 25) return `fmul f${fd},f${fa},f${fc}`;
      if (xo5 === 26) return `frsqrte f${fd},f${fb}`;
      if (four[xo5]) return `${four[xo5]} f${fd},f${fa},f${fc},f${fb}`;
      const rc = w & 1 ? '.' : '';
      if (xo10 === 38 || xo10 === 70) return `${xo10 === 38 ? 'mtfsb1' : 'mtfsb0'}${rc} ${fd}`;
      if (xo10 === 64) return `mcrfs cr${(w >>> 23) & 7},cr${(w >>> 18) & 7}`;
      if (xo10 === 134) return `mtfsfi${rc} cr${(w >>> 23) & 7},0x${((w >>> 12) & 15).toString(16)}`;
      if (xo10 === 583) return `mffs${rc} f${fd}`;
      if (xo10 === 711) return `mtfsf${rc} 0x${((w >>> 17) & 0xff).toString(16)},f${fb}`;
      return `F63_${xo10} f${fd},f${fa},f${fb}`;
    }
    default: return `OP_${op}`;
  }
}
for (const a of addrs) {
  console.log('===== ' + a.toString(16));
  let n = 0;
  // LEN words at most (default 60); STOP=0 keeps going past blr/bctr/b.
  const maxw = parseInt(process.env.LEN || '60', 10);
  const b = readAt(a, maxw * 4);
  for (let i = 0; i < maxw * 4; i += 4) {
    const w = b.readUInt32BE(i);
    const text = dec(w, a + i);
    console.log((a + i).toString(16) + ': ' + w.toString(16).padStart(8, '0') + '  ' + text);
    n++;
    if (n >= maxw) break;
    const op = w >>> 26;
    if (process.env.STOP === '0') continue;
    if (w === 0x4e800020 || w === 0x4c820020) break; // blr
    if (op === 19 && ((w >>> 1) & 0x3ff) === 528) break; // bcctr
    if (op === 18 && (w & 1) === 0) break; // tail b
  }
}
