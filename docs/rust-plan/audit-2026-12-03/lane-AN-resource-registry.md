# Lane AN audit report - resource/registry.rs, resource/bres.rs, resource/course.rs

Scope: remaining `# Confidence: medium`/`low` bodies in the three resource
files, avoiding the bodies already settled by lanes O and Z. Decoder:
`tools/disasm-ppc.js work/dol/main.elf <addr>` with `STOP=0`; every address
below is main.dol. `cargo check --lib`: 0 errors, 24 warnings (baseline), final
tree.

Bodies decoded: 40 (6 FIXED, 34 CORRECT, 0 UNSURE).

## FIXED

### `0x8023C610` - `mdl_buffer_word_emit` (bres.rs:6628) - FIXED
The non-sync paths wrote only the count word. The listing writes a 0x40 FIFO
byte command, then the block address, then the count:
- `0x8023C678 stb 0x40`, `0x8023C680 stw block+0x20`, `0x8023C684 stw size-0x20`
  (skip-header arm, after `0x8023C674 addi`).
- `0x8023C6D8 stb 0x40`, `0x8023C6DC stw block`, `0x8023C6E0 stw size`.
The check path (`0x8023C64C`/`0x8023C6B0` tail calls `0x801C95E0`) was right.
Added `write_u8(GX_FIFO, 0x40)` plus the missing `write_u32`.

### `0x8023C6F0` - `mdl_aux_buffer_word_emit` (bres.rs:6698) - FIXED
Same defect in the direct arm: `0x8023C744 stb 0x40`, `0x8023C748 stw block`,
`0x8023C74C stw size`; the checked arm tails to `0x801C95E0` at `0x8023C71C`.
Added the command byte and block store. Offsets `+0x2C/+0x28/+0x24` already
matched (`0x8023C720/0x8023C738`).

### `0x8023CB00` - `res_gx_word_emit_20` (bres.rs:6968) - FIXED
Direct arm is `0x8023CB1C stb 0x40`, `0x8023CB24 stw data`, `0x8023CB28 stw 32`
(`data = *this` loaded at `0x8023CB04`). Rust wrote only the constant; the doc
claim that the block pointer is unused is wrong. Added both stores.

### `0x8023CB30` - `res_gx_word_emit_80` (bres.rs:7001) - FIXED
Identical twin: `0x8023CB4C stb 0x40`, `0x8023CB54 stw data`,
`0x8023CB58 stw 128`. Added the command byte and data store.

### `0x8023D5B0` - `res_cache_emit_40` (bres.rs:7325) - FIXED
`0x8023D5D4 stb 0x40`, `0x8023D5D8 stw data`, `0x8023D5DC stw 64`; checked arm
tails to `0x801C95E0` at `0x8023D5C8`. Added both missing FIFO stores.

### `0x8023DDD0` - `res_cache_publish_counted` (bres.rs:7463) - FIXED
All four non-sync arms write the command byte, the data word and the selected
size: `0x8023DE2C/DE30/DE38`, `0x8023DE50/DE54/DE58`, `0x8023DE70/DE78/DE7C`,
`0x8023DE8C/DE94/DE98`. Rust wrote only the size. Thresholds
(`0x8023DDE4..DE18`), `count == 0` guard (`0x8023DDD0`) and the sync arms already
matched.

## CORRECT (decoded, no change)

### course.rs
- `0x80081900` `object_id_in_list` (257): `sth 0,cursor` (`0x80081908`), top
  terminator test `0x8008193C..94C`, index bumped before compare
  (`0x8008191C/920`), mask `rlwinm 1,15,30` (`0x80081924`), `cmpl` id vs
  zero-extended `lhzx` (`0x8008192C`).
- `0x80081AB0` `object_id_remap` (447): flags `r13-0x5680` (`0x80081AC8`),
  gate `0x800D87D0` (`0x80081AD0`), bit0 ids `0x1E/0x30/0x2E`
  (`0x80081AF0..B1C`), bit1 `0x3B/0x3C` (`0x80081B34..B50`), camera
  `r13-0x58B0` + `0x80078510` (`0x80081B54..B5C`) and `0x3B/0x3C` again
  (`0x80081B64..B80`) all match; the camera path returns the original id
  (`0x80081B84`).
- `0x80081BA0` `is_special_object_id` (299): `li r3,0x2E` / call
  (`0x80081BA8/B0`), `rlwinm ..,0,16,31` (`0x80081BB4`), `addi -0x2F`
  (`0x80081BB8`), `cntlzw` (`0x80081BBC`), `rlwinm 27,5,31` = `>>5`
  (`0x80081BC0`).

### registry.rs
- `0x801629B0` `fn_801629b0` (6054): end `0x80161700(this+0x10)`
  (`0x801629C8`), node `+0x14` (`0x801629CC`), payload `+0x10`/byte `+0x0A`
  (`0x801629D8/9DC`), next `0x801616C0` (`0x801629F0`), loop test
  `0x801629F8/62A00`.
- `0x80163180` `fn_80163180` (6623): calls `0x802AB4F0` (ignores r3, verified
  `0x802AB4FC` loads its own r3), factory `(size,heap,4)`
  (`0x801631A0..AC`), descriptor `0x803394A0` at `+0x34` (`0x801631B0..BC`),
  allocation `0x1C` (`0x801631C4..CC`), conditional `0x8016A5E0`
  (`0x801631D0..D8`), SDA `-0x52C0` (`0x801631DC`) and `-0x48B8`
  (`0x801631EC/F0`), final `0x80163170`.
- `0x80163280` `fn_80163280` (6676): `0x80163220`, list `0x80377AB0` with
  `0x80228FF0` (`0x80163298..A4`), virtual `*(node+8) + 0x0C` with r3=node
  (`0x801632B0..C0`), final `0x80163170`.
- `0x80163A60` `fn_80163a60` (10118): `lwz 0x94`, `rlwinm ..,0,31,31`
  (`0x80163A60..68`), `lwzu r12,0x10(r3)` and slot `+0x38`
  (`0x80163A74/78`) forward the updated r3.
- `0x80163C70` `fn_80163c70` (10187): busy `+0x20` returns 1
  (`0x80163C8C..C9C`), source fallback `+0x84` (`0x80163CA8`), create
  `(parent,0,arg)` (`0x80163CBC..CC8`), embedded vtable at `this+0x10`, slot
  `+0x0C`, `r5 = *(parent+4)` (`0x80163CE0..CF4`), callback `*(this+8)` slot
  `+0x10` with `this` (`0x80163D04..D14`).
- `0x80163D40` `fn_80163d40` (12619): filter==0/leaf paths
  (`0x80163D54..DA8`), `cmpli r3,1` filter test (`0x80163D84`), header
  `node+0x14` and `*(node+0x14)` loop bound (`0x80163DB0/DE8`), child
  `*(link+4)` minus 4 (`0x80163DB8/DC8`), break on nonzero
  (`0x80163DD4..DE0`).
- `0x80163E10` `fn_80163e10` (12745): argument rotation
  (`0x80163E18..E30`) gives `(this, *(this+0x20), a, b, c)`, and
  `(2-r)|(r-2)` bit 31 (`0x80163E38..E44`) equals "result != 2".
- `0x80164080` `fn_80164080` (10292): circular head `list+0x10`
  (`0x80164094`), key/object/0 lookup (`0x801640B0..BC`), virtual slot `+0x5C`
  with `(object, *(found+8), value, 0)` (`0x801640CC..E0`), next `*(node)`.
- `0x80164120` `fn_80164120` (10325): same walk, lookup `(key, *(node+8), 0)`
  (`0x80164154..164`), then `0x801642C0` with f1=value and `(key, object)`
  (`0x80164170..17C`).
- `0x801642C0` `fn_801642c0` (10391): tree is r4, key r3 (`0x801642E0/E8`),
  slot `+0x58(tree,key+4)` and store `*(found+8)+0x10` (`0x801642F0..310`),
  count `+0x64` masked to byte (`0x80164328`), index<count
  (`0x80164374/378`), child `+0x6C` then child `+0x24(key+4)`
  (`0x80164334..35C`).
- `0x80164990` `fn_80164990` (12693): negative/`>= count` guards use
  `r13-0x52A8` (`0x801649AC..9B8`), table `r13-0x52A4`
  (`0x801649BC..9C8`), alloc `(0x10,heap,4)` (`0x801649D8..9E4`), id masked
  to 16 bits for `0x802C6550` (`0x801649F4`), store and return 1
  (`0x80164A10..A18`).
- `0x80168080` / `0x801680A0` / `0x801680C0` / `0x801680E0` (6755/6780/6805/6830):
  all four are pure `bcctr` tails (`0x80168090/680B0/680D0/680F0`) loading
  `*(element+4)` then slots `+0x20/+0x1C/+0x2C/+0x28`. They forward r4/f1 etc.
  in the original; the Rust wrappers take only `element`, which is equivalent
  for every Rust caller in the tree (only registry passes just the element, and
  other files call the address directly with their own arguments).
- `0x80168F10` `fn_80168f10` (18063): zero at `r2-0x53D0`
  (`0x80168F18`), one at `r2-0x53C8` (`0x80168F60`), clamp/`mode==1`
  (`0x80168F4C..F64`), stores `+0x28` value / `+0x2C` zero
  (`0x80168F6C/74`), virtual `+0x1C(target)` and `+0x28(minimum)` with the
  `+0x04` object (`0x80168F78..FA0`), `+0x34`/`+0x30` (`0x80168FA4/A8`).
- `0x80169020` `fn_80169020` (18182): virtual `+0x20/+0x2C` on `*(element+4)`
  (`0x8016903C..64`), rate<0 or mode 3 (`0x80169068..7C`), bound
  `+0x2C` (`0x80169080`), `cror 2,0,2` extracts `current<=bound`
  (`0x80169084..8C`), mode 1 uses `+0x28 - 1.0` and `cror 2,1,2`
  (`0x801690A0..B8`). Slots `-0x53D0`/`-0x53C8` match.
- `0x801690E0` `fn_801690e0` (18232): equality early-out
  (`0x8016911C..138`), rate<0 or mode bit 1 (`0x80169150..164`), both range
  directions and strictness (`0x80169168..1EC`) reproduce the four
  `value < bound` / `current <= value` combinations.
- `0x8016AB90` `fn_8016ab90` (14841): `0x8016DC00` forwards r3..r5
  (`0x8016ABA4`), vtable `0x80329700` at `+0` (`0x8016ABA8..B0`),
  `0x801DD1D0` (it builds its own r3 at `0x801DD1E0`) byte at `+0x14`.
- `0x8016C400` `fn_8016c400` (14883): `0x802D8DE0(arg6,arg7,heap)`
  (`0x8016C428..434`), five-word block starting `[heap,tag,...]`
  (`0x8016C438..450`), queue `r13-0x46B0` (`0x8016C440/454`),
  `0x802DA590` (ignores r3, verified `0x802DA590`), alloc `(0x20,heap,4)`
  (`0x8016C45C..468`), conditional `0x802DA310` (`0x8016C46C..47C`), store
  `r13-0x5250` (`0x8016C480`), return 1.
- `0x8016E500` `fn_8016e500` (4799): heap fallback `r13-0x4870`
  (`0x8016E514..52C`), size clamp (`0x8016E530..538`), `base == -1` test via
  `addis 1 / cmpli 0xFFFF` (`0x8016E53C..544`), `0x8016E610` else vtable
  `+0x28` (`0x8016E548..56C`), factory `+0x14` (`0x8016E574..58C`),
  `0x8016E4B0` + `0x802B9360` with 16-bit mask (`0x8016E5A0..5B8`), cleanup
  `+0x18` (`0x8016E5C8..5DC`), `+0x34` store (`0x8016E5E4..5EC`).
- `0x8016E630` `fn_8016e630` (4893): same skeleton with `0x8016E7D0`
  (`0x8016E67C`) and `0x802B9840` (`0x8016E6E8`).
- `0x8016E7F0` `fn_8016e7f0` (4975): heap is r5, args map
  `base,heap_arg,heap,user_param,size,flags` (`0x8016E804..828`), buffer thunk
  `0x8016E8E0(base,heap_arg,size)` (`0x8016E830..838`), factory `+0x14`
  (`0x8016E844..85C`), `0x802B9B80(object,buffer,base,size,filter)`
  (`0x8016E878..88C`), cleanup/store/return (`0x8016E89C..8C8`).
- `0x8016E9B0` `fn_8016e9b0` (5137): tail calls `0x8016E630` with the five
  incoming words untouched (`0x8016E9C0`), then `0x8016E4F0` and the store at
  `r13-0x5238` (`0x8016E9D0..D4`).

### bres.rs
- `0x8023A350` `brres_bind_check` (4046): models tag `0x8034DF60`
  (`0x8023A364..370`), count `*(section+4)` (`0x8023A3AC`), entry
  `section+(i+1)*16+0x14` (`0x8023A404..428`), `mdl_bind_check` with a stack
  word holding `*brres_ptr` (`0x8023A438..450`) and the `&&` accumulation
  (`0x8023A454..468`); animation tag `0x8035E020`, call `0x8023F720` and the
  overwrite (`0x8023A478..558`).
- `0x8023C100` `mdl_polygon_material` (4660): owner offset `+0x04`
  (`0x8023C110..128`), `lha +0x48` (`0x8023C130`), call `0x8023B3A0`
  (`0x8023C134`); signed index passed unchanged.
- `0x8023C950` `res_texcoord_command_emit` (5533): sync call `0x801A9B90`
  (`0x8023C96C`), table `0x803084D0`, `(byte+0xC - 1)*4` (`0x8023C974..98C`),
  `0x801C95E0(record+0x20, word)` (`0x8023C980/990`).
- `0x8023CE30` `res_palette_cache_copy` (5730): bitset to `out`
  (`0x8023CE48/4C`), `0xFC == 0` → 0x20 (`0x8023CE58..E70`), `0xE0 == 0` →
  0x40 (`0x8023CE74..E8C`), else 0x60 (`0x8023CE90..E9C`), return out.
- `0x8023D3C0` `res_texcoord_emit` (6137): `(index-1)*0x14`
  (`0x8023D3CC/D8`), first/second `index*2+0xE0/0xE1` (`0x8023D3D0/DC/3E4`),
  byte packing `rlwimi` (`0x8023D3EC..410`), four `0x80239980` calls at
  `record+0/5/10/15` (`0x8023D414..438`).
- `0x8023D5F0` `fn_8023d5f0` (8660): stage slots +0x0A/+0x20/+0x2F
  (`0x8023D620/628/630`), present byte (`0x8023D640..650`), exponent
  `((g0>>22)&3)|(((g1>>22)&3)<<2)|(((g2>>22)&3)<<4)-17`
  (`0x8023D6BC..6D0`), `2^e`/`0.5^-e` loops (`0x8023D6DC..790`), then the
  twelve stores `+0..+0x2C` with fields `0,2,4,1,3,5`, zeroes at
  `+0xC/+0x1C/+0x20/+0x24`, 1.0 at `+0x28` (`0x8023D79C..898`). The two scale
  words are 1.0 (`-0x4B6C`) and 1/1024 (`-0x4B50`), so `1/1024 * 2^e`
  is exact and matches the Rust association.
- `0x8023EAE0` `res_palette_bind` (4313): `data=*this`, `size=*(data+4)`
  (`0x8023EAE0..E8`), mode picks `0x801AC4A0` else `0x801AC500`
  (`0x8023EAEC..EF4`).
- `0x8023CA20` / `0x8023CAE0` `res_cache_publish` / `res_cache_publish_alt`
  (6778/6945): `data=*this`, `size=*(data)` and the same two cache tails
  (`0x8023CA20..34`, `0x8023CAE0..AF4`).

## Notes / not settled

- The six FIFO fixes change draw-stream bytes only; the lockstep checker does
  not compare writes to `0xCC008000` (CONTEXT "Checker notes"), so these need a
  visual/trace check on a build host. They are listing-proven.
- The four `0x8016808x` element wrappers are tail calls and therefore forward
  every argument register in the original. No Rust caller supplies extra
  registers today, so no body change was made; a future typed caller must call
  the address directly with the slot's real argument shape.
- `fn_8023d5f0` models the two per-op `fmuls` as one exact power-of-two scale;
  no rounding difference is possible for 11-bit integer fields.
- Working tree was reset concurrently once during this lane; the six bres edits
  were re-applied from the listing and re-verified in the final tree.
