//! # Boss actors (`d_en_bossNP`, REL module 4)
//!
//! **Synthetic-base warning.** Every `0x80C...` address below is an analysis
//! address from the REL-to-ELF conversion: the module is placed at the
//! synthetic slot `0x80C00000` and the entry point is `0x80C000F0`. These are
//! **not runtime addresses**. The loader chooses the real REL base at boot, so
//! do not compare these values with a live game or with memory dumps. Calls
//! into `main.dol` (for example `0x8015F7C0`) are absolute DOL addresses and
//! are unaffected by the REL base.
//!
//! ## What this module covers
//!
//! This module is the reconstruction of `d_en_bossNP`, the boss-actor REL. The
//! first pass translated 23 functions, the wave-3 second pass added 20, the
//! wave-4 pass added 24, the wave-5 pass added 25, the wave-6 pass added 25,
//! the wave-10 pass added 25, the wave-12 pass added 24, the wave-13 pass
//! added 25, the wave-14 pass added 25, the wave-15 pass added 25, the
//! wave-16 pass added 25, the wave-17 pass added 25, the wave-19 pass added
//! 25, the wave-20 pass added 25, the wave-21 pass added 25, the wave-22 pass
//! added 25, the wave-23 pass added 25, the wave-24 pass added 25, the wave-25
//! pass added 25, the wave-26 pass added 24 state-id factories, the wave-27
//! pass added 24 bodies (twenty state-id factories and four destructor
//! adapters), the wave-28 pass added 20 bodies (fourteen Morton state-id
//! factories and six destructor adapters), the wave-29 pass added 24
//! bodies (seventeen Roy and five Wendy state-id factories and the Larry
//! destructor pair), the wave-30 pass added 24 bodies (the twelve remaining
//! Wendy state-id factories and six destructor-adapter pairs), the wave-31
//! pass added 23 bodies (thirteen state-id factories and the five remaining
//! destructor-adapter pairs), the wave-32 pass added 22 state-id factories
//! (two whole runs: thirteen at `0x80C3D1F0` and nine at `0x80C37D60`), and
//! the wave-33 pass adds 45 state-id factories (all of the `0x80C20000`
//! bucket's factory runs: sixteen at `0x80C211E0`, sixteen at `0x80C218D0`,
//! one at `0x80C292D0`, four at `0x80C2A4A0`, six at `0x80C2C430` and two at
//! `0x80C2FDB0`), and the wave-34 pass adds 84 bodies (eighty-three 12-byte
//! constant/address factories across the remaining `0x80C0`, `0x80C1`,
//! `0x80C3` and `0x80C4` buckets, plus the `0x80C38230` virtual-dispatch
//! wrapper), for 756 in total; the wave-107 pass adds the eight bodies whose
//! C export truncated at `halt_baddata()`, recovered from the raw REL text, for
//! 764 in total; the wave-113 pass adds the last two truncated-export
//! bodies in the `0x80C40000` bucket, also recovered from the raw REL text, for
//! 766 in total; and the wave-114 pass adds the last two truncated-export
//! bodies in the `0x80C50000` bucket, for 768 in total; the wave-117 pass
//! adds the last truncated-export body in the `0x80C00000` bucket, for 769 in
//! total; and the wave-118 pass adds the last truncated-export body in the
//! `0x80C20000` bucket, for 770 in total. Wave 246 converts the first
//! twenty-five of the forty-four `0x802DCBFC` destructor adapters from the old
//! `platform::call3` transcription to the shared `game::bases::interface_call`
//! model, which supplies the hidden `r12` descriptor (`param_1 + 0x18` or
//! `param_1 + 0x24`); the remaining nineteen stay `partial`.
//! Evidence is the export at `work/ghidra/rel-d_en_bossNP/export/`.
//!
//! * the module entry point and the global state-list primitives
//!   (`0x80C000F0..0x80C001E8`);
//! * all eight `StateID`-bearing registrars, one per boss actor
//!   (`0x80C03880`, `0x80C10BD0`, `0x80C146B0`, `0x80C29CC0`, `0x80C37030`,
//!   `0x80C45810`, `0x80C49540`, `0x80C4E010`);
//! * the Iggy actor factory, destructor and name comparison helpers
//!   (`0x80C046D0..0x80C04C10`);
//! * the model/animation loaders and constructors for the cage, Kameck,
//!   Larry, W4/W6/W8 flying bosses and Wendy
//!   (`0x80C297A0..0x80C4AAD0`);
//! * the controller constructor/destructor pair (`0x80C04C80`,
//!   `0x80C04CC0`) and the array release callback `0x80C00200`;
//! * the recursive object-chain resolver `0x80C04930` and the Iggy-family
//!   destructor variant `0x80C003C0`;
//! * the nine sibling state-object teardown runners (`0x80C04730`,
//!   `0x80C11830`, `0x80C11890`, `0x80C15820`, `0x80C2A050`, `0x80C37940`,
//!   `0x80C464B0`, `0x80C4A4B0`, `0x80C4EFA0`);
//! * five large per-actor action runners (`0x80C2F0C0`, `0x80C30D10`,
//!   `0x80C331C0`, `0x80C32800`, `0x80C22CA0`) and the post-Wendy gameplay
//!   setup `0x80C4FF10` (the second pass's largest additions);
//! * the Castle Iggy sled action/phase family (`0x80C00D50..0x80C02DC0`), the
//!   phase handler `0x80C0CF60`, the two action handlers `0x80C10610` and
//!   `0x80C14390`, the Larry actor constructor `0x80C37DF0`, the castle
//!   spawn/attack phase manager `0x80C23FD0`, and the two shared-shape phase
//!   runners `0x80C198B0`/`0x80C44770` (wave 4);
//! * the Iggy actor constructor and its 0x18-byte controller elements
//!   (`0x80C00240`, `0x80C00380`, `0x80C00500`, `0x80C00550`, `0x80C005B0`),
//!   the two rider/sled effect spawners (`0x80C00900`, `0x80C00980`), the
//!   landing/contact phase handlers `0x80C05D80`, `0x80C08390`, `0x80C08DC0`,
//!   `0x80C0C650`, `0x80C0F660`, the `damage`-clip entries `0x80C0F830` and
//!   `0x80C4D1C0`, the two castle aim solvers and their heading helpers
//!   (`0x80C23680`, `0x80C239C0`, `0x80C12790`, `0x80C23940`), the castle
//!   target selection pair (`0x80C23B60`, `0x80C243F0`), the `Wm_*` impact
//!   effects (`0x80C33A20`, `0x80C43D10`, `0x80C43E90`, `0x80C43EF0`) and
//!   the state entry `0x80C10570` (wave 5);
//! * the six per-boss actor constructors (`0x80C18640`, `0x80C34D90`,
//!   `0x80C3D730`, `0x80C42D70`, `0x80C46970`, `0x80C4A940`), the matching
//!   `damage`/`damage_s` entries, the Koopa shout/death handlers, the castle
//!   aim/fire phase handlers, the castle phase dispatcher `0x80C21FE0`, the
//!   `Wm_ob_witchcraft` spawner `0x80C07870` and three heading helpers
//!   (`0x80C120D0`, `0x80C13560`, `0x80C27400`) (wave 6);
//! * the Castle Iggy phase-object library: release wrappers, the 0x1138 and
//!   0x12E8 constructors, clip/state entries, effect spawners, the heading
//!   step, collision and nearest-child helpers, and the six-object chain
//!   builder (`0x80C067C0..0x80C0E4C0`) (wave 10);
//! * the second phase-object family and the `0xFD0` actor handlers: a rig
//!   height helper, the name-compare/release/chain utilities, the
//!   `Wm_ob_witchcraft` spawner, the `0xFD0` constructor/destructor, the
//!   water-impact probe, the `jumpA`/`jumpB` per-frame handlers, the
//!   two-sided impact spawner and the demo-escape clip entries
//!   (`0x80C0B4E0`, `0x80C0E230..0x80C0E890`, `0x80C15C20..0x80C1AD50`)
//!   (wave 12);
//! * the `0x1238`-byte actor library: its factory and constructor
//!   (`0x80C1C690`, `0x80C1C740`), the collision box test, the phase and clip
//!   handlers and the chain/name utilities (`0x80C1A330..0x80C1E420`), three
//!   base phase-object constructors (`0x80C37CB0`, `0x80C46840`, `0x80C4A870`),
//!   the controller-step handler `0x80C4ACA0` and the `+0x2E4` flash/input
//!   helpers (`0x80C4D570..0x80C50B10`) (wave 13);
//! * the wave-14 clip-entry handlers for the Castle Iggy, `0x1238`, fly-boss,
//!   Roy/Larry, Morton and Wendy families, two per-frame handlers, the
//!   collision/damage response `0x80C38C30`, the four-slot damage relay
//!   `0x80C43860` and the four-slot aim/travel update `0x80C51310`
//!   (`0x80C0EBF0..0x80C51310`);
//! * the wave-15 constructors (`0x80C11C70`, `0x80C215C0`, `0x80C295C0`,
//!   `0x80C2C350`, `0x80C3D5A0`, `0x80C55DB0`) and the three `0x128` element
//!   lifecycle methods (`0x80C21770`, `0x80C217D0`, `0x80C21840`), the state
//!   entries `0x80C2E5C0`/`0x80C30240`/`0x80C399B0`, the per-frame handlers
//!   `0x80C316D0`/`0x80C53C60`/`0x80C33A90`, the clip selector `0x80C35990`,
//!   the facing helper `0x80C38900`, the collision/tier queries `0x80C390B0`
//!   and `0x80C39410`, the Morton damage relay `0x80C47340` with its release
//!   `0x80C473F0`, the two clamped-ratio helpers `0x80C22580`/`0x80C25CB0`
//!   and the two model-space offset helpers `0x80C2EDC0`/`0x80C33880`;
//! * the wave-16 companion spawners and placement helpers (`0x80C2E8D0`,
//!   `0x80C2E980`, `0x80C2EAC0`, `0x80C30760`, `0x80C30820`, `0x80C32680`,
//!   `0x80C4B230`), the destructor wrappers `0x80C11D60`/`0x80C55F30`, the
//!   phase/clip handlers `0x80C2CC60`/`0x80C4B9F0`/`0x80C43FD0`/`0x80C477B0`,
//!   the motion integrators `0x80C56720`/`0x80C56870`, the collision/impact
//!   helpers `0x80C3E270`/`0x80C4B0E0`/`0x80C4B5B0`/`0x80C543B0`, the effect
//!   spawner `0x80C3E1A0`, and the aim/path helpers `0x80C36F60`,
//!   `0x80C39380`, `0x80C050D0`, `0x80C05200` and `0x80C05CB0`;
//! * the wave-17 state entry/exit hooks (`0x80C38B50`, `0x80C38BC0`,
//!   `0x80C38EE0`, `0x80C38FC0`), the flag/input helpers
//!   (`0x80C560B0`, `0x80C561E0`, `0x80C562A0`, `0x80C56950`,
//!   `0x80C56B20`), the collision/probe helpers (`0x80C3E370`,
//!   `0x80C3E400`, `0x80C4B700`, `0x80C4B870`), the damage/clip selectors
//!   (`0x80C3E4C0`, `0x80C476D0`, `0x80C47750`), the aim/predict helpers
//!   (`0x80C41490`, `0x80C0EB30`, `0x80C0EBA0`) and the phase/mode
//!   selectors (`0x80C430D0`, `0x80C43490`, `0x80C446F0`, `0x80C50460`,
//!   `0x80C525A0`, `0x80C2E720`);
//! * the wave-20 chain/effect cluster: the `+0x30` chain resolver
//!   (`0x80C06980`) and name compare (`0x80C06A60`), the `0x188`/`0x189`
//!   effect-chain spawner and its `3 x 8` tile probe (`0x80C0A910`,
//!   `0x80C0AB10`), the phase-2 chain update (`0x80C0ADD0`), the timer and
//!   clip entries (`0x80C12070`, `0x80C123E0`), the two proximity scans
//!   (`0x80C1D430`, `0x80C1D550`), the nearest-player selector
//!   (`0x80C23CD0`), the matrix sync (`0x80C298F0`), the `0x780` constructor
//!   with its element (`0x80C2A390`, `0x80C2A460`), the `0xC60`/`0xC3C`
//!   destructors (`0x80C2E550`, `0x80C301D0`), the partner forward
//!   (`0x80C2EF60`), the guarded dispatch (`0x80C300E0`), the `0x129`/`299`
//!   ring spawner (`0x80C30560`), the action dispatch and render-scale setup
//!   (`0x80C34220`, `0x80C34360`), the `0xE98` constructor (`0x80C34CD0`),
//!   the flash-block clear (`0x80C508A0`), the interpolated position and
//!   phase selector (`0x80C536F0`, `0x80C53EC0`) and the shared position
//!   helper (`0x80C566F0`);
//! * the wave-21 companion cluster: three more five-link chain resolvers
//!   (`0x80C09ED0`, `0x80C0E150`, `0x80C11A70`, `0x80C2A190`), their name
//!   comparators (`0x80C09FB0`, `0x80C11B50`, `0x80C2A270`), five release
//!   wrappers (`0x80C06C50`, `0x80C09CC0`, `0x80C157C0`, `0x80C181D0`,
//!   `0x80C53800`), the `0xE80` constructor (`0x80C18590`), the two
//!   `0x80C55DB0`-based constructors (`0x80C537C0`, `0x80C55490`), the
//!   route-position copy (`0x80C051B0`), the two controller steps
//!   (`0x80C31630`, `0x80C31690`), the state exit (`0x80C350E0`), the two
//!   partner point/matrix forwards (`0x80C339A0`, `0x80C35640`), the Z
//!   clamp (`0x80C53E80`), the two-slot matrix relay (`0x80C55A90`), the
//!   mask-to-index selector (`0x80C56B90`) and the eight-slot clear
//!   (`0x80C56E00`);
//! * the wave-22 factory and route/phase cluster: the four allocating
//!   factories (`0x80C2E490`, `0x80C300B0`, `0x80C32350`, `0x80C42C80`), the
//!   Kameck route pair builder and element constructor (`0x80C51460`,
//!   `0x80C516E0`), the route-tile collision probe (`0x80C56EC0`), the two
//!   effect teardowns (`0x80C05380`, `0x80C102A0`), the phase entries
//!   (`0x80C08D80`, `0x80C109A0`, `0x80C38FD0`, `0x80C2C8A0`,
//!   `0x80C3DAB0`), the edge marker and countdown helpers (`0x80C0FEB0`,
//!   `0x80C517B0`, `0x80C517F0`), the motion integrator (`0x80C52670`), the
//!   three flag helpers (`0x80C56240`, `0x80C56270`, `0x80C56910`), the
//!   partner-handle forwarder (`0x80C43670`), the five-link resolver
//!   (`0x80C15A20`) and its name comparator (`0x80C15B00`);
//! * the wave-23 chain and damage cluster: fourteen remaining five-link
//!   `+0x30` resolvers (`0x80C18390`, `0x80C213C0`, `0x80C293C0`,
//!   `0x80C2C150`, `0x80C2E290`, `0x80C2FEB0`, `0x80C32150`, `0x80C34AD0`,
//!   `0x80C37AB0`, `0x80C3D3A0`, `0x80C42A80`, `0x80C46640`, `0x80C4A670`,
//!   `0x80C4F1A0`), eight of their name comparators (`0x80C18470`,
//!   `0x80C214A0`, `0x80C294A0`, `0x80C2C230`, `0x80C2E370`, `0x80C2FF90`,
//!   `0x80C32230`, `0x80C34BB0`), the partner handle forwarder `0x80C47210`,
//!   the controller step `0x80C18970` and the word swap `0x80C1DF40`;
//! * the wave-24 constructor/aim/release cluster: the 1,056-byte actor
//!   constructor `0x80C21BC0`, the vertical aim clamp `0x80C43B20` and its
//!   elevation selector `0x80C44110`, the contact/travel update `0x80C54050`,
//!   the two seven-slot effect sweeps `0x80C2EBE0`/`0x80C30940`, the last five
//!   name comparators (`0x80C37B90`, `0x80C3D480`, `0x80C42B60`, `0x80C46720`,
//!   `0x80C4F280`), the magic-attack state entry `0x80C39000`, and thirteen
//!   release wrappers (`0x80C0DF20`, `0x80C0DF80`, `0x80C21180`, `0x80C21730`,
//!   `0x80C29270`, `0x80C2C010`, `0x80C2E150`, `0x80C2FCF0`, `0x80C2FD50`,
//!   `0x80C51D20`, `0x80C51EC0`, `0x80C55330`, `0x80C554D0`).
//! * the wave-25 close-out cluster: the 444-byte Kameck route population
//!   `0x80C51520`, the seven remaining `0x8015F800` release wrappers
//!   (`0x80C09D20`, `0x80C31F90`, `0x80C31FF0`, `0x80C348F0`, `0x80C34950`,
//!   `0x80C3D190`, `0x80C428F0`), the four-byte `0x80C51460` thunk
//!   `0x80C51450`, the one-call hook `0x80C2C8D0`, the four constant-`1`
//!   callbacks (`0x80C189D0`, `0x80C35140`, `0x80C3E360`, `0x80C46D10`), the
//!   empty hook `0x80C001F0`, and ten `0x802DCBFC` destructor adapters
//!   (`0x80C04AD0`, `0x80C04B00`, `0x80C06B20`, `0x80C06B50`, `0x80C0A070`,
//!   `0x80C0A0A0`, `0x80C0E2F0`, `0x80C0E320`, `0x80C11C10`, `0x80C11C40`);
//! * the wave-26 state-id factory tables: the twelve Castle Iggy entries
//!   (`0x80C04790..0x80C04840`) called by the Iggy registrar and the twelve
//!   Castle Roy entries (`0x80C15880..0x80C15930`) called by the Roy
//!   registrar; every body is a single constant return.
//! * the wave-27 factory and adapter close-out: the eight remaining Castle Roy
//!   entries (`0x80C11DF0..0x80C11E60`) that complete the registrar's
//!   twenty-state table, Larry's nine entries (`0x80C34D30..0x80C34D80` and
//!   `0x80C379A0..0x80C379C0`), the three Koopa demo-cage entries
//!   (`0x80C29650..0x80C29670`), and the four `0x802DCBFC` destructor
//!   adapters (`0x80C15BC0`, `0x80C15BF0`, `0x80C37C50`, `0x80C37C80`).
//! * the wave-28 Morton factory and adapter close-out: the fourteen remaining
//!   Morton state-id factories (`0x80C42CE0..0x80C42D60`,
//!   `0x80C46510..0x80C46550`) that complete the table registered by
//!   `0x80C45810`, plus the three `0x802DCBFC` destructor pairs
//!   (`0x80C42C20`/`0x80C42C50`, `0x80C467E0`/`0x80C46810`,
//!   `0x80C4A810`/`0x80C4A840`).
//! * the wave-29 Roy/Wendy factory and Larry adapter close-out: the seventeen
//!   Roy state-id factories (`0x80C468E0..0x80C46960`,
//!   `0x80C4A510..0x80C4A580`) that complete the table registered by
//!   `0x80C49540`, five Wendy factories (`0x80C4A8F0..0x80C4A930`), and the
//!   Larry `0x802DCBFC` destructor pair (`0x80C34C70`/`0x80C34CA0`).
//! * the wave-30 Wendy factory close-out and adapter pairs: the twelve
//!   remaining Wendy state-id factories (`0x80C4F000..0x80C4F0B0`) that
//!   complete the table registered by `0x80C4E010`, plus six `0x802DCBFC`
//!   destructor pairs (`0x80C1C630`/`0x80C1C660`,
//!   `0x80C29560`/`0x80C29590`, `0x80C2C2F0`/`0x80C2C320`,
//!   `0x80C2E430`/`0x80C2E460`, `0x80C30050`/`0x80C30080`,
//!   `0x80C322F0`/`0x80C32320`).
//! * the wave-31 factory and adapter close-out: the thirteen state-id factories
//!   (`0x80C1C2E0..0x80C1C3A0`) and the five remaining `0x802DCBFC` destructor
//!   pairs (`0x80C18530`/`0x80C18560`, `0x80C21560`/`0x80C21590`,
//!   `0x80C2A330`/`0x80C2A360`, `0x80C3D540`/`0x80C3D570`,
//!   `0x80C4F340`/`0x80C4F370`). With these ten forwarders every `0x802DCBFC`
//!   adapter in the module (44 in total) is translated.
//! * the wave-34 final factory sweep: the last eighty-three 12-byte
//!   constant/address factories, in eleven runs - `0x80C32050`/`0x80C32060`,
//!   `0x80C349B0..0x80C349E0`, `0x80C3D620..0x80C3D720`,
//!   `0x80C118F0..0x80C11980`, `0x80C18230..0x80C182A0`,
//!   `0x80C185F0..0x80C18630`, `0x80C1C6C0..0x80C1C730`,
//!   `0x80C06820..0x80C06890`, `0x80C09D80..0x80C09DE0`,
//!   `0x80C0DFE0..0x80C0E060` and `0x80C42950..0x80C42990` - plus the
//!   `0x80C38230` virtual-dispatch wrapper, which is the only body in the
//!   sweep with real control flow.
//! * the wave-107 truncated-export recovery: the eight bodies whose Ghidra C
//!   export stops at `halt_baddata()` but whose raw REL text is intact - the
//!   28-byte spawn helper `0x80C32660`, the four 72-byte `+0x164` float/binder
//!   initializers (`0x80C389B0`, `0x80C38A00`, `0x80C3DFE0`, `0x80C3E030`) and
//!   the three four-byte tail branches (`0x80C336F0`, `0x80C3AF50`,
//!   `0x80C3AF60`).
//! * the wave-113 truncated-export close-out: the two remaining bodies in the
//!   `0x80C40000` bucket whose C export truncates - the four-byte
//!   `0x800AD4F0` thunk `0x80C4C160` and the 16-byte `+0x2E1` clear/mode-reset
//!   `0x80C4FDE0`, both decoded from the raw REL text.
//! * the wave-114 truncated-export close-out: the two remaining bodies in the
//!   `0x80C50000` bucket - the 20-byte `+0x14` slot reloader `0x80C512F0` and
//!   the 24-byte route sampler `0x80C51430`, decoded from the raw REL text with
//!   their call targets taken from the REL relocation stream.
//! * the wave-117 truncated-export close-out: the last remaining body in the
//!   `0x80C00000` bucket - the 8-byte `+0x770` handle resolver `0x80C0B510`,
//!   decoded from the raw REL text; its tail target, taken from the REL
//!   relocation stream, is the `main.dol` bank lookup `0x80162D00`.
//! * the wave-118 truncated-export close-out: the last remaining body in the
//!   `0x80C20000` bucket - the 40-byte position-effect spawner `0x80C228A0`,
//!   decoded from the raw REL text; its tail target, taken from the REL
//!   relocation stream, is the `main.dol` effect factory `0x80064610`.
//!
//! The eight registrars are the strongest evidence in this REL: every one is
//! tied to a `daEnBoss..._c::StateID_...` string that Ghidra recovered from the
//! data section. Together they register 113 state descriptors, each with the
//! same nine-word copy pattern.
//!
//! ## Start here
//!
//! [`fn_80c00160`] shows how the global state list is linked, and
//! [`fn_80c03880`] is the first complete registrar (Iggy's 18 states). Read a
//! registrar together with the private `register_state` helper to see how the
//! repeated blocks map onto one call per state.
//!
//! For the wave-3 action runners, start with [`fn_80c2f0c0`] (six states, one
//! jump arc) and then read [`fn_80c32800`] (twelve states) to see how the same
//! shape scales. The two share the state counter at `+0x360` and the same
//! animation/animation-controller calls.
//!
//! For wave 4, start with [`fn_80c00d50`] and read the sled action family in
//! address order; the shared model-transform ritual is [`fn_80c01120`]. The
//! large phase dispatchers are [`fn_80c10610`] and [`fn_80c23fd0`].
//!
//! For wave 5, start with [`fn_80c00240`] (the Iggy constructor and its
//! controller elements), then read the two aim solvers [`fn_80c23680`] and
//! [`fn_80c239c0`] together with the heading primitives [`fn_80c12790`] and
//! [`fn_80c23940`]; [`fn_80c0f830`] is the shortest complete `damage`-clip
//! entry.
//!
//! For wave 6, start with [`fn_80c34d90`] (a complete per-boss constructor)
//! and compare it with [`fn_80c42d70`] and [`fn_80c4a940`]. Then read
//! [`fn_80c21fe0`] (the castle phase dispatcher that calls both aim solvers),
//! and [`fn_80c27230`]/[`fn_80c27860`] for the aiming and multi-step fire
//! scripts. The heading helpers are [`fn_80c120d0`] (transform rebuild),
//! [`fn_80c13560`] (bounded ratio) and [`fn_80c27400`] (heading window).
//!
//! For wave 10, start with [`fn_80c06b80`] and [`fn_80c0a0d0`] (the two
//! constructors), then read [`fn_80c07990`]/[`fn_80c07b90`] (clip-and-state
//! entries) and [`fn_80c07a80`]/[`fn_80c081b0`] (the two per-frame handlers).
//! [`fn_80c0e4c0`] builds the six phase objects and is the widest body in the
//! pass.
//!
//! For wave 13, start with [`fn_80c1c740`] (the `0x1238`-byte constructor) and
//! [`fn_80c1c690`] (its factory), then read [`fn_80c1dbc0`] and
//! [`fn_80c1e420`] (the two per-frame handlers) together with the collision
//! box test [`fn_80c1d2d0`]. The three base constructors [`fn_80c37cb0`],
//! [`fn_80c46840`] and [`fn_80c4a870`] repeat the same skeleton.
//!
//! For wave 15, start with [`fn_80c215c0`] (the widest constructor in the pass)
//! and its three `0x128` element methods [`fn_80c21770`], [`fn_80c217d0`] and
//! [`fn_80c21840`]. Then read the two state entries [`fn_80c2e5c0`] and
//! [`fn_80c30240`] together with the per-frame handler [`fn_80c316d0`], which
//! shows the same `+0x360` state counter used by the wave-3 runners. The
//! Morton damage relay [`fn_80c47340`] is the closest sibling of the wave-14
//! [`fn_80c43860`] relay and differs only in stride, offset and timer.
//!
//! For wave 16, start with [`fn_80c4b9f0`] (the `jumpA` phase entry) and then
//! read [`fn_80c56720`], which shows how the input bit at `+0x70` selects the
//! attack vector before the position integration. The six companion spawners
//! [`fn_80c2e8d0`], [`fn_80c2e980`], [`fn_80c2eac0`], [`fn_80c30760`],
//! [`fn_80c30820`] and [`fn_80c32680`] are the direct callees of the wave-15
//! state entries. The shortest complete collision body is [`fn_80c543b0`];
//! [`fn_80c05200`] is the route-node selector and [`fn_80c050d0`] the
//! fall-step predictor that feeds it.
//!
//! For wave 17, start with [`fn_80c38fc0`] and its three callers
//! [`fn_80c38b50`], [`fn_80c38bc0`] and [`fn_80c38ee0`]: they are the complete
//! state enter/exit hook set for the `+0xEB8` counter. Then read the flag
//! helpers [`fn_80c561e0`] and [`fn_80c562a0`], which show how `+0x70` gates
//! the `+0x150` countdown and the vtable at `+4`. The damage selectors
//! [`fn_80c3e4c0`] and [`fn_80c476d0`] are the shortest complete collision
//! responses in the pass; [`fn_80c41490`] is the wave-16 `face_1` helper with
//! the joint handed in directly.
//!
//! For wave 20, start with [`fn_80c0a910`] and [`fn_80c0add0`]: they are the two
//! halves of the same `0x1118` effect rig (spawn/relink and per-frame chain
//! placement). [`fn_80c0ab10`] is the `3 x 8` tile probe that can fire the rig
//! once, and [`fn_80c1d430`]/[`fn_80c1d550`] are the two 64-slot proximity
//! scans. Read [`fn_80c2a390`] and [`fn_80c34cd0`] as the two constructors of
//! the pass, then [`fn_80c30560`] for the ring spawn and [`fn_80c53ec0`] for
//! the phase selector that the wave-19 transition uses.
//!
//! For wave 22, start with the four factories [`fn_80c2e490`],
//! [`fn_80c300b0`], [`fn_80c32350`] and [`fn_80c42c80`]. The Kameck route pair
//! [`fn_80c51460`]/[`fn_80c516e0`] and the tile probe [`fn_80c56ec0`] show the
//! remaining route/collision path in this REL. The shortest complete
//! phase entries are [`fn_80c2c8a0`] and [`fn_80c38fd0`]; [`fn_80c15a20`] and
//! [`fn_80c15b00`] were the wave-22 chain resolver/comparator pair.
//!
//! For wave 23, start with [`fn_80c47210`] (partner handle forward) and
//! [`fn_80c18970`] (controller step). The repeated chain family is documented
//! once in [`fn_80c18390`] and [`fn_80c18470`]; the other bodies of that family
//! differ only in their address.
//!
//! For wave 24, start with [`fn_80c21bc0`] (the actor constructor and its five
//! `0xA4`-byte sub-objects), then read the aim pair [`fn_80c43b20`] and
//! [`fn_80c44110`]. [`fn_80c54050`] is the contact/travel sibling of
//! [`fn_80c52730`]; the two effect sweeps [`fn_80c2ebe0`] and [`fn_80c30940`]
//! differ only in their slot window and constants. The release wrappers are
//! documented once in [`fn_80c09cc0`] and [`fn_80c53800`].
//!
//! For wave 26, start with [`fn_80c04790`] and [`fn_80c15880`]: they are the
//! first entries of the two complete state-id factory tables. Read them next
//! to `register_state` and the two registrars [`fn_80c03880`] (Iggy) and
//! [`fn_80c146b0`] (Roy); each factory's value lands in the state's `+0x30`
//! word. Twenty entries return an opaque `0x8035...` id and four return the
//! address of a word in this REL's BSS.
//!
//! For wave 27, start with [`fn_80c11df0`]: it is the first of eight Castle
//! Roy entries that all return the same opaque word and, together with the
//! wave-26 twelve at [`fn_80c15880`], complete the registrar's twenty-state
//! table. Then compare the two Larry blocks [`fn_80c34d30`] and
//! [`fn_80c379a0`] with the three cage entries [`fn_80c29650`], and finish with
//! the Castle Roy adapter pair [`fn_80c15bc0`], whose hidden `r12` adjustment
//! is documented per entry.
//!
//! For wave 28, start with [`fn_80c42ce0`]: the first of the fourteen Morton
//! entries called by [`fn_80c45810`]. Nine of them share the opaque
//! `0x80377A04` word; the five at [`fn_80c46510`] return distinct ids. Then
//! read the three adapter pairs [`fn_80c42c20`] (Morton), [`fn_80c467e0`]
//! (Roy) and [`fn_80c4a810`] (Wendy); each pair brackets the `+0x18` and
//! `+0x24` hidden-`r12` adjustments.
//!
//! For wave 31, start with [`fn_80c1c2e0`]: it is the first of thirteen
//! consecutive constant-return factories (`0x80C1C2E0..0x80C1C3A0`) whose
//! owner is not named by this module. Then read [`fn_80c18530`] and
//! [`fn_80c18560`]: they are the first of the last five destructor pairs, and
//! their `+0x18`/`+0x24` immediates were verified in the raw REL text.
//!
//! For wave 32, start with [`fn_80c3d1f0`]: it opens a whole thirteen-body
//! constant-return run (`0x80C3D1F0..0x80C3D2B0`) between the runner
//! [`fn_80c3d190`] and the next handler family. Then read [`fn_80c37d60`]: it
//! opens a nine-body run (`0x80C37D60..0x80C37DE0`) that returns the same
//! `0x80377A04` word from every entry and sits immediately before the Larry
//! actor constructor [`fn_80c37df0`].
//!
//! For wave 33, start with [`fn_80c211e0`]: it opens the sixteen-body run at
//! `0x80C211E0..0x80C212D0`, the widest of the six factory runs that this pass
//! takes from the `0x80C20000` bucket. Then read [`fn_80c218d0`], whose sixteen
//! entries all return the shared `0x80377A04` word; the single factory
//! [`fn_80c292d0`], the four-body run at [`fn_80c2a4a0`], the six-body run at
//! [`fn_80c2c430`] and the pair at [`fn_80c2fdb0`] follow the same shape.
//!
//! For wave 34, start with [`fn_80c32050`]: it opens the last two-body factory
//! run in the `0x80C30000` bucket. The seventeen-entry run at
//! [`fn_80c3d620`] is the widest of the pass. Then read the `0x80C10000`
//! runs, headed by [`fn_80c118f0`] (ten bodies), [`fn_80c18230`] (eight),
//! [`fn_80c185f0`] (five) and [`fn_80c1c6c0`] (eight); the `0x80C00000`
//! runs, headed by [`fn_80c06820`] (eight), [`fn_80c09d80`] (seven) and
//! [`fn_80c0dfe0`] (nine); and the five-body `0x80C40000` run at
//! [`fn_80c42950`]. [`fn_80c38230`] is the one non-factory body of the pass.
//!
//! For wave 107, start with [`fn_80c389b0`]: it shows the four-float copy into
//! `+0x164..+0x170` and the five-argument `0x8006D090` binder, which
//! [`fn_80c38a00`] repeats with the next floats and the
//! `0x80C584F4`/`0x80C58500`/`0x80C58510` descriptor triple and
//! [`fn_80c3dfe0`]/[`fn_80c3e030`] repeat with the `0x80C687xx` triple.
//! [`fn_80c32660`] is the smallest complete spawn helper in the module, and
//! [`fn_80c336f0`] is the one thunk whose target is already translated.
//!
//! For wave 114, start with [`fn_80c51430`]: it is the clearest example of the
//! EABI point this module's recoveries keep running into - a `float` first
//! argument occupies `f1`, so the two integer arguments land in `r3` and `r4`
//! and the `r5` reused as the float-literal base is *not* an argument. Read it
//! next to [`fn_80c512f0`], which shows the same five-instruction
//! load-and-tail-call shape with two plain integer arguments.
//!
//! For wave 117, read [`fn_80c0b510`]: it is the whole `0x80C00000` remainder,
//! an eight-byte `lwz`/`b` accessor whose tail branch resolves to the
//! `main.dol` lookup `0x80162D00`. [`fn_80c191a0`] and [`fn_80c43670`] spell
//! the same read-then-lookup chain inline, and two of the four call sites pass
//! the resolved handle beside `this + 0x774`, which is the handle/vector pair
//! that this accessor feeds.
//!
//! For wave 118, read [`fn_80c228a0`]: it is the whole `0x80C20000` remainder,
//! a ten-instruction position-effect spawner whose tail branch resolves to the
//! `main.dol` effect factory `0x80064610`. Its `+0x76C` phase word selects
//! variant `0x10` when the phase is zero and `0x11` otherwise. The two aim
//! scripts [`fn_80c27230`] and [`fn_80c27860`] now call it directly and pass
//! the position vector they sampled with `0x800E7880`; the returned handle
//! feeds `0x806BAEB0` with the clamped heading.
//!
//! ## State-registration data model
//!
//! All eight registrars use the same shapes (`// observed:` in every block):
//!
//! | object | offset | meaning |
//! |---|---|---|
//! | state | `+0x00` | vtable pointer |
//! | state | `+0x0C..+0x2C` | nine descriptor words, copied with a 12-byte rotation |
//! | state | `+0x30` | optional state-id/callback result (only some state families) |
//! | descriptor | `+0x00..+0x20` | nine source words |
//! | list node | `+0x00` | next node |
//! | list node | `+0x04` | per-state runner function pointer |
//! | list node | `+0x08` | state object |
//!
//! The copy rotation is fixed: state `+0x0C` reads descriptor `+0x18`, state
//! `+0x10` reads `+0x1C`, state `+0x14` reads `+0x20`, state `+0x18` reads
//! `+0x0C`, state `+0x1C` reads `+0x10`, state `+0x20` reads `+0x14`, state
//! `+0x24` reads `+0x00`, state `+0x28` reads `+0x04`, and state `+0x2C`
//! reads `+0x08`. It is documented once in `copy_state_descriptor`.
//!
//! The list head is the first word of this REL's BSS: `0x80C6C900`.
//!
//! ## Action-runner data model
//!
//! The six large functions added in wave 3 share one actor layout
//! (`// inferred:` from the repeated field accesses; every offset is exact and
//! comes straight from the export):
//!
//! | offset | meaning |
//! |---|---|
//! | `+0x60` | actor class vtable (`+0x3F0`, `+0x3F4`, `+0x3F8` action slots) |
//! | `+0x102` | 16-bit animation/action selector |
//! | `+0x348` | byte flag reset or set at a state transition |
//! | `+0x360` | 32-bit action-state counter; each runner dispatches on it |
//! | `+0x544` | animation-controller object (`+0x24` plays a clip id) |
//! | `+0x600` | model root used for animation-name lookup |
//! | `+0x604` | model object; vtable slot `+0x1C` updates it every frame |
//! | `+0x644` | animation object tested and rebound at each transition |
//! | `+0xAC/+0xB0/+0xB4` | position x/y/z |
//! | `+0xE8/+0xEC` | horizontal speed / vertical velocity |
//! | `+0x114` | per-frame vertical acceleration |
//!
//! Each state performs the same ritual: call the per-frame virtual update,
//! test whether the current clip finished (`0x80169020`), bind a clip by name
//! (`0x8023A0B0` then `0x801651F0`), set the clip's blend parameters, and
//! increment `+0x360`. States 3/4 and 9/10 in the jump family also integrate a
//! vertical arc by hand to derive the horizontal speed written to `+0xE8`.
//!
//! ## Dependencies
//!
//! [`crate::platform`] supplies volatile byte/word access and the `call0..call6`
//! shims. Everything outside this file is kept as a raw address. Names such as
//! `fn_80c046d0` are reconstruction names, not Nintendo symbols; the REL has no
//! symbol table.
//!
//! ## Unknowns and deferred work
//!
//! * `// unknown:` the exact roles of the imported DOL helpers called by the
//!   registrars (`0x802DCD50/64/68/6C` lock variants and
//!   `0x802DCD9C/B0/B4/B8` unlock variants). They bracket static initialization
//!   and are called with no arguments.
//! * `// unknown:` the meaning of the `0x8035...`/`0x8037...` values returned by
//!   the state-id factories. They are stored in an object field, not called.
//!   The Castle Iggy and Castle Roy tables are now translated at
//!   [`fn_80c04790`] and [`fn_80c15880`]; the constants remain opaque.
//! * `// unknown:` most vtable slots and object fields touched by the model
//!   loaders. The offsets and call arguments are exact; the roles are inferred
//!   from the `g3d/...brres` strings and from neighbouring functions.
//! * `// unknown:` the release callback `0x80C00200` is exported with a
//!   zero-argument call to `0x802B9280`, unlike its eight sibling runners that
//!   pass the object. It is translated literally and marked `partial`.
//! * `// unknown:` the five recursive probes in `0x80C04930` are virtual calls
//!   whose export shows no arguments. The receiver may travel in `r3`; only the
//!   call address and the `== 0` test are proven.
//! * `// unknown:` the paired-single/GQR preamble Ghidra printed at the top of
//!   `0x80C22CA0` is decompiler noise (register spills and `ldexpf` scaling).
//!   It is documented, not translated; the gameplay body after it is.
//! * `// unknown:` the numeric values behind the `DAT_80c57...`, `DAT_80c580...`
//!   and `DAT_80c581...` motion constants are not present in the C export.
//!   Every read is kept as a memory load from its original address.
//! * `// unknown:` the remaining wave-4 callee `0x80C0EBF0` is still
//!   untranslated; its call site keeps the raw address so the surrounding
//!   control flow stays readable. `0x80C23B60`, `0x80C243F0`, `0x80C33A20`,
//!   `0x80C43E90` and `0x80C43EF0` are translated in the wave-5 section.
//! * `// unknown:` `0x80C23FD0` and `0x80C10610` were compiled from
//!   paired-single code. The GQR save/restore and `ldexpf` blocks Ghidra prints
//!   are compiler bookkeeping and are not translated; the gameplay body after
//!   them is complete.
//! * `// inferred:` `0x80C228A0` is now [`fn_80c228a0`]. Its `+0x76C` word is the
//!   castle phase selector used by [`fn_80c23fd0`]; the body only tests it for
//!   zero, and the second argument is the position pointer sampled by the two
//!   aim scripts. The effect id `0x105` and the `0x10`/`0x11` variants remain
//!   opaque object kinds (see the wave-16 note below).
//! * `// unknown:` `0x80C23CD0` is now [`fn_80c23cd0`]; its caller supplies the
//!   actor and consumes the published pointer. The export drops the argument
//!   and return registers, so the caller signature is the evidence.
//! * Deferred: `0x80C04C70` (the array constructor paired with
//!   [`fn_80c00200`]) and the remaining action/model cluster after
//!   `0x80C4E010`.
//! * `// unknown:` `0x80C0A330` is passed as the element constructor of the
//!   second array in [`fn_80c0a0d0`] but is not a separate entry in
//!   `functions.tsv`; the raw address is kept.
//! * `// unknown:` `0x80C3F840` (called by [`fn_80c0b9e0`]) and `0x80C38900`
//!   (called by [`fn_80c081b0`]) remain untranslated; both call sites keep the
//!   raw address.
//! * `// unknown:` the list probes `0x80C1D350` and `0x80C1D430` are now
//!   [`fn_80c1d350`] and [`fn_80c1d430`] and are called with explicit
//!   arguments. The sibling `0x80C4FDE0` is now [`fn_80c4fde0`];
//!   `0x80160AE0` (called by [`fn_80c509b0`]) is an imported helper whose role
//!   is inferred from its arguments.
//! * `// unknown:` the wave-16 spawn types `0x128`, `0x12A`, `0x137`, `0x186`,
//!   `0x19D`, `0x12C`, `0x12D`, `0x107` and `0x105` are opaque object kinds.
//!   The spawn helper `0x80064610`/`0x80064680` argument order and the
//!   `+0x738` owner word are observed, not named.
//! * `// unknown:` `0x80663290` is an imported thunk tested by
//!   [`fn_80c32680`]; its meaning is not proven. `0x806B7690` is called by
//!   [`fn_80c4b230`] with no printed argument; the selected object is passed by
//!   convention.
//! * `// unknown:` class slots `+0x314`, `+0x3F0`, `+0x3F4`, `+0x4B4` and
//!   `+0x620` return single-precision values or objects whose exact roles are
//!   not proven. Their call sites keep the original slot numbers.
//! * `// unknown:` the BSS name at `0x80C706C4` (used by [`fn_80c43fd0`]) and
//!   the DOL names `0x803585C4`/`0x80358204` (used by [`fn_80c477b0`]) are
//!   runtime-initialized class descriptors, not strings in the REL image.
//! * `// unknown:` the route manager passed in `r3` to [`fn_80c05200`] is
//!   unnamed; only the node table at `+0xE98`, the current index at `+0xEAC`
//!   and the five-node bound are proven.
//! * `// unknown:` the wave-17 helpers `0x800A4270` (position conversion),
//!   `0x8009B540` (base frame update), `0x800A9EC0`, `0x800A9190`,
//!   `0x800A9280`, `0x800A99D0` (sound/hook entries) and `0x80C43900`
//!   (the `+0xE7C` countdown target) are called by raw address; their exact
//!   roles are not proven.
//! * `// unknown:` `0x80162D50` is printed with only the object type in
//!   [`fn_80c4b870`]; the sibling [`fn_80c4b0e0`] proves the second argument
//!   is the previous object, so the translation walks the list with that
//!   cursor.
//! * `// unknown:` the BSS words `0x80C6FF7C` and `0x80C702BC` passed to
//!   class slot `+0xD4` in [`fn_80c3e4c0`] are runtime-initialized
//!   descriptors, not strings in the REL image.
//! * `// unknown:` `0x80377A04`, returned by the eight Castle Roy factories,
//!   six of Larry's nine factories and all three Koopa demo-cage factories
//!   added in wave 27. It is an opaque id stored at state `+0x30`, never
//!   called or dereferenced by these exports; the three remaining Larry
//!   factories return distinct `0x8035....` words.
//! * Deferred after wave 27: 211 state-id factories and 31 `0x802DCBFC`
//!   adapters, plus the fourteen truncated or thunk exports listed in
//!   `docs/COVERAGE_WAVE27_BOSSES.md`.
//! * Deferred after wave 31 (historical): 150 state-id factories and no
//!   `0x802DCBFC` adapters remained, plus the same fourteen truncated or thunk
//!   exports.
//! * Deferred after wave 34: no state-id factory and no `0x802DCBFC` adapter
//!   remains. The only untranslated inventory entries are the fourteen
//!   truncated or thunk exports listed in `docs/COVERAGE_WAVE34_BOSSES.md`;
//!   every one of them stops at `halt_baddata()` before its body is complete.
//! * `// unknown:` the owner registrar of the wave-34 factory runs. No
//!   decompiled caller and no data-section relocation in this module names
//!   them, so only the literal returns are proven. Eighteen of the bodies
//!   return the fixed address of a module-image word (`DAT_80c6f...`,
//!   `DAT_80c70...`); the exports never dereference those words.
//! * `// unknown:` the owner of the thirteen `0x80C1C2E0..0x80C1C3A0`
//!   factories. No decompiled caller and no data-section relocation in this
//!   module names the run, so only the constant returns are proven.
//! * Deferred after wave 118: none. `0x80C0B510` (8 bytes) and `0x80C228A0`
//!   (40 bytes), the last two `halt_baddata()` exports, are now
//!   [`fn_80c0b510`] and [`fn_80c228a0`], recovered from the raw REL text with
//!   the method used by waves 107, 113, 114 and 117.
//!
//! No lib.rs, mod.rs, Cargo.toml or platform.rs edits are part of this module.

pub(crate) use crate::game::bases::interface_call;
pub(crate) use crate::platform;

/// First word of this REL's BSS: head of the module-global state list.
///
/// `// observed:` every registrar passes its three-word node to
/// [`fn_80c00160`], which links it here; [`fn_80c00180`] walks and clears it.
pub(crate) const STATE_LIST_HEAD: usize = 0x80C6_C900;

/// `main.dol` constructor called as `(state, name)` before the descriptor copy.
///
/// `// inferred:` it initializes the state's name/id sub-object, because every
/// registrar calls it exactly once per state and passes the `StateID` string.
pub(crate) const STATE_NAME_CTOR: usize = 0x8015_F7C0;

/// Calls a no-argument function and keeps its `u32` return value.
///
/// `crate::platform::call0` intentionally models the void-call form and drops
/// the return register. The state-id factories in this module return a value
/// (`uVar10 = FUN_...();`), so this local shim preserves `r3` instead.
///
/// # Safety
/// `addr` must point to a function with the PowerPC EABI no-argument form.
///
/// # Confidence
/// high - mechanical ABI shim; the same pattern appears in other lanes.
pub(crate) unsafe fn call0_ret(addr: usize) -> u32 {
    let f = crate::platform::guest_fn!(addr, fn() -> u32);
    f()
}

/// Copies the nine-word descriptor with the rotation observed in all 113 state
/// blocks.
///
/// The source is a contiguous 9-word table (`src + 0x00..+0x20`). The
/// destination state stores those words in the rotated order shown below. The
/// rotation is identical across all eight bosses, so it is implemented once.
///
/// # Safety
/// `src..src+0x24` must be readable and `dst+0x0C..dst+0x30` writable.
///
/// # Confidence
/// high - the same nine moves appear in every registrar block.
pub(crate) unsafe fn copy_state_descriptor(dst: usize, src: usize) {
    platform::write_u32(dst + 0x0C, platform::read_u32(src + 0x18));
    platform::write_u32(dst + 0x10, platform::read_u32(src + 0x1C));
    platform::write_u32(dst + 0x14, platform::read_u32(src + 0x20));
    platform::write_u32(dst + 0x18, platform::read_u32(src + 0x0C));
    platform::write_u32(dst + 0x1C, platform::read_u32(src + 0x10));
    platform::write_u32(dst + 0x20, platform::read_u32(src + 0x14));
    platform::write_u32(dst + 0x24, platform::read_u32(src + 0x00));
    platform::write_u32(dst + 0x28, platform::read_u32(src + 0x04));
    platform::write_u32(dst + 0x2C, platform::read_u32(src + 0x08));
}

/// Registers one boss state: name construction, descriptor copy, optional
/// state-id factory, then list insertion.
///
/// This is the body shared by the repeated block in every `StateID` registrar.
/// `callback_factory == 0` means the state has **no** `+0x30` field; the first
/// and last state families in several bosses use the 0x30-byte form, while the
/// middle action families use the 0x34-byte form.
///
/// The original orders the independent vtable/descriptor stores differently in
/// a few blocks; this helper always writes the vtable first, then the nine
/// descriptor words. Every store and every call is preserved.
///
/// # Safety
/// `state`, `desc` and `node` must point to the writable synthetic-BSS objects
/// named by their addresses; `name` and `callback_factory` must be readable
/// code/data addresses.
///
/// # Confidence
/// high - matches every one of the 113 observed blocks.
pub(crate) unsafe fn register_state(
    state: usize,
    desc: usize,
    vtable: usize,
    callback_factory: usize,
    runner: usize,
    node: usize,
    name: usize,
) {
    // The original evaluates the factory before constructing the state name.
    let callback_value = if callback_factory != 0 {
        call0_ret(callback_factory)
    } else {
        0
    };

    platform::call2(STATE_NAME_CTOR, state as u32, name as u32);
    platform::write_u32(state, vtable as u32);
    copy_state_descriptor(state, desc);

    if callback_factory != 0 {
        platform::write_u32(state + 0x30, callback_value);
    }

    fn_80c00160(state, runner, node);
}

// ---------------------------------------------------------------------------
// Module entry and state-list primitives (0x80C000F0..0x80C001E8)
// ---------------------------------------------------------------------------

/// REL entry point: hands the module's constructor table to the DOL runtime.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `entry`, address `0x80C000F0`, size 44 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c000f0_entry.c`.
///
/// # Arguments
/// None. The REL prolog is entered by the game's `OSLink`-style loader.
///
/// # Side effects
/// Calls the `main.dol` table walker at `0x80160A20` with the address of the
/// module's function-pointer table (`0x80C5711C`), then calls the empty
/// [`fn_80c001e0`]. The table walker is what eventually reaches the eight
/// registrars in this file.
///
/// # Safety
/// Must run only after the REL has been relocated to its real base. The
/// synthetic image is not directly executable.
///
/// # Confidence
/// high - entry stub is unambiguous; the table-walker role is inferred.
pub unsafe fn fn_80c000f0() {
    platform::call1(0x8016_0A20, crate::platform::rel(0x80C5_711C));
    fn_80c001e0();
}

/// Links one state node at the front of the module-global list.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00160`, address `0x80C00160`, size 28 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00160_FUN_80c00160.c`.
///
/// # Arguments
/// * `state` - state object, stored in the node's third word.
/// * `runner` - per-state runner, stored in the node's second word.
/// * `node` - three-word list node (`next`, `runner`, `state`).
///
/// # Side effects
/// Writes node `+0x00/+0x04/+0x08` and updates the head at
/// `0x80C6C900`. `node` must be distinct from the current head.
///
/// # Safety
/// `node..node+0x0C` must be writable.
///
/// # Confidence
/// high - the four stores are exact.
pub unsafe fn fn_80c00160(state: usize, runner: usize, node: usize) {
    let head = platform::read_u32(crate::platform::rel(STATE_LIST_HEAD));
    platform::write_u32(node, head);
    platform::write_u32(node + 0x04, runner as u32);
    platform::write_u32(node + 0x08, state as u32);
    platform::write_u32(crate::platform::rel(STATE_LIST_HEAD), node as u32);
}

/// Walks and destroys every state node, calling each node's runner with `-1`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00180`, address `0x80C00180`, size 84 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00180_FUN_80c00180.c`.
///
/// # Side effects
/// For each node: reads `next`, advances the head first, then calls
/// `runner(state, 0xFFFFFFFF)`. The head is therefore already advanced if the
/// runner observes it. Stops when the head is null.
///
/// # Safety
/// The runner pointers must be valid PowerPC code and every state must accept
/// the `(state, -1)` convention.
///
/// # Confidence
/// high - loop order and the `-1` argument are exact.
pub unsafe fn fn_80c00180() {
    loop {
        let node = platform::read_u32(crate::platform::rel(STATE_LIST_HEAD)) as usize;
        if node == 0 {
            break;
        }
        let next = platform::read_u32(node);
        let runner = platform::read_u32(node + 0x04) as usize;
        let state = platform::read_u32(node + 0x08);
        platform::write_u32(crate::platform::rel(STATE_LIST_HEAD), next);
        platform::call2(runner, state, 0xFFFF_FFFF);
    }
}

/// Empty constructor hook called by [`fn_80c000f0`].
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c001e0`, address `0x80C001E0`, size 4 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c001e0_FUN_80c001e0.c`.
///
/// # Side effects
/// None. The Ghidra body is a bare `return`.
///
/// # Confidence
/// high - empty function.
pub(crate) unsafe fn fn_80c001e0() {}

/// Registers Wendy's 17 `daEnBossWendy_c` states.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c4e010`, address `0x80C4E010`, size 3,880 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4e010_FUN_80c4e010.c`.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the body has no incoming
///   register read and no return value.
///
/// # Side effects
/// Writes eight table words and fifteen state-id words, runs the guarded table
/// initialization keyed by `0x80C71100`, then registers seventeen 0x34-byte
/// states with vtable `0x80C6B8AC`, runner `0x80C4EFA0` and the
/// `0x80C4F0xx`/`0x80C4A9xx` factories.
///
/// # Safety
/// The table, state, descriptor and node ranges must be writable.
///
/// # Confidence
/// high - seventeen complete blocks plus exact table data.
pub unsafe fn fn_80c4e010() {
    // observed: eight static table words written before registration; role unknown.
    platform::write_u32(crate::platform::rel(0x80C6A75C), platform::read_u32(crate::platform::rel(0x80C58F74usize)));
    platform::write_u32(crate::platform::rel(0x80C6A760), platform::read_u32(crate::platform::rel(0x80C58FE8usize)));
    platform::write_u32(crate::platform::rel(0x80C6A764), platform::read_u32(crate::platform::rel(0x80C58F74usize)));
    platform::write_u32(crate::platform::rel(0x80C6A768), platform::read_u32(crate::platform::rel(0x80C58FF0usize)));
    platform::write_u32(crate::platform::rel(0x80C6A76C), platform::read_u32(crate::platform::rel(0x80C58F74usize)));
    platform::write_u32(crate::platform::rel(0x80C6A770), platform::read_u32(crate::platform::rel(0x80C59060usize)));
    platform::write_u32(crate::platform::rel(0x80C6A774), platform::read_u32(crate::platform::rel(0x80C58F74usize)));
    platform::write_u32(crate::platform::rel(0x80C6A778), platform::read_u32(crate::platform::rel(0x80C59064usize)));

    // observed: fifteen state-id words; 0x449 repeats as a separator value.
    platform::write_u32(crate::platform::rel(0x80C6AA30), 0x48B);
    platform::write_u32(crate::platform::rel(0x80C6AA38), 0x48C);
    platform::write_u32(crate::platform::rel(0x80C6AA40), 0x48D);
    platform::write_u32(crate::platform::rel(0x80C6AA48), 0x48E);
    platform::write_u32(crate::platform::rel(0x80C6AA50), 0x449);
    platform::write_u32(crate::platform::rel(0x80C6AA58), 0x48F);
    platform::write_u32(crate::platform::rel(0x80C6AA60), 0x484);
    platform::write_u32(crate::platform::rel(0x80C6AA68), 0x485);
    platform::write_u32(crate::platform::rel(0x80C6AA70), 0x486);
    platform::write_u32(crate::platform::rel(0x80C6AA78), 0x487);
    platform::write_u32(crate::platform::rel(0x80C6AA80), 0x449);
    platform::write_u32(crate::platform::rel(0x80C6AA88), 0x488);
    platform::write_u32(crate::platform::rel(0x80C6AA90), 0x489);
    platform::write_u32(crate::platform::rel(0x80C6AA98), 0x449);
    platform::write_u32(crate::platform::rel(0x80C6AAA0), 0x449);

    // observed: one-time table initialization guarded by 0x80C71100.
    if platform::read_u8(crate::platform::rel(0x80C71100)) == 0 {
        platform::write_u32(crate::platform::rel(0x80C6AB00), platform::read_u32(crate::platform::rel(0x80C58F78usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB04), platform::read_u32(crate::platform::rel(0x80C59068usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB08), platform::read_u32(crate::platform::rel(0x80C58FA0usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB0C), platform::read_u32(crate::platform::rel(0x80C59068usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB10), platform::read_u32(crate::platform::rel(0x80C58F78usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB14), platform::read_u32(crate::platform::rel(0x80C59008usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB18), platform::read_u32(crate::platform::rel(0x80C59008usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB1C), platform::read_u32(crate::platform::rel(0x80C59008usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB20), platform::read_u32(crate::platform::rel(0x80C58F78usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB24), platform::read_u32(crate::platform::rel(0x80C58F78usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB28), platform::read_u32(crate::platform::rel(0x80C58F7Cusize)));
        platform::write_u8(crate::platform::rel(0x80C71100), 1);
    }

    // observed: s__daEnBossWendy_c__StateID_DieFum_80c6b623 + 1
    register_state(crate::platform::rel(0x80C70CCC), crate::platform::rel(0x80C6B3C0), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F0B0), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70CC0), crate::platform::rel(0x80C6B624));
    // observed: s_daEnBossWendy_c__StateID_ShellOu_80c6b648
    register_state(crate::platform::rel(0x80C70D0C), crate::platform::rel(0x80C6B3E4), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F0A0), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70D00), crate::platform::rel(0x80C6B648));
    // observed: s_daEnBossWendy_c__StateID_Attack_80c6b670
    register_state(crate::platform::rel(0x80C70D4C), crate::platform::rel(0x80C6B408), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F090), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70D40), crate::platform::rel(0x80C6B670));
    // observed: s_daEnBossWendy_c__StateID_Jump_80c6b690
    register_state(crate::platform::rel(0x80C70D8C), crate::platform::rel(0x80C6B42C), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F080), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70D80), crate::platform::rel(0x80C6B690));
    // observed: s_daEnBossWendy_c__StateID_BigJump_80c6b6b0
    register_state(crate::platform::rel(0x80C70DCC), crate::platform::rel(0x80C6B450), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F070), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70DC0), crate::platform::rel(0x80C6B6B0));
    // observed: s_daEnBossWendy_c__StateID_DemoAwa_80c6b6d4
    register_state(crate::platform::rel(0x80C70E0C), crate::platform::rel(0x80C6B474), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F060), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70E00), crate::platform::rel(0x80C6B6D4));
    // observed: s_daEnBossWendy_c__StateID_DemoAwa_80c6b6f8
    register_state(crate::platform::rel(0x80C70E4C), crate::platform::rel(0x80C6B498), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F050), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70E40), crate::platform::rel(0x80C6B6F8));
    // observed: s_daEnBossWendy_c__StateID_DemoIka_80c6b720
    register_state(crate::platform::rel(0x80C70E8C), crate::platform::rel(0x80C6B4BC), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F040), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70E80), crate::platform::rel(0x80C6B720));
    // observed: s_daEnBossWendy_c__StateID_DemoIka_80c6b748
    register_state(crate::platform::rel(0x80C70ECC), crate::platform::rel(0x80C6B4E0), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F030), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70EC0), crate::platform::rel(0x80C6B748));
    // observed: s_daEnBossWendy_c__StateID_DemoFal_80c6b770
    register_state(crate::platform::rel(0x80C70F0C), crate::platform::rel(0x80C6B504), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4A8F0), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70F00), crate::platform::rel(0x80C6B770));
    // observed: s_daEnBossWendy_c__StateID_DemoFal_80c6b794
    register_state(crate::platform::rel(0x80C70F4C), crate::platform::rel(0x80C6B528), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4A900), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70F40), crate::platform::rel(0x80C6B794));
    // observed: s_daEnBossWendy_c__StateID_DemoEsc_80c6b7b8
    register_state(crate::platform::rel(0x80C70F8C), crate::platform::rel(0x80C6B54C), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F020), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70F80), crate::platform::rel(0x80C6B7B8));
    // observed: s_daEnBossWendy_c__StateID_DemoEsc_80c6b7e0
    register_state(crate::platform::rel(0x80C70FCC), crate::platform::rel(0x80C6B570), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4A910), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70FC0), crate::platform::rel(0x80C6B7E0));
    // observed: s_daEnBossWendy_c__StateID_DemoEsc_80c6b80c
    register_state(crate::platform::rel(0x80C7100C), crate::platform::rel(0x80C6B594), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4A920), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C71000), crate::platform::rel(0x80C6B80C));
    // observed: s_daEnBossWendy_c__StateID_ShellAt_80c6b838
    register_state(crate::platform::rel(0x80C7104C), crate::platform::rel(0x80C6B5B8), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F010), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C71040), crate::platform::rel(0x80C6B838));
    // observed: s_daEnBossWendy_c__StateID_ShellAt_80c6b860
    register_state(crate::platform::rel(0x80C7108C), crate::platform::rel(0x80C6B5DC), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F000), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C71080), crate::platform::rel(0x80C6B860));
    // observed: s_daEnBossWendy_c__StateID_ShellAt_80c6b884
    register_state(crate::platform::rel(0x80C710CC), crate::platform::rel(0x80C6B600), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4A930), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C710C0), crate::platform::rel(0x80C6B884));
}

// ---------------------------------------------------------------------------
// Wave 3 shared helpers
// ---------------------------------------------------------------------------
//
// These are host-side shims for ABI shapes that `crate::platform` does not
// cover: floating-point arguments/returns, 64-bit reads, and the two-level
// vtable call pattern. They contain no game logic.

/// Reads one big-endian signed halfword.
///
/// # Safety
/// `addr..addr+2` must be readable in the target address space.
pub(crate) unsafe fn read_i16(addr: usize) -> i16 {
    platform::read_u16(addr) as i16
}

/// Reads one big-endian IEEE-754 double from two consecutive words.
///
/// # Safety
/// `addr..addr+8` must be readable in the target address space.
pub(crate) unsafe fn read_f64(addr: usize) -> f64 {
    let hi = platform::read_u32(addr) as u64;
    let lo = platform::read_u32(addr + 4) as u64;
    f64::from_bits((hi << 32) | lo)
}

/// Calls a function that takes one integer and returns a `f32` in `f1`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_f32_1(addr: usize, a: u32) -> f32 {
    let f = crate::platform::guest_fn!(addr, fn(u32) -> f32);
    f(a)
}

/// Calls a function that takes one `f64` and returns `f64`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_f64_ret(addr: usize, value: f64) -> f64 {
    let f = crate::platform::guest_fn!(addr, fn(f64) -> f64);
    f(value)
}

/// Calls a function shaped `(f64, u32)`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_f64_1(addr: usize, value: f64, a: u32) -> u32 {
    let f = crate::platform::guest_fn!(addr, fn(f64, u32) -> u32);
    f(value, a)
}

/// Calls a function shaped `(f64, u32, u32)`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_f64_2(addr: usize, value: f64, a: u32, b: u32) -> u32 {
    let f = crate::platform::guest_fn!(addr, fn(f64, u32, u32) -> u32);
    f(value, a, b)
}

/// Calls a function shaped `(f64, f64, f64, u32, u32, u32)`.
///
/// Used by the collision sweep at `0x8065C9A0`, whose first three arguments
/// the export promotes to `double`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_fff_uuu(addr: usize, a: f64, b: f64, c: f64, d: u32, e: u32, f: u32) -> u32 {
    let func = crate::platform::guest_fn!(addr, fn(f64, f64, f64, u32, u32, u32) -> u32);
    func(a, b, c, d, e, f)
}

/// Reconstructs the PowerPC `0x43300000` integer-to-double conversion idiom.
///
/// The export writes `CONCAT44(0x43300000, value ^ 0x80000000)` and subtracts
/// the bias stored at `0x80C57CF0`. That produces the signed 32-bit `value` as
/// a `double` when the bias is `2^52 + 2^31`; the actual constant is read from
/// memory rather than assumed here.
///
/// # Safety
/// None; pure arithmetic.
pub(crate) unsafe fn int_to_double(value: u32, bias: f64) -> f64 {
    let low = (value ^ 0x8000_0000) as u64;
    f64::from_bits((0x4330_0000u64 << 32) | low) - bias
}

/// Calls vtable slot `slot` of the object whose vtable pointer lives at
/// `vtable_object`, with no arguments.
///
/// # Safety
/// `vtable_object` must hold a readable vtable pointer and the slot must be a
/// valid code address.
pub(crate) unsafe fn vcall0(vtable_object: usize, slot: usize) -> u32 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    platform::call1(function, vtable_object as u32)
}

/// Calls vtable slot `slot` with one argument.
///
/// # Safety
/// As [`vcall0`]; the argument must match the slot's prototype.
pub(crate) unsafe fn vcall1(vtable_object: usize, slot: usize, a: u32) -> u32 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    platform::call1(function, a)
}

/// Calls vtable slot `slot` with two arguments.
///
/// # Safety
/// As [`vcall0`]; the arguments must match the slot's prototype.
pub(crate) unsafe fn vcall2(vtable_object: usize, slot: usize, a: u32, b: u32) -> u32 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    platform::call2(function, a, b)
}

/// Calls vtable slot `slot` with three arguments.
///
/// # Safety
/// As [`vcall0`]; the arguments must match the slot's prototype.
pub(crate) unsafe fn vcall3(vtable_object: usize, slot: usize, a: u32, b: u32, c: u32) -> u32 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    platform::call3(function, a, b, c)
}

/// Calls vtable slot `slot` with six arguments.
///
/// # Safety
/// As [`vcall0`]; the arguments must match the slot's prototype.
pub(crate) unsafe fn vcall6(
    vtable_object: usize,
    slot: usize,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
) -> u32 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    platform::call6(function, a, b, c, d, e, f)
}

// ---------------------------------------------------------------------------
// Controller helpers and destructor variants (0x80C00200..0x80C04CC0)
// ---------------------------------------------------------------------------

/// Array release callback used by the `0x802DC9A0`/`0x802DCA98` controller
/// array constructors.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00200`, address `0x80C00200`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00200_FUN_80c00200.c`.
///
/// # Arguments
/// * `this` - first element of the array, or null.
/// * `free_it` - positive asks the callback to release the array storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280` with `this` when `this != 0` and `free_it > 0`.
///
/// # Safety
/// `this` must be null or the array base passed by the controller runtime.
///
/// # Confidence
/// high - the guard and the callee address are exact, and `r3` still holds
/// `this` at `bl 0x802B9280` (`0x80C00224`): it is never reloaded after entry
/// (`mr r31,r3` at `0x80C00214` only copies it). `arc_heap_free_object` takes
/// the block in `r3`.
pub unsafe fn fn_80c00200(this: usize, free_it: i32) -> usize {
    if this != 0 && free_it > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Wendy state teardown runner (17 states).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c4efa0`, address `0x80C4EFA0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4efa0_FUN_80c4efa0.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Same base teardown and release calls as [`fn_80c046d0`].
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - identical body; the role comes from the Wendy registrar.
pub unsafe fn fn_80c4efa0(this: usize, free_it: i32) -> usize {
    fn_80c046d0(this, free_it)
}

/// One link of [`fn_80c04930`]: call `(*(node + 0x30))->vtable[+0x0C]` with the
/// object at `[node + 0x30]` as the receiver.
///
/// # Safety
/// `node + 0x30` must point to a readable object with a valid vtable.
pub(crate) unsafe fn chain_probe(node: usize) -> i32 {
    let object = platform::read_u32(node + 0x30) as usize;
    vcall1(object, 0x0C, object as u32) as i32
}

// ---------------------------------------------------------------------------
// Action runners with a +0x360 state counter (0x80C2F0C0..0x80C32800)
// ---------------------------------------------------------------------------

/// Actor offset of the 32-bit action-state counter (`// inferred:`).
pub(crate) const ACTOR_STATE: usize = 0x360;
/// Actor offset of the animation object (`// inferred:`).
pub(crate) const ACTOR_ANIM: usize = 0x644;
/// Actor offset of the model object (`// inferred:`).
pub(crate) const ACTOR_MODEL: usize = 0x604;
/// Actor offset of the model root used for clip lookup (`// inferred:`).
pub(crate) const ACTOR_MODEL_ROOT: usize = 0x600;
/// Actor offset of the byte transition flag (`// inferred:`).
pub(crate) const ACTOR_FLAG_348: usize = 0x348;
/// Actor offset of position x (`// inferred:` from the jump math).
pub(crate) const ACTOR_POS_X: usize = 0xAC;
/// Actor offset of position y (`// inferred:`).
pub(crate) const ACTOR_POS_Y: usize = 0xB0;
/// Actor offset of position z (`// inferred:`).
pub(crate) const ACTOR_POS_Z: usize = 0xB4;
/// Actor offset of horizontal speed (`// inferred:`).
pub(crate) const ACTOR_SPEED_X: usize = 0xE8;
/// Actor offset of vertical velocity (`// inferred:`).
pub(crate) const ACTOR_VELOCITY_Y: usize = 0xEC;
/// Actor offset of per-frame vertical acceleration (`// inferred:`).
pub(crate) const ACTOR_ACCEL_Y: usize = 0x114;

// ---------------------------------------------------------------------------
// Wave 4 shared helpers
// ---------------------------------------------------------------------------
//
// The wave-4 actors pass floating-point values through more ABI shapes than
// `crate::platform` models. These shims carry those values; they contain no
// game logic.

/// Calls a function shaped `(f64, u32) -> f64`.
///
/// `0x80C00D50` passes one promoted `f32` and one pointer to `0x800E85A0` and
/// consumes a `double` result. `crate::call_f64_1` returns `u32`, so
/// it cannot carry this call.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_f64_f64_u32(addr: usize, value: f64, a: u32) -> f64 {
    let f = crate::platform::guest_fn!(addr, fn(f64, u32) -> f64);
    f(value, a)
}

/// Calls a function shaped `(f64, f64, f64, u32)` and drops the result.
///
/// The matrix builders `0x801C0BD0` promote three `f32` coordinates to
/// `double`; `crate::platform::call3` cannot carry them.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_fff_u(addr: usize, a: f64, b: f64, c: f64, d: u32) {
    let f = crate::platform::guest_fn!(addr, fn(f64, f64, f64, u32));
    f(a, b, c, d);
}

/// Converts an unsigned 32-bit value to `f64` with the `0x43300000` idiom.
///
/// The export prints `CONCAT44(0x43300000, value)` and subtracts a bias word
/// read from memory. Unlike [`int_to_double`], no sign-bit flip is applied, so
/// the input is treated as unsigned.
///
/// # Safety
/// None; pure arithmetic, but `bias_addr` must point to the bias constant.
pub(crate) unsafe fn u32_to_f64(value: u32, bias_addr: usize) -> f64 {
    f64::from_bits((0x4330_0000u64 << 32) | value as u64) - read_f64(bias_addr)
}

/// Calls vtable slot `slot` with the shape `(f64, u32)`.
///
/// Used by the recoil handler `0x80C14390`, whose virtual call prints a
/// `double` before the actor pointer.
///
/// # Safety
/// `vtable_object` must hold a readable vtable pointer and the slot must be a
/// valid code address with that prototype.
pub(crate) unsafe fn vcall_f64_1(vtable_object: usize, slot: usize, value: f64, a: u32) -> u32 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    call_f64_1(function, value, a)
}

/// Calls vtable slot `slot` with the shape `(f64, u32, u32)`.
///
/// Used by the witchcraft effect at `0x80C012E0`.
///
/// # Safety
/// As [`vcall_f64_1`]; the arguments must match the slot's prototype.
pub(crate) unsafe fn vcall_f64_2(vtable_object: usize, slot: usize, value: f64, a: u32, b: u32) -> u32 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    call_f64_2(function, value, a, b)
}

// ---------------------------------------------------------------------------
// Wave 5: actor scaffolding, phase handlers, aim solvers and impact effects
// (0x80C00240..0x80C4D1C0)
// ---------------------------------------------------------------------------
//
// This section follows call-graph holes left by the earlier passes: the
// controller-array element type used by the Iggy object at `0x80C00240`, the
// three effect spawners that fill the rider/sled slots `+0xE80/+0xE84`, the
// Castle phase handlers in the `0x80C05xxx..0x80C10xxx` range, the two aim
// solvers called by the castle spawn manager, its target-selection helpers, and
// the `Wm_*` impact effects around `0x80C4xxxx`.

/// Calls a no-argument function that returns `f32` in `f1`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_f32_0(addr: usize) -> f32 {
    let f = crate::platform::guest_fn!(addr, fn() -> f32);
    f()
}

/// Calls `(f64, f64) -> i16`, the shape of the angle helper `0x801611C0`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_i16_ff(addr: usize, a: f64, b: f64) -> i16 {
    let f = crate::platform::guest_fn!(addr, fn(f64, f64) -> i16);
    f(a, b)
}

/// Calls vtable slot `slot` with no arguments and keeps the `f64` in `f1`.
///
/// # Safety
/// `vtable_object` must hold a readable vtable pointer and the slot must be a
/// valid code address whose prototype returns `f64`.
pub(crate) unsafe fn vcall_f64_ret(vtable_object: usize, slot: usize) -> f64 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    let f = crate::platform::guest_fn!(function, fn() -> f64);
    f()
}

// ---------------------------------------------------------------------------
// Wave 6: boss constructors, damage entries, castle aim/fire handlers
// (0x80C07870..0x80C4A940)
// ---------------------------------------------------------------------------
//
// This pass follows the boss-family call graph rather than an address sample:
// the six per-boss actor constructors, the `damage`/`damage_s` entries that
// their state tables install, the Koopa shout/death phases, the two castle
// aim/fire scripts and the dispatcher that drives both aim solvers, three
// heading helpers, and the `Wm_ob_witchcraft` spawner that the wave-5 landing
// handler `0x80C08DC0` called by raw address.

/// Calls `(f64, f64, u32, u32, u32, u32)`, the shape of `0x800E7970`.
///
/// The export promotes the first two arguments to `double` and passes four
/// integer/pointer words.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_ff_uuuu(addr: usize, a: f64, b: f64, c: u32, d: u32, e: u32, f: u32) -> u32 {
    let func = crate::platform::guest_fn!(addr, fn(f64, f64, u32, u32, u32, u32) -> u32);
    func(a, b, c, d, e, f)
}

/// Calls `(f64, f64, u32, u32, u32, u32, u32)`, the shape of `0x800E79F0`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_ff_uuuuu(
    addr: usize,
    a: f64,
    b: f64,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
) -> u32 {
    let func = crate::platform::guest_fn!(addr, fn(f64, f64, u32, u32, u32, u32, u32) -> u32);
    func(a, b, c, d, e, f, g)
}

/// Calls vtable slot `slot` with four arguments.
///
/// # Safety
/// `vtable_object` must hold a readable vtable pointer and the slot must be a
/// valid code address whose prototype takes four integer/pointer words.
pub(crate) unsafe fn vcall4(vtable_object: usize, slot: usize, a: u32, b: u32, c: u32, d: u32) -> u32 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    platform::call4(function, a, b, c, d)
}

/// Calls vtable slot `slot` with one argument and returns the `f64` in `f1`.
///
/// # Safety
/// `vtable_object` must hold a readable vtable pointer and the slot must be a
/// valid code address with that prototype.
pub(crate) unsafe fn vcall_f64_arg1(vtable_object: usize, slot: usize, a: u32) -> f64 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    let f = crate::platform::guest_fn!(function, fn(u32) -> f64);
    f(a)
}

// ---------------------------------------------------------------------------
// Wave 12: second phase-object family and the 0xFD0 actor handlers
// (0x80C0B4E0, 0x80C0E230..0x80C0E890, 0x80C15C20..0x80C1AD50)
// ---------------------------------------------------------------------------
//
// `// inferred:` this band is the second half of the Castle Iggy phase-object
// library (wave 10 covered `0x80C067C0..0x80C0E4C0`). The `0x80C0E2xx`/
// `0x80C0E4xx` helpers are the release, name-compare and chain utilities for
// the object built by `0x80C0E380`; the `0x80C0E7B0` spawner drives its
// `+0xEE0` effect controller. The `0x80C15xxx`/`0x80C16xxx`/`0x80C19xxx`
// actor has the water flag at `+0xFB4`, the `jumpA`/`jumpB` clips and the
// `Wm_we_wlandsmoke` effect; the `0x80C1Axxx` handlers build the demo-escape
// animation and reset the velocity words.
//
// No export string names the owning boss, so the docs describe mechanics only.
// Every `0x80C...` value is an analysis address in the synthetic image.

/// Calls a `(f64, f64, u32, u32)` function.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_ff_uu(addr: usize, a: f64, b: f64, c: u32, d: u32) -> u32 {
    let f = crate::platform::guest_fn!(addr, fn(f64, f64, u32, u32) -> u32);
    f(a, b, c, d)
}

// ---------------------------------------------------------------------------
// Wave 13: the 0x1238 actor library, base constructors and phase helpers
// (0x80C1A330..0x80C1E420, 0x80C37CB0..0x80C4ACA0, 0x80C4D570..0x80C50B10)
// ---------------------------------------------------------------------------
//
// `// inferred:` the `0x80C1A3xx..0x80C1E4xx` band is one actor family. The
// factory `0x80C1C690` allocates the `0x1238`-byte object initialized by
// `0x80C1C740`; every other function in the band reads the same fields:
//
// | offset | meaning |
// |---|---|
// | `+0x060` | class vtable pointer (a field, not the first word) |
// | `+0x0AC..+0x0B4` | position x/y/z |
// | `+0x120` | 32-bit flag word (bit 3 cleared by `0x80C1DBC0`) |
// | `+0x148` | object passed to `0x8008C380` |
// | `+0x1EC` | object passed to the ground probe `0x80072BC0` |
// | `+0x2E4` | phase id (group C only) |
// | `+0x2F4..+0x300` | controller slot counts (group C) |
// | `+0x394` | sub-object with its own vtable (slot `+0x10`) |
// | `+0x544` | animation controller (clip slot `+0x24`, speed slot `+0x30`) |
// | `+0x5F0` | signed halfword copied into the controller call |
// | `+0x5F8` | query object (vtable slots `+0x0C/+0x10/+0x14`) |
// | `+0x600` | model context |
// | `+0x604` | model object (vtable slot `+0x1C`) |
// | `+0x644` | animation object |
// | `+0x67C` | model-switch object |
// | `+0x6A4` | table of two model-switch triggers (`+0x04`, `+0x3C`) |
// | `+0x6AC` | secondary animation |
// | `+0x760` | effect table (`+0x0C` gates the demo clip) |
// | `+0x1080` | signed retry counter |
// | `+0x1084` | phase counter |
// | `+0x1114` | effect controller (vtable slot `+0xB0`) |
// | `+0x1228/+0x122C` | box origin x/y, copied from `+0xAC/+0xB0` |
//
// `// inferred:` group B is three base phase-object constructors with the
// common boss layout (`+0x60` class vtable, `+0xE74` profile pointer, `+0xE78`
// back-pointer, `+0xE7C` controller). Group C is the `+0x2E4` phase actor's
// flash/input layer: the actor tracks four controller slot counts at
// `+0x2F4..+0x300`, indexes the effect-object table at `+0x20C`, and toggles
// bit 0 of each object's `+0xBB` byte.
//
// Every `0x80C...` value below is an analysis address in the synthetic image,
// not a runtime address.

/// Calls class-vtable slot `slot` on an actor whose class pointer is stored at
/// `actor + 0x60`.
///
/// `// observed:` the export spells the call
/// `(**(code **)(*(int *)(actor + 0x60) + slot))(...)`; the class pointer is a
/// field of the actor, so [`vcall1`] cannot be used directly.
///
/// # Safety
/// `actor + 0x60` must hold a readable vtable pointer, `slot` must be a valid
/// code entry, and `a` must match the slot's prototype.
pub(crate) unsafe fn class_call1(actor: usize, slot: usize, a: u32) -> u32 {
    let vtable = platform::read_u32(actor + 0x60) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    platform::call1(function, a)
}

/// Calls class-vtable slot `slot` with two arguments.
///
/// # Safety
/// As [`class_call1`]; the arguments must match the slot's prototype.
pub(crate) unsafe fn class_call2(actor: usize, slot: usize, a: u32, b: u32) -> u32 {
    let vtable = platform::read_u32(actor + 0x60) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    platform::call2(function, a, b)
}

/// Calls a function shaped `(f64, f64, f64, u32, u32)`.
///
/// Used by [`fn_80c509b0`], where the export promotes three `float` fields to
/// `double` before passing two pointers.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_fff_uu(addr: usize, a: f64, b: f64, c: f64, d: u32, e: u32) -> u32 {
    let f = crate::platform::guest_fn!(addr, fn(f64, f64, f64, u32, u32) -> u32);
    f(a, b, c, d, e)
}

/// Marks the effect-slot objects named by one table slice as visible.
///
/// `// observed:` the table at `0x80C591F8` holds descending slot indices. A
/// count below two selects the first entry of the slice; a count of two or
/// more walks `count` entries backwards from index `count`, exactly as the
/// original's `piVar5 = piVar4 + count; do { ... } while (count != 0)` loop.
///
/// # Arguments
/// * `actor` - actor whose slot table lives at `+0x20C`.
/// * `count` - signed count read from `+0x2F4/+0x2F8/+0x2FC/+0x300`.
/// * `table_base` - byte offset into `0x80C591F8` for this group.
///
/// # Side effects
/// Sets bit 0 of each selected slot object's `+0xBB` byte; the `& 0xFE` mask
/// only clears that same bit before the `| 1`, so bits 1..7 are preserved.
///
/// # Safety
/// Every selected slot must hold a valid object pointer.
///
/// # Confidence
/// high - the table layout, the descending loop and the byte update are literal.
pub(crate) unsafe fn mark_effect_slots(actor: usize, count: i32, table_base: usize) {
    if count < 2 {
        let index = platform::read_u32(crate::platform::rel(0x80C5_91F8) + table_base) as usize;
        let handle = platform::read_u32(actor + 0x20C + index * 4) as usize;
        let flags = platform::read_u8(handle + 0xBB);
        platform::write_u8(handle + 0xBB, (flags & 0xFE) | 1);
        return;
    }

    let mut remaining = count;
    let mut entry = crate::platform::rel(0x80C5_91F8) + table_base + count as usize * 4;
    while remaining != 0 {
        let index = platform::read_u32(entry) as usize;
        remaining -= 1;
        entry -= 4;
        let handle = platform::read_u32(actor + 0x20C + index * 4) as usize;
        let flags = platform::read_u8(handle + 0xBB);
        platform::write_u8(handle + 0xBB, (flags & 0xFE) | 1);
    }
}

/// Reads the four controller slot counts and selects the next phase.
///
/// When neither top bit of `0x80429F80` is set and `+0x304` is non-zero, each
/// enabled controller (`0x80354E50..0x80354E5C`) contributes the signed value
/// at its object's `+0x50`. A negative value returns immediately; otherwise it
/// is stored to `+0x2F4/+0x2F8/+0x2FC/+0x300` and a value below two sets the
/// "ready" flag. Ready runs `0x800C92F0(actor, 3, 0)`, [`fn_80c4fdf0`],
/// `0x800C9560(actor)`, class slot `+0x10` and stores phase 4; not ready runs
/// `0x80C4FDE0(actor)` and stores phase 7. The same not-ready path is taken
/// when either top bit of `0x80429F80` is set.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c504e0`, address `0x80C504E0`, size 388 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c504e0_FUN_80c504e0.c`.
///
/// # Arguments
/// * `actor` - `+0x2E4` phase actor with the counts, the slot table and the
///   phase word.
///
/// # Side effects
/// Up to four count writes, the flash update, one class call and the phase
/// write.
///
/// # Safety
/// Every enabled controller object must be readable at `+0x50`; the class
/// vtable at `+0x08` must be valid on the ready path.
///
/// # Confidence
/// high - the guard bits, the early return, the four controller reads and both
/// phase values are literal.
pub unsafe fn fn_80c504e0(actor: usize) {
    let input = platform::read_u32(0x8042_9F80);
    if (input & 0x8000_0000) != 0 || (input & 0x4000_0000) != 0 {
        platform::call1(crate::platform::rel(0x80C4_FDE0), actor as u32);
        platform::write_u32(actor + 0x2E4, 7);
        return;
    }

    let mut ready = false;
    if platform::read_u32(actor + 0x304) != 0 {
        let controllers = platform::read_u32(0x8042_A028) as usize;
        for index in 0..4 {
            if platform::read_u32(0x8035_4E50 + index * 4) == 0 {
                continue;
            }
            let controller = platform::read_u32(controllers + 4 + index * 4) as usize;
            let value = platform::read_i32(controller + 0x50);
            if value < 0 {
                return;
            }
            platform::write_i32(actor + 0x2F4 + index * 4, value);
            if value < 2 {
                ready = true;
            }
        }
    }

    if ready {
        platform::call3(0x800C_92F0, actor as u32, 3, 0);
        fn_80c4fdf0(actor);
        platform::call1(0x800C_9560, actor as u32);
        let vtable = platform::read_u32(actor + 0x08) as usize;
        let function = platform::read_u32(vtable + 0x10) as usize;
        platform::call1(function, actor as u32);
        platform::write_u32(actor + 0x2E4, 4);
    } else {
        platform::call1(crate::platform::rel(0x80C4_FDE0), actor as u32);
        platform::write_u32(actor + 0x2E4, 7);
    }
}

/// Computes the frame velocity, the travel vector and its length.
///
/// The helper `0x80160AE0` is called with three floats from `+0x2C/+0x30/+0x34`
/// and the two pointers `+0x0C` and `+0x00`. The three deltas between the new
/// and previous `+0x0C/+0x10/+0x14` triple are stored at `+0x18/+0x1C/+0x20`.
/// The travel vector (current `+0x0C/+0x10/+0x14` minus base `+0x00/+0x04/
/// +0x08`) is measured with `0x801C14C0`; when the length is at most
/// `+0x24 * +0x38` the valid byte at `+0x28` is cleared.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c509b0`, address `0x80C509B0`, size 232 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c509b0_FUN_80c509b0.c`.
///
/// # Arguments
/// * `object` - sub-object with a base triple at `+0x00`, a current triple at
///   `+0x0C`, a delta triple at `+0x18`, the factors at `+0x24/+0x38` and the
///   valid byte `+0x28`.
///
/// # Side effects
/// Three velocity writes and one optional byte clear.
///
/// # Safety
/// `object..object+0x3C` must be readable and writable as described.
///
/// # Confidence
/// medium - the stores and the comparison are literal; `0x80160AE0` and
/// `0x801C14C0` are unresolved helpers whose roles are inferred from their
/// argument shapes.
pub unsafe fn fn_80c509b0(object: usize) {
    let previous_x = platform::read_f32(object + 0x0C);
    let previous_y = platform::read_f32(object + 0x10);
    let previous_z = platform::read_f32(object + 0x14);

    call_fff_uu(
        0x8016_0AE0,
        platform::read_f32(object + 0x2C) as f64,
        platform::read_f32(object + 0x30) as f64,
        platform::read_f32(object + 0x34) as f64,
        (object + 0x0C) as u32,
        object as u32,
    );

    let delta_x = platform::read_f32(object + 0x0C) - previous_x;
    let delta_y = platform::read_f32(object + 0x10) - previous_y;
    let delta_z = platform::read_f32(object + 0x14) - previous_z;

    let travel = crate::platform::GuestLocal::new( [
        platform::read_f32(object + 0x0C) - platform::read_f32(object + 0x00),
        platform::read_f32(object + 0x10) - platform::read_f32(object + 0x04),
        platform::read_f32(object + 0x14) - platform::read_f32(object + 0x08),
    ]);

    platform::write_f32(object + 0x18, delta_x);
    platform::write_f32(object + 0x1C, delta_y);
    platform::write_f32(object + 0x20, delta_z);

    let length = call_f32_1(0x801C_14C0, travel.as_ptr() as u32) as f64;
    let limit = (platform::read_f32(object + 0x24) * platform::read_f32(object + 0x38)) as f64;
    if length <= limit {
        platform::write_u8(object + 0x28, 0);
    }
}

/// Destroys the two effect-slot pairs and optionally releases the object.
///
/// The object's vtable word becomes `0x80C6C474`. For each of the two entries,
/// the word at `+0x0C` is released with `0x80106200(object, 1)` and the word at
/// `+0x14` is destroyed through its own vtable slot `+0x08` with argument 1.
/// A positive `free_it` releases the object itself with `0x802B9280`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c50b10`, address `0x80C50B10`, size 196 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c50b10_FUN_80c50b10.c`.
///
/// # Arguments
/// * `this` - sub-object to destroy, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One vtable write, two release calls, two virtual destructor calls and one
/// optional allocation release.
///
/// # Safety
/// `this` must be null or a live object; every non-null child must be a valid
/// object.
///
/// # Confidence
/// high - the two-entry loop, both release calls and the return are literal.
pub unsafe fn fn_80c50b10(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::write_u32(this, crate::platform::rel(0x80C6_C474));
        for index in 0..2 {
            let owner = platform::read_u32(this + 0x0C + index * 4) as usize;
            if owner != 0 {
                platform::call2(0x8010_6200, owner as u32, 1);
            }
            let child = platform::read_u32(this + 0x14 + index * 4) as usize;
            if child != 0 {
                vcall2(child, 0x08, child as u32, 1);
            }
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Aim/travel update for one of four launcher slots.
///
/// The slot object's current transform is written to the actor position, the
/// travel vector is measured against the previous position, and a random gate
/// decides whether that travel is handed to `0x800F6410` as a velocity. The
/// slot object's own progress value is returned unchanged.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c51310`, address `0x80C51310`, size 284 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51310_FUN_80c51310.c`.
///
/// # Arguments
/// * `owner` - container with the actor pointer at `+0x08` and four slot
///   object pointers at `+0x14..+0x20`.
/// * `index` - slot index (the export scales it by four).
///
/// # Returns
/// The `0x80103B40(slot)` progress value, returned unchanged.
///
/// # Side effects
/// `0x80103C80` overwrites the actor position at `+0xAC/+0xB0/+0xB4`;
/// `0x801C1650` updates the two local vectors; when
/// `0x80C592A0 < 0x802BE470()`, the difference vector is written at
/// `+0x44/+0x48/+0x4C` and passed to `0x800F6410(actor, actor + 0x44)`.
///
/// # Safety
/// `owner + 0x14 + index*4` must hold a valid slot object and the actor must
/// be live.
///
/// # Confidence
/// medium - the control flow and stores are literal; the two vector helpers'
/// exact semantics are not proven, so their addresses are kept raw.
pub unsafe fn fn_80c51310(owner: usize, index: i32) -> u32 {
    let slot = platform::read_u32((owner as isize + index as isize * 4 + 0x14) as usize);
    let progress = platform::call1(0x8010_3B40, slot);

    let actor = platform::read_u32(owner + 8) as usize;
    let mut previous = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);

    let mut transformed = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(
        0x8010_3C80,
        transformed.as_mut_ptr() as u32,
        slot,
    );
    platform::write_f32(actor + 0xAC, transformed[0]);
    platform::write_f32(actor + 0xB0, transformed[1]);
    platform::write_f32(actor + 0xB4, transformed[2]);

    let actor = platform::read_u32(owner + 8) as usize;
    let mut current = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);
    // observed: 0x801C1650 returns the squared distance in f1, and
    // 0x802BE470 (a square root) takes it straight from f1.
    let squared = call_f32_2(
        0x801C_1650,
        previous.as_mut_ptr() as u32,
        current.as_mut_ptr() as u32,
    );

    let threshold = platform::read_f32(crate::platform::rel(0x80C5_92A0)) as f64;
    let sqrt = crate::platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32);
    let sample = sqrt(squared) as f64;
    if threshold < sample {
        platform::write_f32(owner + 0x44, current[0] - previous[0]);
        platform::write_f32(owner + 0x48, current[1] - previous[1]);
        platform::write_f32(owner + 0x4C, current[2] - previous[2]);
        platform::call2(0x800F_6410, actor as u32, (owner + 0x44) as u32);
    }

    progress
}

/// Calls `(f64, f64, f64, f64, u32)`, the shape of the interval initializer
/// `0x80C508F0`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
///
/// # Confidence
/// high - mechanical ABI shim; the prototype is read from the export.
pub(crate) unsafe fn call_ffff_u(addr: usize, a: f64, b: f64, c: f64, d: f64, e: u32) {
    let f = crate::platform::guest_fn!(addr, fn(f64, f64, f64, f64, u32));
    f(a, b, c, d, e);
}

/// Constructs an effect/interval object in caller-provided storage.
///
/// The body installs the vtable `0x80C6C820`, stores the owner argument at
/// `+0x08`, clears sixteen float words in groups of six/six/four, initializes
/// three embedded interval objects (`+0x7C`, `+0xD0`, `+0x154`), stores the
/// raw word `0x80C59330` (the float `9999.0`) at `+0x190`, registers two
/// eight-element `0xC`-stride arrays at `+0x1BC` and `+0x21C`, and finally
/// configures the `+0x154` and `+0xD0` intervals.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55db0`, address `0x80C55DB0`, size 380 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55db0_FUN_80c55db0.c`.
///
/// # Arguments
/// * `owner` - only the caller's identity is stored (at `+0x08`); the body
///   never dereferences it.
///
/// # Returns
/// `this`, the new object.
///
/// # Side effects
/// Calls the base initializer `0x80C508A0` three times, registers two arrays,
/// and initializes two intervals. The helper `0x80C04C70` is a single `blr`
/// (return-only) function in this image.
///
/// # Safety
/// `this` must point to writable storage covering every field written,
/// including the two eight-element arrays at `+0x1BC` and `+0x21C`.
///
/// # Confidence
/// medium - all stores are literal; the interval helper `0x80C508F0` is
/// untranslated, so its five-argument prototype is taken from the export.
pub unsafe fn fn_80c55db0(this: usize, owner: u32) -> usize {
    let zero = platform::read_f32(crate::platform::rel(0x80C5_932C));
    platform::write_u32(this + 0x04, crate::platform::rel(0x80C6_C820));
    platform::write_u32(this + 0x08, owner);
    platform::write_f32(this + 0x0C, zero);
    platform::write_f32(this + 0x10, zero);
    platform::write_f32(this + 0x14, zero);
    platform::write_f32(this + 0x24, zero);
    platform::write_f32(this + 0x28, zero);
    platform::write_f32(this + 0x2C, zero);
    platform::write_u32(this + 0x70, 0);
    platform::write_u32(this + 0x74, 0);
    platform::write_u32(this + 0x78, 0);
    fn_80c508a0(this + 0x7C);

    platform::write_f32(this + 0xB8, zero);
    platform::write_f32(this + 0xBC, zero);
    platform::write_f32(this + 0xC0, zero);
    platform::write_f32(this + 0xC4, zero);
    platform::write_f32(this + 0xC8, zero);
    platform::write_f32(this + 0xCC, zero);
    fn_80c508a0(this + 0xD0);

    platform::write_f32(this + 0x118, zero);
    platform::write_f32(this + 0x11C, zero);
    platform::write_f32(this + 0x120, zero);
    platform::write_f32(this + 0x124, zero);
    fn_80c508a0(this + 0x154);

    // 0x80C59330 holds the IEEE-754 bits of 9999.0; the export stores the
    // word unchanged.
    platform::write_u32(this + 0x190, platform::read_u32(crate::platform::rel(0x80C5_9330)));

    platform::call5(
        0x802D_C9A0,
        (this + 0x1BC) as u32,
        crate::platform::rel(0x80C0_4C70),
        crate::platform::rel(0x80C0_0200usize) as u32,
        0xC,
        8,
    );
    platform::call5(
        0x802D_C9A0,
        (this + 0x21C) as u32,
        crate::platform::rel(0x80C0_4C70),
        crate::platform::rel(0x80C0_0200usize) as u32,
        0xC,
        8,
    );

    call_ffff_u(
        crate::platform::rel(0x80C5_08F0),
        platform::read_f32(crate::platform::rel(0x80C5_9334)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_9338)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_933C)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64,
        (this + 0x154) as u32,
    );
    call_ffff_u(
        crate::platform::rel(0x80C5_08F0),
        platform::read_f32(crate::platform::rel(0x80C5_9334)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_9340)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_933C)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64,
        (this + 0xD0) as u32,
    );
    this
}

/// Per-frame update for the `0x80C53C60` effect body.
///
/// If the global object's `+0xB4` lies between this object's `+0x68` and
/// `+0x5C` bounds, the delta against the global `+0xC0` is added to `+0x2C`.
/// The body then calls two virtual slots (`+0x80`, then `+0x54` with the first
/// result), steps the interval object at `+0x7C`, integrates the three
/// velocities `+0x94/+0x98/+0x9C` into `+0x24/+0x28/+0x2C`, updates the `+0x74`
/// flag word through `0x80C56240`, and copies the integrated position to
/// `+0x0C/+0x10/+0x14`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53c60`, address `0x80C53C60`, size 356 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53c60_FUN_80c53c60.c`.
///
/// # Arguments
/// * `this` - effect/interval object; its own vtable pointer lives at `+0x04`.
///
/// # Side effects
/// The global `0x8042A1A0` object is read, never written. Two virtual calls,
/// one interval step and five position stores.
///
/// # Safety
/// The global object and the `+0x04` vtable must be live.
///
/// # Confidence
/// medium - the virtual slots and interval helper are exact, but the roles of
/// the global object and of `0x80C56240` are inferred from the field layout.
pub unsafe fn fn_80c53c60(this: usize) {
    let global = platform::read_u32(0x8042_A1A0) as usize;
    let sample = platform::read_f32(global + 0xB4);
    let inside = platform::read_f32(this + 0x68) <= sample
        && sample <= platform::read_f32(this + 0x5C);
    if inside {
        let delta = sample - platform::read_f32(global + 0xC0);
        platform::write_f32(this + 0x2C, platform::read_f32(this + 0x2C) + delta);
    }

    let handle = vcall1(this + 0x04, 0x80, this as u32);
    vcall2(this + 0x04, 0x54, this as u32, handle);
    platform::in_frame(crate::platform::rel(0x80C5_09B0u32), || fn_80c509b0(this + 0x7C));

    platform::write_f32(this + 0x24, platform::read_f32(this + 0x24) + platform::read_f32(this + 0x94));
    platform::write_f32(this + 0x28, platform::read_f32(this + 0x28) + platform::read_f32(this + 0x98));
    platform::write_f32(this + 0x2C, platform::read_f32(this + 0x2C) + platform::read_f32(this + 0x9C));

    platform::call3(
        crate::platform::rel(0x80C5_6240),
        this as u32,
        1,
        platform::read_u8(this + 0xA4) as u32,
    );

    platform::write_u32(this + 0x0C, platform::read_u32(this + 0x24));
    platform::write_u32(this + 0x10, platform::read_u32(this + 0x28));
    platform::write_u32(this + 0x14, platform::read_u32(this + 0x2C));
}

// ---------------------------------------------------------------------------
// Wave 16 - companion spawners, phase/clip handlers, collision probes and
// aim/path helpers (0x80C050D0..0x80C56870)
// ---------------------------------------------------------------------------
//
// This pass fills the call-graph holes around the wave-15 constructors: the
// three companion spawners of each flying boss, the destructor wrappers for the
// controller arrays, the water/hit probes, the face-joint heading helper and
// the route-node selector. Every function below is a complete body from the
// export; calls that still have no Rust translation stay at their raw address.
//
// `// observed:` the export's `CONCAT44(0x43300000, x)` / `DAT_..._bias` pairs
// are the PowerPC compiler idiom for unsigned-int-to-double conversion. Their
// net value is exactly `x`, so the translations use an integer cast and keep
// the source counter/constant in a comment.

/// Calls a two-argument function that returns an `f32` in `f1`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_f32_2(addr: usize, a: u32, b: u32) -> f32 {
    let f = crate::platform::guest_fn!(addr, fn(u32, u32) -> f32);
    f(a, b)
}

/// Calls vtable slot `slot` with one argument and returns the `f32` in `f1`.
///
/// # Safety
/// `vtable_object` must hold a readable vtable pointer and `slot` must point
/// to code with that prototype.
pub(crate) unsafe fn vcall_f32_arg1(vtable_object: usize, slot: usize, a: u32) -> f32 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    let f = crate::platform::guest_fn!(function, fn(u32) -> f32);
    f(a)
}

/// Resolves a hit between the segment at `+0x128`/`+0x134` and the world.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c543b0`, address `0x80C543B0`, size 244 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c543b0_FUN_80c543b0.c`.
///
/// # Arguments
/// * `magnitude` - signed impulse magnitude; its absolute value is stored.
/// * `actor` - object with the embedded collider at `+4` and the two segment
///   endpoints `+0x128`/`+0x134`.
/// * `direction` - three-word vector copied to `+0x11C/+0x120/+0x124`.
///
/// # Side effects
/// Sets flag bit `8` through `0x80C56240`, calls collider slot `+0x24`,
/// writes the result byte `+0x140`, and on a hit stores the magnitude at
/// `+0x118`, the direction, the relative offset `+0xB8..+0xC0`, and clears
/// `+0x285/+0x286`.
///
/// # Safety
/// The collider vtable and the two endpoints must be initialized.
///
/// # Confidence
/// high - the collider call and all stores are literal.
pub unsafe fn fn_80c543b0(magnitude: f64, actor: usize, direction: usize) {
    if platform::read_u32(actor + 0x78) & 8 != 0 {
        platform::call3(crate::platform::rel(0x80C5_6240), actor as u32, 8, 1);
    }

    let hit = vcall3(
        actor + 4,
        0x24,
        actor as u32,
        (actor + 0x128) as u32,
        (actor + 0x134) as u32,
    );
    platform::write_u8(actor + 0x140, hit as u8);

    if hit as u8 != 0 {
        platform::write_f32(actor + 0x118, magnitude.abs() as f32);
        platform::write_u32(actor + 0x11C, platform::read_u32(direction));
        platform::write_u32(actor + 0x120, platform::read_u32(direction + 4));
        platform::write_u32(actor + 0x124, platform::read_u32(direction + 8));
        platform::write_f32(
            actor + 0xB8,
            platform::read_f32(actor + 0x134) - platform::read_f32(actor + 0xC),
        );
        platform::write_f32(
            actor + 0xBC,
            platform::read_f32(actor + 0x138) - platform::read_f32(actor + 0x10),
        );
        platform::write_f32(
            actor + 0xC0,
            platform::read_f32(actor + 0x13C) - platform::read_f32(actor + 0x14),
        );
        platform::write_u8(actor + 0x286, 0);
        platform::write_u8(actor + 0x285, 0);
    }
}

/// Destructor wrapper for the two eight-slot `0x0C`-stride arrays.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55f30`, address `0x80C55F30`, size 132 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55f30_FUN_80c55f30.c`.
///
/// # Arguments
/// * `this` - object created by the wave-15 interval constructor; null is
///   returned unchanged.
/// * `free_it` - positive to release the object with `0x802B9280`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases the array at `+0x21C` then the array at `+0x1BC`, both with
/// [`fn_80c00200`], stride `0x0C` and eight slots.
///
/// # Safety
/// `this` must be a live interval object or null.
///
/// # Confidence
/// high - the descriptor order and the two array bounds are literal.
pub unsafe fn fn_80c55f30(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call4(
            0x802D_CA98,
            (this + 0x21C) as u32,
            crate::platform::rel(0x80C0_0200usize) as u32,
            0x0C,
            8,
        );
        platform::call4(
            0x802D_CA98,
            (this + 0x1BC) as u32,
            crate::platform::rel(0x80C0_0200usize) as u32,
            0x0C,
            8,
        );
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Builds the attack direction vector and integrates the actor position.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56720`, address `0x80C56720`, size 324 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56720_FUN_80c56720.c`.
///
/// # Arguments
/// * `actor` - object with the input word `+0x70`, the velocity
///   `+0x160/+0x164/+0x168` and the direction `+0x154..+0x17C`.
///
/// # Side effects
/// When bit `2` of `+0x70` is clear the direction is `(-x, -y, -z)`; when set
/// it is `(-x, -y, -300-z)` and `-300` is also written to `+0x15C`. The angle
/// of that vector is stored at `+0x178` with `0x801C14C0`, then
/// `0x80C509B0` and `0x80C56240` are called and the velocity is added to
/// `+0xC/+0x10/+0x14`.
///
/// # Safety
/// `0x801C14C0` must accept a three-float vector and the actor fields must be
/// initialized.
///
/// # Confidence
/// high - the branch condition, both vectors and the integration are exact.
/// The export also writes a second, unread local vector in each branch; those
/// dead stack stores are omitted.
pub unsafe fn fn_80c56720(actor: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x80C5_932C)); // 0.0
    let negative = platform::read_f32(crate::platform::rel(0x80C5_9350)); // -300.0
    let mut direction = crate::platform::GuestLocal::new( [0u32; 3]);

    if platform::read_u32(actor + 0x70) & 2 == 0 {
        direction[0] = (zero - platform::read_f32(actor + 0x160)).to_bits();
        platform::write_f32(actor + 0x154, zero);
        direction[1] = (zero - platform::read_f32(actor + 0x164)).to_bits();
        direction[2] = (zero - platform::read_f32(actor + 0x168)).to_bits();
        platform::write_f32(actor + 0x158, zero);
        platform::write_f32(actor + 0x15C, zero);
        platform::write_u8(actor + 0x17C, 1);
    } else {
        direction[2] = (negative - platform::read_f32(actor + 0x168)).to_bits();
        platform::write_f32(actor + 0x154, zero);
        direction[1] = (zero - platform::read_f32(actor + 0x164)).to_bits();
        direction[0] = (zero - platform::read_f32(actor + 0x160)).to_bits();
        platform::write_f32(actor + 0x158, zero);
        platform::write_f32(actor + 0x15C, negative);
        platform::write_u8(actor + 0x17C, 1);
    }

    let angle = call_f32_1(0x801C_14C0, direction.as_ptr() as u32);
    platform::write_f32(actor + 0x178, angle);

    platform::in_frame(crate::platform::rel(0x80C5_09B0u32), || fn_80c509b0(actor + 0x154));
    platform::call3(
        crate::platform::rel(0x80C5_6240),
        actor as u32,
        2,
        platform::read_u8(actor + 0x17C) as u32,
    );

    platform::write_f32(actor + 0x0C, platform::read_f32(actor + 0x0C) + platform::read_f32(actor + 0x160));
    platform::write_f32(actor + 0x10, platform::read_f32(actor + 0x10) + platform::read_f32(actor + 0x164));
    platform::write_f32(actor + 0x14, platform::read_f32(actor + 0x14) + platform::read_f32(actor + 0x168));
}

/// Integrates velocity and drift into the actor position.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56870`, address `0x80C56870`, size 156 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56870_FUN_80c56870.c`.
///
/// # Arguments
/// * `actor` - object with the position `+0x24/+0x28/+0x2C`, velocity
///   `+0xE8/+0xEC/+0xF0` and drift `+0xC4/+0xC8/+0xCC`.
///
/// # Side effects
/// Sets flag `4` through `0x80C56240` from byte `+0xF8`, calls
/// [`fn_80c509b0`] on `+0xD0`, then adds both velocity and drift to the
/// three position words.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three sums and both calls are literal.
pub unsafe fn fn_80c56870(actor: usize) {
    platform::call3(
        crate::platform::rel(0x80C5_6240),
        actor as u32,
        4,
        platform::read_u8(actor + 0xF8) as u32,
    );
    platform::in_frame(crate::platform::rel(0x80C5_09B0u32), || fn_80c509b0(actor + 0xD0));

    // observed: `+0xE8 + +0xC4` (and siblings) first, then added to the position.
    platform::write_f32(
        actor + 0x24,
        platform::read_f32(actor + 0x24) + (platform::read_f32(actor + 0xE8) + platform::read_f32(actor + 0xC4)),
    );
    platform::write_f32(
        actor + 0x28,
        platform::read_f32(actor + 0x28) + (platform::read_f32(actor + 0xEC) + platform::read_f32(actor + 0xC8)),
    );
    platform::write_f32(
        actor + 0x2C,
        platform::read_f32(actor + 0x2C) + (platform::read_f32(actor + 0xF0) + platform::read_f32(actor + 0xCC)),
    );
}

/// Initializes the three-entry `+0x2E4` phase timer when the actor has no
/// active animation.
///
/// The phase is `3` in the normal scene (`0x80315B98 == 0` and the byte at
/// `0x80315B9D` is not `')'`), otherwise `6`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c50460`, address `0x80C50460`, size 128 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c50460_FUN_80c50460.c`.
///
/// # Arguments
/// * `actor` - actor with the four `+0x2F4..+0x300` words and the phase at
///   `+0x2E4`.
///
/// # Side effects
/// When `0x800C9610(actor, 0)` returns zero, writes four `-1` words and the
/// selected phase.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the guard, the scene test and all five stores are literal.
pub unsafe fn fn_80c50460(actor: usize) {
    if platform::call2(0x800C_9610, actor as u32, 0) == 0 {
        platform::write_u32(actor + 0x2F4, 0xFFFF_FFFF);
        platform::write_u32(actor + 0x2F8, 0xFFFF_FFFF);
        platform::write_u32(actor + 0x2FC, 0xFFFF_FFFF);
        platform::write_u32(actor + 0x300, 0xFFFF_FFFF);
        if platform::read_u32(0x8031_5B98) == 0 && platform::read_u8(0x8031_5B9D) != 0x29 {
            platform::write_u32(actor + 0x2E4, 3);
        } else {
            platform::write_u32(actor + 0x2E4, 6);
        }
    }
}

/// Returns the scenario-dependent boss phase id.
///
/// The global object at `0x8042A1A0` holds the mode word at `+0x240`. Mode `4`
/// returns `6` unless the staging word at `0x80C6C81C` is zero; mode `5`
/// returns `1` unless the word is one; every other mode returns `6`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c525a0`, address `0x80C525A0`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c525a0_FUN_80c525a0.c`.
///
/// # Returns
/// `0`, `1` or `6`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The global at `0x8042A1A0` must point to a readable object.
///
/// # Confidence
/// medium - the phase ids and comparisons are exact; the meaning of the staging
/// byte is inferred.
pub unsafe fn fn_80c525a0() -> u32 {
    let global = platform::read_u32(0x8042_A1A0) as usize;
    let mode = platform::read_i32(global + 0x240);
    let staging = platform::read_u32(crate::platform::rel(0x80C6_C81C));

    if mode == 4 {
        if staging != 0 {
            return 0;
        }
    } else if mode == 5 && staging != 1 {
        return 1;
    }
    6
}

/// Runs the three callbacks selected by flag `0x10` of `+0x78`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c560b0`, address `0x80C560B0`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c560b0_FUN_80c560b0.c`.
///
/// # Arguments
/// * `actor` - object with the flags `+0x78`/`+0x70` and the vtable at `+4`.
///
/// # Side effects
/// When `+0x78` bit `0x10` is set and `+0x70` bit `0x40` is clear, calls vtable
/// slots `+0x64`, `+0x44` and `+0x68` (the first printed without arguments,
/// the other two with the actor).
///
/// # Safety
/// The vtable at `+4` must be valid.
///
/// # Confidence
/// medium - the guard and the three slots are literal; the no-argument slot
/// follows the receiver convention.
pub unsafe fn fn_80c560b0(actor: usize) {
    if (platform::read_u32(actor + 0x78) & 0x10) != 0
        && (platform::read_u32(actor + 0x70) & 0x40) == 0
    {
        vcall1(actor + 4, 0x64, actor as u32);
        vcall1(actor + 4, 0x44, actor as u32);
        vcall1(actor + 4, 0x68, actor as u32);
    }
}

/// Sets or clears a flag bit and resets the `+0x150` gate.
///
/// `// observed:` the `+0x150` store is the second operand of a comma
/// expression, so it happens whenever `flag == 1`, even when the remaining
/// conditions fail.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c561e0`, address `0x80C561E0`, size 84 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c561e0_FUN_80c561e0.c`.
///
/// # Arguments
/// * `actor` - object with the flags `+0x70` and the gate `+0x150`.
/// * `flag` - bit to set or clear.
/// * `enable` - non-zero sets the bit, zero clears it.
///
/// # Side effects
/// May clear `+0x150`, may set `+0x150 = 1`, and updates `+0x70`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the comma expression, the gate and the masked store are literal.
pub unsafe fn fn_80c561e0(actor: usize, flag: u32, enable: i32) {
    if flag == 1 {
        platform::write_u32(actor + 0x150, 0);
        if (platform::read_u32(actor + 0x70) & 1) == 0 && enable == 1 {
            platform::write_u32(actor + 0x150, 1);
        }
    }

    if enable != 0 {
        platform::write_u32(actor + 0x70, platform::read_u32(actor + 0x70) | flag);
    } else {
        platform::write_u32(actor + 0x70, platform::read_u32(actor + 0x70) & !flag);
    }
}

/// Advances the `+0x150` countdown or dispatches the `0x80`/`1` flag pair.
///
/// When bit `1` or bit `0x80` of `+0x70` is set, a zero `+0x150` dispatches
/// `leading_zeros(flags & 0x80) >> 5` through vtable slot `+0x48`; otherwise
/// the counter is decremented. Bit `0x10` of `+0x70` always calls slot `+0x4C`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c562a0`, address `0x80C562A0`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c562a0_FUN_80c562a0.c`.
///
/// # Arguments
/// * `actor` - object with the flags `+0x70`, the counter `+0x150` and the
///   vtable at `+4`.
///
/// # Side effects
/// One or two virtual calls and one signed decrement.
///
/// # Safety
/// The vtable at `+4` must be valid.
///
/// # Confidence
/// high - the bit masks, the `countLeadingZeros` expression and both slots are
/// literal.
pub unsafe fn fn_80c562a0(actor: usize) {
    let flags = platform::read_u32(actor + 0x70);
    if (flags & 1) != 0 || (flags & 0x80) != 0 {
        if platform::read_i32(actor + 0x150) == 0 {
            let index = (flags & 0x80).leading_zeros() >> 5;
            vcall2(actor + 4, 0x48, actor as u32, index);
        } else {
            platform::write_i32(actor + 0x150, platform::read_i32(actor + 0x150) - 1);
        }
    }

    if (platform::read_u32(actor + 0x70) & 0x10) != 0 {
        vcall1(actor + 4, 0x4C, actor as u32);
    }
}

/// Blends the previous position into the current one when flag `0x20` of
/// `+0x78` is set.
///
/// Each component is `new * (1 - 0.2) + old * 0.2` using the constants at
/// `0x80C5933C` (`1.0`) and `0x80C59374` (`0.2`). The resulting position is
/// always copied into the previous-position triple at `+0x30`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56950`, address `0x80C56950`, size 180 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56950_FUN_80c56950.c`.
///
/// # Arguments
/// * `actor` - actor with the flag `+0x78`, the position `+0xC..+0x14` and the
///   previous position `+0x30..+0x38`.
///
/// # Side effects
/// Up to three `f32` blends and three word copies.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the blend weights and the three copies are literal.
pub unsafe fn fn_80c56950(actor: usize) {
    if (platform::read_u32(actor + 0x78) & 0x20) != 0 {
        let blend = platform::read_f32(crate::platform::rel(0x80C5_9374)); // 0.2
        let keep = platform::read_f32(crate::platform::rel(0x80C5_933C)) - blend; // 1.0 - 0.2
        let old_x = platform::read_f32(actor + 0xC);
        let old_y = platform::read_f32(actor + 0x10);
        let old_z = platform::read_f32(actor + 0x14);

        platform::write_f32(
            actor + 0xC,
            platform::read_f32(actor + 0x30) * keep + old_x * blend,
        );
        platform::write_f32(
            actor + 0x10,
            platform::read_f32(actor + 0x34) * keep + old_y * blend,
        );
        platform::write_f32(
            actor + 0x14,
            platform::read_f32(actor + 0x38) * keep + old_z * blend,
        );
    }

    platform::write_u32(actor + 0x30, platform::read_u32(actor + 0xC));
    platform::write_u32(actor + 0x34, platform::read_u32(actor + 0x10));
    platform::write_u32(actor + 0x38, platform::read_u32(actor + 0x14));
}

/// Maps a single input bit to its flag mask.
///
/// The five inputs and their masks are `0x20000000 -> 0x40`,
/// `0x40000000 -> 0x20`, `0x80 -> 1`, `0x400000 -> 0x10` and
/// `0x80000000 -> 0x80`; everything else maps to `0x100`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56b20`, address `0x80C56B20`, size 108 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56b20_FUN_80c56b20.c`.
///
/// # Arguments
/// * `_unused` - printed as `param_1` but never read.
/// * `mask` - the single input bit.
///
/// # Returns
/// The flag mask, or `0x100` for an unknown input.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; pure arithmetic.
///
/// # Confidence
/// high - the six comparisons and their results are literal.
pub unsafe fn fn_80c56b20(_unused: u32, mask: u32) -> u32 {
    if mask == 0x2000_0000 {
        return 0x40;
    }
    if mask == 0x4000_0000 {
        return 0x20;
    }
    if mask == 0x80 {
        return 1;
    }
    if mask != 0x0040_0000 {
        if mask != 0x8000_0000 {
            return 0x100;
        }
        return 0x80;
    }
    0x10
}

/// Initialises the `+0x7C` flash block once.
///
/// The block is only written while its `+0x29` guard byte is clear. The first
/// six words, the ninth word and the four `f32` parameters at `+0x2C..+0x38`
/// are stored, then the guard is set.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c508f0`, address `0x80C508F0`, size 108 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c508f0_FUN_80c508f0.c`.
///
/// # Arguments
/// * `a`, `b`, `c`, `d` - the four flash parameters.
/// * `block` - destination block with the guard byte at `+0x29`.
///
/// # Side effects
/// Up to eleven word stores and one byte store on the first call.
///
/// # Safety
/// `block + 0x38` must be writable.
///
/// # Confidence
/// high - the guard and every index are literal.
pub unsafe fn fn_80c508f0(a: f64, b: f64, c: f64, d: f64, block: usize) {
    if platform::read_u8(block + 0x29) == 0 {
        let zero = platform::read_u32(crate::platform::rel(0x80C5_9298));
        for index in [0usize, 1, 2, 3, 4, 5, 9] {
            platform::write_u32(block + index * 4, zero);
        }
        platform::write_f32(block + 0x2C, a as f32);
        platform::write_f32(block + 0x30, b as f32);
        platform::write_f32(block + 0x34, c as f32);
        platform::write_f32(block + 0x38, d as f32);
        platform::write_u8(block + 0x29, 1);
    }
}

/// Moves the actor along X against the target and updates the contact vector.
///
/// The function copies the two points to `+0x128..+0x13C`, asks the class slot
/// `+0x24` whether the points are acceptable, and, when they are, builds the
/// `+0xD0..+0xD8` contact vector, its length at `+0xF4`, and accumulates it
/// into `+0x10C..+0x114`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c52730`, address `0x80C52730`, size 628 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c52730_FUN_80c52730.c`.
///
/// # Arguments
/// * `actor` - actor with the position `+0x24` and the contact accumulator
///   `+0x10C`.
/// * `enabled` - when zero the side test is skipped.
/// * `from` - first point (`x`, `y`, `z`).
/// * `to` - second point (`x`, `y`, `z`).
///
/// # Side effects
/// Six copies into `+0x128..+0x13C`, possible feedback writes to
/// `+0x10C..+0x114`, and the class slot `+0x24` call.
///
/// # Safety
/// Both points must hold three floats and the class vtable at `+4` must be
/// valid.
///
/// # Confidence
/// medium - the branch tree and every arithmetic step are literal; the GQR
/// staging in the export is a spill of single-precision stores.
pub unsafe fn fn_80c52730(actor: usize, enabled: i32, from: usize, to: usize) {
    platform::write_u32(actor + 0x128, platform::read_u32(from));
    platform::write_u32(actor + 0x12C, platform::read_u32(from + 4));
    platform::write_u32(actor + 0x130, platform::read_u32(from + 8));
    platform::write_u32(actor + 0x134, platform::read_u32(to));
    platform::write_u32(actor + 0x138, platform::read_u32(to + 4));
    platform::write_u32(actor + 0x13C, platform::read_u32(to + 8));

    let zero = platform::read_f32(crate::platform::rel(0x80C5_92B8)); // 0.0
    let from_x = platform::read_f32(from);
    if enabled == 0 || from_x == platform::read_f32(to) {
        if enabled != 0 {
            platform::write_u32(actor + 0x10C, platform::read_u32(0x8037_7DC8));
            platform::write_u32(actor + 0x110, platform::read_u32(0x8037_7DCC));
            platform::write_u32(actor + 0x114, platform::read_u32(0x8037_7DD0));
        }

        let mode = platform::read_i32(crate::platform::rel(0x80C6_C81C));
        if (mode != 0 || from_x <= platform::read_f32(actor + 0x24))
            && (mode != 1 || platform::read_f32(actor + 0x24) <= from_x)
        {
            let vtable = platform::read_u32(actor + 4) as usize;
            let function = platform::read_u32(vtable + 0x24) as usize;
            let accepted =
                platform::call3(function, actor as u32, from as u32, to as u32) as u8;
            platform::write_u8(actor + 0x140, accepted);

            if accepted != 0 {
                // The six contact components reset before the new vector.
                platform::write_f32(actor + 0xC4, zero);
                platform::write_f32(actor + 0xC8, zero);
                platform::write_f32(actor + 0xCC, zero);
                platform::write_f32(actor + 0xDC, zero);
                platform::write_f32(actor + 0xE0, zero);
                platform::write_f32(actor + 0xE4, zero);

                let mut dx;
                let mut dy;
                if platform::call1(0x800F_A150, from as u32) == 0 {
                    let mut edge = platform::read_f32(actor + 0x3C);
                    if edge <= from_x {
                        edge = platform::read_f32(actor + 0x24);
                    }
                    dy = platform::read_f32(from + 4) - platform::read_f32(actor + 0x28);
                    dx = from_x - edge;
                } else {
                    dy = zero;
                    dx = zero;
                }

                let dz = zero - platform::read_f32(actor + 0xE4);
                platform::write_f32(actor + 0xD0, dx);
                let dy_delta = dy - platform::read_f32(actor + 0xE0);
                let dx_delta = dx - platform::read_f32(actor + 0xDC);
                platform::write_f32(actor + 0xD4, dy);
                platform::write_f32(actor + 0xD8, zero);
                platform::write_u8(actor + 0xF8, 1);

                let mut delta = crate::platform::GuestLocal::new( [dx_delta, dy_delta, dz]);
                let length = call_f32_1(0x801C_14C0, delta.as_mut_ptr() as u32);
                let z_total = platform::read_f32(actor + 0x114) + zero;

                platform::write_f32(actor + 0xF4, length);
                platform::write_f32(
                    actor + 0x10C,
                    platform::read_f32(actor + 0x10C) + dx,
                );
                platform::write_f32(
                    actor + 0x110,
                    platform::read_f32(actor + 0x110) + dy,
                );
                platform::write_f32(actor + 0x114, z_total);
            }
        }
    } else {
        platform::write_u32(actor + 0x10C, platform::read_u32(0x8037_7DC8));
        platform::write_u32(actor + 0x110, platform::read_u32(0x8037_7DCC));
        platform::write_u32(actor + 0x114, platform::read_u32(0x8037_7DD0));
    }
}

/// Runs the scene phase transition and publishes the flash block.
///
/// The function copies the player position into `+0x3C/+0x48`, copies it into
/// `+0x54/+0x60`, sets the staging byte `0x80C6C81C` to `4`, and selects one of
/// the phases `0`/`2`/`3`/`4` from the three scene tables. The fallback is
/// phase `5`, which either announces a discard through `0x8079A350` or snaps
/// the actor back to its base position. Staging `5`/`6` is chosen when the
/// `+0x60` scene word is already set.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53860`, address `0x80C53860`, size 1024 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53860_FUN_80c53860.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the actor from
///   the incoming `r3` (`mr r27,r3`) and has no return value.
///
/// # Arguments
/// * `actor` - the actor; the incoming `r3`.
///
/// # Side effects
/// Many `f32` position copies, the staging word, `0x80C71158..0x80C71178`
/// zeroes, the `+0x6C/+0x78` class slots, and a final
/// [`fn_80c508f0`] call on `+0x7C`.
///
/// # Safety
/// The manager, the scene tables and the actor must be live.
///
/// # Confidence
/// medium - the nested discovery chain and all constants are literal; the
/// scene tables' row meaning is inferred from their masks.
pub unsafe fn fn_80c53860(actor: usize) {
    let manager = platform::read_u32(0x8042_A18C) as usize;
    let row = platform::read_i32(manager + 0x338C) as isize;
    let scene = (manager as isize + row * 0xBF8 + 0x1A0) as usize;
    let stage = (manager as isize + row * 0x16518 + 0x3394) as usize;
    let other = platform::read_u32(0x8042_A1A0) as usize;

    platform::call2(0x800F_1040, scene as u32, (actor + 0x3C) as u32);
    platform::call2(0x800F_1160, scene as u32, (actor + 0x48) as u32);

    let raised_y = platform::read_f32(actor + 0x44) + 130.0; // 0x80C592D8
    let dropped_z = platform::read_f32(actor + 0x50) + -100.0; // 0x80C592DC

    platform::write_u32(actor + 0x54, platform::read_u32(actor + 0x3C));
    platform::write_u32(actor + 0x58, platform::read_u32(actor + 0x40));
    platform::write_f32(actor + 0x5C, raised_y);
    platform::write_u32(actor + 0x60, platform::read_u32(actor + 0x48));
    platform::write_u32(actor + 0x64, platform::read_u32(actor + 0x4C));
    platform::write_f32(actor + 0x68, dropped_z);
    platform::write_u32(actor + 0x24, platform::read_u32(actor + 0x3C));
    platform::write_u32(actor + 0x28, platform::read_u32(actor + 0x40));
    platform::write_u32(actor + 0x2C, platform::read_u32(actor + 0x44));

    platform::write_u32(crate::platform::rel(0x80C6_C81C), 4);

    if platform::read_i32(platform::read_u32(0x8042_9F7C) as usize + 0x60) == 0 {
        let slot = platform::read_u32(other + 0x22C);
        let mut phase = 5i32;

        if platform::call3(0x800F_57A0, stage as u32, slot, 4) != 0
            && (platform::call2(0x800F_10B0, scene as u32, 0) != 0
                || platform::call2(0x800F_10B0, scene as u32, 1) != 0)
        {
            phase = 0;
        } else if platform::call3(0x800F_57A0, stage as u32, slot, 8) != 0
            && platform::call2(0x800F_10B0, scene as u32, 2) != 0
        {
            phase = 2;
        } else if platform::call3(0x800F_57A0, stage as u32, slot, 0x10) != 0
            && platform::call2(0x800F_10B0, scene as u32, 3) != 0
        {
            phase = 3;
        } else if platform::call3(0x800F_57A0, stage as u32, slot, 0x20) != 0
            && platform::call2(0x800F_10B0, scene as u32, 4) != 0
        {
            phase = 4;
        }

        let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
        if phase != 5 {
            platform::call3(
                0x800F_10D0,
                scene as u32,
                phase as u32,
                point.as_mut_ptr() as u32,
            );
            platform::write_f32(actor + 0x24, point[0]);
            platform::write_f32(actor + 0x28, point[1]);
            platform::write_f32(actor + 0x2C, point[2]);

            let vtable = platform::read_u32(actor + 4) as usize;
            let function = platform::read_u32(vtable + 0x6C) as usize;
            platform::call1(function, actor as u32);
        }

        if platform::call1(crate::platform::rel(0x8079_A350), other as u32) == 0 {
            if phase == 5 {
                if platform::call2(crate::platform::rel(0x8079_A4B0), other as u32, slot) == 0 {
                    let mut fallback = crate::platform::GuestLocal::new( [0f32; 3]);
                    let vtable = platform::read_u32(actor + 4) as usize;
                    let function = platform::read_u32(vtable + 0x78) as usize;
                    platform::call2(
                        function,
                        fallback.as_mut_ptr() as u32,
                        actor as u32,
                    );
                    platform::write_f32(actor + 0x24, fallback[0]);
                    platform::write_f32(actor + 0x28, fallback[1]);
                    platform::write_f32(actor + 0x2C, fallback[2]);
                } else {
                    platform::write_u32(actor + 0x24, platform::read_u32(actor + 0x3C));
                    platform::write_u32(actor + 0x28, platform::read_u32(actor + 0x40));
                    platform::write_u32(actor + 0x2C, platform::read_u32(actor + 0x44));
                }
            }
        } else {
            let zero = platform::read_u32(crate::platform::rel(0x80C5_92B8));
            platform::write_u32(crate::platform::rel(0x80C7_1158), zero);
            platform::write_u32(crate::platform::rel(0x80C7_115C), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1160), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1164), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1168), zero);
            platform::write_u32(crate::platform::rel(0x80C7_116C), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1170), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1174), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1178), zero);
            platform::write_u32(crate::platform::rel(0x80C6_C81C), 5);
        }
    } else {
        let mut fallback = crate::platform::GuestLocal::new( [0f32; 3]);
        let vtable = platform::read_u32(actor + 4) as usize;
        let function = platform::read_u32(vtable + 0x78) as usize;
        platform::call2(function, fallback.as_mut_ptr() as u32, actor as u32);
        platform::write_f32(actor + 0x24, fallback[0]);
        platform::write_f32(actor + 0x28, fallback[1]);
        platform::write_f32(actor + 0x2C, fallback[2]);
        platform::write_u32(crate::platform::rel(0x80C6_C81C), 6);
    }

    fn_80c508f0(0.2, 15.0, 1.0, 0.05, actor + 0x7C);
}

/// Moves the actor by the manager's velocity and notifies the owner.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53f90`, address `0x80C53F90`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53f90_FUN_80c53f90.c`.
///
/// # Arguments
/// * `actor` - actor with the position `+0x24..+0x2C`.
/// * `notify` - non-zero runs the `+4` vtable slot `+0x4C`.
///
/// # Side effects
/// Adds the manager `+0xAC - +0xB8` delta to the actor X and the three
/// `0x80C71170..0x80C71178` accumulators.
///
/// # Safety
/// The manager at `0x8042A1A0` and the actor vtable must be live.
///
/// # Confidence
/// high - the only non-zero delta and all five writes are literal.
pub unsafe fn fn_80c53f90(actor: usize, notify: i32) {
    let zero = platform::read_f32(crate::platform::rel(0x80C5_92B8)); // 0.0
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let delta_x = platform::read_f32(manager + 0xAC) - platform::read_f32(manager + 0xB8);

    let y = platform::read_f32(actor + 0x28) + zero;
    let z = platform::read_f32(actor + 0x2C) + zero;

    platform::write_f32(actor + 0x24, platform::read_f32(actor + 0x24) + delta_x);
    platform::write_f32(actor + 0x28, y);
    platform::write_f32(actor + 0x2C, z);

    platform::write_f32(crate::platform::rel(0x80C7_1170), platform::read_f32(crate::platform::rel(0x80C7_1170)) + delta_x);
    platform::write_f32(crate::platform::rel(0x80C7_1174), platform::read_f32(crate::platform::rel(0x80C7_1174)) + zero);
    platform::write_f32(crate::platform::rel(0x80C7_1178), platform::read_f32(crate::platform::rel(0x80C7_1178)) + zero);

    if notify != 0 {
        let vtable = platform::read_u32(actor + 4) as usize;
        let function = platform::read_u32(vtable + 0x4C) as usize;
        platform::call1(function, actor as u32);
    }
}

/// Builds an interpolated position and applies the source offset.
///
/// The function copies `source + 0x24..0x2C` into `out`, replaces the X with
/// `x`, and, when `blend` is zero, rebuilds the point through
/// [`fn_80c566f0`]. The final X is then shifted by `end_x - start_x`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55220`, address `0x80C55220`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55220_FUN_80c55220.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `source` - actor with the base position `+0x24..+0x2C`.
/// * `blend` - zero selects the [`fn_80c566f0`] rebuild path.
/// * `base`, `start`, `end` - pointers to the three input points.
///
/// # Side effects
/// Writes three floats through `out` and calls [`fn_80c566f0`] on the blend
/// path.
///
/// # Safety
/// All four pointers must address three readable floats and `out` must be
/// writable.
///
/// # Confidence
/// medium - the call order and the final offset are literal; the helper is
/// now [`fn_80c566f0`].
pub unsafe fn fn_80c55220(
    out: usize,
    source: usize,
    blend: i32,
    base: usize,
    start: usize,
    end: usize,
) {
    platform::write_u32(out, platform::read_u32(source + 0x24));
    platform::write_u32(out + 4, platform::read_u32(source + 0x28));
    platform::write_u32(out + 8, platform::read_u32(source + 0x2C));
    platform::write_u32(out, platform::read_u32(base));

    if blend == 0 {
        let mut local = crate::platform::GuestLocal::new( [0f32; 3]);
        fn_80c566f0(
            local.as_mut_ptr() as usize,
            source,
            base,
            start,
            end,
        );
        platform::write_f32(out, local[0]);
        platform::write_f32(out + 4, local[1]);
        platform::write_f32(out + 8, local[2]);
        platform::write_u32(out, platform::read_u32(base));
    }

    platform::write_f32(
        out,
        platform::read_f32(out) + (platform::read_f32(end) - platform::read_f32(start)),
    );
}

/// Computes a height ratio from the current and destination scene points.
///
/// The two scene points come from the manager fields `+0x264` and `+0x1FC`
/// when the stage query returns `0x44`, and from the player-pair tables
/// otherwise. The function measures both pair distances, then returns either
/// the player's height difference or the vertical component projected onto
/// that distance.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56390`, address `0x80C56390`, size 516 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56390_FUN_80c56390.c`.
///
/// # Arguments
/// * `actor` - object with the offset `+0x190`.
///
/// # Returns
/// The projected height ratio, or the player height delta when the first
/// distance is zero.
///
/// # Side effects
/// Four `f32` vector calls (`0x801C1650`) and two `0x802BE470` samples.
///
/// # Safety
/// The manager and scene pointers at `0x8042A1A0`/`0x8042A1AC` must be live.
///
/// # Confidence
/// medium - the branch tree and formula are literal; the vector helpers are
/// kept by address because their exact names are unknown.
pub unsafe fn fn_80c56390(actor: usize) -> f64 {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let stage = platform::read_u32(0x8042_A1AC) as usize;

    let mut first: [f32; 3];
    let mut second: [f32; 3];

    let query = platform::call1(crate::platform::rel(0x807A_7F80), stage as u32);
    if query == 0 || platform::call1(0x8010_15E0, stage as u32) == 0x44 {
        if platform::read_i32(manager + 0x22C) == platform::read_i32(manager + 0x230) {
            return platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64; // 0.0
        }
        if platform::read_i32(manager + 0x22C) < 0 || platform::read_i32(manager + 0x230) < 0 {
            return platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64;
        }

        let mut player = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call3(
            0x8010_0200,
            player.as_mut_ptr() as u32,
            platform::read_u32(0x8042_A18C),
            platform::read_u32(manager + 0x22C),
        );
        first = *player;

        let mut destination = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call3(
            0x8010_0200,
            destination.as_mut_ptr() as u32,
            platform::read_u32(0x8042_A18C),
            platform::read_u32(manager + 0x230),
        );
        second = *destination;
    } else {
        first = [
            platform::read_f32(manager + 0x264),
            platform::read_f32(manager + 0x268),
            platform::read_f32(manager + 0x26C),
        ];
        second = [
            platform::read_f32(manager + 0x1FC),
            platform::read_f32(manager + 0x200),
            platform::read_f32(manager + 0x204),
        ];
        if platform::read_f32(crate::platform::rel(0x80C5_9330)) != platform::read_f32(actor + 0x190) {
            second[1] = first[1] + platform::read_f32(actor + 0x190);
        }
    }

    let mut a = crate::platform::GuestLocal::new( [first[0], 0.0, first[2]]);
    let mut b = crate::platform::GuestLocal::new( [second[0], 0.0, second[2]]);
    // observed: 0x801C1650 returns the squared distance in f1, and
    // 0x802BE470 (a square root) takes it straight from f1.
    let squared_a = call_f32_2(0x801C_1650, a.as_mut_ptr() as u32, b.as_mut_ptr() as u32);
    let sqrt = crate::platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32);
    let mut distance_a = sqrt(squared_a) as f64;

    let mut c = crate::platform::GuestLocal::new( [
        platform::read_f32(manager + 0xAC),
        0.0,
        platform::read_f32(manager + 0xB4),
    ]);
    let mut d = crate::platform::GuestLocal::new( [
        platform::read_f32(manager + 0xB8),
        0.0,
        platform::read_f32(manager + 0xC0),
    ]);
    let squared_b = call_f32_2(0x801C_1650, c.as_mut_ptr() as u32, d.as_mut_ptr() as u32);
    let distance_b = sqrt(squared_b) as f64;

    if platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64 == distance_a {
        distance_a = (platform::read_f32(manager + 0xB0)
            - platform::read_f32(manager + 0xBC)) as f64;
    } else {
        distance_a =
            ((distance_b * (second[1] - first[1]) as f64) / distance_a) as f32 as f64;
    }

    distance_a
}


// ---------------------------------------------------------------------------
// Wave 20 - Iggy chain/effect cluster, collision probes, per-frame handlers,
// constructors and position helpers (0x80C06980..0x80C566F0)
// ---------------------------------------------------------------------------

/// Calls vtable slot `slot` with no arguments and returns the `f32` in `f1`.
///
/// # Arguments
/// * `vtable_object` - object whose first word is the vtable pointer.
/// * `slot` - byte offset of the virtual method inside the vtable.
///
/// # Safety
/// `vtable_object` must hold a readable vtable pointer and `slot` must point
/// to code with that prototype.
///
/// # Confidence
/// high - mechanical ABI shim; it mirrors [`vcall0`] with an `f1` return.
pub(crate) unsafe fn vcall_f32_0(vtable_object: usize, slot: usize) -> f32 {
    let vtable = platform::read_u32(vtable_object) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    let f = crate::platform::guest_fn!(function, fn() -> f32);
    f()
}

/// Calls a function shaped `(f64, f64, u32)` and returns the word in `r3`.
///
/// Used by [`fn_80c0ab10`] for the tile probe `0x80C0AC50`, whose two
/// coordinates the export promotes to `double` and whose result is a `bool`.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
///
/// # Confidence
/// high - mechanical ABI shim.
pub(crate) unsafe fn call_ff_u(addr: usize, a: f64, b: f64, c: u32) -> u32 {
    let f = crate::platform::guest_fn!(addr, fn(f64, f64, u32) -> u32);
    f(a, b, c)
}

/// Clears a six-word flash/effect block and its `+0x29` flag.
///
/// Words `0..5` and `9` are set to the `0x80C59298` constant (`0.0`); byte
/// `+0x29` is cleared. The block is used by the Morton flash and Wendy
/// transformation families.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c508a0`, address `0x80C508A0`, size 80 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c508a0_FUN_80c508a0.c`.
///
/// # Arguments
/// * `block` - writable effect block.
///
/// # Side effects
/// Seven word stores and one byte store.
///
/// # Safety
/// `block + 0x2A` must be writable.
///
/// # Confidence
/// high - every store offset is literal.
pub unsafe fn fn_80c508a0(block: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x80C5_9298));
    platform::write_u32(block, zero);
    platform::write_u32(block + 4, zero);
    platform::write_u32(block + 8, zero);
    platform::write_u32(block + 0x0C, zero);
    platform::write_u32(block + 0x10, zero);
    platform::write_u32(block + 0x14, zero);
    platform::write_u32(block + 0x24, zero);
    platform::write_u8(block + 0x29, 0);
}

/// Builds a position from the source block and the three offset points.
///
/// The X/Z words come from `source + 0x24`/`+0x2C`; the Y is
/// `a.y + (c.y - b.y)`. When `blend` is zero the point is first rebuilt by
/// [`fn_80c566f0`] and the Z is re-read from `a + 8`. The final Z always adds
/// `c.z - b.z`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c536f0`, address `0x80C536F0`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c536f0_FUN_80c536f0.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `source` - actor with the `+0x24..+0x2C` position.
/// * `blend` - zero selects the [`fn_80c566f0`] rebuild.
/// * `a`, `b`, `c` - pointers to the three input points.
///
/// # Side effects
/// Writes three floats through `out`.
///
/// # Safety
/// All five pointers must address three readable/writable floats.
///
/// # Confidence
/// medium - the stores and the branch are literal; the vectors are passed as
/// raw word copies exactly as the export prints them.
pub unsafe fn fn_80c536f0(
    out: usize,
    source: usize,
    blend: i32,
    a: usize,
    b: usize,
    c: usize,
) {
    platform::write_u32(out, platform::read_u32(source + 0x24));
    platform::write_u32(out + 4, platform::read_u32(source + 0x28));
    platform::write_u32(out + 8, platform::read_u32(source + 0x2C));
    platform::write_u32(out + 8, platform::read_u32(a + 8));

    if blend == 0 {
        let mut local = crate::platform::GuestLocal::new( [0f32; 3]);
        fn_80c566f0(local.as_mut_ptr() as usize, source, a, b, c);
        platform::write_f32(out, local[0]);
        platform::write_f32(out + 4, local[1]);
        platform::write_f32(out + 8, local[2]);
        platform::write_u32(out + 8, platform::read_u32(a + 8));
    }

    platform::write_f32(
        out + 8,
        platform::read_f32(out + 8)
            + (platform::read_f32(c + 8) - platform::read_f32(b + 8)),
    );
}

/// Returns the phase id selected by the current scene mode.
///
/// Mode `2` selects phase `4` unless the staging word is already `4`; mode `3`
/// selects phase `5` unless the staging word is already `5`; every other case
/// selects phase `6`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53ec0`, address `0x80C53EC0`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53ec0_FUN_80c53ec0.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `4`, `5` or `6`.
///
/// # Side effects
/// Reads the manager at `0x8042A1A0` and the staging word at `0x80C6C81C`.
///
/// # Safety
/// The manager pointer must be live.
///
/// # Confidence
/// high - the mode tests and the three results are literal.
pub unsafe fn fn_80c53ec0() -> u32 {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let mode = platform::read_i32(manager + 0x240);
    if mode == 2 {
        if platform::read_u32(crate::platform::rel(0x80C6_C81C)) != 4 {
            return 4;
        }
    } else if mode == 3 && platform::read_u32(crate::platform::rel(0x80C6_C81C)) != 5 {
        return 5;
    }
    6
}

/// Rebuilds a point from a source block and the Y difference of two offsets.
///
/// The X/Z words are copied from `source + 0x24`/`+0x2C`. The Y is
/// `a.y + (c.y - b.y)`. This is the shared helper used by
/// [`fn_80c536f0`] and [`fn_80c55220`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c566f0`, address `0x80C566F0`, size 44 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c566f0_FUN_80c566f0.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `source` - actor with the `+0x24..+0x2C` position.
/// * `a`, `b`, `c` - pointers to the three input points.
///
/// # Side effects
/// Three word/float stores through `out`.
///
/// # Safety
/// `source + 0x30` and `a/b/c + 8` must be readable, `out + 12` writable.
///
/// # Confidence
/// high - the three copies and the Y arithmetic are literal.
pub unsafe fn fn_80c566f0(out: usize, source: usize, a: usize, b: usize, c: usize) {
    let c_y = platform::read_f32(c + 4);
    let b_y = platform::read_f32(b + 4);
    let a_y = platform::read_f32(a + 4);
    platform::write_u32(out, platform::read_u32(source + 0x24));
    platform::write_u32(out + 8, platform::read_u32(source + 0x2C));
    platform::write_f32(out + 4, a_y + (c_y - b_y));
}

/// Constructs the `owner == 2` effect object.
///
/// Runs the shared initializer [`fn_80c55db0`] with owner `2`, then replaces the
/// sub-object vtable at `+0x04` with `0x80C6C650`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c537c0`, address `0x80C537C0`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c537c0_FUN_80c537c0.c`.
///
/// # Arguments
/// * `this` - object to initialize; also the return value.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the whole initializer block and the vtable at `+0x04`.
///
/// # Safety
/// `this` must cover every field written by [`fn_80c55db0`].
///
/// # Confidence
/// high - the owner constant and the vtable word are literal.
pub unsafe fn fn_80c537c0(this: usize) -> usize {
    platform::in_frame(crate::platform::rel(0x80C5_5DB0u32), || fn_80c55db0(this, 2));
    platform::write_u32(this + 0x04, crate::platform::rel(0x80C6_C650));
    this
}

/// Destroys an object through [`fn_80c55f30`], then releases it if asked.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53800`, address `0x80C53800`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53800_FUN_80c53800.c`.
///
/// # Arguments
/// * `this` - object, or null.
/// * `free_it` - positive to release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls [`fn_80c55f30`]`(this, 0)` and, when `free_it > 0`, `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live object.
///
/// # Confidence
/// high - the guards and both callees are literal.
pub unsafe fn fn_80c53800(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || fn_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Copies a three-float point and clamps its Z between two bounds.
///
/// The point is copied verbatim first. When the upper bound at `+0x44` is
/// below the copied Z, Z is replaced by that bound; when the lower bound at
/// `+0x50` is above Z, Z is replaced by the lower bound.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53e80`, address `0x80C53E80`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53e80_FUN_80c53e80.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `bounds` - object with the upper bound at `+0x44` and lower at `+0x50`.
/// * `point` - pointer to the three-float source.
///
/// # Side effects
/// Three stores, plus at most two Z corrections.
///
/// # Safety
/// `point + 12` and `bounds + 0x54` must be readable, `out + 12` writable.
///
/// # Confidence
/// high - the copy, both comparisons and both clamp stores are literal; the
/// export's `(float)` cast on the Z word is the `lfs` at `0x80C53E80`.
pub unsafe fn fn_80c53e80(out: usize, bounds: usize, point: usize) {
    let z = platform::read_f32(point + 8);
    let y = platform::read_f32(point + 4);
    let x = platform::read_f32(point);
    platform::write_f32(out, x);
    platform::write_f32(out + 4, y);
    platform::write_f32(out + 8, z);

    let upper = platform::read_f32(bounds + 0x44);
    if upper < z {
        platform::write_f32(out + 8, upper);
    }
    let lower = platform::read_f32(bounds + 0x50);
    if lower <= platform::read_f32(out + 8) {
        return;
    }
    platform::write_f32(out + 8, lower);
}

/// Constructs the `owner == 5` effect object.
///
/// Runs the shared initializer [`fn_80c55db0`] with owner `5`, then replaces the
/// sub-object vtable at `+0x04` with `0x80C6C540`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55490`, address `0x80C55490`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55490_FUN_80c55490.c`.
///
/// # Arguments
/// * `this` - object to initialize; also the return value.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the whole initializer block and the vtable at `+0x04`.
///
/// # Safety
/// `this` must cover every field written by [`fn_80c55db0`].
///
/// # Confidence
/// high - the owner constant and the vtable word are literal.
pub unsafe fn fn_80c55490(this: usize) -> usize {
    platform::in_frame(crate::platform::rel(0x80C5_5DB0u32), || fn_80c55db0(this, 5));
    platform::write_u32(this + 0x04, crate::platform::rel(0x80C6_C540));
    this
}

/// Fills a sixteen-byte block through one virtual call and consumes it in a
/// second.
///
/// Slot `+0x5C` of the sub-object at `+0x04` receives the block; slot `+0x70`
/// then receives the caller's value, the object itself and the same block.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55a90`, address `0x80C55A90`, size 100 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55a90_FUN_80c55a90.c`.
///
/// # Arguments
/// * `value` - first argument of the second virtual call (`param_1`).
/// * `object` - object with the sub-object vtable at `+0x04`.
///
/// # Side effects
/// Two virtual calls; the block contents are produced by the first and read by
/// the second.
///
/// # Safety
/// The sub-object at `+0x04` must be live; the block must be large enough for
/// whatever slot `+0x5C` writes (sixteen bytes are reserved, as in the export).
///
/// # Confidence
/// medium - the two slots and the argument order are literal; the block size
/// comes from the export's 16-byte stack slot.
pub unsafe fn fn_80c55a90(value: u32, object: usize) {
    // observed: the export reserves `undefined1 auStack_18[16]`.
    let mut block = crate::platform::GuestLocal::new( [0u32; 4]);
    vcall1(object + 4, 0x5C, block.as_mut_ptr() as u32);
    vcall3(
        object + 4,
        0x70,
        value,
        object as u32,
        block.as_ptr() as u32,
    );
}

/// Maps a controller mask to the index of its lowest set bit.
///
/// Bit 0 maps to `0`, bit 1 to `1`, and so on through bit 7 (`0x80`) which maps
/// to `7`. A mask with none of those bits set maps to `8`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56b90`, address `0x80C56B90`, size 232 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56b90_FUN_80c56b90.c`.
///
/// # Arguments
/// * `_unused` - first word forwarded to [`fn_80c56b20`]; never read there.
/// * `mask` - the controller bit passed to [`fn_80c56b20`].
///
/// # Returns
/// `0..7` for the first set bit, or `8` when no bit is set.
///
/// # Side effects
/// None beyond the [`fn_80c56b20`] call.
///
/// # Safety
/// None; pure arithmetic.
///
/// # Confidence
/// medium - the eight unrolled bit tests are literal; the second argument is
/// inferred because the export prints `fn_80c56b20()` without arguments while
/// its caller at `0x80C56EC0` passes `(iVar7, param_4)`.
pub unsafe fn fn_80c56b90(_unused: u32, mask: u32) -> u32 {
    let flags = fn_80c56b20(_unused, mask);
    let mut bit = 0u32;
    while bit < 8 {
        if flags & (1u32 << bit) != 0 {
            return bit;
        }
        bit += 1;
    }
    8
}

/// Initializes the eight timestamped slots of an effect block.
///
/// Each slot receives the `-1` sentinel at `+0x194 + 4 * index`, a zero byte at
/// `+0x1B4 + index`, the three-word vector at `+0x1BC + 12 * index` and again
/// at `+0x21C + 12 * index`, plus a zero byte at `+0x27C + index`. The two
/// vectors are copied from the three runtime words at `0x80377DC8`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56e00`, address `0x80C56E00`, size 188 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56e00_FUN_80c56e00.c`.
///
/// # Arguments
/// * `base` - effect block; the initialized fields start at `+0x194`.
///
/// # Side effects
/// Eight iterations of nine stores each.
///
/// # Safety
/// `base + 0x27C + 8` must be writable and the three source words readable.
///
/// # Confidence
/// medium - the offsets and the sentinel are literal; the three copied words
/// are runtime data with no recovered meaning (`// unknown:`).
pub unsafe fn fn_80c56e00(base: usize) {
    let mut index = 0usize;
    while index < 8 {
        platform::write_i32(base + 0x194 + index * 4, -1);
        platform::write_u8(base + 0x1B4 + index, 0);
        platform::write_f32(
            base + 0x1BC + index * 0x0C,
            platform::read_f32(0x8037_7DC8),
        );
        platform::write_f32(
            base + 0x1C0 + index * 0x0C,
            platform::read_f32(0x8037_7DCC),
        );
        platform::write_f32(
            base + 0x1C4 + index * 0x0C,
            platform::read_f32(0x8037_7DD0),
        );
        platform::write_f32(
            base + 0x21C + index * 0x0C,
            platform::read_f32(0x8037_7DC8),
        );
        platform::write_f32(
            base + 0x220 + index * 0x0C,
            platform::read_f32(0x8037_7DCC),
        );
        platform::write_f32(
            base + 0x224 + index * 0x0C,
            platform::read_f32(0x8037_7DD0),
        );
        platform::write_u8(base + 0x27C + index, 0);
        index += 1;
    }
}

/// Builds the two Kameck route entries and their `0x38`-byte elements.
///
/// On first use the two static path pointers at `0x80C71128`/`0x80C7112C` are
/// filled from `0x80C6C148`/`0x80C6C15C` and guarded by `0x80C71130`. The
/// helper then fills both slots: `0x80C51520` consumes the path pointer and
/// [`fn_80c516e0`] consumes the corresponding `+0x0C`/`+0x10` row handle.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c51460`, address `0x80C51460`, size 188 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51460_FUN_80c51460.c`.
///
/// # Arguments
/// * `this` - route owner with the two row handles at `+0x0C` and `+0x10`.
///
/// # Side effects
/// One-time static initialization and, per slot, one path setup and one
/// element construction.
///
/// # Safety
/// `this` must cover `+0x10`; the static path words must be readable.
///
/// # Confidence
/// medium - the guard, both pointers and the loop are literal; the first
/// callee is kept as a by-address call because it is not translated.
pub unsafe fn fn_80c51460(this: usize) {
    if platform::read_u8(crate::platform::rel(0x80C7_1130)) == 0 {
        // observed: PTR_s_kameckRoute1 / PTR_s_kameckRoute2 at these words.
        platform::write_u32(crate::platform::rel(0x80C7_1128), platform::read_u32(crate::platform::rel(0x80C6_C148)));
        platform::write_u32(crate::platform::rel(0x80C7_112C), platform::read_u32(crate::platform::rel(0x80C6_C15C)));
        platform::write_u8(crate::platform::rel(0x80C7_1130), 1);
    }

    let mut index = 0usize;
    while index < 2 {
        let path = platform::read_u32(crate::platform::rel(0x80C7_1128) + index * 4);
        platform::call3(crate::platform::rel(0x80C5_1520), this as u32, index as u32, path);
        platform::in_frame(crate::platform::rel(0x80C5_16E0u32), || fn_80c516e0(
            this,
            index as u32,
            platform::read_u32(this + 0x0C + index * 4),
        ));
        index += 1;
    }
}

/// Constructs one `0x38`-byte Kameck route element and publishes its handle.
///
/// `0x802B9210(0x38)` allocates the element. The constructor `0x80103AC0`
/// produces the handle stored at `slot + 0x14`. A nine-word descriptor is then
/// built from the route constants at `0x80C6C194..0x80C6C1A4`, the runtime
/// vector at `0x80377DC8` and the caller's `value`, and passed to
/// `0x80103D40`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c516e0`, address `0x80C516E0`, size 204 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c516e0_FUN_80c516e0.c`.
///
/// # Arguments
/// * `this` - route owner; the slot is `this + 4 * index + 0x14`.
/// * `index` - element index.
/// * `value` - first word of the descriptor (the path handle).
///
/// # Side effects
/// Allocates `0x38` bytes and performs the descriptor call.
///
/// # Safety
/// `this + 4 * index + 0x14` must be writable.
///
/// # Confidence
/// medium - all stores and the descriptor layout are literal; the export
/// prints `0x80103AC0` without arguments, so the allocator block is not
/// forwarded here.
pub unsafe fn fn_80c516e0(this: usize, index: u32, value: u32) {
    let allocation = platform::call1(0x802B_9210, 0x38);
    let handle = if allocation != 0 {
        platform::call1(0x8010_3AC0, allocation)
    } else {
        0
    };

    let slot = this + index as usize * 4;
    platform::write_u32(slot + 0x14, handle);

    let mut descriptor = crate::platform::GuestLocal::new( [0u32; 9]);
    descriptor[0] = value;
    descriptor[1] = platform::read_u32(crate::platform::rel(0x80C6_C194));
    descriptor[2] = platform::read_u32(crate::platform::rel(0x80C6_C198));
    descriptor[3] = platform::read_u32(crate::platform::rel(0x80C6_C19C));
    descriptor[4] = platform::read_u32(crate::platform::rel(0x80C6_C1A4));
    descriptor[5] = platform::read_u32(crate::platform::rel(0x80C6_C1A0));
    descriptor[6] = platform::read_u32(0x8037_7DC8);
    descriptor[7] = platform::read_u32(0x8037_7DCC);
    descriptor[8] = platform::read_u32(0x8037_7DD0);
    platform::call2(
        0x8010_3D40,
        handle,
        descriptor.as_mut_ptr() as u32,
    );
}

/// Countdown that latches its first value and returns `1` when it expires.
///
/// A `-1` halfword at `+0x2C` is replaced by `initial`. A positive value is
/// decremented and reports `0`; zero or negative reports `1` and resets the
/// halfword to `-1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c517b0`, address `0x80C517B0`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c517b0_FUN_80c517b0.c`.
///
/// # Arguments
/// * `this` - object with the `+0x2C` countdown.
/// * `initial` - first value, used only when the field is `-1`.
///
/// # Returns
/// `1` when the countdown has expired, otherwise `0`.
///
/// # Side effects
/// Updates the `+0x2C` halfword.
///
/// # Safety
/// `this + 0x2C` must be readable and writable.
///
/// # Confidence
/// high - the three branches and the sentinel are literal.
pub unsafe fn fn_80c517b0(this: usize, initial: u16) -> u32 {
    if platform::read_u16(this + 0x2C) == 0xFFFF {
        platform::write_u16(this + 0x2C, initial);
    }
    let remaining = platform::read_u16(this + 0x2C) as i16;
    if remaining > 0 {
        platform::write_u16(this + 0x2C, (remaining - 1) as u16);
        0
    } else {
        platform::write_u16(this + 0x2C, 0xFFFF);
        1
    }
}

/// Cancels the `+0x5C` timer when one is active.
///
/// A non-negative `+0x5C` word is passed to `0x801055D0` together with the
/// global at `0x8042A27C`, and the field is reset to `-1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c517f0`, address `0x80C517F0`, size 72 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c517f0_FUN_80c517f0.c`.
///
/// # Arguments
/// * `this` - object with the `+0x5C` timer.
///
/// # Side effects
/// One cancel call and one store.
///
/// # Safety
/// `this + 0x5C` must be readable and writable.
///
/// # Confidence
/// medium - the guard and store are literal; the exported call prints the
/// timer word but not the global argument, which is supplied from `0x8042A27C`.
pub unsafe fn fn_80c517f0(this: usize) {
    if platform::read_i32(this + 0x5C) >= 0 {
        platform::call2(
            0x8010_55D0,
            platform::read_u32(0x8042_A27C),
            platform::read_u32(this + 0x5C),
        );
        platform::write_i32(this + 0x5C, -1);
    }
}

/// Integrates the local position and the two global accumulators.
///
/// The X/Y fields at `+0x24`/`+0x28` advance by the constant at `0x80C592B8`;
/// the Z field at `+0x2C` advances by the difference of the scene object's
/// fields at `+0xB4` and `+0xC0`, where the scene pointer is read from
/// `0x8042A1A0`. The same deltas are added to the globals at
/// `0x80C71170..0x80C71178`. A nonzero `update` dispatches vtable slot
/// `+0x4C` on the `+4` sub-object.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c52670`, address `0x80C52670`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c52670_FUN_80c52670.c`.
///
/// # Arguments
/// * `this` - object with the `+0x24..+0x2C` position.
/// * `update` - nonzero to dispatch the `+0x4C` slot.
///
/// # Side effects
/// Six float accumulations and one optional virtual call.
///
/// # Safety
/// `this` and the three globals must be writable; the vtable at `+4` must be
/// valid when `update` is nonzero.
///
/// # Confidence
/// medium - every offset and store is literal; the receiver of the argument-less
/// virtual call is supplied as `this` from the vtable-at-`+4` shape.
pub unsafe fn fn_80c52670(this: usize, update: i32) {
    let step = platform::read_f32(crate::platform::rel(0x80C5_92B8));
    let scene = platform::read_u32(0x8042_A1A0) as usize;
    let z_step = platform::read_f32(scene + 0xB4) - platform::read_f32(scene + 0xC0);

    platform::write_f32(this + 0x24, platform::read_f32(this + 0x24) + step);
    platform::write_f32(this + 0x28, platform::read_f32(this + 0x28) + step);
    platform::write_f32(this + 0x2C, platform::read_f32(this + 0x2C) + z_step);
    platform::write_f32(crate::platform::rel(0x80C7_1170), platform::read_f32(crate::platform::rel(0x80C7_1170)) + step);
    platform::write_f32(crate::platform::rel(0x80C7_1174), platform::read_f32(crate::platform::rel(0x80C7_1174)) + step);
    platform::write_f32(crate::platform::rel(0x80C7_1178), platform::read_f32(crate::platform::rel(0x80C7_1178)) + z_step);

    if update != 0 {
        vcall1(this + 4, 0x4C, this as u32);
    }
}

/// Sets or clears one flag in the `+0x74` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56240`, address `0x80C56240`, size 40 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56240_FUN_80c56240.c`.
///
/// # Arguments
/// * `this` - object with the `+0x74` flag word.
/// * `flag` - bit mask.
/// * `enable` - nonzero sets, zero clears.
///
/// # Side effects
/// Reads and writes `+0x74`.
///
/// # Safety
/// `this + 0x74` must be readable and writable.
///
/// # Confidence
/// high - the mask algebra is literal.
pub unsafe fn fn_80c56240(this: usize, flag: u32, enable: i32) {
    if enable != 0 {
        platform::write_u32(this + 0x74, platform::read_u32(this + 0x74) | flag);
    } else {
        platform::write_u32(this + 0x74, platform::read_u32(this + 0x74) & !flag);
    }
}

/// Sets or clears one flag in the `+0x78` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56270`, address `0x80C56270`, size 40 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56270_FUN_80c56270.c`.
///
/// # Arguments
/// * `this` - object with the `+0x78` flag word.
/// * `flag` - bit mask.
/// * `enable` - nonzero sets, zero clears.
///
/// # Side effects
/// Reads and writes `+0x78`.
///
/// # Safety
/// `this + 0x78` must be readable and writable.
///
/// # Confidence
/// high - the mask algebra is literal.
pub unsafe fn fn_80c56270(this: usize, flag: u32, enable: i32) {
    if enable != 0 {
        platform::write_u32(this + 0x78, platform::read_u32(this + 0x78) | flag);
    } else {
        platform::write_u32(this + 0x78, platform::read_u32(this + 0x78) & !flag);
    }
}

/// Copies cached vectors into the live vectors when the `+0x70` flags ask.
///
/// Bit `4` copies `+0x18` to `+0x0C`; bit `8` copies `+0x20` to `+0x14` and
/// `+0x1C` to `+0x10`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56910`, address `0x80C56910`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56910_FUN_80c56910.c`.
///
/// # Arguments
/// * `this` - object with the flag word `+0x70` and the six vectors.
///
/// # Side effects
/// One or three word copies.
///
/// # Safety
/// All six fields must be readable and the destinations writable.
///
/// # Confidence
/// high - the two masks and the three copies are literal.
pub unsafe fn fn_80c56910(this: usize) {
    if (platform::read_u32(this + 0x70) & 4) != 0 {
        platform::write_u32(this + 0x0C, platform::read_u32(this + 0x18));
    }
    if (platform::read_u32(this + 0x70) & 8) != 0 {
        platform::write_u32(this + 0x14, platform::read_u32(this + 0x20));
        platform::write_u32(this + 0x10, platform::read_u32(this + 0x1C));
    }
}

/// Probes the route tile selected by an input mask and publishes the result.
///
/// The route table and actor are the incoming `r3` and `r4`. The mask is mapped
/// by [`fn_80c56b20`] and its set-bit
/// index by [`fn_80c56b90`]. The selected row is resolved through `0x801002C0`
/// and tested with `0x800F57A0`; on success the flag byte at
/// `actor + bit + 0x1B4` is set and the index stored at `actor + bit * 4 +
/// 0x194`. The loop skips rows for which `0x800F9970` returns `1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56ec0`, address `0x80C56EC0`, size 352 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56ec0_FUN_80c56ec0.c`.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The old `call_u64` split the
///   save stub's fake `r3:r4` return: `r3` is the route table (`mr r24,r3`) and
///   `r4` the actor (`mr r26,r4`). The tail `lbz r3,0x1B4(r31)` is the return.
///
/// # Arguments
/// * `table` - route table; the incoming `r3`.
/// * `actor` - route actor; the incoming `r4`.
/// * `index` - starting row index (`r5`).
/// * `mask` - input bit passed to the two mask helpers (`r6`).
///
/// # Returns
/// The selected slot's flag byte (`lbz r3,0x1B4(actor)`).
///
/// # Side effects
/// One row resolution, at most one collision test, and the flag-byte return.
///
/// # Safety
/// The route table and actor must be live; the row stride is five bytes.
///
/// # Confidence
/// medium - every offset and call is literal; the table/actor bindings are the
/// incoming `r3`/`r4`, and the `0x800F57A0` path recomputes its world base from
/// a reused local.
pub unsafe fn fn_80c56ec0(
    actor: usize,
    table: usize,
    index: i32,
    mask: u32,
) -> u32 {
    let world = platform::read_u32(0x8042_A18C) as usize;

    fn_80c56b20(actor as u32, mask);
    let bit = platform::in_frame(crate::platform::rel(0x80C5_6B90u32), || fn_80c56b90(actor as u32, mask)) as usize;
    let slot = actor + bit * 4;

    let row = table + 0x0C;
    let row_base = platform::read_u32(row) as usize;
    let mut tile = platform::call2(
        0x8010_02C0,
        world as u32,
        (row_base + index as usize * 5) as u32,
    );

    if index == platform::read_i32(slot + 0x194) {
        platform::write_u8(actor + bit + 0x1B4, 0);
    }

    let flag_ptr = actor + bit + 0x1B4;
    if platform::read_u8(flag_ptr) == 0 {
        let world_base = world
            + platform::read_u32(world + 0x338C).wrapping_mul(0x16518) as usize
            + 0x3394;
        if platform::call3(0x800F_57A0, world_base as u32, tile, mask) != 0 {
            let mut next = index + 1;
            while next < platform::read_i32(table + 0x10) {
                let next_row = row_base + next as usize * 5;
                if platform::call1(0x800F_9970, next_row as u32) != 1 {
                    tile = platform::call2(0x8010_02C0, world as u32, next_row as u32);
                    let world_base = world
                        + platform::read_u32(world + 0x338C)
                            .wrapping_mul(0x16518) as usize
                        + 0x3394;
                    if platform::call3(
                        0x800F_57A0,
                        world_base as u32,
                        tile,
                        mask,
                    ) != 0
                    {
                        platform::write_u8(flag_ptr, 1);
                        platform::write_i32(slot + 0x194, next);
                    }
                    break;
                }
                next += 1;
            }
        }
    }

    platform::read_u8(flag_ptr) as u32
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`fn_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f1a0`, address `0x80C4F1A0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f1a0_FUN_80c4f1a0.c`.
///
/// # Arguments
/// * `node` - first object of the chain.
///
/// # Returns
/// The first object whose probe returned nonzero, or the recursive result.
///
/// # Side effects
/// Five virtual calls per body; one recursive body when all probes fail.
///
/// # Safety
/// Every `+0x30` link must be readable and hold a valid vtable pointer.
///
/// # Confidence
/// high - the body matches the translated [`fn_80c18390`] after relocation.
pub unsafe fn fn_80c4f1a0(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = platform::read_u32(current + 0x30) as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C4_F1A0u32), || fn_80c4f1a0(platform::read_u32(current + 0x30) as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Same shape as [`fn_80c18470`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f280`, address `0x80C4F280`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f280_FUN_80c4f280.c`.
///
/// # Confidence
/// medium - byte-identical to [`fn_80c37b90`] after relocation; the two string
/// helpers are named from their calling shape only.
pub unsafe fn fn_80c4f280(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Destroys an object through [`fn_80c55f30`], then releases it if asked.
///
/// Same shape as [`fn_80c53800`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c51d20`, address `0x80C51D20`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51d20_FUN_80c51d20.c`.
///
/// # Confidence
/// high - byte-identical to [`fn_80c53800`] after relocation.
pub unsafe fn fn_80c51d20(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || fn_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Destroys an object through [`fn_80c55f30`], then releases it if asked.
///
/// Same shape as [`fn_80c53800`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c51ec0`, address `0x80C51EC0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51ec0_FUN_80c51ec0.c`.
///
/// # Confidence
/// high - byte-identical to [`fn_80c53800`] after relocation.
pub unsafe fn fn_80c51ec0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || fn_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Copies a travel segment and updates the contact vector.
///
/// The function copies the two points into `+0x128..+0x13C`. When `enabled` is
/// zero or the two Z coordinates match, it optionally clears
/// `+0x10C..+0x114`, gates on the staging word `0x80C6C81C` (`5`/`4` against
/// the limit `+0x2C`), and asks the class slot `+0x24` whether the points are
/// acceptable. When they are, it builds the `+0xD0..+0xD8` contact vector, its
/// length at `+0xF4` through `0x801C14C0`, and accumulates it into
/// `+0x10C..+0x114`. If `0x800FA1D0` rejects the point, the vertical/horizontal
/// deltas fall back to the actor's `+0x44`/`+0x2C`/`+0x28` limits. When the two
/// points differ the X component of the contact vector is zero.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c54050`, address `0x80C54050`, size 864 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c54050_FUN_80c54050.c`.
///
/// # Arguments
/// * `actor` - actor with the position `+0x24` and the contact accumulator
///   `+0x10C`.
/// * `enabled` - when zero the Z equality and reset tests are skipped.
/// * `from` - first point (`x`, `y`, `z`).
/// * `to` - second point (`x`, `y`, `z`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six copies into `+0x128..+0x13C`, the contact vector and length writes,
/// possible accumulator updates, and the class slot `+0x24` call.
///
/// # Safety
/// Both points must hold three floats, the class vtable at `+4` must be valid,
/// and `0x800FA1D0`/`0x801C14C0` must accept the values.
///
/// # Confidence
/// medium - the branch tree, every arithmetic step and both mode constants are
/// literal; the export's GQR staging is paired-single register noise, the roles
/// of `0x800FA1D0` and the class check are inferred, and the sibling
/// [`fn_80c52730`] shows the same contact shape with different offsets.
pub unsafe fn fn_80c54050(actor: usize, enabled: i32, from: usize, to: usize) {
    platform::write_u32(actor + 0x128, platform::read_u32(from));
    platform::write_u32(actor + 0x12C, platform::read_u32(from + 4));
    platform::write_u32(actor + 0x130, platform::read_u32(from + 8));
    platform::write_u32(actor + 0x134, platform::read_u32(to));
    platform::write_u32(actor + 0x138, platform::read_u32(to + 4));
    platform::write_u32(actor + 0x13C, platform::read_u32(to + 8));

    let zero = platform::read_f32(crate::platform::rel(0x80C5_92B8)); // observed: 0.0
    let from_x = platform::read_f32(from);
    let from_z = platform::read_f32(from + 8);

    if enabled == 0 || from_z == platform::read_f32(to + 8) {
        if enabled != 0 {
            platform::write_u32(actor + 0x10C, platform::read_u32(0x8037_7DC8));
            platform::write_u32(actor + 0x110, platform::read_u32(0x8037_7DCC));
            platform::write_u32(actor + 0x114, platform::read_u32(0x8037_7DD0));
        }

        let mode = platform::read_i32(crate::platform::rel(0x80C6_C81C));
        if (mode != 5 || from_z <= platform::read_f32(actor + 0x2C))
            && (mode != 4 || platform::read_f32(actor + 0x2C) <= from_z)
        {
            let same_point = from_x == platform::read_f32(to)
                && platform::read_f32(from + 4) == platform::read_f32(to + 4)
                && from_z == platform::read_f32(to + 8);

            let accepted = if same_point {
                platform::write_u8(actor + 0x140, 1);
                true
            } else {
                let vtable = platform::read_u32(actor + 4) as usize;
                let function = platform::read_u32(vtable + 0x24) as usize;
                let verdict =
                    platform::call3(function, actor as u32, from as u32, to as u32) as u8;
                platform::write_u8(actor + 0x140, verdict);
                verdict != 0
            };

            if accepted {
                // The six contact components reset before the new vector.
                platform::write_f32(actor + 0xC4, zero);
                platform::write_f32(actor + 0xC8, zero);
                platform::write_f32(actor + 0xCC, zero);
                platform::write_f32(actor + 0xDC, zero);
                platform::write_f32(actor + 0xE0, zero);
                platform::write_f32(actor + 0xE4, zero);

                let mut dy = zero;
                let mut dz = zero;
                if platform::call1(0x800F_A1D0, from as u32) == 0 {
                    dy = platform::read_f32(from + 4) - platform::read_f32(actor + 0x28);
                    dz = if platform::read_f32(actor + 0x44) <= from_z {
                        from_z - platform::read_f32(actor + 0x44)
                    } else {
                        from_z - platform::read_f32(actor + 0x2C)
                    };
                }

                let dx = if same_point {
                    platform::read_f32(from) - platform::read_f32(actor + 0x24)
                } else {
                    zero
                };
                let dx_delta = dx - platform::read_f32(actor + 0xDC);
                let dy_delta = dy - platform::read_f32(actor + 0xE0);
                let dz_delta = dz - platform::read_f32(actor + 0xE4);

                platform::write_f32(actor + 0xD0, dx);
                platform::write_f32(actor + 0xD4, dy);
                platform::write_f32(actor + 0xD8, dz);
                platform::write_u8(actor + 0xF8, 1);

                let mut delta = crate::platform::GuestLocal::new( [dx_delta, dy_delta, dz_delta]);
                let length = call_f32_1(0x801C_14C0, delta.as_mut_ptr() as u32);

                platform::write_f32(actor + 0xF4, length);
                platform::write_f32(
                    actor + 0x10C,
                    platform::read_f32(actor + 0x10C) + dx,
                );
                platform::write_f32(
                    actor + 0x110,
                    platform::read_f32(actor + 0x110) + dy,
                );
                platform::write_f32(
                    actor + 0x114,
                    platform::read_f32(actor + 0x114) + dz,
                );
            }
        }
    } else {
        platform::write_u32(actor + 0x10C, platform::read_u32(0x8037_7DC8));
        platform::write_u32(actor + 0x110, platform::read_u32(0x8037_7DCC));
        platform::write_u32(actor + 0x114, platform::read_u32(0x8037_7DD0));
    }
}

/// Destroys an object through [`fn_80c55f30`], then releases it if asked.
///
/// Same shape as [`fn_80c53800`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55330`, address `0x80C55330`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55330_FUN_80c55330.c`.
///
/// # Confidence
/// high - byte-identical to [`fn_80c53800`] after relocation.
pub unsafe fn fn_80c55330(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || fn_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Destroys an object through [`fn_80c55f30`], then releases it if asked.
///
/// Same shape as [`fn_80c53800`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c554d0`, address `0x80C554D0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c554d0_FUN_80c554d0.c`.
///
/// # Confidence
/// high - byte-identical to [`fn_80c53800`] after relocation.
pub unsafe fn fn_80c554d0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || fn_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Wave 25: Kameck route population, the last release wrappers, small result
// hooks and ten `0x802DCBFC` destructor adapters
// ---------------------------------------------------------------------------
//
// This is the close-out pass over `d_en_bossNP`. After it, the only bodies
// left in `functions.tsv` are 12-byte state-id factories (already represented
// by their call sites in the eight registrars), the remaining 48-byte
// destructor adapters of the family started below, and five exports that stop
// at `halt_baddata()` and therefore have no complete control flow to record.
//
// `0x80C51520` is the last remaining multi-block body: it turns a scene list
// selected by a route name into one animated Kameck route row. The seven
// wrappers complete the `0x8015F800` release family, the six small hooks are
// the constant results the state machinery expects, and the ten adapters are
// the first slice of the 45-member `0x802DCBFC` destructor family.

/// Follows the signed relative offset stored at `node + field`.
///
/// The scene list used by `0x80C51520` stores its links as byte offsets
/// relative to the node itself, not as absolute pointers. A zero offset means
/// "no successor" and yields `0`.
///
/// # Arguments
/// * `node` - list node, or `0` for an empty list.
/// * `field` - byte offset of the signed link (`0x08` for the payload,
///   `0x60` for the next node).
///
/// # Returns
/// `node + offset`, or `0` when either the node or the link is zero.
///
/// # Safety
/// `node + field .. node + field + 4` must be readable when `node != 0`.
pub(crate) unsafe fn follow_relative(node: usize, field: usize) -> usize {
    if node == 0 {
        return 0;
    }
    let offset = platform::read_i32(node + field);
    if offset == 0 {
        0
    } else {
        (node as isize + offset as isize) as usize
    }
}

/// Calls a function shaped `(f64, u32, u32, u32)`.
///
/// Used by `0x80C51520`, whose route-animation factory `0x80105FD0` takes a
/// single-precision scale the export promotes to `double`, followed by three
/// integer arguments.
///
/// # Safety
/// `addr` must point to a PowerPC EABI function with that prototype.
pub(crate) unsafe fn call_f64_3(addr: usize, value: f64, a: u32, b: u32, c: u32) -> u32 {
    let func = crate::platform::guest_fn!(addr, fn(f64, u32, u32, u32) -> u32);
    func(value, a, b, c)
}

/// Populates one animated Kameck route row from a scene list selected by name.
///
/// The body looks `route_name` up on the current scene (global `0x8042A18C`),
/// counts the list nodes, and only acts when at least three nodes exist. It
/// allocates one `0x18`-byte object with `0x802B9210`, builds the route
/// animation with `0x80105FD0` (row scale from the float table `0x80C6C1A8`,
/// the point count minus two, and the word at `0x80C6C390`), and stores the
/// handle in the row slot at `owner + index * 4 + 0x0C`.
///
/// It then walks the same list a second time. Each node payload is read with
/// `0x801006E0`; the first node seeds the animation with `0x80106D10`, every
/// following node becomes an intermediate key through `0x80106280`, the last
/// node terminates the track with `0x80106D30`, and `0x801062B0` finalizes
/// the animation.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c51520`, address `0x80C51520`, size 444 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51520_FUN_80c51520.c`.
///
/// # Arguments
/// * `owner` - route owner; the row handle lands at `owner + index * 4 + 0x0C`
///   (`+0x0C` for index 0 and `+0x10` for index 1, matching
///   [`fn_80c51460`]).
/// * `index` - row index; also selects the float at
///   `0x80C6C1A8 + index * 4`.
/// * `route_name` - name handle for the scene lookup `0x80100530`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates `0x18` bytes, creates one animation object, performs two scene
/// lookups, and calls `0x801006E0`, `0x80106D10`, `0x80106280`, `0x80106D30`
/// and `0x801062B0` once per list node.
///
/// # Safety
/// The scene global and `route_name` must be valid, the list nodes must be
/// readable at `+0x08` and `+0x60`, and `owner` must cover `+0x10`.
///
/// # Confidence
/// medium - the two loops, every store and every call address are literal.
/// The export's `undefined8 uVar7` is the value left in `r3:r4` by the
/// `__savegprlr_27` prologue thunk `0x802DCD74`, so it is really the incoming
/// `(owner, index)` pair; the recovery is confirmed by the `+0x0C` row slot
/// agreeing with [`fn_80c51460`]. The roles of `0x80105FD0` and of the four
/// animation-key callees are inferred from their position in the loop.
pub unsafe fn fn_80c51520(owner: usize, index: u32, route_name: u32) {
    // observed: 0x8042A18C holds the current scene object (the same global is
    // read by game::bases::fn_8075ab00).
    let scene = platform::read_u32(0x8042_A18C);

    // Count the nodes of the list selected by `route_name`.
    let mut node = platform::call3(0x8010_0530, scene, route_name, 0) as usize;
    let mut count: i32 = 0;
    while node != 0 {
        count += 1;
        node = follow_relative(node, 0x60);
    }

    if count > 2 {
        // observed: 0x802B9210 is the default-heap `operator new(size)`.
        let memory = platform::call1(0x802B_9210, 0x18);

        // inferred: 0x80105FD0 builds the route animation from the per-row
        // scale, the fresh 0x18-byte block, the number of intermediate
        // points and the descriptor word at 0x80C6C390.
        let animation = if memory != 0 {
            call_f64_3(
                0x8010_5FD0,
                platform::read_f32(crate::platform::rel(0x80C6_C1A8) + index as usize * 4) as f64,
                memory,
                (count - 2) as u32,
                platform::read_u32(crate::platform::rel(0x80C6_C390)),
            )
        } else {
            0
        };

        // The route row owns one handle per index; +0x0C is index 0 and +0x10
        // is index 1 (see fn_80c51460).
        let slot = owner + index as usize * 4;
        platform::write_u32(slot + 0x0C, animation);

        // Start the key track from the first node of the same list.
        let first = platform::call3(0x8010_0530, scene, route_name, 0) as usize;
        let mut scratch = crate::platform::GuestLocal::new( [0u32; 10]);
        platform::call3(
            0x8010_06E0,
            scene,
            follow_relative(first, 0x08) as u32,
            scratch.as_mut_ptr() as u32,
        );
        platform::call2(
            0x8010_6D10,
            platform::read_u32(slot + 0x0C),
            scratch.as_mut_ptr() as u32,
        );

        // Every further node appends one key; the final node terminates it.
        let mut node = follow_relative(first, 0x60);
        let mut frame: i32 = 0;
        while node != 0 {
            platform::call3(
                0x8010_06E0,
                scene,
                follow_relative(node, 0x08) as u32,
                scratch.as_mut_ptr() as u32,
            );
            if follow_relative(node, 0x60) == 0 {
                platform::call2(
                    0x8010_6D30,
                    platform::read_u32(slot + 0x0C),
                    scratch.as_mut_ptr() as u32,
                );
            } else {
                platform::call3(
                    0x8010_6280,
                    platform::read_u32(slot + 0x0C),
                    frame as u32,
                    scratch.as_mut_ptr() as u32,
                );
                frame += 1;
            }
            node = follow_relative(node, 0x60);
        }

        platform::call1(0x8010_62B0, platform::read_u32(slot + 0x0C));
    }
}

// ---------------------------------------------------------------------------
// Small result hooks
// ---------------------------------------------------------------------------
//
// These are complete four- and eight-byte bodies whose whole contract is the
// value they return (or the single call they make before returning success).
// They are the callbacks the state dispatchers store as `"return true"` answers,
// so translating them removes the last by-address calls of their owners.

/// Does nothing; the whole four-byte body is a bare return.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c001f0`, address `0x80C001F0`, size 4 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c001f0_FUN_80c001f0.c`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export contains no statements.
pub unsafe fn fn_80c001f0() {}

/// Tail-branches to the Kameck route builder [`fn_80c51460`].
///
/// The REL exports this address as a four-byte thunk, so it is kept as its own
/// symbol even though the body is a single branch. Ghidra inlined the whole
/// target into the export, which is why the C evidence repeats the two-row
/// loop.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `thunk_FUN_80c51460`, address `0x80C51450`, size 4 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51450_thunk_FUN_80c51460.c`.
///
/// # Arguments
/// * `this` - route owner forwarded unchanged to [`fn_80c51460`].
///
/// # Side effects
/// Identical to [`fn_80c51460`].
///
/// # Safety
/// Same requirements as [`fn_80c51460`].
///
/// # Confidence
/// high - the four-byte body can only be a branch to the following function.
pub unsafe fn fn_80c51450(this: usize) {
    fn_80c51460(this);
}

// --- Wendy: the twelve remaining state-id factories ------------------------
//
// 0x80C4E010 registers seventeen Wendy states. Wave 29 translated the five
// entries at 0x80C4A8F0..0x80C4A930; the twelve bodies below complete that
// registrar's table. Unlike the first block, every entry here returns a
// distinct 0x8035.... word. The registrar calls them in descending address
// order, from 0x80C4F0B0 down to 0x80C4F000, and stores each result at the
// matching state's +0x30 word.
//
// `DieFumi` (0x80C4F0B0) is registered from a data string that begins with a
// stray backtick byte; 0x80C4E010 passes `...+ 1` to 0x8015F7C0. The readable
// text is quoted in that function's doc.

/// Returns the opaque Wendy state id `0x80358584`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_ShellAtk` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f000`, address `0x80C4F000`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f000_FUN_80c4f000.c`.
///
/// # Returns
/// `0x80358584`, the id registered for `StateID_ShellAtk`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f000() -> u32 {
    0x8035_8584
}

/// Returns the opaque Wendy state id `0x80358544`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_ShellAtk_St` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f010`, address `0x80C4F010`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f010_FUN_80c4f010.c`.
///
/// # Returns
/// `0x80358544`, the id registered for `StateID_ShellAtk_St`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f010() -> u32 {
    0x8035_8544
}

/// Returns the opaque Wendy state id `0x80358804`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoEscape_St` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f020`, address `0x80C4F020`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f020_FUN_80c4f020.c`.
///
/// # Returns
/// `0x80358804`, the id registered for `StateID_DemoEscape_St`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f020() -> u32 {
    0x8035_8804
}

/// Returns the opaque Wendy state id `0x803587C4`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoIkaku_Wait` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f030`, address `0x80C4F030`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f030_FUN_80c4f030.c`.
///
/// # Returns
/// `0x803587C4`, the id registered for `StateID_DemoIkaku_Wait`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f030() -> u32 {
    0x8035_87C4
}

/// Returns the opaque Wendy state id `0x80358784`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoIkaku` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f040`, address `0x80C4F040`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f040_FUN_80c4f040.c`.
///
/// # Returns
/// `0x80358784`, the id registered for `StateID_DemoIkaku`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f040() -> u32 {
    0x8035_8784
}

/// Returns the opaque Wendy state id `0x80358744`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoAwake_Wait` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f050`, address `0x80C4F050`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f050_FUN_80c4f050.c`.
///
/// # Returns
/// `0x80358744`, the id registered for `StateID_DemoAwake_Wait`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f050() -> u32 {
    0x8035_8744
}

/// Returns the opaque Wendy state id `0x80358704`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoAwake` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f060`, address `0x80C4F060`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f060_FUN_80c4f060.c`.
///
/// # Returns
/// `0x80358704`, the id registered for `StateID_DemoAwake`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f060() -> u32 {
    0x8035_8704
}

/// Returns the opaque Wendy state id `0x80358204`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_BigJump` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f070`, address `0x80C4F070`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f070_FUN_80c4f070.c`.
///
/// # Returns
/// `0x80358204`, the id registered for `StateID_BigJump`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f070() -> u32 {
    0x8035_8204
}

/// Returns the opaque Wendy state id `0x80358184`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_Jump` and stores the result in that
/// state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f080`, address `0x80C4F080`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f080_FUN_80c4f080.c`.
///
/// # Returns
/// `0x80358184`, the id registered for `StateID_Jump`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f080() -> u32 {
    0x8035_8184
}

/// Returns the opaque Wendy state id `0x80358344`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_Attack` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f090`, address `0x80C4F090`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f090_FUN_80c4f090.c`.
///
/// # Returns
/// `0x80358344`, the id registered for `StateID_Attack`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f090() -> u32 {
    0x8035_8344
}

/// Returns the opaque Wendy state id `0x803585C4`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_ShellOut` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f0a0`, address `0x80C4F0A0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f0a0_FUN_80c4f0a0.c`.
///
/// # Returns
/// `0x803585C4`, the id registered for `StateID_ShellOut`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f0a0() -> u32 {
    0x8035_85C4
}

/// Returns the opaque Wendy state id `0x803576F4`.
///
/// `// inferred:` state-id factory. [`fn_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DieFumi` and stores the result in
/// that state's `+0x30` word. The state name is passed to `0x8015F7C0` as
/// `0x80C6B623 + 1`; byte `0x80C6B623` is a stray backtick, so the readable
/// text is quoted here.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f0b0`, address `0x80C4F0B0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f0b0_FUN_80c4f0b0.c`.
///
/// # Returns
/// `0x803576F4`, the id registered for `StateID_DieFumi`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn fn_80c4f0b0() -> u32 {
    0x8035_76F4
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of a destructor-adapter pair that sits `0x60`
/// bytes before the effect-slot publisher [`fn_80c4f3a0`]; the second half
/// [`fn_80c4f370`] is `0x30` bytes further on. The owner is not proven: the
/// following body publishes effect slots and is not a constructor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f340`, address `0x80C4F340`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f340_FUN_80c4f340.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x18`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// Same hidden-`r12` this-adjust convention as `game::bases::fn_806512f0`.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80c4f340(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of a destructor-adapter pair that sits `0x60`
/// bytes before the effect-slot publisher [`fn_80c4f3a0`]; the first half
/// [`fn_80c4f340`] is `0x30` bytes earlier. The owner is not proven.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f370`, address `0x80C4F370`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f370_FUN_80c4f370.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// Same hidden-`r12` this-adjust convention as `game::bases::fn_806512f0`.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80c4f370(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x24);
}

// ---------------------------------------------------------------------------
// Route accessors (0x80C50000 bucket, wave 114)
// ---------------------------------------------------------------------------
//
// The last two entries of the `0x80C50000` bucket are the five- and six-
// instruction adapters below. They sit immediately before the Kameck route
// constructors `0x80C51460`/`0x80C51520`/`0x80C516E0` and both tail-branch into
// `main.dol`. Ghidra's C export stops at `halt_baddata()`, so the bodies were
// decoded from the raw REL text and the REL relocation stream.

/// Sample distance `0.0f` read by [`fn_80c51430`].
///
/// `// observed:` the `lis r5,0x80C6` / `lfs f1,-0x6D60(r5)` pair carries the
/// `ADDR16_HA`/`ADDR16_LO` relocations of this module's data section and
/// resolves to `0x80C592A0`; the word stored there is `0x00000000`, i.e.
/// `0.0f`. `// inferred:` it is the start of the route, because the sampler's
/// other call site in `d_basesNP` (at `0x8076FEB4`) passes its own distance
/// constant in the same `f1` slot.
pub(crate) const ROUTE_SAMPLE_START: usize = 0x80C5_92A0;

/// Reloads one `+0x14` slot word and tail-calls `main.dol`'s `0x80103DB0` with
/// it and the sentinel `-1`.
///
/// `// observed:` the raw REL text is exactly five instructions: `rlwinm
/// r0,r4,2,0,29`, `li r4,-1`, `add r3,r3,r0`, `lwz r3,0x14(r3)` and
/// `b 0x80103DB0`. The first scales the index by four, the third adds it to the
/// incoming object pointer, and the fourth loads the word at
/// `this + 4*index + 0x14`. The second overwrites the index register with
/// `-1`, so the callee receives `(slot_word, -1)`.
///
/// `// inferred:` the `+0x0C`/`+0x14` word pairs are two-slot arrays of heap
/// objects: the destructor [`fn_80c50b10`] releases both slots, the second
/// through vtable slot `+8`. The unlisted state-enter routine at `0x80C50BE0`
/// is the only caller: it invokes this body with index `0` and then writes
/// `+0x24 = 13`, `+0x2C = -1` and `+0x30 = 0.0f` on the same object.
///
/// # Original
/// - Ghidra: `FUN_80c512f0` at `0x80C512F0` (20 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c512f0_FUN_80c512f0.c`
///
/// # Arguments
/// * `this` - owner of the two-slot `+0x14` array.
/// * `index` - slot number; the only call site uses `0`.
///
/// # Returns
/// The callee's `r3`, forwarded unchanged. The only call site ignores it and
/// overwrites `r3` immediately.
///
/// # Side effects
/// Whatever `0x80103DB0` does with the slot word and the `-1` flag; the thunk
/// itself writes no memory.
///
/// # Safety
/// `this + 4*index + 0x14` must be readable, and the callee's own preconditions
/// must hold for the loaded word.
///
/// # Confidence
/// medium - the five instructions and the `-1` argument are literal in the raw
/// text, but `0x80103DB0` is one of the two `main.dol` addresses inside the gap
/// between `FUN_80103d90` and `FUN_80103e20` that have no recovered body, so
/// the meaning of both arguments is inferred from its call site only.
pub unsafe fn fn_80c512f0(this: usize, index: u32) -> u32 {
    // observed: rlwinm r0,r4,2,0,29 ; add r3,r3,r0
    let slot = this + index as usize * 4;
    // observed: lwz r3,0x14(r3)
    let word = platform::read_u32(slot + 0x14);
    // observed: li r4,-1 ; b 0x80103DB0
    platform::call2(0x8010_3DB0, word, 0xFFFF_FFFF)
}

/// Samples a route object at `t = 0.0f` into a caller-supplied three-float
/// vector.
///
/// `// observed:` six instructions: `rlwinm r0,r5,2,0,29`, `lis r5,0x80C6`,
/// `add r4,r4,r0`, `lfs f1,-0x6D60(r5)`, `lwz r4,0xC(r4)` and
/// `b 0x80106B40`. The `lis`/`lfs` pair is a relocated load of the constant at
/// [`ROUTE_SAMPLE_START`] (`0.0f`); the index scales the second argument and
/// the `lwz` picks the route word at `owner + 4*index + 0x0C`. `r3` (the output
/// vector) is never written by this body: the caller at `0x80C50C8C` sets it
/// to its own stack buffer just before the branch, and `r5` ends up holding
/// only the literal-pool base of the float load.
///
/// The tail target `0x80106B40` is the `main.dol` route sampler. Its export
/// takes `(double t, undefined4 out, int *route)`, reads `route[2]` as a
/// segment count and `*route` as the segment table, and forwards to `0x80106620`,
/// which writes three floats to `out`. The second call site of that helper, in
/// `d_basesNP` at `0x8076FEB4`, sets `f1`, `r3 = &local_18` and
/// `r4 = DAT_808327E0` before the branch; that proves the PowerPC EABI mapping
/// is `f1`/`r3`/`r4` - a single-precision first argument does not consume an
/// integer register - and that the route pointer is `r4`, not the `r5` that
/// this body reuses as its float base.
///
/// # Original
/// - Ghidra: `FUN_80c51430` at `0x80C51430` (24 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c51430_FUN_80c51430.c`
///
/// # Arguments
/// * `out` - `r3`, the three-float destination; inherited from the caller.
/// * `owner` - `r4`, object whose `+0x0C` slot array holds the route objects.
/// * `index` - `r5`, slot number; the only call site uses `0`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Side effects
/// Writes three floats to `out`, exactly as `0x80106B40`/`0x80106620` do.
///
/// # Safety
/// `out..out+12` must be writable, the route word must address a structure
/// whose `+0x00` word and `+0x08` count are readable, and its segment table
/// must be in range.
///
/// # Confidence
/// high - all six instructions decode from the raw text, the constant is a
/// relocation-backed load, and the callee's `(f1, r3, r4)` argument order is
/// proven by a second, Ghidra-decompiled call site in `d_basesNP`.
pub unsafe fn fn_80c51430(out: usize, owner: usize, index: u32) -> u32 {
    // observed: rlwinm r0,r5,2,0,29 ; add r4,r4,r0 ; lwz r4,0xC(r4)
    let route = platform::read_u32(owner + index as usize * 4 + 0x0C);
    // observed: lis r5,0x80C6 ; lfs f1,-0x6D60(r5)
    let t = platform::read_f32(crate::platform::rel(ROUTE_SAMPLE_START)) as f64;
    // observed: b 0x80106B40 - (f1 = t, r3 = out, r4 = route)
    call_f64_2(0x8010_6B40, t, out as u32, route)
}

// ---------------------------------------------------------------------------
// `dEnBoss_c` vtable `0x80312750` (wave 255, lane E)
// ---------------------------------------------------------------------------
//
// `0x80312750..0x80312B74` is a 265-word (`0x424`-byte) vtable of `main.dol`
// function pointers. The word at `0x80312B74` is zero and the four words before
// the table (`0x80312740..0x8031274C`) are the tail of an adjacent string plus
// zero padding, so the run is exactly the 265 slots this wave measured. All 265
// targets are unique text addresses in `0x8001D0F0..0x801628B0`; there is no
// null and no data entry. The nearby strings
// `dEnBoss_c::StateID_DieFire/DieSlide/DieShell/DieStar` identify it as the
// `dEnBoss_c` state table.
//
// At the wave-255 snapshot 188 slots are covered and 77 uncovered. The ten
// bodies below close the first ten uncovered slots in table order (3, 7, 8, 9,
// 60, 71, 82, 89, 90, 91). The logged extent of each body is the raw text in
// `work/dol/main.elf`; none of the ten has a `functions.tsv` row or a Ghidra
// export, so their evidence blocks cite the image instead of an export file.

/// `dEnBoss_c` slot 3 (`0x8031275C`): reports the state as accepted.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B770`.
/// - Extent: `0x8009B770..0x8009B778` (8 bytes); 8 padding bytes follow up to
///   `0x8009B780`.
/// - Table: slot 3 of the `0x80312750` `dEnBoss_c` vtable.
/// - Evidence: `work/dol/main.elf` at `0x8009B770` (`li r3,1` / `blr`).
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - both instructions decode from the raw text.
pub unsafe fn fn_8009b770() -> u32 {
    1
}

/// `dEnBoss_c` slot 7 (`0x8031276C`): one frame step gated on the base update.
///
/// [`crate::game::stage::fn_80098830`] runs first and a zero result ends the
/// step with `0`. Otherwise the `+0x5F8` record's signed `+0x04` count is
/// tested: when it is positive the three animation ids at `+0x758..+0x762` are
/// rebound through [`crate::game::stage::fn_8009ba70`]. The two effect channels
/// at `+0x700`/`+0x72C` are then reset by
/// [`crate::game::stage::fn_8009bf60`] on every successful frame.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B4E0`.
/// - Extent: `0x8009B4E0..0x8009B540` (96 bytes); the next body starts at
///   `0x8009B540`.
/// - Table: slot 7 of the `0x80312750` `dEnBoss_c` vtable.
/// - Evidence: `work/dol/main.elf` at `0x8009B4E0` (`bl 0x80098830`, the
///   `lwz r3,0x5F8` / `lwz r0,4` / `ble` guard, `bl 0x8009BA70`,
///   `bl 0x8009BF60`, `li r3,1`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x5F8` is a record pointer.
///
/// # Returns
/// `0` when the base gate fails, else `1`.
///
/// # Side effects
/// The base state machine, an optional animation rebind and the two channel
/// resets.
///
/// # Safety
/// `this` must be a live actor whose `+0x5F8` word points at a readable record
/// when the base gate succeeds.
///
/// # Confidence
/// high - the gate, the signed count test and the three call targets are
/// literal, and the callees are already translated in `game::stage`.
pub unsafe fn fn_8009b4e0(this: usize) -> u32 {
    if platform::in_frame(0x8009_8830u32, || crate::game::stage::fn_80098830(this)) == 0 {
        return 0;
    }
    let record = platform::read_u32(this + 0x5F8) as usize;
    if (platform::read_u32(record + 0x04) as i32) > 0 {
        platform::in_frame(0x8009_BA70u32, || crate::game::stage::fn_8009ba70(this));
    }
    platform::in_frame(0x8009_BF60u32, || crate::game::stage::fn_8009bf60(this));
    1
}

/// `dEnBoss_c` slot 8 (`0x80312770`): mode-`2` pose capture and retarget.
///
/// Only `mode == 2` runs the capture. Vtable `+0x3F8` runs with `this` first,
/// then [`crate::game::stage::fn_8009bc90`] rebuilds the 52-byte transform in a
/// stack block; its first three floats are stored at `+0x764`, `+0x768` and
/// `+0x76C`. The shared [`crate::game::stage::fn_80098900`] retarget always
/// runs afterwards with the same `(this, mode)` pair.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B6F0`.
/// - Extent: `0x8009B6F0..0x8009B76C` (124 bytes); 4 padding bytes follow up to
///   `0x8009B770`.
/// - Table: slot 8 of the `0x80312750` `dEnBoss_c` vtable.
/// - Evidence: `work/dol/main.elf` at `0x8009B6F0` (`cmpwi r4,2`, the `+0x60`
///   `+0x3F8` dispatch, `bl 0x8009BC90`, three `lfs`/`stfs` pairs and
///   `bl 0x80098900`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor.
/// - `mode`: event id; only `2` runs the capture.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `+0x3F8` virtual, one transform copy-out and three `+0x764` float
/// stores, then the shared retarget.
///
/// # Safety
/// `this + 0x60` must hold a vtable with a `+0x3F8` entry and `this + 0x604`
/// a live transform.
///
/// # Confidence
/// high - the `== 2` guard, the slot, the copy-out buffer and the three stores
/// are literal.
pub unsafe fn fn_8009b6f0(this: usize, mode: u32) {
    if mode == 2 {
        let vtable = platform::read_u32(this + 0x60) as usize;
        platform::call1(platform::read_u32(vtable + 0x3F8) as usize, this as u32);
        let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
        platform::in_frame(0x8009_BC90u32, || crate::game::stage::fn_8009bc90(matrix.as_mut_ptr() as u32, this));
        platform::write_f32(this + 0x764, f32::from_bits(matrix[0]));
        platform::write_f32(this + 0x768, f32::from_bits(matrix[1]));
        platform::write_f32(this + 0x76C, f32::from_bits(matrix[2]));
    }
    platform::in_frame(0x8009_8900u32, || crate::game::stage::fn_80098900(this, mode));
}

/// `dEnBoss_c` slot 9 (`0x80312774`): runs the `+0x14` virtual on two members.
///
/// The sub-object at `+0x604` gets its own vtable `+0x14` virtual, passing the
/// sub-object address (not the actor). Then
/// [`crate::game::stage::fn_8009bce0`] tests the actor's `+8` halfword; only a
/// non-zero answer runs the same `+0x14` virtual on the `+0x6C0` sub-object.
/// `// unknown:` the slot's role; the two sub-objects are transform-bearing and
/// the sibling `0x8009B540` uses the same `+0x14` pattern as a reset.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B780`.
/// - Extent: `0x8009B780..0x8009B7E4` (100 bytes); 12 padding bytes follow up
///   to `0x8009B7F0`.
/// - Table: slot 9 of the `0x80312750` `dEnBoss_c` vtable.
/// - Evidence: `work/dol/main.elf` at `0x8009B780` (`lwz r12,0x604(r3)`,
///   `lwz r12,0x14`, `addi r3,r3,0x604`, `bctr`, `bl 0x8009BCE0`, the
///   `+0x6C0` reload and a second `+0x14` `bctr`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// One or two virtual calls.
///
/// # Safety
/// `this + 0x604` and, when the predicate is non-zero, `this + 0x6C0` must hold
/// live vtable-bearing sub-objects with callable `+0x14` entries.
///
/// # Confidence
/// high - both receivers, the shared slot and the predicate call are literal.
pub unsafe fn fn_8009b780(this: usize) -> u32 {
    let transform = this + 0x604;
    let vtable = platform::read_u32(transform) as usize;
    platform::call1(platform::read_u32(vtable + 0x14) as usize, transform as u32);
    if crate::game::stage::fn_8009bce0(this) != 0 {
        let second = this + 0x6C0;
        let vtable = platform::read_u32(second) as usize;
        platform::call1(platform::read_u32(vtable + 0x14) as usize, second as u32);
    }
    1
}

/// `dEnBoss_c` slot 60 (`0x80312840`): relays a state-query event.
///
/// The `+0x540` countdown gates the whole body: while `(i32)+0x540` is positive
/// the slot does nothing. Otherwise [`crate::game::stage::fn_800964a0`] runs
/// with the caller's `request`/`target` pair and mode `2`. Answers `1` and `3`
/// then forward the queried object (`target + 0x04`) to
/// [`crate::game::stage::fn_80098d90`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009BFF0`.
/// - Extent: `0x8009BFF0..0x8009C054` (100 bytes); 12 padding bytes follow up
///   to `0x8009C060`.
/// - Table: slot 60 of the `0x80312750` `dEnBoss_c` vtable.
/// - Evidence: `work/dol/main.elf` at `0x8009BFF0` (`lwz r0,0x540(r3)`,
///   `bgt`, `li r6,2`, `bl 0x800964A0`, the `== 1`/`== 3` tests and the
///   `lwz r4,4(r31)` / `bl 0x80098D90` pair).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x540` is a countdown.
/// - `request`: event/kind word forwarded to the query helper.
/// - `target`: query record whose `+0x04` word is the candidate object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One state query plus, for answers `1`/`3`, the whole
/// [`crate::game::stage::fn_80098d90`] drain path.
///
/// # Safety
/// `this + 0x540` must be readable, and `target` must be the record shape
/// `0x800964A0` and `0x80098D90` expect.
///
/// # Confidence
/// high - the guard, the fixed mode `2`, both answer tests and the object word
/// are literal; the countdown is only read here.
pub unsafe fn fn_8009bff0(this: usize, request: u32, target: usize) {
    if (platform::read_u32(this + 0x540) as i32) > 0 {
        return;
    }
    let answer = platform::in_frame(0x8009_64A0u32, || crate::game::stage::fn_800964a0(this, request, target, 2));
    if answer == 1 || answer == 3 {
        let other = platform::read_u32(target + 0x04) as usize;
        platform::in_frame(0x8009_8D90u32, || crate::game::stage::fn_80098d90(this, other));
    }
}

/// `dEnBoss_c` slot 71 (`0x8031286C`): constant `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099F10`.
/// - Extent: `0x80099F10..0x80099F18` (8 bytes); 8 padding bytes follow up to
///   `0x80099F20`.
/// - Table: slot 71 of the `0x80312750` `dEnBoss_c` vtable.
/// - Evidence: `work/dol/main.elf` at `0x80099F10` (`li r3,0` / `blr`).
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - both instructions decode from the raw text.
pub unsafe fn fn_80099f10() -> u32 {
    0
}

/// `dEnBoss_c` slot 82 (`0x80312898`): constant `0`.
///
/// Byte-identical to [`fn_80099f10`], in a later slot of the same table.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009DD00`.
/// - Extent: `0x8009DD00..0x8009DD08` (8 bytes); 8 padding bytes follow up to
///   `0x8009DD10`.
/// - Table: slot 82 of the `0x80312750` `dEnBoss_c` vtable.
/// - Evidence: `work/dol/main.elf` at `0x8009DD00` (`li r3,0` / `blr`).
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - both instructions decode from the raw text.
pub unsafe fn fn_8009dd00() -> u32 {
    0
}

/// `dEnBoss_c` slot 89 (`0x803128B4`): tail-dispatches to vtable `+0x178`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009DA50`.
/// - Extent: `0x8009DA50..0x8009DA60` (16 bytes).
/// - Table: slot 89 of the `0x80312750` `dEnBoss_c` vtable.
/// - Evidence: `work/dol/main.elf` at `0x8009DA50` (`lwz r12,0x60(r3)`,
///   `lwz r12,0x178(r12)`, `mtctr r12`, `bctr`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor whose `+0x60` word is its vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the target slot does.
///
/// # Safety
/// `this + 0x60` must hold a live vtable with a callable `+0x178` entry.
///
/// # Confidence
/// high - the slot offset and the receiver are literal.
pub unsafe fn fn_8009da50(this: usize) {
    let vtable = platform::read_u32(this + 0x60) as usize;
    platform::call1(platform::read_u32(vtable + 0x178) as usize, this as u32);
}

/// `dEnBoss_c` slot 90 (`0x803128B8`): tail-dispatches to vtable `+0x17C`.
///
/// The table order is not monotonic here: this slot (`+0x17C`) sits between the
/// `+0x178` slot 89 and the `+0x180` slot 91.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009DA70`.
/// - Extent: `0x8009DA70..0x8009DA80` (16 bytes).
/// - Table: slot 90 of the `0x80312750` `dEnBoss_c` vtable.
/// - Evidence: `work/dol/main.elf` at `0x8009DA70` (`lwz r12,0x60(r3)`,
///   `lwz r12,0x17C(r12)`, `mtctr r12`, `bctr`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor whose `+0x60` word is its vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the target slot does.
///
/// # Safety
/// `this + 0x60` must hold a live vtable with a callable `+0x17C` entry.
///
/// # Confidence
/// high - the slot offset and the receiver are literal.
pub unsafe fn fn_8009da70(this: usize) {
    let vtable = platform::read_u32(this + 0x60) as usize;
    platform::call1(platform::read_u32(vtable + 0x17C) as usize, this as u32);
}

/// `dEnBoss_c` slot 91 (`0x803128BC`): tail-dispatches to vtable `+0x180`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009DA60`.
/// - Extent: `0x8009DA60..0x8009DA70` (16 bytes).
/// - Table: slot 91 of the `0x80312750` `dEnBoss_c` vtable.
/// - Evidence: `work/dol/main.elf` at `0x8009DA60` (`lwz r12,0x60(r3)`,
///   `lwz r12,0x180(r12)`, `mtctr r12`, `bctr`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor whose `+0x60` word is its vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the target slot does.
///
/// # Safety
/// `this + 0x60` must hold a live vtable with a callable `+0x180` entry.
///
/// # Confidence
/// high - the slot offset and the receiver are literal.
pub unsafe fn fn_8009da60(this: usize) {
    let vtable = platform::read_u32(this + 0x60) as usize;
    platform::call1(platform::read_u32(vtable + 0x180) as usize, this as u32);
}

// ---------------------------------------------------------------------------
// `dEnBoss_c` vtable `0x80312750` (wave 256, lane D)
// ---------------------------------------------------------------------------
//
// Wave 255 closed slots 3, 7, 8, 9, 60, 71, 82, 89, 90 and 91. This batch
// continues in table order with slots 92, 93, 94, 158, 159, 160, 163, 169, 176
// and 178, taking the coverage snapshot from 67 uncovered words to 57. All ten
// targets are untabled `main.dol` bodies in `0x8001D0F0..0x8009DA50`; none has
// a `functions.tsv` row or a Ghidra export, so each doc block cites the raw
// text in `work/dol/main.elf`.
//
// Three of the ten are shared with the second table at `0x80312200`: its word
// `0x8031221C` names `0x80099F90`, `0x80312234` names `0x80099FF0` and
// `0x80312250` names `0x8001D0F0`. The other seven targets occur only in this
// vtable (`work/wave256/d/refs.txt`). The one non-`0x8009xxxx` target,
// `0x8001D0F0`, sits in the flat `bclr`-stub run near `0x8001D100`.

/// `0x803126D8` - `"clown_damage_s"`, the primary damage clip slot 92 files
/// into the `+0x644` animation.
pub(crate) const D256_S_CLOWN_DAMAGE_S: usize = 0x8031_26D8;

/// `0x80312654` - `"damage_s"`, the shared secondary damage clip slot 92
/// installs on the `+0x67C` animation.
pub(crate) const D256_S_DAMAGE_S: usize = 0x8031_2654;

/// `0x80427A48` - `"wait"`, the idle clip slot 158 files into `+0x644`. It lives
/// in the writable data block, not with the `0x8031` clip strings.
pub(crate) const D256_S_WAIT: usize = 0x8042_7A48;

/// `0x8042C238` (`r2 - 0x6E48`) - `f32 0.0`, the primary velocity reset of
/// slot 92, the attach scale of slot 158 and the vertical cut of slot 159.
pub(crate) const D256_F32_ZERO: usize = 0x8042_C238;

/// `0x8042C234` (`r2 - 0x6E4C`) - `f32 1.0`, the primary animation weight of
/// slots 92 and 158.
pub(crate) const D256_F32_ONE: usize = 0x8042_C234;

/// `0x8042C268` (`r2 - 0x6E18`) - `f32 3.0`, the primary animation scale of
/// slot 92 and the vertical velocity it installs at `+0xEC`.
pub(crate) const D256_F32_THREE: usize = 0x8042_C268;

/// `0x8042C28C` (`r2 - 0x6DF4`) - `f32 -0.15`, the `+0x114` impulse slot 92
/// stores after the damage transition.
pub(crate) const D256_F32_NEG_0_15: usize = 0x8042_C28C;

/// `0x8023A0B0` - animation-name lookup on the resource manager at `+0x600`.
pub(crate) const D256_FN_8023A0B0: usize = 0x8023_A0B0;

/// `0x801651F0` - keyed element filing used for the `+0x644` animation.
pub(crate) const D256_FN_801651F0: usize = 0x8016_51F0;

/// `0x80165FD0` - keyed element commit used for the `+0x67C` animation.
pub(crate) const D256_FN_80165FD0: usize = 0x8016_5FD0;

/// `0x80169F80` - animation attach pass (`f1` first, then object/descriptor).
pub(crate) const D256_FN_80169F80: usize = 0x8016_9F80;

/// `0x801680E0` - animation element advance (`f1` first, then the element).
pub(crate) const D256_FN_801680E0: usize = 0x8016_80E0;

/// `0x80096240` - side probe. The shipped ABI takes the actor in `r3` and the
/// `+0xAC` point in `r4`; the translated `game::stage` wrapper is point-first,
/// so this batch calls the raw address.
pub(crate) const D256_FN_80096240: usize = 0x8009_6240;

/// `0x80312B90` - vtable installed on the 8-byte helper slot 178 lazily
/// allocates at `+0x5F8`. Its first two words are zero and its methods follow.
pub(crate) const D256_VTABLE_8031_2B90: usize = 0x8031_2B90;

/// `8` - byte size slot 178 requests from `0x802B9210`.
pub(crate) const D256_HELPER_SIZE: u32 = 8;

/// `0x12` - initial counter slot 178 stores in the helper's `+0x04` word.
pub(crate) const D256_HELPER_COUNT: u32 = 0x12;

/// `dEnBoss_c` slot 92 (`0x803128C0`): binds both clown damage clips and resets
/// the motion block.
///
/// The body has four stages:
/// 1. `clown_damage_s` is resolved on the `+0x600` resource manager and filed
///    into the `+0x644` animation with `+0x604` as owner and mode `0`. The
///    element is attached with scale `3.0` and advanced with weight `1.0`.
/// 2. `damage_s` is resolved on the same manager and committed to the `+0x67C`
///    animation through `0x80165FD0`; model slot `+0x18` then receives the
///    `(this + 0x604, this + 0x67C)` pair.
/// 3. The collision area at `+0x148` is unlinked by `0x8008C380`.
/// 4. `+0xE8`/`+0xF0` become `0.0`, `+0xEC` becomes `3.0`, `+0x114` becomes
///    `-0.15`, the two `u16` fields at `+0x100`/`+0x102` and the word at
///    `+0x7AC` are cleared, and the state word `+0x360` is set to `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D880`.
/// - Extent: `0x8009D880..0x8009D96C` (236 bytes); four zero bytes follow up to
///   the empty slot-94 stub at `0x8009D970`.
/// - Table: slot 92 of the `0x80312750` `dEnBoss_c` vtable (word `0x803128C0`,
///   offset `+0x170`).
/// - Evidence: `work/dol/main.elf` at `0x8009D880` (two `0x8023A0B0` lookups,
///   the `0x801651F0`/`0x80169F80`/`0x801680E0` sequence, the `0x80165FD0`
///   commit, the `+0x18` dispatch, `bl 0x8008C380` and the four `stfs` stores).
/// - Observed names: `0x803126D8` = `"clown_damage_s"`, `0x80312654` =
///   `"damage_s"`; the two floats are `0x8042C268` = `3.0` and
///   `0x8042C28C` = `-0.15`.
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x600` is the resource manager, `+0x604`
///   the model, `+0x644`/`+0x67C` the two animation blocks and `+0x148` the
///   collision area.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two clip lookups, two keyed animation filings, one model virtual, one
/// collision unlink, four `f32` stores and four state stores.
///
/// # Safety
/// The resource manager, model and both animation blocks must be live; the
/// `+0x148` collision area must be linked; `+0x60` is not read here.
///
/// # Confidence
/// high - both clip names, the three scales, the collision target and every
/// store are literal. The role of the `+0x360 = 1` transition is inferred from
/// the already-translated sibling `0x8009D010`.
pub unsafe fn fn_8009d880(this: usize) {
    let mut primary = crate::platform::GuestLocal::new( [0u32; 1]);
    primary[0] = platform::call2(
        D256_FN_8023A0B0,
        (this + 0x600) as u32,
        D256_S_CLOWN_DAMAGE_S as u32,
    );
    platform::call4(
        D256_FN_801651F0,
        (this + 0x644) as u32,
        (this + 0x604) as u32,
        primary.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        D256_FN_80169F80,
        platform::read_f32(D256_F32_THREE) as f64,
        (this + 0x604) as u32,
        (this + 0x644) as u32,
    );
    call_f64_1(
        D256_FN_801680E0,
        platform::read_f32(D256_F32_ONE) as f64,
        (this + 0x644) as u32,
    );

    let mut secondary = crate::platform::GuestLocal::new( [0u32; 1]);
    // observed: this second lookup is `bl 0x8023A190`, not 0x8023A0B0.
    secondary[0] = platform::call2(
        0x8023_A190,
        (this + 0x600) as u32,
        D256_S_DAMAGE_S as u32,
    );
    platform::call5(
        D256_FN_80165FD0,
        (this + 0x67C) as u32,
        (this + 0x604) as u32,
        secondary.as_mut_ptr() as u32,
        0,
        0,
    );
    vcall2(
        this + 0x604,
        0x18,
        (this + 0x604) as u32,
        (this + 0x67C) as u32,
    );

    // observed: bl 0x8008C380 releases the collision area at +0x148.
    platform::call1(0x8008_C380, (this + 0x148) as u32);

    platform::write_f32(this + 0xE8, platform::read_f32(D256_F32_ZERO));
    platform::write_f32(this + 0xEC, platform::read_f32(D256_F32_THREE));
    platform::write_f32(this + 0xF0, platform::read_f32(D256_F32_ZERO));
    platform::write_f32(this + 0x114, platform::read_f32(D256_F32_NEG_0_15));
    platform::write_u16(this + 0x100, 0);
    platform::write_u16(this + 0x102, 0);
    platform::write_u32(this + 0x7AC, 0);
    platform::write_u32(this + 0x360, 1);
}

/// `dEnBoss_c` slot 93 (`0x803128C4`): one clown frame plus the two-arm
/// `+0x360` state machine.
///
/// The unconditional prologue ticks the `+0x604` sub-object through its `+0x1C`
/// slot, runs the actor's own `+0x2DC` slot, then submits the break smoke
/// ([`crate::game::stage::fn_8009ca30`]) and the two spin effects
/// ([`crate::game::stage::fn_8009c710`]).
///
/// The state word `+0x360` then selects:
/// - `1`: when the position word `+0xB0` is below the target `+0x7A0`, the
///   `+0x500` countdown is armed to `30`, vtable slot `+0x428` runs, and
///   `+0x360` advances to `2`.
/// - `2`: when [`crate::game::player::fn_80065080`] reports a non-zero cull
///   flag, bit `0x08` is cleared in the `+0x120` flag word.
/// - anything else: no extra work.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D980`.
/// - Extent: `0x8009D980..0x8009DA50` (208 bytes); the next slot target
///   `0x8009DA50` follows immediately, so there is no padding.
/// - Table: slot 93 of the `0x80312750` `dEnBoss_c` vtable (word `0x803128C4`,
///   offset `+0x174`).
/// - Evidence: `work/dol/main.elf` at `0x8009D980` (`lwz r12,+0x604` /
///   `+0x1C`, `lwz r12,+0x60` / `+0x2DC`, the two `bl 0x8009CA30`/`0x8009C710`
///   calls, `lwz r0,+0x360`, the `== 1`/`== 2` tests, the `fcmpo` pair
///   `+0xB0`/`+0x7A0`, `sth 30,+0x500`, `+0x428`, the `+0x360` increment and
///   the `rlwinm` mask that clears bit `0x08` of `+0x120`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x604` is the sub-object, `+0x360` the
///   state word, `+0xB0` the current height, `+0x7A0` its target and `+0x500`
///   the countdown.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sub-object virtual, one actor virtual, two effect submissions, and the
/// stores of the selected state arm (including a collision/cull query).
///
/// # Safety
/// `+0x604` must hold a vtable with callable `+0x1C`; `+0x60` must hold one
/// with callable `+0x2DC` and, on the state-1 arm, `+0x428`; the actor fields
/// read by the two effect helpers and by `0x80065080` must be live.
///
/// # Confidence
/// high - both state tests, the `fcmpo` sense, the countdown, the increment and
/// the `0x08` mask are literal. The `+0x7A0` role is inferred from the
/// neighbouring clown state entries.
pub unsafe fn fn_8009d980(this: usize) {
    vcall1(this + 0x604, 0x1C, (this + 0x604) as u32);
    vcall1(this + 0x60, 0x2DC, this as u32);

    platform::in_frame(0x8009_CA30u32, || crate::game::stage::fn_8009ca30(this));
    platform::in_frame(0x8009_C710u32, || crate::game::stage::fn_8009c710(this));

    match platform::read_u32(this + 0x360) {
        1 => {
            if platform::read_f32(this + 0xB0) < platform::read_f32(this + 0x7A0) {
                platform::write_u16(this + 0x500, 30);
                vcall1(this + 0x60, 0x428, this as u32);
                let state = platform::read_u32(this + 0x360);
                platform::write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        2 => {
            if platform::in_frame(0x8006_5080u32, || crate::game::player::fn_80065080(this)) != 0 {
                let flags = platform::read_u32(this + 0x120);
                platform::write_u32(this + 0x120, flags & !0x8);
            }
        }
        _ => {}
    }
}

/// `dEnBoss_c` slot 94 (`0x803128C8`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D970`.
/// - Extent: `0x8009D970..0x8009D974` (4 bytes); twelve zero bytes follow up to
///   the slot-93 body at `0x8009D980`.
/// - Table: slot 94 of the `0x80312750` `dEnBoss_c` vtable (word `0x803128C8`,
///   offset `+0x178`).
/// - Evidence: `work/dol/main.elf` at `0x8009D970` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009d970() {}

/// `dEnBoss_c` slot 158 (`0x803129C8`): files the `wait` clip into `+0x644`.
///
/// The body looks up `"wait"` on the `+0x600` resource manager and files the
/// handle into the `+0x644` animation with `+0x604` as owner and mode `0`. The
/// element is then attached with scale `0.0` and advanced with weight `1.0`.
/// It is the slot-92 first block with the second clip, the collision unlink and
/// the motion reset removed.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CAC0`.
/// - Extent: `0x8009CAC0..0x8009CB28` (104 bytes); eight zero bytes follow up
///   to the empty slot-160 stub at `0x8009CB30`.
/// - Table: slot 158 of the `0x80312750` `dEnBoss_c` vtable (word `0x803129C8`,
///   offset `+0x278`).
/// - Evidence: `work/dol/main.elf` at `0x8009CAC0` (`addi r4,r13,-0x7C38`, the
///   direct string address `0x80427A48`, `bl 0x8023A0B0`, the `0x801651F0`
///   filing and the `0x80169F80`/`0x801680E0` pair).
/// - Observed name: `0x80427A48` = `"wait"`.
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x600` is the resource manager, `+0x604`
///   the model and `+0x644` the primary animation.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One clip lookup, one keyed filing, one attach and one advance.
///
/// # Safety
/// The resource manager, model and `+0x644` animation must be live.
///
/// # Confidence
/// high - the name, both call shapes and the two float arguments are literal.
pub unsafe fn fn_8009cac0(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = platform::call2(
        D256_FN_8023A0B0,
        (this + 0x600) as u32,
        D256_S_WAIT as u32,
    );
    platform::call4(
        D256_FN_801651F0,
        (this + 0x644) as u32,
        (this + 0x604) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        D256_FN_80169F80,
        platform::read_f32(D256_F32_ZERO) as f64,
        (this + 0x604) as u32,
        (this + 0x644) as u32,
    );
    call_f64_1(
        D256_FN_801680E0,
        platform::read_f32(D256_F32_ONE) as f64,
        (this + 0x644) as u32,
    );
}

/// `dEnBoss_c` slot 159 (`0x803129CC`): one mode-`1` step with the vertical
/// cut, the side probe and the animation-value refresh.
///
/// The body ticks the `+0x604` sub-object through `+0x1C`, then runs
/// [`crate::game::player::fn_8006cde0`] and
/// [`crate::game::stage::fn_800955f0`]. A non-zero
/// [`crate::game::stage::fn_80072bc0`] on `+0x1EC` zeroes the vertical velocity
/// `+0xEC`. The side probe `0x80096240(this, this + 0xAC)` supplies the byte
/// stored at `+0x348`, and the low halfword of vtable slot `+0x40C` is
/// sign-extended and handed to [`crate::game::stage::fn_8009b980`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CB40`.
/// - Extent: `0x8009CB40..0x8009CBD8` (152 bytes); eight zero bytes follow up
///   to the next vtable target at `0x8009CBE0`.
/// - Table: slot 159 of the `0x80312750` `dEnBoss_c` vtable (word `0x803129CC`,
///   offset `+0x27C`).
/// - Evidence: `work/dol/main.elf` at `0x8009CB40` (`lwz r12,+0x604` / `+0x1C`,
///   the two motion calls, `addi r3,+0x1EC` / `bl 0x80072BC0`, the `f0 = 0.0`
///   store at `+0xEC`, `addi r4,+0xAC` / `bl 0x80096240` / `stb +0x348`,
///   `+0x40C` dispatch and `extsh r4,r0` before `bl 0x8009B980`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x604` is the sub-object, `+0x1EC` the
///   collision probe and `+0xAC` the position used by the side probe.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sub-object virtual, the two motion helpers, an optional velocity cut,
/// the `+0x348` side byte and one animation value call.
///
/// # Safety
/// `+0x604` must hold a vtable with callable `+0x1C`; `+0x1EC` must be the live
/// collision object expected by `0x80072BC0`; `+0x60` must hold a vtable with
/// a callable `+0x40C` entry.
///
/// # Confidence
/// high - every call, guard and offset is literal, and the raw-address side
/// probe matches the same two-argument call shape already used throughout this
/// module.
pub unsafe fn fn_8009cb40(this: usize) {
    vcall1(this + 0x604, 0x1C, (this + 0x604) as u32);

    crate::game::player::fn_8006cde0(this);
    platform::in_frame(0x8009_55F0u32, || crate::game::stage::fn_800955f0(this));

    if platform::in_frame(0x8007_2BC0u32, || crate::game::stage::fn_80072bc0(this + 0x1EC)) != 0 {
        platform::write_f32(this + 0xEC, platform::read_f32(D256_F32_ZERO));
    }

    // observed: the shipped probe takes the actor in r3 and the point in r4.
    let side = platform::call2(D256_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
    platform::write_u8(this + 0x348, side);

    let value = vcall1(this + 0x60, 0x40C, this as u32);
    platform::in_frame(0x8009_B980u32, || crate::game::stage::fn_8009b980(this, (value as u16 as i16 as i32) as u32));
}

/// `dEnBoss_c` slot 160 (`0x803129D0`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CB30`.
/// - Extent: `0x8009CB30..0x8009CB34` (4 bytes); twelve zero bytes follow up to
///   the slot-159 body at `0x8009CB40`.
/// - Table: slot 160 of the `0x80312750` `dEnBoss_c` vtable (word `0x803129D0`,
///   offset `+0x280`).
/// - Evidence: `work/dol/main.elf` at `0x8009CB30` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009cb30() {}

/// `dEnBoss_c` slot 163 (`0x803129DC`): tail-dispatches to vtable `+0x174`.
///
/// The same word is also the second table's `0x8031221C`, so this body closes
/// two slots. It is byte-identical to the dEn_c forwarder `0x80099FC0` and to
/// [`fn_80099ff0`] below.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099F90`.
/// - Extent: `0x80099F90..0x80099FA0` (16 bytes); the next vtable target
///   `0x80099FA0` follows immediately.
/// - Table: slot 163 of the `0x80312750` `dEnBoss_c` vtable (word `0x803129DC`,
///   offset `+0x28C`).
/// - Evidence: `work/dol/main.elf` at `0x80099F90` (`lwz r12,r3+0x60` /
///   `lwz r12,r12+0x174` / `mtspr 9,r12` / `bcctr 20,0`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor whose `+0x60` word is its vtable.
///
/// # Returns
/// Nothing; the target's answer is discarded.
///
/// # Side effects
/// Whatever the `+0x174` entry does.
///
/// # Safety
/// `this + 0x60` must hold a live vtable with a callable `+0x174` entry.
///
/// # Confidence
/// high - the receiver, the slot offset and the tail transfer are literal.
pub unsafe fn fn_80099f90(this: usize) {
    let vtable = platform::read_u32(this + 0x60) as usize;
    platform::call1(platform::read_u32(vtable + 0x174) as usize, this as u32);
}

/// `dEnBoss_c` slot 169 (`0x803129F4`): tail-dispatches to vtable `+0x174`.
///
/// A second word for the same `+0x174` forwarder; this target is also the
/// second table's `0x80312234`. The body is byte-identical to
/// [`fn_80099f90`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099FF0`.
/// - Extent: `0x80099FF0..0x8009A000` (16 bytes); the next vtable target
///   `0x8009A000` follows immediately.
/// - Table: slot 169 of the `0x80312750` `dEnBoss_c` vtable (word `0x803129F4`,
///   offset `+0x2A4`).
/// - Evidence: `work/dol/main.elf` at `0x80099FF0` (`lwz r12,r3+0x60` /
///   `lwz r12,r12+0x174` / `mtspr 9,r12` / `bcctr 20,0`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor whose `+0x60` word is its vtable.
///
/// # Returns
/// Nothing; the target's answer is discarded.
///
/// # Side effects
/// Whatever the `+0x174` entry does.
///
/// # Safety
/// `this + 0x60` must hold a live vtable with a callable `+0x174` entry.
///
/// # Confidence
/// high - the four instructions are the byte-identical twin of [`fn_80099f90`].
pub unsafe fn fn_80099ff0(this: usize) {
    let vtable = platform::read_u32(this + 0x60) as usize;
    platform::call1(platform::read_u32(vtable + 0x174) as usize, this as u32);
}

/// `dEnBoss_c` slot 176 (`0x80312A10`): empty `bclr` stub.
///
/// This word is also the second table's `0x80312250`. It sits in the little run
/// of one-word stubs at `0x8001D0F0..0x8001D100`; the second stub at
/// `0x8001D100` is untabled and not named by this vtable, so it is left for a
/// later batch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8001D0F0`.
/// - Extent: `0x8001D0F0..0x8001D0F4` (4 bytes); twelve zero bytes and the
///   untabled `bclr` stub at `0x8001D100` follow, then more zero padding up to
///   the next vtable target at `0x8001D110`.
/// - Table: slot 176 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A10`,
///   offset `+0x2C0`).
/// - Evidence: `work/dol/main.elf` at `0x8001D0F0` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8001d0f0() {}

/// `dEnBoss_c` slot 178 (`0x80312A18`): lazily allocates the `0x80312B90`
/// helper at `+0x5F8`.
///
/// When `+0x5F8` is zero, the body requests `8` bytes from
/// [`crate::resource::archive::fn_802b9210`], stamps the `0x80312B90` vtable at
/// `+0x0` and the counter `0x12` at `+0x4` (when the allocation succeeded), and
/// stores the result - even a failed zero - back into `+0x5F8`. It is the same
/// lazy-helper shape as the dEn_c `0x80098790` body, with a different vtable
/// and the same `0x12` initial counter.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B7F0`.
/// - Extent: `0x8009B7F0..0x8009B84C` (92 bytes); four zero bytes follow up to
///   the next vtable target at `0x8009B850`.
/// - Table: slot 178 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A18`,
///   offset `+0x2C8`).
/// - Evidence: `work/dol/main.elf` at `0x8009B7F0` (`lwz r0,r3+0x5F8` /
///   `cmpi 0` / the `li r3,8` / `bl 0x802B9210` allocation, the `0x12` store at
///   `+0x4`, `lis r4,0x8031` / `addi r4,0x2B90` / `stw r4,0(r3)`, and the
///   final `stw r3,+0x5F8`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x5F8` is the helper pointer slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On the first call, allocates eight bytes, installs the helper vtable and
/// counter, and writes the pointer.
///
/// # Safety
/// `+0x5F8` must be readable and writable; a live helper needs at least eight
/// writable bytes.
///
/// # Confidence
/// high for the guard, the allocation size and the three stores; the counter's
/// role is inferred from the shared `0x80098790` helper.
pub unsafe fn fn_8009b7f0(this: usize) {
    if platform::read_u32(this + 0x5F8) != 0 {
        return;
    }

    let helper = crate::resource::archive::fn_802b9210(D256_HELPER_SIZE) as usize;
    if helper != 0 {
        platform::write_u32(helper + 4, D256_HELPER_COUNT);
        platform::write_u32(helper, D256_VTABLE_8031_2B90 as u32);
    }

    platform::write_u32(this + 0x5F8, helper as u32);
}

// ---------------------------------------------------------------------------
// `dEnBoss_c` vtable `0x80312750` (wave 257, lane D, tag `_D257`)
// ---------------------------------------------------------------------------
//
// Waves 255 and 256 closed twenty slots; this batch takes the next ten
// uncovered words in table order - 179, 181, 182, 183, 185, 187, 189, 190, 195
// and 197 - moving the coverage snapshot from 57 uncovered words to 47. All ten
// are untabled `main.dol` bodies in `0x80098F90..0x8009C530`: none has a
// `functions.tsv` row or a Ghidra export, so every evidence block cites the raw
// text in `work/dol/main.elf`. Five of them (`0x8009B400`, `0x8009C450`,
// `0x8009C060`, `0x8009C170`, `0x8009C270`) are also wave-226 corpus entries;
// the other five start with a plain `lwz`/`li`/`bclr` and were never detected
// as prologue-bearing starts.
//
// Three targets are shared with the second table at `0x80312200`: its word
// `0x8031226C` names `0x800992C0`, `0x80312274` names `0x80098F90` and
// `0x803122A4` names `0x80099F00`. None of the ten is reachable by a direct
// branch; those three table words are the only references outside this vtable
// (`work/wave257/d/refs.txt`).
//
// The four 200-plus-byte bodies 187/189/190/195 are the damage-spin report family
// already translated for `dEn_c` at [`crate::game::stage::fn_8009c350`] (slot
// 196) and [`crate::game::stage::fn_8009c530`] (slot 198). They share the
// collision unregister, the `+0x6C` kind query, the `+0x7B0` resolve pair and
// the `+0x3F4`/`0x800A4C40` size-class report; they differ only in the entry
// guard, the notice/stat calls and the final mode word.

/// `0x8042C1A4` - the signed-halfword angle-limit table. Entry `1` is
/// `-0x2000`, the value slot 179 files into `+0x102`. It is the same table the
/// clown action runner [`fn_80c2f0c0`] above reads as `0x8042_C1A4`.
pub(crate) const D257_TABLE_ANGLE_LIMITS: usize = 0x8042_C1A4;

/// `0x8042C238` (`r2 - 0x6E48`) - `f32 0.0`, the velocity/angle reset of slot
/// 179, the comparison constant of 187/189/190/195 and the value slot 182
/// installs. The same word [`D256_F32_ZERO`] names.
pub(crate) const D257_F32_ZERO: usize = 0x8042_C238;

/// `0x8042CC88` (`r2 - 0x63F8`) - `f32 0.0`, the first notice sample offset of
/// 187/189/190/195.
pub(crate) const D257_F32_SAMPLE_X: usize = 0x8042_CC88;

/// `0x8042CC8C` (`r2 - 0x63F4`) - `f32 24.0`, the second notice sample offset
/// of 187/189/190/195.
pub(crate) const D257_F32_SAMPLE_Y: usize = 0x8042_CC8C;

/// `0x8042A050` (`r13 - 0x5630`) - effect/notice owner word handed to
/// `0x800E20A0`.
pub(crate) const D257_G_NOTICE_OWNER: usize = 0x8042_A050;

/// `0x80429FB0` (`r13 - 0x56D0`) - pointer to the per-player stat block. Slot
/// 190 passes it to [`crate::game::stage::fn_800cea20`].
pub(crate) const D257_G_PLAYER_STATS: usize = 0x8042_9FB0;

/// `0x8008C380` - collision-area unregister on `+0x148`.
pub(crate) const D257_FN_COLLISION_UNREGISTER: usize = 0x8008_C380;

/// `0x800E20A0` - notice/effect spawn, shaped `(f64, f64, u32, u32, u32, u32)`.
pub(crate) const D257_FN_800E20A0: usize = 0x800E_20A0;

/// `0x80162D00` - element-id resolve used by the `+0x7B0` pair.
pub(crate) const D257_FN_80162D00: usize = 0x8016_2D00;

/// `0x80162510` - recursive shutdown mark for the resolved `+0x7B0` element.
pub(crate) const D257_FN_80162510: usize = 0x8016_2510;

/// `0x801662F0` - element value set. The original passes `f1` as well; the
/// translated [`crate::resource::registry::fn_801662f0`] wrapper drops that
/// argument, so slot 182 calls the raw address.
pub(crate) const D257_FN_801662F0: usize = 0x8016_62F0;

/// `0x800A4C40` - size-class report; stores the mode word and two derived sizes.
pub(crate) const D257_FN_800A4C40: usize = 0x800A_4C40;

/// `dEnBoss_c` slot 179 (`0x80312A1C`): snapshots the pose and resets the spin
/// block.
///
/// The body first copies the current position `+0xAC`/`+0xB0`/`+0xB4` into
/// `+0x77C`/`+0x780`/`+0x784`, then rewrites the whole motion block: the six
/// `u16` fields at `+0x758..+0x762`, thirteen `f32` fields (`+0x764..+0x770`,
/// `+0x774..+0x778`, `+0x788..+0x790`, `+0x794..+0x79C`, `+0x7A0`), the two
/// words `+0x7AC`/`+0x7B0` and the byte `+0x7B7` all become zero. `+0x102`
/// takes the second entry of [`D257_TABLE_ANGLE_LIMITS`] (`-0x2000`), the flag
/// word `+0x120` gains bit `0x08`, `+0x380` becomes `2`, and the three bytes
/// `+0x7B4..+0x7B6` become `1`. The `+0x3F8` class slot then runs with `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B400`.
/// - Extent: `0x8009B400..0x8009B4DC` (220 bytes); four zero bytes follow up to
///   the slot-7 body at `0x8009B4E0`.
/// - Table: slot 179 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A1C`,
///   offset `+0x2CC`).
/// - Evidence: `work/dol/main.elf` at `0x8009B400` (`lis r7,0x8043` /
///   `addi r7,r7,-0x3E5C` / `lha r7,2(r7)`, the three `lfs`/`stfs` snapshot
///   pairs, the six `sth` zero stores, the thirteen `stfs` zero stores,
///   `ori r5,r4,8`, `stw r4,0x380` and the `+0x3F8` `bctr`).
/// - Observed value: `0x8042C1A6` = `0xE000` (`-8192`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0xAC..+0xB4` is the position, `+0x120`
///   the flag word and `+0x60` the class vtable.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// The position snapshot, the whole `+0x758..+0x7B7` reset, three word stores
/// and one `+0x3F8` virtual call.
///
/// # Safety
/// `this` must be writable through `+0x7B7` and `+0x60` must hold a live vtable
/// with a callable `+0x3F8` entry.
///
/// # Confidence
/// high - every load, store and the final slot are literal. The roles of
/// `+0x380` and of the `+0x7B4..+0x7B6` flags are left as `// unknown:`.
pub unsafe fn fn_8009b400(this: usize) -> u32 {
    let zero = platform::read_f32(D257_F32_ZERO);
    let flags = platform::read_u32(this + 0x120);
    let x = platform::read_f32(this + 0xAC);
    let y = platform::read_f32(this + 0xB0);
    let z = platform::read_f32(this + 0xB4);

    platform::write_f32(this + 0x77C, x);
    platform::write_f32(this + 0x780, y);
    platform::write_f32(this + 0x784, z);
    // observed: TABLE_ANGLE_LIMITS[1] = 0xE000 (-8192).
    platform::write_u16(this + 0x102, read_i16(D257_TABLE_ANGLE_LIMITS + 2) as u16);

    platform::write_u16(this + 0x758, 0);
    platform::write_u16(this + 0x75A, 0);
    platform::write_u16(this + 0x75C, 0);
    platform::write_u16(this + 0x75E, 0);
    platform::write_u16(this + 0x760, 0);
    platform::write_u16(this + 0x762, 0);

    platform::write_f32(this + 0x76C, zero);
    platform::write_f32(this + 0x768, zero);
    platform::write_f32(this + 0x764, zero);
    platform::write_f32(this + 0x778, zero);
    platform::write_f32(this + 0x774, zero);
    platform::write_f32(this + 0x770, zero);
    platform::write_f32(this + 0x790, zero);
    platform::write_f32(this + 0x78C, zero);
    platform::write_f32(this + 0x788, zero);
    platform::write_f32(this + 0x79C, zero);
    platform::write_f32(this + 0x798, zero);
    platform::write_f32(this + 0x794, zero);
    platform::write_f32(this + 0x7A0, zero);

    platform::write_u32(this + 0x7AC, 0);
    platform::write_u32(this + 0x7B0, 0);
    platform::write_u8(this + 0x7B7, 0);

    platform::write_u32(this + 0x120, flags | 0x08);
    // unknown: the role of the +0x380 word; the stored value 2 is literal.
    platform::write_u32(this + 0x380, 2);
    // unknown: the three +0x7B4..+0x7B6 bytes are armed together.
    platform::write_u8(this + 0x7B4, 1);
    platform::write_u8(this + 0x7B5, 1);
    platform::write_u8(this + 0x7B6, 1);

    vcall1(this + 0x60, 0x3F8, this as u32);
    1
}

/// `dEnBoss_c` slot 181 (`0x80312A24`): releases the primary animation element.
///
/// When the `+0x6A4` motion record's `+0x04` word is zero the body returns
/// immediately. Otherwise it tail-dispatches to
/// [`crate::resource::registry::fn_80166280`] with the `+0x67C` element owner
/// and index `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CFF0`.
/// - Extent: `0x8009CFF0..0x8009D00C` (28 bytes); the unreferenced one-word
///   `bclr` stub `0x8009D00C` follows immediately, then the tabled body
///   `0x8009D010` (slot 238 of the same vtable) with no padding.
/// - Table: slot 181 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A24`,
///   offset `+0x2D4`).
/// - Evidence: `work/dol/main.elf` at `0x8009CFF0` (`lwz r4,0x6A4(r3)` /
///   `lwz r0,4(r4)` / `cmpi cr0,0,r0,0` / `bclr 12,2`, `addi r3,r3,0x67C`,
///   `li r4,0` and `b 0x80166280`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x6A4` is the motion record and `+0x67C`
///   the animation element owner.
///
/// # Returns
/// Nothing; it is a tail call.
///
/// # Side effects
/// The whole [`crate::resource::registry::fn_80166280`] release path.
///
/// # Safety
/// `this + 0x6A4` must point at a readable record and `this + 0x67C` must own a
/// live element array.
///
/// # Confidence
/// high - the guard, the owner offset and the tail target are literal.
pub unsafe fn fn_8009cff0(this: usize) {
    let record = platform::read_u32(this + 0x6A4) as usize;
    if platform::read_u32(record + 0x04) == 0 {
        return;
    }
    crate::resource::registry::fn_80166280(this + 0x67C, 0);
}

/// `dEnBoss_c` slot 182 (`0x80312A28`): sets the primary animation element to
/// zero.
///
/// The `+0x6A4` guard is identical to [`fn_8009cff0`]. When the record's
/// `+0x04` word is non-zero the body tail-dispatches to `0x801662F0` with
/// `f1 = 0.0`, the `+0x67C` element owner and index `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B3D0`.
/// - Extent: `0x8009B3D0..0x8009B3F0` (32 bytes); the untabled `bclr` stub
///   `0x8009B3F0` follows, then twelve zero bytes up to the slot-179 body at
///   `0x8009B400`.
/// - Table: slot 182 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A28`,
///   offset `+0x2D8`).
/// - Evidence: `work/dol/main.elf` at `0x8009B3D0` (the `lwz r4,0x6A4(r3)` /
///   `lwz r0,4(r4)` / `cmpi` / `bclr 12,2` guard, `lfs f1,-0x6E48(r2)`,
///   `li r4,0`, `addi r3,r3,0x67C` and `b 0x801662F0`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x6A4` is the motion record and `+0x67C`
///   the animation element owner.
///
/// # Returns
/// Nothing; it is a tail call.
///
/// # Side effects
/// The whole `0x801662F0` element value-set path (`+0x1C` dispatch and the
/// `+0x30` float write).
///
/// # Safety
/// `this + 0x6A4` must point at a readable record and `this + 0x67C` must own a
/// live element array.
///
/// # Confidence
/// high - the guard, the `0.0` constant, the owner offset and the tail target
/// are literal; the raw address is used because the typed
/// [`crate::resource::registry::fn_801662f0`] wrapper omits `f1`.
pub unsafe fn fn_8009b3d0(this: usize) {
    let record = platform::read_u32(this + 0x6A4) as usize;
    if platform::read_u32(record + 0x04) == 0 {
        return;
    }
    call_f64_2(
        D257_FN_801662F0,
        platform::read_f32(D257_F32_ZERO) as f64,
        (this + 0x67C) as u32,
        0,
    );
}

/// `dEnBoss_c` slot 183 (`0x80312A2C`): constant `40`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800992C0`.
/// - Extent: `0x800992C0..0x800992C8` (8 bytes); eight zero bytes follow up to
///   `0x800992D0`.
/// - Table: slot 183 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A2C`,
///   offset `+0x2DC`). The same word is the second table's `0x8031226C`.
/// - Evidence: `work/dol/main.elf` at `0x800992C0` (`li r3,40` / `blr`).
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `40`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - both instructions decode from the raw text.
pub unsafe fn fn_800992c0() -> u32 {
    40
}

/// `dEnBoss_c` slot 185 (`0x80312A34`): constant `40`.
///
/// Byte-identical to [`fn_800992c0`], in a later slot of the same table.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80098F90`.
/// - Extent: `0x80098F90..0x80098F98` (8 bytes); eight zero bytes follow up to
///   `0x80098FA0`.
/// - Table: slot 185 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A34`,
///   offset `+0x2E4`). The same word is the second table's `0x80312274`.
/// - Evidence: `work/dol/main.elf` at `0x80098F90` (`li r3,40` / `blr`).
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `40`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - both instructions decode from the raw text.
pub unsafe fn fn_80098f90() -> u32 {
    40
}

/// `dEnBoss_c` slot 187 (`0x80312A3C`): reports the spin result as mode `0`.
///
/// The body runs [`D257_FN_COLLISION_UNREGISTER`] on `+0x148`, asks `other`'s
/// `+0x6C` class slot for a kind byte, and when that byte is `<= 3` submits the
/// `5` notice at the `+0xAC` position through `0x800E20A0`. It then resolves
/// `[+0x7B0]` through `0x80162D00` and, if non-zero, hands the answer to
/// `0x80162510`. Finally the `+0x3F4` class slot supplies the report target and
/// `0x800A4C40` runs with mode `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009C450`.
/// - Extent: `0x8009C450..0x8009C530` (224 bytes); the slot-188 body
///   `0x8009C530` follows immediately.
/// - Table: slot 187 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A3C`,
///   offset `+0x2EC`).
/// - Evidence: `work/dol/main.elf` at `0x8009C450` (`addi r3,r3,0x148` /
///   `bl 0x8008C380`, `lwz r12,r31+0x60` / `lwz r12,0x6C`, `lbz`/`extsb`/
///   `cmpli 3`, `li r5,5` before `bl 0x800E20A0`, the `+0x7B0` /
///   `0x80162D00` / `0x80162510` pair, and `li r5,0` before `bl 0x800A4C40`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x148` is the collision area, `+0x7B0`
///   the element word, `+0xAC`/`+0x788` the position pair and `+0x60` the class
///   vtable.
/// - `other`: the actor whose `+0x60` `+0x6C` slot yields the kind byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One collision unregister, one optional notice, one optional resolve/shutdown
/// pair and one size-class report.
///
/// # Safety
/// `this + 0x148`, `this + 0x7B0` and `other + 0x60` must be readable; the
/// `+0x6C` and `+0x3F4` slots must be callable; the `r13 - 0x5630` owner word
/// must hold a valid manager when the kind byte is `<= 3`.
///
/// # Confidence
/// high - every call, guard and offset is literal; the two `r2` floats are the
/// `0.0`/`24.0` pair already named in `game::stage`.
pub unsafe fn fn_8009c450(this: usize, other: usize) {
    platform::call1(D257_FN_COLLISION_UNREGISTER, (this + 0x148) as u32);

    let vtable = platform::read_u32(other + 0x60) as usize;
    let kind_ptr = platform::call1(platform::read_u32(vtable + 0x6C) as usize, other as u32);
    let kind = platform::read_u8(kind_ptr as usize) as u32;
    // observed: the original sign-extends the byte, so only 0..=3 take this arm.
    if kind <= 3 {
        call_ff_uuuu(
            D257_FN_800E20A0,
            platform::read_f32(D257_F32_SAMPLE_X) as f64,
            platform::read_f32(D257_F32_SAMPLE_Y) as f64,
            platform::read_u32(D257_G_NOTICE_OWNER),
            this as u32,
            5,
            kind,
        );
    }

    let holder = platform::read_u32(this + 0x7B0);
    let resolved = if holder == 0 {
        0
    } else {
        platform::call1(D257_FN_80162D00, holder)
    };
    if resolved != 0 {
        platform::call1(D257_FN_80162510, resolved);
    }

    // observed: `fcmpo f1,f0` + `bc 4,0` is `!(delta < 0.0)`, 1 also when unordered.
    let delta = platform::read_f32(this + 0xAC) - platform::read_f32(this + 0x788);
    let flag = u32::from(!(delta < platform::read_f32(D257_F32_ZERO)));
    let target = vcall1(this + 0x60, 0x3F4, this as u32);
    platform::call3(D257_FN_800A4C40, target, flag, 0);
}

/// `dEnBoss_c` slot 189 (`0x80312A44`): gated sibling of [`fn_8009c450`] with
/// mode `1`.
///
/// The whole body is skipped unless the `+0x5F8` helper's `+0x18` class slot
/// answers non-zero. Otherwise it is [`fn_8009c450`] with mode `1` in the final
/// report.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009C060`.
/// - Extent: `0x8009C060..0x8009C15C` (252 bytes); four zero bytes follow, then
///   the untabled slot-251 getter at `0x8009C160`, then eight zero bytes up to
///   the slot-190 body at `0x8009C170`.
/// - Table: slot 189 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A44`,
///   offset `+0x2F4`).
/// - Evidence: `work/dol/main.elf` at `0x8009C060` (`lwz r3,0x5F8(r3)` /
///   `lwz r12,0` / `lwz r12,0x18` / `bctr`, `cmpi cr0,0,r3,0` /
///   `bc 12,2` to the epilogue, then the `0x8008C380`, `0x800E20A0`, `+0x7B0`
///   and `0x800A4C40` sequence with `li r5,1`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x5F8` is the helper installed by slot
///   178, `+0x148` the collision area and `+0x7B0` the element word.
/// - `other`: the actor whose `+0x6C` slot yields the kind byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`fn_8009c450`], but only when the helper slot answers non-zero, and with
/// mode `1`.
///
/// # Safety
/// `this + 0x5F8` must hold the live helper object created by `fn_8009b7f0`;
/// the remaining contract is that of [`fn_8009c450`].
///
/// # Confidence
/// high - the guard, the slot offset and every later call match [`fn_8009c450`]
/// instruction for instruction apart from the mode literal.
pub unsafe fn fn_8009c060(this: usize, other: usize) {
    let helper = platform::read_u32(this + 0x5F8) as usize;
    if vcall0(helper, 0x18) == 0 {
        return;
    }

    platform::call1(D257_FN_COLLISION_UNREGISTER, (this + 0x148) as u32);

    let vtable = platform::read_u32(other + 0x60) as usize;
    let kind_ptr = platform::call1(platform::read_u32(vtable + 0x6C) as usize, other as u32);
    let kind = platform::read_u8(kind_ptr as usize) as u32;
    if kind <= 3 {
        call_ff_uuuu(
            D257_FN_800E20A0,
            platform::read_f32(D257_F32_SAMPLE_X) as f64,
            platform::read_f32(D257_F32_SAMPLE_Y) as f64,
            platform::read_u32(D257_G_NOTICE_OWNER),
            this as u32,
            5,
            kind,
        );
    }

    let holder = platform::read_u32(this + 0x7B0);
    let resolved = if holder == 0 {
        0
    } else {
        platform::call1(D257_FN_80162D00, holder)
    };
    if resolved != 0 {
        platform::call1(D257_FN_80162510, resolved);
    }

    let delta = platform::read_f32(this + 0xAC) - platform::read_f32(this + 0x788);
    let flag = u32::from(!(delta < platform::read_f32(D257_F32_ZERO)));
    let target = vcall1(this + 0x60, 0x3F4, this as u32);
    platform::call3(D257_FN_800A4C40, target, flag, 1);
}

/// `dEnBoss_c` slot 190 (`0x80312A48`): sibling of [`fn_8009c450`] that also
/// bumps the per-player counter, with mode `1`.
///
/// The kind byte arm uses notice `6` and then calls
/// [`crate::game::stage::fn_800cea20`] with the `r13 - 0x56D0` stat block, so
/// the defeated player's counter advances. The `+0x120` flag word drops bit
/// `0x08` before the `+0x3F4`/`0x800A4C40` report, whose mode is `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009C170`.
/// - Extent: `0x8009C170..0x8009C26C` (252 bytes); four zero bytes follow up to
///   the slot-195 body at `0x8009C270`.
/// - Table: slot 190 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A48`,
///   offset `+0x2F8`).
/// - Evidence: `work/dol/main.elf` at `0x8009C170` (`addi r3,r3,0x148` /
///   `bl 0x8008C380`, the `+0x6C` kind query, `li r5,6` before
///   `bl 0x800E20A0`, `lwz r3,-0x5630(r13)` / `mr r4,r31` / `bl 0x800CEA20`,
///   `rlwinm r0,r0,0,29,27` on `+0x120`, and `li r5,1` before
///   `bl 0x800A4C40`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x148` is the collision area, `+0x120`
///   the flag word and `+0x7B0` the element word.
/// - `other`: the actor whose `+0x6C` slot yields the kind byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One collision unregister, one optional notice plus player-counter bump, one
/// optional resolve/shutdown pair, one flag clear and one size-class report.
///
/// # Safety
/// `this + 0x148`, `this + 0x120`, `this + 0x7B0` and `other + 0x60` must be
/// readable and writable as required; the `r13 - 0x5630` and `r13 - 0x56D0`
/// globals must hold valid objects when the kind byte is `<= 3`.
///
/// # Confidence
/// high - every call, guard and store is literal; the body is `fn_8009c350`'s
/// shape with mode `1`.
pub unsafe fn fn_8009c170(this: usize, other: usize) {
    platform::call1(D257_FN_COLLISION_UNREGISTER, (this + 0x148) as u32);

    let vtable = platform::read_u32(other + 0x60) as usize;
    let kind_ptr = platform::call1(platform::read_u32(vtable + 0x6C) as usize, other as u32);
    let kind = platform::read_u8(kind_ptr as usize) as u32;
    if kind <= 3 {
        call_ff_uuuu(
            D257_FN_800E20A0,
            platform::read_f32(D257_F32_SAMPLE_X) as f64,
            platform::read_f32(D257_F32_SAMPLE_Y) as f64,
            platform::read_u32(D257_G_NOTICE_OWNER),
            this as u32,
            6,
            kind,
        );
        platform::in_frame(0x800C_EA20u32, || crate::game::stage::fn_800cea20(platform::read_u32(D257_G_PLAYER_STATS) as usize, kind));
    }

    let holder = platform::read_u32(this + 0x7B0);
    let resolved = if holder == 0 {
        0
    } else {
        platform::call1(D257_FN_80162D00, holder)
    };
    if resolved != 0 {
        platform::call1(D257_FN_80162510, resolved);
    }

    let delta = platform::read_f32(this + 0xAC) - platform::read_f32(this + 0x788);
    platform::write_u32(this + 0x120, platform::read_u32(this + 0x120) & !0x08);
    let flag = u32::from(!(delta < platform::read_f32(D257_F32_ZERO)));
    let target = vcall1(this + 0x60, 0x3F4, this as u32);
    platform::call3(D257_FN_800A4C40, target, flag, 1);
}

/// `dEnBoss_c` slot 195 (`0x80312A5C`): sibling of [`fn_8009c450`] with mode
/// `2`.
///
/// Instruction for instruction it is [`fn_8009c450`] with the final mode word
/// set to `2`; it is the counterpart of the `dEn_c` body
/// [`crate::game::stage::fn_8009c350`] without the extra stat arm.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009C270`.
/// - Extent: `0x8009C270..0x8009C350` (224 bytes); the tabled `0x8009C350` body
///   follows immediately.
/// - Table: slot 195 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A5C`,
///   offset `+0x30C`).
/// - Evidence: `work/dol/main.elf` at `0x8009C270` (the same `0x8008C380`,
///   `+0x6C`, `0x800E20A0` with `li r5,5`, `+0x7B0` pair and
///   `0x800A4C40` sequence as `0x8009C450`, ending with `li r5,2`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; same field use as [`fn_8009c450`].
/// - `other`: the actor whose `+0x6C` slot yields the kind byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`fn_8009c450`], with mode `2`.
///
/// # Safety
/// Same contract as [`fn_8009c450`].
///
/// # Confidence
/// high - the body has the same instruction sequence as `0x8009C450` apart from
/// the relocated branch displacements and the final mode literal.
pub unsafe fn fn_8009c270(this: usize, other: usize) {
    platform::call1(D257_FN_COLLISION_UNREGISTER, (this + 0x148) as u32);

    let vtable = platform::read_u32(other + 0x60) as usize;
    let kind_ptr = platform::call1(platform::read_u32(vtable + 0x6C) as usize, other as u32);
    let kind = platform::read_u8(kind_ptr as usize) as u32;
    if kind <= 3 {
        call_ff_uuuu(
            D257_FN_800E20A0,
            platform::read_f32(D257_F32_SAMPLE_X) as f64,
            platform::read_f32(D257_F32_SAMPLE_Y) as f64,
            platform::read_u32(D257_G_NOTICE_OWNER),
            this as u32,
            5,
            kind,
        );
    }

    let holder = platform::read_u32(this + 0x7B0);
    let resolved = if holder == 0 {
        0
    } else {
        platform::call1(D257_FN_80162D00, holder)
    };
    if resolved != 0 {
        platform::call1(D257_FN_80162510, resolved);
    }

    let delta = platform::read_f32(this + 0xAC) - platform::read_f32(this + 0x788);
    let flag = u32::from(!(delta < platform::read_f32(D257_F32_ZERO)));
    let target = vcall1(this + 0x60, 0x3F4, this as u32);
    platform::call3(D257_FN_800A4C40, target, flag, 2);
}

/// `dEnBoss_c` slot 197 (`0x80312A64`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099F00`.
/// - Extent: `0x80099F00..0x80099F04` (4 bytes); twelve zero bytes follow up to
///   the constant-`0` body at `0x80099F10`.
/// - Table: slot 197 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A64`,
///   offset `+0x314`). The same word is the second table's `0x803122A4`.
/// - Evidence: `work/dol/main.elf` at `0x80099F00` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099f00() {}

// ---------------------------------------------------------------------------
// `dEnBoss_c` vtable `0x80312750` (wave 258, lane C, tag `_C258`)
// ---------------------------------------------------------------------------
//
// Waves 255-257 closed thirty slots; this batch takes the next ten uncovered
// words in table order - 198, 199, 200, 202, 203, 205, 208, 209, 210 and 224 -
// moving the coverage snapshot from 47 uncovered words to 37. All ten are
// untabled `main.dol` bodies in `0x80098C90..0x8009C640`: none has a
// `functions.tsv` row or a Ghidra export, so every evidence block cites the raw
// text in `work/dol/main.elf`. Only 202 (`0x8009BE40`) is a wave-226 corpus
// entry; the other nine start with a plain `li`/`lwz`/`bclr` and were never
// detected as prologue-bearing starts.
//
// Seven targets are shared with the second boss table at `0x80312200`, which
// lane E decodes this wave: its words 42, 47, 49, 52, 53, 54 and 68 name 198,
// 203, 205, 208, 209, 210 and 224. None of the ten is reachable by a direct
// branch; those table words and this vtable are the only references
// (`work/wave258/c/refs.txt`).
//
// Nine of the ten are leaves: four empty `bclr` stubs (198, 209, 210, 224),
// three `li r3,0` getters (203, 205, 208) and two class-vtable forwarders
// (199, 200). Slot 202 is the only framed body; it drives the manager's `+0x18`
// object, the actor-retirement sweep and one animation clip switch.

/// `0x80429D40` (`r13 - 0x5940`) - the shared actor-manager word. Slot 202 reads
/// its `+0x18` owner object and passes the manager itself to
/// [`crate::game::player::fn_80066a40`]. The same word [`crate::game::enemies`]
/// names `SHARED_ACTOR_MANAGER_8042_9D40_C247`.
pub(crate) const C258_G_ACTOR_MANAGER: usize = 0x8042_9D40;

/// Clip id `0x4EC` selected by slot 202 on the `+0x544` animation controller.
/// `// unknown:` the shipped clip name is not recoverable from the body.
pub(crate) const C258_CLIP_4EC: u32 = 0x4EC;

/// `dEnBoss_c` slot 198 (`0x80312A68`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099ED0`.
/// - Extent: `0x80099ED0..0x80099ED4` (4 bytes); twelve zero bytes follow up to
///   the body at `0x80099EE0`.
/// - Table: slot 198 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A68`,
///   offset `+0x318`). The same word is the second table's `0x803122A8`.
/// - Evidence: `work/dol/main.elf` at `0x80099ED0` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099ed0() {}

/// `dEnBoss_c` slot 199 (`0x80312A6C`): tail-dispatches to class slot `+0x314`.
///
/// The receiver is `this` and the forwarded slot is the class vtable word
/// `+0x314`, which the base vtable fills with the empty stub [`fn_80099f00`]
/// (slot 197); a derived class may override it. No frame is built, so the
/// callee's `r3` is this method's result.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009C630`.
/// - Extent: `0x8009C630..0x8009C640` (16 bytes); it abuts slot 200 at
///   `0x8009C640` with no padding.
/// - Table: slot 199 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A6C`,
///   offset `+0x31C`).
/// - Evidence: `work/dol/main.elf` at `0x8009C630` (`lwz r12,0x60(r3)`,
///   `lwz r12,0x314(r12)`, `mtctr r12`, `bctr`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor whose `+0x60` word is its class vtable.
///
/// # Returns
/// Whatever the target slot leaves in `r3`.
///
/// # Side effects
/// Whatever the target slot does.
///
/// # Safety
/// `this + 0x60` must hold a live vtable with a callable `+0x314` entry.
///
/// # Confidence
/// high - the slot offset and the receiver are literal.
pub unsafe fn fn_8009c630(this: usize) -> u32 {
    class_call1(this, 0x314, this as u32)
}

/// `dEnBoss_c` slot 200 (`0x80312A70`): tail-dispatches to class slot `+0x318`.
///
/// The `+0x318` word is the base vtable's slot 198, the empty stub
/// [`fn_80099ed0`]; a derived class may override it. This is the immediate
/// neighbour of [`fn_8009c630`] (`+0x314`) and differs only in the slot word.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009C640`.
/// - Extent: `0x8009C640..0x8009C650` (16 bytes); the next body starts
///   immediately at `0x8009C650` with no padding.
/// - Table: slot 200 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A70`,
///   offset `+0x320`).
/// - Evidence: `work/dol/main.elf` at `0x8009C640` (`lwz r12,0x60(r3)`,
///   `lwz r12,0x318(r12)`, `mtctr r12`, `bctr`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor whose `+0x60` word is its class vtable.
///
/// # Returns
/// Whatever the target slot leaves in `r3`.
///
/// # Side effects
/// Whatever the target slot does.
///
/// # Safety
/// `this + 0x60` must hold a live vtable with a callable `+0x318` entry.
///
/// # Confidence
/// high - the slot offset and the receiver are literal.
pub unsafe fn fn_8009c640(this: usize) -> u32 {
    class_call1(this, 0x318, this as u32)
}

/// `dEnBoss_c` slot 202 (`0x80312A78`): manager watchdog sweep.
///
/// `// inferred:` the "watchdog" role comes from the three-step shape below; no
/// shipped name survives for the body.
///
/// The body does three things in order. First it reads the shared actor-manager
/// word [`C258_G_ACTOR_MANAGER`], takes its `+0x18` object and, when that is
/// non-null, calls the object's class slot `+0x11C` with the object as the
/// argument. Then it reloads the manager word and runs
/// [`crate::game::player::fn_80066a40`] in mode `0` (retire and reward the
/// eligible actors). Finally it points the `+0x544` animation controller at
/// clip [`C258_CLIP_4EC`] through controller slot `+0x24`.
///
/// The manager reload is preserved: the class call may replace the global, and
/// the original reads `0x80429D40` a second time at `0x8009BE74`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009BE40`.
/// - Extent: `0x8009BE40..0x8009BEB0` (112 bytes); the next body starts
///   immediately at `0x8009BEB0` with no padding.
/// - Table: slot 202 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A78`,
///   offset `+0x328`).
/// - Evidence: `work/dol/main.elf` at `0x8009BE40` (`lwz r4,r13+0xFFFFA6C0` /
///   `lwz r3,r4+0x18` / `cmpi cr0,0,r3,0` / `beq`, the `+0x60`/`+0x11C`
///   `bcctr`, the reload `lwz r3,r13+0xFFFFA6C0` / `li r4,0` /
///   `bl 0x80066A40`, and `lwz r12,r31+0x544` / `addi r3,r31,1348` /
///   `li r4,1260` / `li r5,0` / `lwz r12,r12+0x24` / `bcctr`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x544` is its animation controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One optional class-slot call on the manager's `+0x18` object, one retirement
/// sweep, and one controller clip switch.
///
/// # Safety
/// `0x80429D40` must hold the live actor manager; the `+0x18` object, when
/// non-null, must have a readable class vtable at `+0x60`; `this + 0x544` must
/// hold a live controller with a callable `+0x24` entry.
///
/// # Confidence
/// high - every load, guard, call and clip id is literal. The role of the
/// manager's `+0x18` object and of clip `0x4EC` is `// unknown:` beyond its
/// shape.
pub unsafe fn fn_8009be40(this: usize) {
    let manager = platform::read_u32(C258_G_ACTOR_MANAGER) as usize;
    let watcher = platform::read_u32(manager + 0x18) as usize;
    if watcher != 0 {
        class_call1(watcher, 0x11C, watcher as u32);
    }

    platform::in_frame(0x8006_6A40u32, || crate::game::player::fn_80066a40(platform::read_u32(C258_G_ACTOR_MANAGER), 0));

    vcall3(this + 0x544, 0x24, (this + 0x544) as u32, C258_CLIP_4EC, 0);
}

/// `dEnBoss_c` slot 203 (`0x80312A7C`): returns `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80098C90`.
/// - Extent: `0x80098C90..0x80098C98` (8 bytes); eight zero bytes follow up to
///   the body at `0x80098CA0`.
/// - Table: slot 203 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A7C`,
///   offset `+0x32C`). The same word is the second table's `0x803122BC`.
/// - Evidence: `work/dol/main.elf` at `0x80098C90` (`li r3,0`,
///   `bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// The constant `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - both instructions decode from the raw text.
pub unsafe fn fn_80098c90() -> u32 {
    0
}

/// `dEnBoss_c` slot 205 (`0x80312A84`): returns `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800992B0`.
/// - Extent: `0x800992B0..0x800992B8` (8 bytes); eight zero bytes follow up to
///   the constant-`40` body at `0x800992C0`.
/// - Table: slot 205 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A84`,
///   offset `+0x334`). The same word is the second table's `0x803122C4`.
/// - Evidence: `work/dol/main.elf` at `0x800992B0` (`li r3,0`,
///   `bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// The constant `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - both instructions decode from the raw text.
pub unsafe fn fn_800992b0() -> u32 {
    0
}

/// `dEnBoss_c` slot 208 (`0x80312A90`): returns `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099CD0`.
/// - Extent: `0x80099CD0..0x80099CD8` (8 bytes); eight zero bytes follow up to
///   the body at `0x80099CE0`.
/// - Table: slot 208 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A90`,
///   offset `+0x340`). The same word is the second table's `0x803122D0`.
/// - Evidence: `work/dol/main.elf` at `0x80099CD0` (`li r3,0`,
///   `bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// The constant `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - both instructions decode from the raw text.
pub unsafe fn fn_80099cd0() -> u32 {
    0
}

/// `dEnBoss_c` slot 209 (`0x80312A94`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80098FA0`.
/// - Extent: `0x80098FA0..0x80098FA4` (4 bytes); twelve zero bytes follow up to
///   the body at `0x80098FB0`.
/// - Table: slot 209 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A94`,
///   offset `+0x344`). The same word is the second table's `0x803122D4`.
/// - Evidence: `work/dol/main.elf` at `0x80098FA0` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80098fa0() {}

/// `dEnBoss_c` slot 210 (`0x80312A98`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099010`.
/// - Extent: `0x80099010..0x80099014` (4 bytes); twelve zero bytes follow up to
///   the body at `0x80099020`.
/// - Table: slot 210 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312A98`,
///   offset `+0x348`). The same word is the second table's `0x803122D8`.
/// - Evidence: `work/dol/main.elf` at `0x80099010` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099010() {}

/// `dEnBoss_c` slot 224 (`0x80312AD0`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009A080`.
/// - Extent: `0x8009A080..0x8009A084` (4 bytes); twelve zero bytes follow up to
///   the constant-`1` body at `0x8009A090`.
/// - Table: slot 224 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312AD0`,
///   offset `+0x380`). The same word is the second table's `0x80312310`
///   (word 68).
/// - Evidence: `work/dol/main.elf` at `0x8009A080` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009a080() {}


// ---------------------------------------------------------------------------
// Second boss table `0x80312200` (wave 258, lane E, tag `_E258`)
// ---------------------------------------------------------------------------
//
// The table is the 70-word run `0x80312200..0x80312318` (280 B), terminated by
// the two zero words at `0x80312318`/`0x8031231C` that are the header of the
// next vtable `0x80312320` (14 slots). Slot `i` is the word at
// `0x80312200 + 4*i`; the run shares many method bodies with the `dEnBoss_c`
// state table `0x80312750` but has its own slot numbering, and `work/wave257/d`
// records word 27, 29 and 41 of it by that numbering.
//
// The run occupies slots 156..225 of the 226-slot array headed by `0x80311F88`
// and installed at `+0x60` by `fn_800983c0` (`src/game/stage.rs`). `0x80312200`
// is the project's lane-D numbering for the second logical table; no `lis`/
// `addi` materialisation or raw pointer word in `main.dol` or the four RELs
// names it as a standalone vtable header (`e_materialise.mjs`, `e_relrefs.mjs`).
//
// Coverage at the start of this lane (`work/wave258/e_scan_before.txt`):
// 23 of the 70 words are uncovered (47 covered). The first ten in table order
// are slots 2, 3, 4, 25, 26, 31, 32, 33, 34 and 39. Each target is a 4-byte
// `bclr 20,0` body followed by twelve zero bytes, i.e. the empty/default body
// of a 16-byte virtual slot; all ten are untabled (no `functions.tsv` row and
// no Ghidra export), so the docs cite the raw text in `work/dol/main.elf`.
//
// Reference audit (`work/wave258/e_refs_batch.txt`): each of the ten targets is
// named by exactly one raw word, the table word itself, and no `b`/`bl`/`bc`
// anywhere in the loadable image targets any of them.

/// Second boss table slot 2 (`0x80312208`, offset `+0x08`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099F20`.
/// - Extent: `0x80099F20..0x80099F24` (4 bytes); twelve zero bytes follow up to
///   the slot-4 body at `0x80099F30`.
/// - Table: slot 2 of `0x80312200` (word `0x80312208`, offset `+0x08`).
/// - Evidence: `work/dol/main.elf` at `0x80099F20` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099f20() {}

/// Second boss table slot 3 (`0x8031220C`, offset `+0x0C`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099F40`.
/// - Extent: `0x80099F40..0x80099F44` (4 bytes); twelve zero bytes follow up to
///   the empty stub at `0x80099F50`.
/// - Table: slot 3 of `0x80312200` (word `0x8031220C`, offset `+0x0C`).
/// - Evidence: `work/dol/main.elf` at `0x80099F40` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099f40() {}

/// Second boss table slot 4 (`0x80312210`, offset `+0x10`): empty vtable stub.
///
/// The table places this body after slot 3's `0x80099F40`, so the pointer
/// order does not follow the text order.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099F30`.
/// - Extent: `0x80099F30..0x80099F34` (4 bytes); twelve zero bytes follow up to
///   the slot-3 body at `0x80099F40`.
/// - Table: slot 4 of `0x80312200` (word `0x80312210`, offset `+0x10`).
/// - Evidence: `work/dol/main.elf` at `0x80099F30` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099f30() {}

/// Second boss table slot 25 (`0x80312264`, offset `+0x64`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800988E0`.
/// - Extent: `0x800988E0..0x800988E4` (4 bytes); twelve zero bytes follow up to
///   the slot-26 body at `0x800988F0`.
/// - Table: slot 25 of `0x80312200` (word `0x80312264`, offset `+0x64`).
/// - Evidence: `work/dol/main.elf` at `0x800988E0` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_800988e0() {}

/// Second boss table slot 26 (`0x80312268`, offset `+0x68`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800988F0`.
/// - Extent: `0x800988F0..0x800988F4` (4 bytes); twelve zero bytes follow up to
///   the translated body at `0x80098900`.
/// - Table: slot 26 of `0x80312200` (word `0x80312268`, offset `+0x68`).
/// - Evidence: `work/dol/main.elf` at `0x800988F0` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_800988f0() {}

/// Second boss table slot 31 (`0x8031227C`, offset `+0x7C`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099040`.
/// - Extent: `0x80099040..0x80099044` (4 bytes); twelve zero bytes follow up to
///   the empty stub at `0x80099050`.
/// - Table: slot 31 of `0x80312200` (word `0x8031227C`, offset `+0x7C`).
/// - Evidence: `work/dol/main.elf` at `0x80099040` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099040() {}

/// Second boss table slot 32 (`0x80312280`, offset `+0x80`): empty vtable stub.
///
/// `src/game/enemies.rs` already records this word as one of the `bclr` stubs
/// in the `dEn_c` vtable commentary, but no body exists for it there.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80098FF0`.
/// - Extent: `0x80098FF0..0x80098FF4` (4 bytes); twelve zero bytes follow up to
///   the empty stub at `0x80099000`.
/// - Table: slot 32 of `0x80312200` (word `0x80312280`, offset `+0x80`).
/// - Evidence: `work/dol/main.elf` at `0x80098FF0` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80098ff0() {}

/// Second boss table slot 33 (`0x80312284`, offset `+0x84`): empty vtable stub.
///
/// `src/game/enemies.rs` already records this word among the `bclr` stubs near
/// `0x800993C0`, but no body exists for it there.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800993B0`.
/// - Extent: `0x800993B0..0x800993B4` (4 bytes); twelve zero bytes follow up to
///   the untabled body at `0x800993C0`.
/// - Table: slot 33 of `0x80312200` (word `0x80312284`, offset `+0x84`).
/// - Evidence: `work/dol/main.elf` at `0x800993B0` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_800993b0() {}

/// Second boss table slot 34 (`0x80312288`, offset `+0x88`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099300`.
/// - Extent: `0x80099300..0x80099304` (4 bytes); twelve zero bytes follow up to
///   the untabled body at `0x80099310`.
/// - Table: slot 34 of `0x80312200` (word `0x80312288`, offset `+0x88`).
/// - Evidence: `work/dol/main.elf` at `0x80099300` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099300() {}

/// Second boss table slot 39 (`0x8031229C`, offset `+0x9C`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099D30`.
/// - Extent: `0x80099D30..0x80099D34` (4 bytes); twelve zero bytes follow up to
///   the untabled body at `0x80099D40`.
/// - Table: slot 39 of `0x80312200` (word `0x8031229C`, offset `+0x9C`).
/// - Evidence: `work/dol/main.elf` at `0x80099D30` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099d30() {}


// ---------------------------------------------------------------------------
// Second boss table `0x80312200` tail (wave 259, lane C, tag `_C259`)
// ---------------------------------------------------------------------------
//
// This batch closes the last six uncovered words of the 70-word run
// `0x80312200..0x80312318`: slots 40, 43, 44, 45, 46 and 69. With them the
// table census is **70 / 70 covered, 0 uncovered**
// (`work/wave259/c/c_scan_after.txt`), and the run's share of the enclosing
// 226-slot `0x80311F88` array (slots 156..225) is fully translated too.
//
// All six are the same 16-byte virtual-slot default: a 4-byte `bclr 20,0`
// return followed by twelve zero bytes. None is referenced by a `b`/`bl`/`bc`
// anywhere in the loadable image and none has a `functions.tsv` row or a Ghidra
// export, so every doc block cites the raw text in `work/dol/main.elf`
// (`work/wave259/c/c_disasm.txt`, `c_refs_batch.txt`). Three of the six
// (`0x80099680`, `0x80099650`, `0x80099000`) are already named as `bclr`
// neighbours in `src/game/enemies.rs` commentary and `0x80099050` in the
// `src/game/bosses.rs` commentary, but none had a body there.
//
// Slot 69 is also `dEnBoss_c` slot 225 (word `0x80312AD4`), so the one body
// covers both tables; the other five are named by exactly one raw word, the
// table word itself.

/// Second boss table slot 40 (`0x803122A0`, offset `+0xA0`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099D00`.
/// - Extent: `0x80099D00..0x80099D04` (4 bytes); twelve zero bytes follow up to
///   the translated `0x80099D10` body (`src/game/enemies.rs` slot 215).
/// - Table: slot 40 of `0x80312200` (word `0x803122A0`, offset `+0xA0`).
/// - Evidence: `work/dol/main.elf` at `0x80099D00` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099d00() {}

/// Second boss table slot 43 (`0x803122AC`, offset `+0xAC`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099680`.
/// - Extent: `0x80099680..0x80099684` (4 bytes); twelve zero bytes follow up to
///   the untabled 536-byte body at `0x80099690`.
/// - Table: slot 43 of `0x80312200` (word `0x803122AC`, offset `+0xAC`).
/// - Evidence: `work/dol/main.elf` at `0x80099680` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099680() {}

/// Second boss table slot 44 (`0x803122B0`, offset `+0xB0`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099650`.
/// - Extent: `0x80099650..0x80099654` (4 bytes); twelve zero bytes follow up to
///   the translated `0x80099660` body (slot 217 of `src/game/enemies.rs`).
/// - Table: slot 44 of `0x80312200` (word `0x803122B0`, offset `+0xB0`).
/// - Evidence: `work/dol/main.elf` at `0x80099650` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099650() {}

/// Second boss table slot 45 (`0x803122B4`, offset `+0xB4`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099050`.
/// - Extent: `0x80099050..0x80099054` (4 bytes); twelve zero bytes follow up to
///   the untabled body at `0x80099060`.
/// - Table: slot 45 of `0x80312200` (word `0x803122B4`, offset `+0xB4`).
/// - Evidence: `work/dol/main.elf` at `0x80099050` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099050() {}

/// Second boss table slot 46 (`0x803122B8`, offset `+0xB8`): empty vtable stub.
///
/// The word sits directly after the slot-32 stub `0x80098FF0` translated by
/// wave 258 lane E, with twelve zero bytes between them.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80099000`.
/// - Extent: `0x80099000..0x80099004` (4 bytes); twelve zero bytes follow up to
///   the translated `0x80099010` body (second boss table slot 54, `dEnBoss_c`
///   slot 210, `src/game/bosses.rs`).
/// - Table: slot 46 of `0x80312200` (word `0x803122B8`, offset `+0xB8`).
/// - Evidence: `work/dol/main.elf` at `0x80099000` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_80099000() {}

/// Second boss table slot 69 (`0x80312314`, offset `+0x114`): empty vtable stub.
///
/// The last word of the run: the two zero words at `0x80312318`/`0x8031231C`
/// follow it. The same body is `dEnBoss_c` slot 225 (word `0x80312AD4`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009A070`.
/// - Extent: `0x8009A070..0x8009A074` (4 bytes); twelve zero bytes follow up to
///   the translated `0x8009A080` body (second-table slot 68, `dEnBoss_c`
///   slot 224).
/// - Table: slot 69 of `0x80312200` (word `0x80312314`, offset `+0x114`); also
///   slot 225 of the `dEnBoss_c` vtable `0x80312750` (word `0x80312AD4`).
/// - Evidence: `work/dol/main.elf` at `0x8009A070` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009a070() {}


// ---------------------------------------------------------------------------
// `0x80311F88` array, slot 9 (wave 259, lane E, tag `_E259`)
// ---------------------------------------------------------------------------
//
// The array is the 226-slot run `0x80311F90..0x80312318` (904 B) whose header
// word `0x80311F88` is zero; `fn_800983c0` installs it at `+0x60`
// (`src/game/stage.rs`). Slot `i` is the word at `0x80311F90 + 4*i`; slots
// 156..225 are the second boss table `0x80312200` translated by wave 258 lane E
// and completed by wave 259 lane C.
//
// Census at the end of lane C's pass (`work/wave259/e_scan_after.txt`): 1 of
// 226 slots uncovered, and it is the only uncovered slot of the 156 outside
// `0x80312200`. Slot 9 (`0x80311FB4`, offset `+0x24`) names `0x801621D0`, an
// 8-byte constant-true predicate. The remaining 155 outside slots and all 70
// of `0x80312200` already have bodies, so the array is 226/226 once this body
// lands.
//
// Reference audit (`work/wave259/e_refs.txt`): no `b`/`bl`/`bc` in `main.dol`
// or any REL targets the address, one REL-only `bl` from `0x80C226A4`
// (`d_en_bossNP.elf`) does, and the pointer word recurs 82 times in the
// loadable images (25 in `main.dol`), i.e. the body is shared by many vtables.

/// `0x801621D0` constant-true predicate (slot 9 of the 226-slot array).
///
/// The body is `li r3,1; blr`: it ignores every argument, including the
/// virtual-slot receiver, and returns `1`. The single direct caller checks the
/// result and falls back to `0` when it is zero, so this is the default
/// "accepted" answer of the slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x801621D0`.
/// - Extent: `0x801621D0..0x801621D8` (8 bytes); eight zero bytes follow up to
///   the `0x801621E0` body in `src/resource/registry.rs`.
/// - Table: slot 9 of the 226-slot array headed by `0x80311F88` (word
///   `0x80311FB4`, offset `+0x24`).
/// - Evidence: `work/dol/main.elf` at `0x801621D0` (`li r3,1`) and
///   `0x801621D4` (`blr`).
///
/// # Arguments
/// None are read; the caller's `r3` is overwritten before any use.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn fn_801621d0() -> u32 {
    1
}

// ---------------------------------------------------------------------------
// `dEnBoss_c` vtable `0x80312750` (wave 259, lane B, tag `_B259`)
// ---------------------------------------------------------------------------
//
// Waves 255-258 closed thirty-seven of the thirty-nine remaining slots; this
// batch takes the next twelve uncovered words in table order - 225, 226, 227,
// 228, 229, 230, 231, 232, 233, 234, 235 and 236 - moving the coverage
// snapshot from 37 uncovered words to 25. All twelve are untabled `main.dol`
// bodies in `0x8009A070..0x8009CED0`: none has a `functions.tsv` row or a Ghidra
// export, so every evidence block cites the raw text in `work/dol/main.elf`.
// Six of them (`0x8009D780`, `0x8009D810`, `0x8009D2B0`, `0x8009D3C0`,
// `0x8009CC20`, `0x8009CED0`) are wave-226 corpus entries; the others start
// with a plain `bclr` or `b` and were never detected as prologue-bearing starts.
//
// Slot 225's body (`0x8009A070`) is the second boss table's word 69
// (`0x80312314`), which wave 259 lane E landed concurrently as `fn_8009a070`
// above. This section therefore defines the other eleven bodies and records
// slot 225 as already closed; together the two lanes take the snapshot to 25.
//
// Reference audit (`work/wave259/b/refs.txt`): no `b`/`bl`/`bc` in `main.dol`
// targets any of the twelve. The other eleven words occur only in `0x80312750`
// there; `d_basesNP.elf` holds its own copies of slots 226-236 and
// `d_en_bossNP.elf` of slots 229-236, and `d_en_bossNP.elf` calls slots 228,
// 235 and 236 directly. Slot 234 is a four-byte
// `b 0x8009C7C0` thunk, so its callee is translated here as well; besides this
// slot it is entered by the `b` at `0x8009CEC0`.
//
// Five slots are one-word leaves (four empty `bclr` stubs, 226/227/228/231,
// and the slot-234 tail branch). Slots 229, 232 and 235 are animation/clip entry
// bodies of the clown boss; 230 is its aim step; 233 and 236 are the two- and
// three-arm `+0x360` state machines that keep ticking the `+0x604` sub-object
// and the `+0x60` class slot `+0x2DC`.

/// `0x80312728` - `"clown_wait"`, the idle clip slot 229 files into the `+0x644`
/// animation.
pub(crate) const B259_S_CLOWN_WAIT: usize = 0x8031_2728;

/// `0x8042C288` (`r2 - 0x6DF8`) - `f32 1500.0`, the `+0xB4` value slot 229
/// installs with the `clown_wait` clip.
pub(crate) const B259_F32_1500: usize = 0x8042_C288;

/// `0x8023A190` - keyed element lookup on the `+0x18` set of the `+0x600`
/// resource manager. Slots 232 and 235 use it for `damage_s`; the primary
/// `clown_damage_s` clip goes through `0x8023A0B0` instead.
pub(crate) const B259_FN_8023A190: usize = 0x8023_A190;

/// `0x80166310` - element advance by index on a filed animation block. The
/// original passes the blend weight in `f1` and the index in `r4`; the
/// translated wrapper drops `f1`, so slots 232 and 235 call the raw address.
pub(crate) const B259_FN_80166310: usize = 0x8016_6310;

/// `0x8008C380` - collision-area unregister on `+0x148`.
pub(crate) const B259_FN_COLLISION_UNREGISTER: usize = 0x8008_C380;

/// `0x8042C270` (`r2 - 0x6E10`) - the `0x4330_0000_8000_0000` double bias of
/// the PowerPC unsigned-int-to-double conversion, as an exact bit pattern.
pub(crate) const B259_F64_U32_BIAS: u64 = 0x4330_0000_8000_0000;

/// Converts the `+0x424` frame count with the `0x4330_0000` idiom used by slot
/// 235, then narrows it to the `f32` the three delta divisions consume.
#[inline]
pub(crate) fn b259_count_to_f32(count: u32) -> f32 {
    let biased = 0x4330_0000_0000_0000u64 | ((count ^ 0x8000_0000) as u64);
    (f64::from_bits(biased) - f64::from_bits(B259_F64_U32_BIAS)) as f32
}

/// `dEnBoss_c` slot 226 (`0x80312AD8`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CBF0`.
/// - Extent: `0x8009CBF0..0x8009CBF4` (4 bytes); twelve zero bytes follow up to
///   the slot-228 stub at `0x8009CC00`.
/// - Table: slot 226 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312AD8`,
///   offset `+0x388`).
/// - Evidence: `work/dol/main.elf` at `0x8009CBF0` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009cbf0() {}

/// `dEnBoss_c` slot 227 (`0x80312ADC`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CC10`.
/// - Extent: `0x8009CC10..0x8009CC14` (4 bytes); twelve zero bytes follow up to
///   the slot-235 body at `0x8009CC20`.
/// - Table: slot 227 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312ADC`,
///   offset `+0x38C`).
/// - Evidence: `work/dol/main.elf` at `0x8009CC10` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009cc10() {}

/// `dEnBoss_c` slot 228 (`0x80312AE0`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CC00`.
/// - Extent: `0x8009CC00..0x8009CC04` (4 bytes); twelve zero bytes follow up to
///   the slot-227 stub at `0x8009CC10`.
/// - Table: slot 228 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312AE0`,
///   offset `+0x390`).
/// - Evidence: `work/dol/main.elf` at `0x8009CC00` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009cc00() {}

/// `dEnBoss_c` slot 229 (`0x80312AE4`): files the `clown_wait` clip and arms the
/// `+0x7AC` flag.
///
/// The body looks up `"clown_wait"` on the `+0x600` resource manager and files
/// the handle into the `+0x644` animation with `+0x604` as owner and mode `0`.
/// The element is attached with scale `3.0` and advanced with weight `1.0`.
/// Then the literal `1500.0` is stored at `+0xB4` and `+0x7AC` becomes `1`.
/// It is the slot-158 block with a different clip, scale and tail.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D780`.
/// - Extent: `0x8009D780..0x8009D7FC` (124 bytes); four zero bytes follow up to
///   the slot-231 stub at `0x8009D800`.
/// - Table: slot 229 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312AE4`,
///   offset `+0x394`).
/// - Evidence: `work/dol/main.elf` at `0x8009D780` (`lis r4,0x8031` /
///   `addi r4,r4,0x2728`, `bl 0x8023A0B0`, the `0x801651F0` filing, the
///   `0x80169F80` attach with `r2-0x6E18`, the `0x801680E0` advance with
///   `r2-0x6E4C`, `lfs f0,r2-0x6DF8` / `stfs f0,+0xB4`, `stw 1,+0x7AC`).
/// - Observed names: `0x80312728` = `"clown_wait"`; the floats are
///   `0x8042C268` = `3.0`, `0x8042C234` = `1.0`, `0x8042C288` = `1500.0`.
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x600` is the resource manager, `+0x604`
///   the model and `+0x644` the primary animation.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One clip lookup, one keyed filing, one attach, one advance, a `f32` store and
/// a word store.
///
/// # Safety
/// The resource manager, model and `+0x644` animation must be live; `+0xB4` and
/// `+0x7AC` must be writable.
///
/// # Confidence
/// high - the name, both call shapes, the two float arguments and the two
/// literal stores are observed. The role of `+0xB4`/`+0x7AC` beyond their
/// literal values is `// unknown:`.
pub unsafe fn fn_8009d780(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = platform::call2(
        D256_FN_8023A0B0,
        (this + 0x600) as u32,
        B259_S_CLOWN_WAIT as u32,
    );
    platform::call4(
        D256_FN_801651F0,
        (this + 0x644) as u32,
        (this + 0x604) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        D256_FN_80169F80,
        platform::read_f32(D256_F32_THREE) as f64,
        (this + 0x604) as u32,
        (this + 0x644) as u32,
    );
    call_f64_1(
        D256_FN_801680E0,
        platform::read_f32(D256_F32_ONE) as f64,
        (this + 0x644) as u32,
    );

    platform::write_f32(this + 0xB4, platform::read_f32(B259_F32_1500));
    platform::write_u32(this + 0x7AC, 1);
}

/// `dEnBoss_c` slot 230 (`0x80312AE8`): one aim step towards the tracked player.
///
/// The body ticks the `+0x604` sub-object through its `+0x1C` slot, runs the
/// shared aim solver [`crate::game::stage::fn_8009bad0`], then takes the class
/// slot `+0x40C` answer, sign-extends its low halfword and hands it to
/// [`crate::game::stage::fn_8009b980`]. Unlike slot 93 it submits no effects and
/// touches no state word.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D810`.
/// - Extent: `0x8009D810..0x8009D878` (104 bytes); eight zero bytes follow up to
///   the slot-92 body at `0x8009D880`.
/// - Table: slot 230 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312AE8`,
///   offset `+0x398`).
/// - Evidence: `work/dol/main.elf` at `0x8009D810` (`lwz r12,+0x604` /
///   `+0x1C`, `bl 0x8009BAD0`, `lwz r12,+0x60` / `+0x40C`, `extsh r4,r0`,
///   `bl 0x8009B980`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x604` is the sub-object, `+0x60` the
///   class vtable and the aim inputs are the ones read by `0x8009BAD0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sub-object virtual, one aim solve and one angle update through
/// `0x8009B980`.
///
/// # Safety
/// `+0x604` must hold a vtable with callable `+0x1C`; `+0x60` must hold one with
/// a callable `+0x40C`; the aim solver's player and angle fields must be live.
///
/// # Confidence
/// high - every call, slot and the sign extension are literal.
pub unsafe fn fn_8009d810(this: usize) {
    vcall1(this + 0x604, 0x1C, (this + 0x604) as u32);
    platform::in_frame(0x8009_BAD0u32, || crate::game::stage::fn_8009bad0(this));

    let value = vcall1(this + 0x60, 0x40C, this as u32);
    platform::in_frame(0x8009_B980u32, || crate::game::stage::fn_8009b980(this, (value as u16 as i16 as i32) as u32));
}

/// `dEnBoss_c` slot 231 (`0x80312AEC`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D800`.
/// - Extent: `0x8009D800..0x8009D804` (4 bytes); twelve zero bytes follow up to
///   the slot-230 body at `0x8009D810`.
/// - Table: slot 231 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312AEC`,
///   offset `+0x39C`).
/// - Evidence: `work/dol/main.elf` at `0x8009D800` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009d800() {}

/// `dEnBoss_c` slot 232 (`0x80312AF0`): clown attack entry with both damage
/// clips and no scale sampling.
///
/// The body is the slot-235 block with the `+0x41C`/`+0x770` scale work
/// removed:
/// 1. `clown_damage_s` is resolved with `0x8023A0B0` and filed into `+0x644`,
///    attached with scale `3.0` and advanced with weight `1.0`.
/// 2. `damage_s` is resolved with `0x8023A190` and committed to `+0x67C`; the
///    `+0x604` model dispatches its `+0x18` slot and element `0` of `+0x67C` is
///    advanced with `f1 = 1.0`.
/// 3. The `+0x148` collision area is unlinked, `+0x102` is cleared, class slot
///    `+0x420`'s `u16` answer is stored at `+0x500`, the six `u16` fields at
///    `+0x758..+0x762` are cleared by [`crate::game::stage::fn_8009ba50`], and
///    the state word `+0x360` is set to `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D2B0`.
/// - Extent: `0x8009D2B0..0x8009D3A8` (248 bytes); eight zero bytes follow up to
///   the slot-234 thunk at `0x8009D3B0`.
/// - Table: slot 232 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312AF0`,
///   offset `+0x3A0`).
/// - Evidence: `work/dol/main.elf` at `0x8009D2B0` (the `0x26D8` rename,
///   `0x8023A0B0`/`0x801651F0`/`0x80169F80`/`0x801680E0` block, the `0x2654`
///   rename through `0x8023A190`, `0x80165FD0`, the `+0x18` dispatch,
///   `lfs r2-0x6E4C` / `bl 0x80166310`, `bl 0x8008C380`, `sth 0,+0x102`,
///   the `+0x420` `bcctr` / `sth +0x500`, `bl 0x8009BA50` and `stw 1,+0x360`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x600` is the resource manager, `+0x604`
///   the model, `+0x644`/`+0x67C` the two animation blocks and `+0x148` the
///   collision area.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two clip lookups, two keyed filings, one element advance, one model virtual,
/// one collision unlink, three state stores and one six-field reset.
///
/// # Safety
/// The resource manager, model and both animations must be live; `+0x148` must
/// be linked; `+0x60` must hold a vtable with a callable `+0x420` entry.
///
/// # Confidence
/// high - both clip names, every call and every store are literal. The role of
/// the `+0x420` answer as the `+0x500` timer is inferred from the slot-233 /
/// slot-236 state machines that poll it.
pub unsafe fn fn_8009d2b0(this: usize) {
    let mut primary = crate::platform::GuestLocal::new( [0u32; 1]);
    primary[0] = platform::call2(
        D256_FN_8023A0B0,
        (this + 0x600) as u32,
        D256_S_CLOWN_DAMAGE_S as u32,
    );
    platform::call4(
        D256_FN_801651F0,
        (this + 0x644) as u32,
        (this + 0x604) as u32,
        primary.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        D256_FN_80169F80,
        platform::read_f32(D256_F32_THREE) as f64,
        (this + 0x604) as u32,
        (this + 0x644) as u32,
    );
    call_f64_1(
        D256_FN_801680E0,
        platform::read_f32(D256_F32_ONE) as f64,
        (this + 0x644) as u32,
    );

    let mut secondary = crate::platform::GuestLocal::new( [0u32; 1]);
    secondary[0] = platform::call2(
        B259_FN_8023A190,
        (this + 0x600) as u32,
        D256_S_DAMAGE_S as u32,
    );
    platform::call5(
        D256_FN_80165FD0,
        (this + 0x67C) as u32,
        (this + 0x604) as u32,
        secondary.as_mut_ptr() as u32,
        0,
        0,
    );
    vcall2(
        this + 0x604,
        0x18,
        (this + 0x604) as u32,
        (this + 0x67C) as u32,
    );
    call_f64_2(
        B259_FN_80166310,
        platform::read_f32(D256_F32_ONE) as f64,
        (this + 0x67C) as u32,
        0,
    );

    platform::call1(B259_FN_COLLISION_UNREGISTER, (this + 0x148) as u32);
    platform::write_u16(this + 0x102, 0);

    let timer = vcall1(this + 0x60, 0x420, this as u32);
    platform::write_u16(this + 0x500, timer as u16);

    crate::game::stage::fn_8009ba50(this);
    platform::write_u32(this + 0x360, 1);
}

/// `dEnBoss_c` slot 233 (`0x80312AF4`): two-arm `+0x360` state machine.
///
/// The body ticks the `+0x604` sub-object through `+0x1C` and the class slot
/// `+0x2DC`, then selects:
/// - `1`: when the `+0x500` timer is zero, `+0x360` advances and the first spin
///   effect pair is submitted by [`crate::game::stage::fn_8009c650`].
/// - `2`: the second spin effect pair is submitted by
///   [`crate::game::stage::fn_8009c710`].
/// - anything else: no extra work.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D3C0`.
/// - Extent: `0x8009D3C0..0x8009D450` (144 bytes); the next body starts
///   immediately at `0x8009D450` with no padding.
/// - Table: slot 233 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312AF4`,
///   offset `+0x3A4`).
/// - Evidence: `work/dol/main.elf` at `0x8009D3C0` (`lwz r12,+0x604` / `+0x1C`,
///   `lwz r12,+0x60` / `+0x2DC`, `lwz r3,+0x360`, the `== 1`/`== 2` tests,
///   `lhz r0,+0x500` / `cmpi 0`, `addi r0,r3,1` / `stw +0x360`,
///   `bl 0x8009C650` and `bl 0x8009C710`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x604` is the sub-object, `+0x360` the
///   state word and `+0x500` the countdown.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two unconditional virtual ticks plus the selected effect submission and state
/// increment.
///
/// # Safety
/// `+0x604` must hold a vtable with callable `+0x1C`; `+0x60` must hold one with
/// a callable `+0x2DC`; the effect objects read by the two spin helpers must be
/// live.
///
/// # Confidence
/// high - both tests, the timer poll, the increment and the two callees are
/// literal.
pub unsafe fn fn_8009d3c0(this: usize) {
    vcall1(this + 0x604, 0x1C, (this + 0x604) as u32);
    vcall1(this + 0x60, 0x2DC, this as u32);

    match platform::read_u32(this + 0x360) {
        1 => {
            if platform::read_u16(this + 0x500) == 0 {
                let state = platform::read_u32(this + 0x360);
                platform::write_u32(this + 0x360, state.wrapping_add(1));
                platform::in_frame(0x8009_C650u32, || crate::game::stage::fn_8009c650(this));
            }
        }
        2 => platform::in_frame(0x8009_C710u32, || crate::game::stage::fn_8009c710(this)),
        _ => {}
    }
}

/// `dEnBoss_c` slot 234 (`0x80312AF8`): tail-calls the `0x8009C7C0` spin stop.
///
/// The body is the single word `b 0x8009C7C0`. The callee ticks the `+0xA08`
/// and `+0xB1C` effect objects through their `+0x14` slots and returns, so this
/// slot builds no frame and passes its `r3` straight through.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D3B0`.
/// - Extent: `0x8009D3B0..0x8009D3B4` (4 bytes); twelve zero bytes follow up to
///   the slot-233 body at `0x8009D3C0`.
/// - Table: slot 234 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312AF8`,
///   offset `+0x3A8`).
/// - Evidence: `work/dol/main.elf` at `0x8009D3B0` (`b 0x8009C7C0`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor, forwarded unchanged.
///
/// # Returns
/// Whatever [`fn_8009c7c0`] leaves in `r3`.
///
/// # Side effects
/// Whatever the tail target does.
///
/// # Safety
/// `this + 0xA08` and `this + 0xB1C` must hold live effect objects with callable
/// `+0x14` slots.
///
/// # Confidence
/// high - the branch target is literal.
pub unsafe fn fn_8009d3b0(this: usize) {
    fn_8009c7c0(this);
}

/// `0x8009C7C0` (called by slot 234): stops both spin effect emitters.
///
/// Each of the two effect objects at `+0xA08` and `+0xB1C` is ticked through its
/// own `+0x14` slot with the effect object as the receiver. The frame holds only
/// the saved `r31`, so the body is the same "stop" shape as the `+0x14` tick
/// used by the clown siblings.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009C7C0`.
/// - Extent: `0x8009C7C0..0x8009C810` (80 bytes); the `0x8009C810` body follows
///   immediately with no padding.
/// - Table: reached by the slot-234 `b` at `0x8009D3B0` and by the `b` at
///   `0x8009CEC0`.
/// - Evidence: `work/dol/main.elf` at `0x8009C7C0` (`stwu r1,-0x10` / `mflr`,
///   `lwz r12,+0xA08` / `+0x14` / `addi r3,+0xA08` / `bcctr`, then the same four
///   words for `+0xB1C`).
///
/// # Arguments
/// - `this`: the actor owning both effect objects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two effect-object virtual calls; no direct stores.
///
/// # Safety
/// Both `+0xA08` and `+0xB1C` must hold live objects whose `+0x14` entries are
/// callable with the object itself.
///
/// # Confidence
/// high - both offsets, both slot words and both receivers are literal.
pub unsafe fn fn_8009c7c0(this: usize) {
    vcall1(this + 0xA08, 0x14, (this + 0xA08) as u32);
    vcall1(this + 0xB1C, 0x14, (this + 0xB1C) as u32);
}

/// `dEnBoss_c` slot 235 (`0x80312AFC`): the shared clown attack-start helper.
///
/// This is the body the shipped d_en_bossNP entries call as `0x8009CC20`
/// (for example `game::bosses::fn_80c31520` and `fn_80c34360`). It:
/// 1. resolves `clown_damage_s` with `0x8023A0B0` and files it into `+0x644`,
///    attached with scale `3.0` and advanced with weight `1.0`;
/// 2. resolves `damage_s` with `0x8023A190` and commits it to `+0x67C`, after
///    which the `+0x604` model dispatches its `+0x18` slot and element `0` of
///    `+0x67C` is advanced with `f1 = 1.0`;
/// 3. unlinks the `+0x148` collision area and clears `+0x102`;
/// 4. samples class slot `+0x41C` into `+0xDC`/`+0xE0`/`+0xE4`, writes class
///    slot `+0x420`'s `u16` answer to the `+0x500` timer, and reads class slot
///    `+0x424` as the frame count;
/// 5. repeats the `+0x41C` sample / `+0x418` target pair three times and stores
///    `(target - sample[axis]) / frames` at `+0x770`, `+0x774` and `+0x778`
///    (axis `0`, `1`, `2` for the three samples);
/// 6. clears the six `u16` fields at `+0x758..+0x762` through
///    [`crate::game::stage::fn_8009ba50`] and sets `+0x360` to `1`.
///
/// Slot 236 then adds the three deltas to `+0xDC..+0xE4` each frame until
/// `+0xE0` reaches the `+0x418` target, so the triple is a per-frame motion step.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CC20`.
/// - Extent: `0x8009CC20..0x8009CE70` (592 bytes); the next body starts
///   immediately at `0x8009CE70` with no padding.
/// - Table: slot 235 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312AFC`,
///   offset `+0x3AC`).
/// - Evidence: `work/dol/main.elf` at `0x8009CC20` (the `0x26D8`/`0x2654`
///   rename pair, `0x8023A0B0` then `0x8023A190`, `0x801651F0`, `0x80169F80`,
///   `0x801680E0`, `0x80165FD0`, the `+0x18` dispatch, `bl 0x80166310`,
///   `bl 0x8008C380`, `+0x41C` `bcctr` with `addi r3,r1,52`, the three
///   `lfs`/`stfs` pairs, `+0x420` / `sth +0x500`, `+0x424` / `mr r30,r3`,
///   the three `+0x41C` + `+0x418` + `xoris r0,r30,0x8000` + `fdivs` blocks,
///   `bl 0x8009BA50` and `stw 1,+0x360`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x600` is the resource manager, `+0x604`
///   the model, `+0x644`/`+0x67C` the animations, `+0x148` the collision area
///   and `+0x60` the class vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two clip lookups, two keyed filings, one element advance, one model virtual,
/// one collision unlink, one timer arm, three motion-step stores, one six-field
/// reset and one state store.
///
/// # Safety
/// The resource manager, model and both animations must be live; `+0x148` must
/// be linked; `+0x60` must hold a vtable with callable `+0x418`, `+0x41C`,
/// `+0x420` and `+0x424` entries; the count returned by `+0x424` must be
/// non-zero.
///
/// # Confidence
/// high - every call, offset and arithmetic step is literal. The vector role of
/// the `+0x41C` sample and the target role of `+0x418` are inferred from slot
/// 236, which integrates the stored step into `+0xDC..+0xE4`.
pub unsafe fn fn_8009cc20(this: usize) {
    let mut primary = crate::platform::GuestLocal::new( [0u32; 1]);
    primary[0] = platform::call2(
        D256_FN_8023A0B0,
        (this + 0x600) as u32,
        D256_S_CLOWN_DAMAGE_S as u32,
    );
    platform::call4(
        D256_FN_801651F0,
        (this + 0x644) as u32,
        (this + 0x604) as u32,
        primary.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        D256_FN_80169F80,
        platform::read_f32(D256_F32_THREE) as f64,
        (this + 0x604) as u32,
        (this + 0x644) as u32,
    );
    call_f64_1(
        D256_FN_801680E0,
        platform::read_f32(D256_F32_ONE) as f64,
        (this + 0x644) as u32,
    );

    let mut secondary = crate::platform::GuestLocal::new( [0u32; 1]);
    secondary[0] = platform::call2(
        B259_FN_8023A190,
        (this + 0x600) as u32,
        D256_S_DAMAGE_S as u32,
    );
    platform::call5(
        D256_FN_80165FD0,
        (this + 0x67C) as u32,
        (this + 0x604) as u32,
        secondary.as_mut_ptr() as u32,
        0,
        0,
    );
    vcall2(
        this + 0x604,
        0x18,
        (this + 0x604) as u32,
        (this + 0x67C) as u32,
    );
    call_f64_2(
        B259_FN_80166310,
        platform::read_f32(D256_F32_ONE) as f64,
        (this + 0x67C) as u32,
        0,
    );

    platform::call1(B259_FN_COLLISION_UNREGISTER, (this + 0x148) as u32);
    platform::write_u16(this + 0x102, 0);

    // observed: the +0x41C getter fills the three-float sample block.
    let mut current = crate::platform::GuestLocal::new( [0f32; 3]);
    vcall2(
        this + 0x60,
        0x41C,
        current.as_mut_ptr() as u32,
        this as u32,
    );
    platform::write_f32(this + 0xDC, current[0]);
    platform::write_f32(this + 0xE0, current[1]);
    platform::write_f32(this + 0xE4, current[2]);

    let timer = vcall1(this + 0x60, 0x420, this as u32);
    platform::write_u16(this + 0x500, timer as u16);

    let frames = vcall1(this + 0x60, 0x424, this as u32);
    let divisor = b259_count_to_f32(frames);

    // observed: one sample/target pair per axis; the sample index matches the
    // axis stored into +0x770, +0x774 and +0x778.
    for axis in 0..3usize {
        let mut sample = crate::platform::GuestLocal::new( [0f32; 3]);
        vcall2(
            this + 0x60,
            0x41C,
            sample.as_mut_ptr() as u32,
            this as u32,
        );
        let target = vcall_f32_arg1(this + 0x60, 0x418, this as u32);
        platform::write_f32(this + 0x770 + axis * 4, (target - sample[axis]) / divisor);
    }

    crate::game::stage::fn_8009ba50(this);
    platform::write_u32(this + 0x360, 1);
}

/// `dEnBoss_c` slot 236 (`0x80312B00`): three-arm `+0x360` state machine that
/// integrates the slot-235 motion step.
///
/// The body ticks the `+0x604` sub-object through `+0x1C` and the class slot
/// `+0x2DC`, then selects:
/// - `1`: when the `+0x500` timer is zero, `+0x360` advances.
/// - `2`: adds `+0x770`/`+0x774`/`+0x778` to `+0xDC`/`+0xE0`/`+0xE4`; when the
///   new `+0xE0` reaches the class slot `+0x418` value, all three fields are
///   pinned to that value, the first spin effect pair is submitted by
///   [`crate::game::stage::fn_8009c650`], and `+0x360` advances.
/// - `3`: the second spin effect pair is submitted by
///   [`crate::game::stage::fn_8009c710`].
/// - anything else: no extra work.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CED0`.
/// - Extent: `0x8009CED0..0x8009CFEC` (284 bytes); four zero bytes follow up to
///   the body at `0x8009CFF0`.
/// - Table: slot 236 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B00`,
///   offset `+0x3B0`).
/// - Evidence: `work/dol/main.elf` at `0x8009CED0` (`lwz r12,+0x604` / `+0x1C`,
///   `lwz r12,+0x60` / `+0x2DC`, `lwz r3,+0x360` with the `== 1/2/3` tests,
///   `lhz +0x500`, the three `lfs`/`fadds`/`stfs` triples, `+0x418` `bcctr`
///   with `fcmpo cr0,f0,f1` / `cror 2,1,2` / `bc 4,2`, the three `stfs f1`
///   stores, `bl 0x8009C650`, the `+0x360` increment and `bl 0x8009C710`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x604` is the sub-object, `+0x360` the
///   state word, `+0x500` the countdown, `+0xDC..+0xE4` the integrated triple
///   and `+0x770..+0x778` its per-frame step.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two unconditional virtual ticks plus the selected motion integration, effect
/// submission and state increment.
///
/// # Safety
/// `+0x604` must hold a vtable with callable `+0x1C`; `+0x60` must hold one with
/// callable `+0x2DC` and `+0x418`; the effect objects read by the two spin
/// helpers must be live.
///
/// # Confidence
/// high - every test, the `fcmpo`/`cror` ordering, the three sums, the clamp and
/// the two callees are literal.
pub unsafe fn fn_8009ced0(this: usize) {
    vcall1(this + 0x604, 0x1C, (this + 0x604) as u32);
    vcall1(this + 0x60, 0x2DC, this as u32);

    let state = platform::read_u32(this + 0x360);
    match state {
        1 => {
            if platform::read_u16(this + 0x500) == 0 {
                platform::write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        2 => {
            platform::write_f32(
                this + 0xDC,
                platform::read_f32(this + 0xDC) + platform::read_f32(this + 0x770),
            );
            platform::write_f32(
                this + 0xE0,
                platform::read_f32(this + 0xE0) + platform::read_f32(this + 0x774),
            );
            platform::write_f32(
                this + 0xE4,
                platform::read_f32(this + 0xE4) + platform::read_f32(this + 0x778),
            );

            let limit = vcall_f32_arg1(this + 0x60, 0x418, this as u32);
            if platform::read_f32(this + 0xE0) >= limit {
                platform::write_f32(this + 0xDC, limit);
                platform::write_f32(this + 0xE0, limit);
                platform::write_f32(this + 0xE4, limit);
                platform::in_frame(0x8009_C650u32, || crate::game::stage::fn_8009c650(this));
                platform::write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        3 => platform::in_frame(0x8009_C710u32, || crate::game::stage::fn_8009c710(this)),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// `dEnBoss_c` vtable `0x80312750` (wave 260, lane A, tag `_A260`)
// ---------------------------------------------------------------------------
//
// Before this batch the `0x80312750` table stood at 25 uncovered words of 265.
// This lane takes the first thirteen in table order - 237, 239, 240, 241, 242,
// 243, 245, 246, 248, 249, 250, 251 and 252 - moving the coverage snapshot to
// 12; lane B takes the other twelve. All thirteen are untabled `main.dol` bodies
// in `0x8009B5A0..0x8009DD18`: none has a `functions.tsv` row or a Ghidra
// export, so every evidence block cites the raw text in `work/dol/main.elf`.
//
// Reference audit (`work/wave260/a/refs.txt`): `main.dol` has no `b`/`bl`/`bc`
// to any of the thirteen, and the second boss table `0x80312200` does not
// reference them. In `main.dol` each target appears exactly once as a raw word,
// in its own `0x80312750` slot; the REL images repeat the inherited words in
// derived boss vtables (`d_basesNP.elf` `0x807F6DBC..`, `d_en_bossNP.elf`
// `0x80C63E60..`/`0x80C64568..`/`0x80C64E1C..`), and `d_en_bossNP.elf` also
// branches to slots 237, 240, 241, 242, 243 and 252. The `lwz r12,r12+off` census for
// the thirteen offsets shows the busiest dispatch slots are 242 (`+0x3C8`, 33
// sites), 241 (`+0x3C4`, 27) and 245 (`+0x3D4`, 21); the four stubs (240, 243,
// 246, 249) and the two getters (250, 251) are the least reached.
//
// Five slots are one-word leaves (four empty `bclr` stubs, 240/243/246/249, and
// the slot-237 tail branch to the wave-259 `0x8009C7C0`). Slots 250 and 251 are
// byte-identical `+0x7A8` getters at different addresses. Slot 239 is the
// second clown state machine (clip wait, controller id `0x5AF`, 30-frame timer,
// state descriptor `0x803579F4`); 245 is its three-state sibling (selector
// `0x40C`, controller ids `0x5B0`, timer 60, descriptor `0x803578F4`). Slot 241
// binds `clown_damage_up` in filing mode `1`; 242 is a clip-progress gate with
// the `0x4ED` controller id; 248 is the bare selector step shared with slots
// 230/245; and 252 rebuilds the `+0x7C` matrix from the three `u16` angles at
// `+0x100..+0x104` and commits it to the `+0x604` holder.

/// `0x80312700` - `"clown_damage_up"`, the clip slot 241 resolves.
pub(crate) const A260_S_CLOWN_DAMAGE_UP: usize = 0x8031_2700;

/// `0x8042C280` (`r2 - 0x6E00`) - `f32 2.0`, the slot-242 clip-progress
/// threshold.
pub(crate) const A260_F32_TWO: usize = 0x8042_C280;

/// `0x8042C284` (`r2 - 0x6DFC`) - `f32 84.0`, the slot-245 clip-progress
/// threshold.
pub(crate) const A260_F32_84: usize = 0x8042_C284;

/// `0x8042C23C` (`r2 - 0x6E44`) - `f32 16.0`, the pitch offset of the first
/// slot-252 matrix concatenation.
pub(crate) const A260_F32_16: usize = 0x8042_C23C;

/// `0x8042C240` (`r2 - 0x6E40`) - `f32 -16.0`, the pitch offset of the second
/// slot-252 matrix concatenation.
pub(crate) const A260_F32_NEG_16: usize = 0x8042_C240;

/// `0x8042C244` (`r2 - 0x6E3C`) - `f32 -6488.0`, the z coordinate of the
/// slot-252 `+0x6C0` matrix.
pub(crate) const A260_F32_NEG_6488: usize = 0x8042_C244;

/// `0x803579F4` - state descriptor handed to class slot `+0xD4` by slot 239
/// once its 30-frame timer expires.
pub(crate) const A260_DESC_803579F4: usize = 0x8035_79F4;

/// `0x803578F4` - state descriptor handed to class slot `+0xD4` by slot 245
/// once its 60-frame timer expires.
pub(crate) const A260_DESC_803578F4: usize = 0x8035_78F4;

/// `0x80169020` - clip-finished query on a `+0x644`-style animation element.
pub(crate) const A260_FN_80169020: usize = 0x8016_9020;

/// `0x801690E0` - clip-progress query; the threshold arrives in `f1`.
pub(crate) const A260_FN_801690E0: usize = 0x8016_90E0;

/// `0x800A47B0` - release of the `+0x7A8` partner actor.
pub(crate) const A260_FN_800A47B0: usize = 0x800A_47B0;

/// `0x8008C330` - collision-area reset on `+0x148`.
pub(crate) const A260_FN_8008C330: usize = 0x8008_C330;

/// `0x801C0BD0` - Euler-to-matrix builder: three promoted coordinates then the
/// output matrix.
pub(crate) const A260_FN_801C0BD0: usize = 0x801C_0BD0;

/// `0x801C0540` - matrix concatenation.
pub(crate) const A260_FN_801C0540: usize = 0x801C_0540;

/// `0x8016EDD0` - yaw component write on the `+0x7C` matrix.
pub(crate) const A260_FN_8016EDD0: usize = 0x8016_EDD0;

/// `0x8016ECB0` - pitch component write on the `+0x7C` matrix.
pub(crate) const A260_FN_8016ECB0: usize = 0x8016_ECB0;

/// `0x8016EEF0` - roll component write on the `+0x7C` matrix.
pub(crate) const A260_FN_8016EEF0: usize = 0x8016_EEF0;

/// `0x8016A170` - commits a matrix to an animation holder.
pub(crate) const A260_FN_8016A170: usize = 0x8016_A170;

/// `0x8016A150` - sets the three-float scale vector of an animation holder.
pub(crate) const A260_FN_8016A150: usize = 0x8016_A150;

/// `0x8016A1A0` - commits the pending holder transform.
pub(crate) const A260_FN_8016A1A0: usize = 0x8016_A1A0;

/// `dEnBoss_c` slot 237 (`0x80312B04`): tail-calls the `0x8009C7C0` spin stop.
///
/// The body is the single word `b 0x8009C7C0`, the same callee slot 234
/// reaches. [`fn_8009c7c0`] ticks the `+0xA08` and `+0xB1C` effect objects
/// through their `+0x14` slots, so this slot builds no frame and forwards its
/// `r3` unchanged.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CEC0`.
/// - Extent: `0x8009CEC0..0x8009CEC4` (4 bytes); twelve zero bytes follow up to
///   the slot-236 body at `0x8009CED0`.
/// - Table: slot 237 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B04`,
///   offset `+0x3B4`).
/// - Evidence: `work/dol/main.elf` at `0x8009CEC0` (`b 0x8009C7C0`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor, forwarded unchanged.
///
/// # Returns
/// Whatever [`fn_8009c7c0`] leaves in `r3`.
///
/// # Side effects
/// Whatever the tail target does.
///
/// # Safety
/// `this + 0xA08` and `this + 0xB1C` must hold live effect objects with callable
/// `+0x14` slots.
///
/// # Confidence
/// high - the branch target is literal.
pub unsafe fn fn_8009cec0(this: usize) {
    fn_8009c7c0(this);
}

/// `dEnBoss_c` slot 239 (`0x80312B0C`): two-state clown clip-wait machine.
///
/// The body ticks the `+0x604` sub-object through `+0x1C` and the class slot
/// `+0x2DC`, then selects:
/// - `1`: once the `+0x644` clip has finished, the `+0x7A8` partner is
///   released, controller id `0x5AF` is played, [`crate::game::stage::fn_8009bfe0`]
///   resets with mode `0`, `+0x500` is armed with `30` and `+0x360` advances.
/// - `2`: when the `+0x500` timer is zero, class slot `+0xD4` receives the
///   descriptor `0x803579F4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D0A0`.
/// - Extent: `0x8009D0A0..0x8009D188` (232 bytes); eight zero bytes follow up to
///   the slot-241 body at `0x8009D190`.
/// - Table: slot 239 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B0C`,
///   offset `+0x3BC`).
/// - Evidence: `work/dol/main.elf` at `0x8009D0A0` (`lwz r12,+0x604` /
///   `+0x1C`, `lwz r12,+0x60` / `+0x2DC`, `lwz r3,+0x360` with the `== 1`/`== 2`
///   tests, `bl 0x80169020`, `lwz r3,+0x7A8` / `bl 0x800A47B0`, the `+0x544`
///   `+0x24` dispatch with `r4 = 0x5AF`, `bl 0x8009BFE0` with `r4 = 0`,
///   `li r0,30` / `sth +0x500`, `addi r0,r3,1` / `stw +0x360`, and the `+0xD4`
///   dispatch with `lis r4,0x8035` / `addi r4,r4,31220`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x604` is the sub-object, `+0x644` the
///   primary animation, `+0x7A8` the partner, `+0x544` the controller and
///   `+0x60` the class vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two unconditional virtual ticks plus the selected release, controller play,
/// reset, timer and descriptor dispatch.
///
/// # Safety
/// `+0x604` must hold a vtable with callable `+0x1C`; `+0x544` one with `+0x24`;
/// `+0x60` one with `+0x2DC` and `+0xD4`; `+0x7A8` must be zero or a live actor.
///
/// # Confidence
/// high - both states, every call, the timer and the descriptor are literal.
pub unsafe fn fn_8009d0a0(this: usize) {
    vcall1(this + 0x604, 0x1C, (this + 0x604) as u32);
    vcall1(this + 0x60, 0x2DC, this as u32);

    let state = platform::read_u32(this + 0x360);
    if state == 1 {
        if platform::call1(A260_FN_80169020, (this + 0x644) as u32) != 0 {
            platform::call1(A260_FN_800A47B0, platform::read_u32(this + 0x7A8));
            vcall3(this + 0x544, 0x24, (this + 0x544) as u32, 0x5AF, 0);
            crate::game::stage::fn_8009bfe0(this, 0);

            platform::write_u16(this + 0x500, 30);
            platform::write_u32(this + 0x360, state.wrapping_add(1));
        }
    } else if state == 2 && platform::read_u16(this + 0x500) == 0 {
        vcall2(
            this + 0x60,
            0xD4,
            this as u32,
            A260_DESC_803579F4 as u32,
        );
    }
}

/// `dEnBoss_c` slot 240 (`0x80312B10`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D090`.
/// - Extent: `0x8009D090..0x8009D094` (4 bytes); twelve zero bytes follow up to
///   the slot-239 body at `0x8009D0A0`.
/// - Table: slot 240 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B10`,
///   offset `+0x3C0`).
/// - Evidence: `work/dol/main.elf` at `0x8009D090` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009d090() {}

/// `dEnBoss_c` slot 241 (`0x80312B14`): files `clown_damage_up` in mode `1`.
///
/// The body resolves `"clown_damage_up"` on the `+0x600` resource manager,
/// files the handle into `+0x644` with `+0x604` as owner and mode `1`, attaches
/// the element with scale `3.0`, advances it with weight `1.0`, runs the shared
/// six-field reset [`crate::game::stage::fn_8009ba50`], resets the `+0x148`
/// collision area, and dispatches class slot `+0x2E0`. It is the shared
/// clip-entry shape of slots 229/232/235 with a different name and filing mode.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D190`.
/// - Extent: `0x8009D190..0x8009D220` (144 bytes); the slot-243 stub starts
///   immediately at `0x8009D220` with no padding.
/// - Table: slot 241 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B14`,
///   offset `+0x3C4`).
/// - Evidence: `work/dol/main.elf` at `0x8009D190` (`lis r4,0x8031` /
///   `addi r4,r4,9984`, `bl 0x8023A0B0`, the `0x801651F0` filing with
///   `li r6,1`, the `0x80169F80` attach with `r2-0x6E18`,
///   `0x801680E0` with `r2-0x6E4C`, `bl 0x8009BA50`, `bl 0x8008C330` and the
///   `+0x2E0` `bcctr`).
/// - Observed names: `0x80312700` = `"clown_damage_up"`; the floats are
///   `0x8042C268` = `3.0` and `0x8042C234` = `1.0`.
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor; `+0x600` is the resource manager, `+0x604`
///   the model, `+0x644` the primary animation, `+0x148` the collision area and
///   `+0x60` the class vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One clip lookup, one keyed filing, one attach, one advance, one six-field
/// reset, one collision reset and one class virtual.
///
/// # Safety
/// The resource manager, model and `+0x644` animation must be live; `+0x148`
/// must be linked; `+0x60` must hold a vtable with a callable `+0x2E0` entry.
///
/// # Confidence
/// high - the name, the mode-`1` filing, both call shapes and every slot are
/// literal.
pub unsafe fn fn_8009d190(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = platform::call2(
        D256_FN_8023A0B0,
        (this + 0x600) as u32,
        A260_S_CLOWN_DAMAGE_UP as u32,
    );
    platform::call4(
        D256_FN_801651F0,
        (this + 0x644) as u32,
        (this + 0x604) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );
    call_f64_2(
        D256_FN_80169F80,
        platform::read_f32(D256_F32_THREE) as f64,
        (this + 0x604) as u32,
        (this + 0x644) as u32,
    );
    call_f64_1(
        D256_FN_801680E0,
        platform::read_f32(D256_F32_ONE) as f64,
        (this + 0x644) as u32,
    );

    crate::game::stage::fn_8009ba50(this);
    platform::call1(A260_FN_8008C330, (this + 0x148) as u32);
    vcall1(this + 0x60, 0x2E0, this as u32);
}

/// `dEnBoss_c` slot 242 (`0x80312B18`): clip-progress gate with controller id
/// `0x4ED`.
///
/// The body ticks the `+0x604` sub-object through `+0x1C`, then asks
/// `0x801690E0` whether the `+0x644` animation has passed `2.0`. When it has,
/// controller id `0x4ED` is played and
/// [`crate::game::stage::fn_8009bfe0`] runs with mode `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D230`.
/// - Extent: `0x8009D230..0x8009D2A8` (120 bytes); eight zero bytes follow up to
///   the slot-232 body at `0x8009D2B0`.
/// - Table: slot 242 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B18`,
///   offset `+0x3C8`).
/// - Evidence: `work/dol/main.elf` at `0x8009D230` (`lwz r12,+0x604` /
///   `+0x1C`, `lfs f1,r2-0x6E00` / `bl 0x801690E0`, `cmpi cr0,0,r3,0` /
///   `bc 12,2` past the tail, the `+0x544` `+0x24` dispatch with `li r4,1261`,
///   and `bl 0x8009BFE0` with `li r4,1`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x604` is the sub-object, `+0x644` the
///   animation, `+0x544` the controller and `+0x60` the class vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sub-object tick and, when the gate passes, one controller play and one
/// mode-`1` reset.
///
/// # Safety
/// `+0x604` must hold a callable `+0x1C` and `+0x544` a callable `+0x24`; the
/// `+0x644` animation must be live.
///
/// # Confidence
/// high - the threshold, the gate and both controller arguments are literal.
pub unsafe fn fn_8009d230(this: usize) {
    vcall1(this + 0x604, 0x1C, (this + 0x604) as u32);

    if call_f64_1(
        A260_FN_801690E0,
        platform::read_f32(A260_F32_TWO) as f64,
        (this + 0x644) as u32,
    ) != 0
    {
        vcall3(this + 0x544, 0x24, (this + 0x544) as u32, 0x4ED, 0);
        crate::game::stage::fn_8009bfe0(this, 1);
    }
}

/// `dEnBoss_c` slot 243 (`0x80312B1C`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D220`.
/// - Extent: `0x8009D220..0x8009D224` (4 bytes); twelve zero bytes follow up to
///   the slot-242 body at `0x8009D230`.
/// - Table: slot 243 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B1C`,
///   offset `+0x3CC`).
/// - Evidence: `work/dol/main.elf` at `0x8009D220` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009d220() {}

/// `dEnBoss_c` slot 245 (`0x80312B24`): three-state clown selector machine.
///
/// The body ticks the `+0x604` sub-object through `+0x1C`, records the
/// [`crate::game::stage::fn_8009bd10`] answer at `+0x348`, and then selects:
/// - `1`: the class slot `+0x40C` selector is sign-extended into
///   [`crate::game::stage::fn_8009b980`], the shared aim solver
///   [`crate::game::stage::fn_8009bad0`] runs, and when `0x801690E0` reports the
///   `+0x644` clip passed `84.0`, class slot `+0x414` fires, controller id
///   `0x5B0` is played, `+0x7B7 = 1`, `+0x7B0 = 0` and `+0x360` advances.
/// - `2`: once the `+0x644` clip finishes, `+0x500` is armed with `60` and
///   `+0x360` advances.
/// - `3`: when the `+0x500` timer is zero, the class slot `+0x3F4` object is
///   ticked through its own `+0x60` slot `+0x310`, then class slot `+0xD4`
///   receives the descriptor `0x803578F4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D600`.
/// - Extent: `0x8009D600..0x8009D76C` (364 bytes); four zero bytes follow up to
///   the body at `0x8009D770`.
/// - Table: slot 245 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B24`,
///   offset `+0x3D4`).
/// - Evidence: `work/dol/main.elf` at `0x8009D600` (`lwz r12,+0x604` /
///   `+0x1C`, `bl 0x8009BD10`, `stb r3,+0x348`, `lwz r0,+0x360` with the
///   `== 1`/`== 2`/`== 3` tests, the `+0x40C` `bcctr` / `extsh r4,r0` /
///   `bl 0x8009B980`, `bl 0x8009BAD0`, `lfs r2-0x6DFC` / `bl 0x801690E0`, the
///   `+0x414` `bcctr`, the `+0x544` `+0x24` dispatch with `li r4,1456`,
///   `stb 1,+0x7B7`, `li r0,60` / `sth +0x500`, the `+0x3F4` `bcctr`, the
///   returned object's `+0x60` / `+0x310` `bcctr`, and the `+0xD4` dispatch with
///   `lis r4,0x8035` / `addi r4,r4,30964`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x604` is the sub-object, `+0x644` the
///   animation, `+0x544` the controller, `+0x348`/`+0x7B0`/`+0x7B7` the motion
///   flags and `+0x60` the class vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two unconditional virtual ticks plus the selected selector, aim, controller,
/// timer, sub-object and descriptor work.
///
/// # Safety
/// `+0x604` must hold a callable `+0x1C`; `+0x544` a callable `+0x24`; `+0x60`
/// one with callable `+0x3F4`, `+0x40C`, `+0x414` and `+0xD4` entries; the
/// object returned by `+0x3F4` must have a class vtable with a callable `+0x310`.
///
/// # Confidence
/// high - all three states, every call, the two literals and the descriptor are
/// literal.
pub unsafe fn fn_8009d600(this: usize) {
    vcall1(this + 0x604, 0x1C, (this + 0x604) as u32);
    platform::write_u8(this + 0x348, platform::in_frame(0x8009_BD10u32, || crate::game::stage::fn_8009bd10(this)) as u8);

    let state = platform::read_u32(this + 0x360);
    if state == 1 {
        let selector = vcall1(this + 0x60, 0x40C, this as u32);
        platform::in_frame(0x8009_B980u32, || crate::game::stage::fn_8009b980(this, (selector as u16 as i16 as i32) as u32));
        platform::in_frame(0x8009_BAD0u32, || crate::game::stage::fn_8009bad0(this));

        if call_f64_1(
            A260_FN_801690E0,
            platform::read_f32(A260_F32_84) as f64,
            (this + 0x644) as u32,
        ) != 0
        {
            vcall1(this + 0x60, 0x414, this as u32);
            vcall3(this + 0x544, 0x24, (this + 0x544) as u32, 0x5B0, 0);
            platform::write_u8(this + 0x7B7, 1);
            platform::write_u32(this + 0x7B0, 0);
            platform::write_u32(this + 0x360, state.wrapping_add(1));
        }
    } else if state == 2 {
        if platform::call1(A260_FN_80169020, (this + 0x644) as u32) != 0 {
            platform::write_u16(this + 0x500, 60);
            platform::write_u32(this + 0x360, state.wrapping_add(1));
        }
    } else if state == 3 && platform::read_u16(this + 0x500) == 0 {
        let object = vcall1(this + 0x60, 0x3F4, this as u32);
        vcall1(object as usize + 0x60, 0x310, object);
        vcall2(
            this + 0x60,
            0xD4,
            this as u32,
            A260_DESC_803578F4 as u32,
        );
    }
}

/// `dEnBoss_c` slot 246 (`0x80312B28`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D5F0`.
/// - Extent: `0x8009D5F0..0x8009D5F4` (4 bytes); twelve zero bytes follow up to
///   the slot-245 body at `0x8009D600`.
/// - Table: slot 246 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B28`,
///   offset `+0x3D8`).
/// - Evidence: `work/dol/main.elf` at `0x8009D5F0` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009d5f0() {}

/// `dEnBoss_c` slot 248 (`0x80312B30`): bare selector step.
///
/// The body ticks the `+0x604` sub-object through `+0x1C`, takes the class slot
/// `+0x40C` answer, sign-extends its low halfword and hands it to
/// [`crate::game::stage::fn_8009b980`]. It is slot 230 without the aim solve and
/// without the state word, and the prefix of slot 245's state `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D4E0`.
/// - Extent: `0x8009D4E0..0x8009D540` (96 bytes); the body at `0x8009D540` starts
///   immediately with no padding.
/// - Table: slot 248 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B30`,
///   offset `+0x3E0`).
/// - Evidence: `work/dol/main.elf` at `0x8009D4E0` (`lwz r12,+0x604` /
///   `+0x1C`, `lwz r12,+0x60` / `+0x40C`, `extsh r4,r0`, `bl 0x8009B980`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x604` is the sub-object and `+0x60` the
///   class vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sub-object virtual and one angle update through `0x8009B980`.
///
/// # Safety
/// `+0x604` must hold a callable `+0x1C` and `+0x60` one with a callable `+0x40C`.
///
/// # Confidence
/// high - the two calls and the sign extension are literal.
pub unsafe fn fn_8009d4e0(this: usize) {
    vcall1(this + 0x604, 0x1C, (this + 0x604) as u32);

    let selector = vcall1(this + 0x60, 0x40C, this as u32);
    platform::in_frame(0x8009_B980u32, || crate::game::stage::fn_8009b980(this, (selector as u16 as i16 as i32) as u32));
}

/// `dEnBoss_c` slot 249 (`0x80312B34`): empty vtable stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D4D0`.
/// - Extent: `0x8009D4D0..0x8009D4D4` (4 bytes); twelve zero bytes follow up to
///   the slot-248 body at `0x8009D4E0`.
/// - Table: slot 249 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B34`,
///   offset `+0x3E4`).
/// - Evidence: `work/dol/main.elf` at `0x8009D4D0` (`bclr 20,0`).
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one return instruction.
pub unsafe fn fn_8009d4d0() {}

/// `dEnBoss_c` slot 250 (`0x80312B38`): partner getter for `+0x7A8`.
///
/// The body is `lwz r3,+0x7A8` / `blr`. It is byte-identical to the slot-251
/// getter [`fn_8009c160`] at a different address, and returns the partner actor
/// slots 239 and 245 release or drive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009DD10`.
/// - Extent: `0x8009DD10..0x8009DD18` (8 bytes); eight zero bytes follow up to
///   `0x8009DD20`.
/// - Table: slot 250 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B38`,
///   offset `+0x3E8`).
/// - Evidence: `work/dol/main.elf` at `0x8009DD10` (`lwz r3,0x7A8(r3)` /
///   `blr`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor.
///
/// # Returns
/// The word at `this + 0x7A8` (the partner actor pointer).
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x7A8` must be mapped and readable.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn fn_8009dd10(this: usize) -> u32 {
    platform::read_u32(this + 0x7A8)
}

/// `dEnBoss_c` slot 251 (`0x80312B3C`): partner getter for `+0x7A8`.
///
/// The body is `lwz r3,+0x7A8` / `blr`, byte-identical to the slot-250 getter
/// [`fn_8009dd10`]. Wave 259 lane D already described it as "the untabled
/// slot-251 getter" while closing slot 189; this is its body.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009C160`.
/// - Extent: `0x8009C160..0x8009C168` (8 bytes); eight zero bytes follow up to
///   the slot-190 body at `0x8009C170`.
/// - Table: slot 251 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B3C`,
///   offset `+0x3EC`).
/// - Evidence: `work/dol/main.elf` at `0x8009C160` (`lwz r3,0x7A8(r3)` /
///   `blr`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor.
///
/// # Returns
/// The word at `this + 0x7A8` (the partner actor pointer).
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x7A8` must be mapped and readable.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn fn_8009c160(this: usize) -> u32 {
    platform::read_u32(this + 0x7A8)
}

/// `dEnBoss_c` slot 252 (`0x80312B40`): rebuilds and commits the `+0x7C`
/// matrix.
///
/// The body:
/// 1. seeds `+0x7C` from the `+0xAC..+0xB4` position;
/// 2. writes the `+0x102` halfword as the yaw, concatenates a `(0, 16, 0)`
///    offset, then the `+0x100` halfword as the pitch, concatenates a
///    `(0, -16, 0)` offset, and finally the `+0x104` halfword as the roll;
/// 3. commits `+0x7C` to the `+0x604` holder, copies the `+0xDC` scale vector
///    and commits the holder transform;
/// 4. when [`crate::game::stage::fn_8009bce0`] answers non-zero, commits a
///    `(+0x788, +0x78C, -6488.0)` matrix to the `+0x6C0` holder with a
///    `(1, 1, 1)` scale;
/// 5. finishes with [`crate::game::stage::fn_8009beb0`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B5A0`.
/// - Extent: `0x8009B5A0..0x8009B6E4` (324 bytes); twelve zero bytes follow up to
///   `0x8009B6F0`.
/// - Table: slot 252 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B40`,
///   offset `+0x3F0`).
/// - Evidence: `work/dol/main.elf` at `0x8009B5A0` (`lfs f1..f3,+0xAC..+0xB4` /
///   `addi r3,r3,0x7C` / `bl 0x801C0BD0`, `lhz +0x102` / `bl 0x8016EDD0`,
///   `bl 0x801C0BD0` with `r2-0x6E44` and `r2-0x6E48` / `bl 0x801C0540`,
///   `lhz +0x100` / `bl 0x8016ECB0`, the same pair with `r2-0x6E40`, `lhz
///   +0x104` / `bl 0x8016EEF0`, `bl 0x8016A170`/`0x8016A150`/`0x8016A1A0` on
///   `+0x604`, `bl 0x8009BCE0`, the `+0x788`/`+0x78C`/`r2-0x6E3C` matrix with
///   `bl 0x801C0BD0` and the `+0x6C0` commits, then `bl 0x8009BEB0`).
/// - Observed floats: `0x8042C23C` = `16.0`, `0x8042C240` = `-16.0`,
///   `0x8042C244` = `-6488.0`, `0x8042C234` = `1.0` and `0x8042C238` = `0.0`.
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x7C` is the matrix, `+0xAC..+0xB4` the
///   position, `+0x100..+0x104` the three angles, `+0xDC` the scale vector,
///   `+0x604`/`+0x6C0` the two holders and `+0x788`/`+0x78C` the second
///   matrix's x/y.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three angle writes, two concatenations, six holder calls, one conditional
/// matrix commit and one tail helper.
///
/// # Safety
/// The `+0x7C` matrix, both holders and the animation blocks they own must be
/// live; `+0x100..+0x104` must be readable.
///
/// # Confidence
/// high - every call, offset and constant is literal. The yaw/pitch/roll split
/// of the three `u16` fields follows the paired `0x8016EDD0` / `0x8016ECB0` /
/// `0x8016EEF0` calls and is `// inferred:` beyond the observed slot order.
pub unsafe fn fn_8009b5a0(this: usize) {
    call_fff_u(
        A260_FN_801C0BD0,
        platform::read_f32(this + 0xAC) as f64,
        platform::read_f32(this + 0xB0) as f64,
        platform::read_f32(this + 0xB4) as f64,
        (this + 0x7C) as u32,
    );

    let mut yaw = crate::platform::GuestLocal::new( [0u16; 2]);
    yaw[0] = platform::read_u16(this + 0x102);
    platform::call2(
        A260_FN_8016EDD0,
        (this + 0x7C) as u32,
        yaw.as_mut_ptr() as u32,
    );

    let mut offset = crate::platform::GuestLocal::new( [0u32; 12]);
    call_fff_u(
        A260_FN_801C0BD0,
        platform::read_f32(D256_F32_ZERO) as f64,
        platform::read_f32(A260_F32_16) as f64,
        platform::read_f32(D256_F32_ZERO) as f64,
        offset.as_mut_ptr() as u32,
    );
    platform::call3(
        A260_FN_801C0540,
        (this + 0x7C) as u32,
        offset.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    let mut pitch = crate::platform::GuestLocal::new( [0u16; 2]);
    pitch[0] = platform::read_u16(this + 0x100);
    platform::call2(
        A260_FN_8016ECB0,
        (this + 0x7C) as u32,
        pitch.as_mut_ptr() as u32,
    );

    let mut offset2 = crate::platform::GuestLocal::new( [0u32; 12]);
    call_fff_u(
        A260_FN_801C0BD0,
        platform::read_f32(D256_F32_ZERO) as f64,
        platform::read_f32(A260_F32_NEG_16) as f64,
        platform::read_f32(D256_F32_ZERO) as f64,
        offset2.as_mut_ptr() as u32,
    );
    platform::call3(
        A260_FN_801C0540,
        (this + 0x7C) as u32,
        offset2.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    let mut roll = crate::platform::GuestLocal::new( [0u16; 2]);
    roll[0] = platform::read_u16(this + 0x104);
    platform::call2(
        A260_FN_8016EEF0,
        (this + 0x7C) as u32,
        roll.as_mut_ptr() as u32,
    );

    platform::call2(A260_FN_8016A170, (this + 0x604) as u32, (this + 0x7C) as u32);
    platform::call2(A260_FN_8016A150, (this + 0x604) as u32, (this + 0xDC) as u32);
    platform::call2(A260_FN_8016A1A0, (this + 0x604) as u32, 0);

    if crate::game::stage::fn_8009bce0(this) != 0 {
        let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
        call_fff_u(
            A260_FN_801C0BD0,
            platform::read_f32(this + 0x788) as f64,
            platform::read_f32(this + 0x78C) as f64,
            platform::read_f32(A260_F32_NEG_6488) as f64,
            matrix.as_mut_ptr() as u32,
        );
        platform::call2(A260_FN_8016A170, (this + 0x6C0) as u32, matrix.as_mut_ptr() as u32);

        let scale = crate::platform::GuestLocal::new( [1.0f32; 3]);
        platform::call2(A260_FN_8016A150, (this + 0x6C0) as u32, scale.as_ptr() as u32);
    }

    crate::game::stage::fn_8009beb0(this);
}

// ---------------------------------------------------------------------------
// `dEnBoss_c` vtable `0x80312750` (wave 260, lane B, tag `_B260`)
// ---------------------------------------------------------------------------
//
// Wave 260 lane A translated slots 237..252; this batch takes the other twelve
// uncovered words, the table tail 253..264, and closes `0x80312750` at
// **265 of 265**. All twelve are untabled `main.dol` bodies in
// `0x8009B850..0x8009DCF8`: none has a `functions.tsv` row or a Ghidra export,
// so every evidence block cites raw words in `work/dol/main.elf`
// (`work/wave260/b/disasm.txt`).
//
// Three targets are wave-226 corpus entries (`0x8009B850`, `0x8009B8E0`,
// `0x8009B9E0`); the other nine start with a plain `bclr`, `li`, `lfs` or `lwz`
// and were never detected as prologue-bearing starts.
//
// The batch is mostly the class's default answers: constants `8192`, `2048`,
// `0`, `30`, `6`, `1.0f`, the `1.4f`/`0.7f` triple reset and two empty bodies.
// The four substantial entries are the attachment-offset probe (253), the
// state/clip range gate (254), the facing-scaled `+0x404` answer (256) and the
// global switch-target arm (264). None of the twelve has a direct `b`/`bl`/`bc`
// caller in any loadable image; in `main.dol` each word occurs exactly once, in
// `0x80312750` itself. The REL derived boss vtables repeat 253, 254 and 264
// four more times (`d_basesNP.elf` `0x807F6DFC/6E00/6E28`, `d_en_bossNP.elf`
// `0x80C63EA0/A4/CC`, `0x80C645A8/AC/D4` and `0x80C64E54/58/80`)
// (`work/wave260/b/refs.txt`).
//
// Reused data: [`D256_F32_ONE`] is the `1.0f` at `0x8042C234` that slot 260
// loads, and the `+0x348` face table `0x8042C1A0` is the one wave-259 lane F
// confirmed for `game::bases` (`fn_806be160`, `fn_807216e0`).

/// `0x802F04DC` (`0x802F04C0 + 0x1C`) - `f32 72.0`, the lower clip bound of
/// slot 254.
pub(crate) const B260_F32_72: usize = 0x802F_04DC;

/// `0x8042C248` (`r2 - 0x6E38`) - `f32 83.0`, the upper clip bound of slot 254.
pub(crate) const B260_F32_83: usize = 0x8042_C248;

/// `0x8042C278` (`r2 - 0x6E08`) - `f32 1.4`, stored at `+0` and `+8` by the
/// slot-261 triple reset.
pub(crate) const B260_F32_ONE_POINT_FOUR: usize = 0x8042_C278;

/// `0x8042C27C` (`r2 - 0x6E04`) - `f32 0.7`, stored at `+4` by the slot-261
/// triple reset.
pub(crate) const B260_F32_ZERO_POINT_SEVEN: usize = 0x8042_C27C;

/// `0x80429D40` (`r13 - 0x5940`) - the global switch block whose `+0x18` word
/// slot 264 arms. The same block feeds the castle-boss target writes in
/// `game::bases` (`fn_8066bea0`, `fn_806b07e0`).
pub(crate) const B260_G_SWITCH_BLOCK: usize = 0x8042_9D40;

/// `0x80357A34` - the runtime-initialised `.bss` state instance that slot 254
/// compares the `+0x394` state interface against. It has no file image; the
/// object is built before the first boss tick.
pub(crate) const B260_G_STATE_INSTANCE: usize = 0x8035_7A34;

/// `0x8042C1A0` - the sixteen signed per-face bytes indexed by the actor's
/// `+0x348` byte. Slot 256 multiplies the virtual `+0x404` answer by one entry.
pub(crate) const B260_TABLE_FACE: usize = 0x8042_C1A0;

/// `0x80168080(element)` - animation clip query. The translated wrapper
/// [`crate::resource::registry::fn_80168080`] drops the `f1` result, so slot 254
/// calls the raw address through [`call_f32_1`].
pub(crate) const B260_FN_80168080: usize = 0x8016_8080;

/// `dEnBoss_c` slot 253 (`0x80312B44`, `+0x3F4`): writes the attachment offset
/// of the `+0x604` model into the effect-argument block at `+0x164`/`+0x168`.
///
/// The body asks [`crate::resource::registry::fn_80168180`] to build the
/// 0x30-byte transform of the `+0x604` model for attachment key `11`, extracts
/// the three-float translation with
/// [`crate::resource::registry::fn_8016f130`], and subtracts the actor position
/// `+0xAC`/`+0xB0`/`+0xB4`:
/// - `+0x164 = translation.x - +0xAC`;
/// - `+0x168 = translation.y - +0xB0`;
/// - the `z` difference is computed into the scratch frame at `r1+0x10` and
///   `r1+0x1C` but never read back, so it has no stored effect.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B850`.
/// - Extent: `0x8009B850..0x8009B8D8` (136 bytes); eight zero bytes follow up to
///   slot 254 at `0x8009B8E0`.
/// - Table: slot 253 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B44`,
///   offset `+0x3F4`).
/// - Evidence: `work/dol/main.elf` at `0x8009B850` (`li r4,11`,
///   `addi r5,r1,48`, `bl 0x80168180`, `addi r3,r1,48` / `addi r4,r1,32` /
///   `bl 0x8016F130`, the `lfs` of `+0x28`/`+0x24`/`+0x20` and
///   `+0xB4`/`+0xB0`/`+0xAC`, the three `fsubs`, the `stfs +0x168` /
///   `stfs +0x164` pair and the dead `stfs` stores at `r1+0x08..0x1C`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x604` is the model, `+0xAC..+0xB4` the
///   position triple and `+0x164..+0x16C` the effect-argument block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One transform build, one translation extract and two effect-argument stores.
///
/// # Safety
/// `+0x604` must hold a model whose `+0x04` cast object is live; the 0x30-byte
/// stack transform and the 12-byte translation buffer are local.
///
/// # Confidence
/// high - the call order, buffer offsets and two stores are literal. The role of
/// key `11` as an attachment index is `// inferred:` from the transform/extract
/// pair; the `+0x16C` word is not written.
pub unsafe fn fn_8009b850(this: usize) {
    let mut transform = crate::platform::GuestLocal::new( [0u32; 12]); // 0x30-byte matrix at r1+0x30
    let mut translation = crate::platform::GuestLocal::new( [0f32; 3]); // r1+0x20
    let _ = platform::in_frame(0x8016_8180u32, || crate::resource::registry::fn_80168180(
        this + 0x604,
        11,
        transform.as_mut_ptr() as u32,
    ));
    crate::resource::registry::fn_8016f130(
        transform.as_mut_ptr() as usize,
        translation.as_mut_ptr() as usize,
    );

    platform::write_f32(
        this + 0x164,
        translation[0] - platform::read_f32(this + 0xAC),
    );
    platform::write_f32(
        this + 0x168,
        translation[1] - platform::read_f32(this + 0xB0),
    );
    // observed: the z difference is computed into the scratch frame at
    // r1+0x10/r1+0x1C and never read.
    let _z = translation[2] - platform::read_f32(this + 0xB4);
}

/// `dEnBoss_c` slot 254 (`0x80312B48`, `+0x3F8`): state-clip range gate.
///
/// The body asks the state interface at `+0x394` for its handler (`+0x28`),
/// compares that handler's `+0x14` slot against the runtime state instance
/// `0x80357A34`, and then samples the `+0x644` animation clip twice:
/// - handler mismatch, or a clip value `<= 72.0`, or a clip value `>= 83.0`
///   returns `-0x1000` (`0xFFFFF000`);
/// - a clip value strictly between `72.0` and `83.0` returns `-0x3000`
///   (`0xFFFFD000`).
///
/// The two `fcmpo`/`bc 4,0` pairs are the `>=` senses (`bge`), so both bounds
/// are exclusive. The same `+0x394` handler/`+0x14` shape appears in
/// `game::bases::fn_8066bea0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B8E0`.
/// - Extent: `0x8009B8E0..0x8009B978` (152 bytes); eight zero bytes follow up to
///   `0x8009B980` ([`crate::game::stage::fn_8009b980`]).
/// - Table: slot 254 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B48`,
///   offset `+0x3F8`).
/// - Evidence: `work/dol/main.elf` at `0x8009B8E0` (`lwz r12,+0x394` /
///   `+0x28` with `addi r3,r3,916`, `lwz r12,r3` / `+0x14` with
///   `lis r4,0x8035` / `addi r4,31284`, `cmpi r3,0` / `bc 12,2`,
///   two `bl 0x80168080` calls, `lfs` of `0x802F04DC` (72.0) and `r2-0x6E38`
///   (83.0), the `fcmpo`/`bc 4,0` pairs and the `li r3,-4096` / `li r3,-12288`
///   answers).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x394` is the state interface, `+0x644`
///   the animation clip.
///
/// # Returns
/// `-0x1000` outside the open clip interval, `-0x3000` inside it.
///
/// # Side effects
/// Three virtual calls (two handler queries, two clip samples).
///
/// # Safety
/// `+0x394` must hold a live interface whose `+0x28` handler has a callable
/// `+0x14`; `+0x644` must be a live clip.
///
/// # Confidence
/// high - every load, comparison, bound and answer is literal. What `-0x1000`
/// and `-0x3000` mean to the caller is `// unknown:`; they are returned as the
/// shipped constants.
pub unsafe fn fn_8009b8e0(this: usize) -> i32 {
    let handler = vcall1(this + 0x394, 0x28, (this + 0x394) as u32) as usize;
    let matched = vcall2(
        handler,
        0x14,
        handler as u32,
        B260_G_STATE_INSTANCE as u32,
    );
    if matched == 0 {
        return -0x1000;
    }

    let clip = call_f32_1(B260_FN_80168080, (this + 0x644) as u32);
    if platform::read_f32(B260_F32_72) >= clip {
        return -0x1000;
    }

    let clip = call_f32_1(B260_FN_80168080, (this + 0x644) as u32);
    if clip >= platform::read_f32(B260_F32_83) {
        return -0x1000;
    }

    -0x3000
}

/// `dEnBoss_c` slot 255 (`0x80312B4C`, `+0x3FC`): unsigned answer `8192`
/// (`0x2000`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009BA40`.
/// - Extent: `0x8009BA40..0x8009BA48` (8 bytes); eight zero bytes follow up to
///   `0x8009BA50` ([`crate::game::stage::fn_8009ba50`]).
/// - Table: slot 255 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B4C`,
///   offset `+0x3FC`).
/// - Evidence: `work/dol/main.elf` at `0x8009BA40` (`li r3,8192`, `bclr 20,0`).
///
/// # Returns
/// `8192`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn fn_8009ba40() -> u32 {
    8192
}

/// `dEnBoss_c` slot 256 (`0x80312B50`, `+0x400`): facing-scaled `+0x404`
/// answer.
///
/// The body dispatches slot `+0x404` of the `+0x60` vtable with the actor as the
/// receiver, indexes the signed byte table `0x8042C1A0` with the actor's
/// `+0x348` byte, multiplies the two and truncates the product to a signed
/// 16-bit answer. `game::bases::fn_806be160` and `fn_807216e0` are the same
/// shape over other virtual slots.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009B9E0`.
/// - Extent: `0x8009B9E0..0x8009BA34` (84 bytes); twelve zero bytes follow up to
///   slot 255 at `0x8009BA40`.
/// - Table: slot 256 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B50`,
///   offset `+0x400`).
/// - Evidence: `work/dol/main.elf` at `0x8009B9E0` (`lwz r12,r3+0x60` /
///   `+0x404` with `bcctr`, `lbz r0,+0x348`, `lis r4,0x8043` / `addi r4,-15968`
///   (0x8042C1A0), `lbzx`, `extsb`, `mullw` and `extsh r3,r0`).
///
/// # Arguments
/// - `this`: the `dEnBoss_c` actor. `+0x60` is the vtable, `+0x348` the face
///   byte.
///
/// # Returns
/// `(i8) table[+0x348] * (i32) vcall(+0x404)`, truncated to `i16` and widened.
///
/// # Side effects
/// One virtual call; no memory is written.
///
/// # Safety
/// `+0x60` must hold a vtable with a callable `+0x404`; `+0x348` must be inside
/// the sixteen-entry table.
///
/// # Confidence
/// high - the dispatch, table base, sign extension and truncation are literal.
pub unsafe fn fn_8009b9e0(this: usize) -> i32 {
    let value = vcall1(this + 0x60, 0x404, this as u32) as i32;
    let face = platform::read_u8(this + 0x348) as usize;
    let scale = platform::read_u8(B260_TABLE_FACE + face) as i8 as i32;
    scale.wrapping_mul(value) as i16 as i32
}

/// `dEnBoss_c` slot 257 (`0x80312B54`, `+0x404`): unsigned answer `2048`
/// (`0x800`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CBE0`.
/// - Extent: `0x8009CBE0..0x8009CBE8` (8 bytes); eight zero bytes follow up to
///   the wave-259 slot-226 stub at `0x8009CBF0`.
/// - Table: slot 257 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B54`,
///   offset `+0x404`).
/// - Evidence: `work/dol/main.elf` at `0x8009CBE0` (`li r3,2048`, `bclr 20,0`).
///
/// # Returns
/// `2048`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn fn_8009cbe0() -> u32 {
    2048
}

/// `dEnBoss_c` slot 258 (`0x80312B58`, `+0x408`): unsigned answer `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009DCF0`.
/// - Extent: `0x8009DCF0..0x8009DCF8` (8 bytes); eight zero bytes follow up to
///   the untabled `li r3,0` stub at `0x8009DD00`.
/// - Table: slot 258 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B58`,
///   offset `+0x408`).
/// - Evidence: `work/dol/main.elf` at `0x8009DCF0` (`li r3,0`, `bclr 20,0`).
///
/// # Returns
/// `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn fn_8009dcf0() -> u32 {
    0
}

/// `dEnBoss_c` slot 259 (`0x80312B5C`, `+0x40C`): empty vtable body.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009D770`.
/// - Extent: `0x8009D770..0x8009D774` (4 bytes); twelve zero bytes follow up to
///   the wave-259 slot-229 body at `0x8009D780`.
/// - Table: slot 259 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B5C`,
///   offset `+0x40C`).
/// - Evidence: `work/dol/main.elf` at `0x8009D770` (`bclr 20,0`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the body is one `bclr` word.
pub unsafe fn fn_8009d770() {}

/// `dEnBoss_c` slot 260 (`0x80312B60`, `+0x410`): `f32 1.0` answer.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CEB0`.
/// - Extent: `0x8009CEB0..0x8009CEB8` (8 bytes); eight zero bytes follow up to
///   the wave-260 lane A slot-237 thunk at `0x8009CEC0`.
/// - Table: slot 260 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B60`,
///   offset `+0x410`).
/// - Evidence: `work/dol/main.elf` at `0x8009CEB0` (`lfs f1,r2-0x6E4C`
///   (0x8042C234 = 1.0), `bclr 20,0`).
///
/// # Returns
/// `1.0f`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the literal address is the shared `1.0f` already named
/// [`D256_F32_ONE`].
pub unsafe fn fn_8009ceb0() -> f32 {
    platform::read_f32(D256_F32_ONE)
}

/// `dEnBoss_c` slot 261 (`0x80312B64`, `+0x414`): resets the receiver's first
/// three floats to `1.4f`, `0.7f`, `1.4f`.
///
/// All six dispatch sites pass the actor itself in `r3`
/// (`0x8004CE20`, `0x800517A4`, `0x8009D69C`, `0x8013C8EC`, `0x80140270`,
/// `0x8014BDF4`), so on this class the three stores land in the actor's own
/// `+0`/`+4`/`+8` words.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CE70`.
/// - Extent: `0x8009CE70..0x8009CE88` (24 bytes); eight zero bytes follow up to
///   slot 262 at `0x8009CE90`.
/// - Table: slot 261 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B64`,
///   offset `+0x414`).
/// - Evidence: `work/dol/main.elf` at `0x8009CE70` (`lfs f1,r2-0x6E08`
///   (1.4), `lfs f0,r2-0x6E04` (0.7), `stfs f1,+0`, `stfs f0,+4`,
///   `stfs f1,+8`, `bclr 20,0`).
///
/// # Arguments
/// - `this`: the receiver that receives the three floats.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three `f32` values at `+0`, `+4` and `+8`.
///
/// # Safety
/// `this..this+0x0C` must be writable.
///
/// # Confidence
/// high - the two literals and three stores are literal. The meaning of the
/// triple is `// unknown:`; no other body in `0x80090000..0x800A0000` reads those
/// three words as floats.
pub unsafe fn fn_8009ce70(this: usize) {
    let first = platform::read_f32(B260_F32_ONE_POINT_FOUR);
    let second = platform::read_f32(B260_F32_ZERO_POINT_SEVEN);
    platform::write_f32(this, first);
    platform::write_f32(this + 4, second);
    platform::write_f32(this + 8, first);
}

/// `dEnBoss_c` slot 262 (`0x80312B68`, `+0x418`): unsigned answer `30`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CE90`.
/// - Extent: `0x8009CE90..0x8009CE98` (8 bytes); eight zero bytes follow up to
///   slot 263 at `0x8009CEA0`.
/// - Table: slot 262 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B68`,
///   offset `+0x418`).
/// - Evidence: `work/dol/main.elf` at `0x8009CE90` (`li r3,30`, `bclr 20,0`).
///
/// # Returns
/// `30`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn fn_8009ce90() -> u32 {
    30
}

/// `dEnBoss_c` slot 263 (`0x80312B6C`, `+0x41C`): unsigned answer `6`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009CEA0`.
/// - Extent: `0x8009CEA0..0x8009CEA8` (8 bytes); eight zero bytes follow up to
///   slot 260 at `0x8009CEB0`.
/// - Table: slot 263 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B6C`,
///   offset `+0x41C`).
/// - Evidence: `work/dol/main.elf` at `0x8009CEA0` (`li r3,6`, `bclr 20,0`).
///
/// # Returns
/// `6`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn fn_8009cea0() -> u32 {
    6
}

/// `dEnBoss_c` slot 264 (`0x80312B70`, `+0x420`): arms the global switch
/// target.
///
/// The body loads the switch block `0x80429D40`, takes its `+0x18` object,
/// returns when that word is null, and otherwise writes `1` to the object's
/// `+0x3D4`. `game::bases::fn_8066bea0` reaches the same `+0x18` object for its
/// `+0x454`/`+0x458` pair.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8009BEC0`.
/// - Extent: `0x8009BEC0..0x8009BEDC` (28 bytes); four zero bytes follow up to
///   the untabled body at `0x8009BEE0`.
/// - Table: slot 264 of the `0x80312750` `dEnBoss_c` vtable (word `0x80312B70`,
///   offset `+0x420`), the last word of the array.
/// - Evidence: `work/dol/main.elf` at `0x8009BEC0` (`lwz r3,r13-0x5940`,
///   `lwz r3,r3+0x18`, `cmpi r3,0`, `bclr 12,2`, `li r0,1`,
///   `stw r0,r3+0x3D4`, `bclr 20,0`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the `+0x18` object exists, sets its `+0x3D4` word to `1`.
///
/// # Safety
/// The switch block and its `+0x18` object must be live; `+0x3D4` writable.
///
/// # Confidence
/// high - the two loads, the null gate and the store are literal.
pub unsafe fn fn_8009bec0() {
    let block = platform::read_u32(B260_G_SWITCH_BLOCK) as usize;
    let target = platform::read_u32(block + 0x18) as usize;
    if target == 0 {
        return;
    }
    platform::write_u32(target + 0x3D4, 1);
}

// ---------------------------------------------------------------------------
// Wave 284, lane E - 0x80161120: radians -> 16-bit angle
// ---------------------------------------------------------------------------

/// `0x8042DC08` (`r2 - 0x5478`): the `double` `2*pi` loaded into `f2` before
/// `0x802E8614` (`fmod`).
///
/// observed: `C842AB88 lfd f2,-0x5478(r2)`; the image word pair is
/// `0x401921FB60000000` = `6.2831854820251465`, i.e. `2*pi` rounded through
/// `f32`.
pub(crate) const W284_D_TAU_5478: f64 = f64::from_bits(0x4019_21FB_6000_0000);

/// `0x8042DC10` (`r2 - 0x5470`): the `f32` scale `32768 / pi`
/// (`10430.3779296875`) multiplied into the reduced angle.
pub(crate) const W284_F32_RAD_TO_S16_5470: usize = 0x8042_DC10;

/// Reduces a `double` angle modulo `2*pi` and converts it to the 16-bit angle
/// unit used by the heading helpers.
///
/// In plain English: `fmod(angle, 2*pi)` as a `f64`, narrowed to `f32`,
/// multiplied by `32768 / pi`, converted to an integer with `fctiwz` (round
/// toward zero) and truncated to `i16` with `extsh`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80161120`.
/// - Extent: `0x80161120..0x8016117C` (92 bytes, 23 words), ending at the
///   `blr` at `0x80161178`; one zero word at `0x8016117C` precedes the
///   `0x80161180` reciprocal-table helper.
/// - Reach: no `b`/`bl` and no data word in the main image; `d_en_bossNP`
///   calls it from `0x80C238A8`. It is the single-argument counterpart of the
///   `(f64, f64) -> i16` heading helper `0x801611C0`.
/// - Observed: `9421FFF0 stwu r1,-0x10(r1)`; `mflr r0`;
///   `C842AB88 lfd f2,-0x5478(r2)` (`2*pi`); `stw r0,0x14(r1)`;
///   `bl 0x802E8614` (`fmod`); `FC200818 frsp f1,f1`;
///   `C002AB90 lfs f0,-0x5470(r2)`; `EC010032 fmuls f0,f1,f0`;
///   `FC00001E fctiwz f0,f0`; `stfd f0,8(r1)`; `lwz r3,0xC(r1)`;
///   `cmpi cr0,r3,-32768`; `4080000C bc 4,0` (`bf cr0.lt` = `r3 >= -32768`,
///   skip the first addis); `addis r3,r3,1`; `b`; `cmpi cr0,r3,32767`;
///   `40810008 bc 4,1` (`bf cr0.gt` = `r3 <= 32767`, skip the second addis);
///   `addis r3,r3,0xFFFF`; `extsh r3,r3`; epilogue.
/// - Decoder note: `EC010032` has A-form `XO = 25` = **`fmuls`**, and the
///   operand order is `fmuls fD,fA,fC`: `FRT = 0` (`f0`), `FRA = 1` (`f1`),
///   `FRC = 0` (`f0`), so the word is `fmuls f0,f1,f0` = `reduced * scale`;
///   it is **not** `f0 * f0`. `FC00001E` is `fctiwz f0,f0` (`XO = 15`), and
///   `FC200818` is `frsp f1,f1` (`XO = 12`).
/// - Decoder note: the two `addis` arms are dead with respect to the final
///   `extsh`: they add `0x00010000` / `0xFFFF0000`, neither of which touches
///   the low 16 bits that `extsh` sign-extends. The shipped body therefore
///   reduces to `(i16)(i32)(reduced * 32768/pi)`, and the branch scaffolding is
///   documented but not reproduced as code.
/// - Evidence: `work/wave284/e_dis.txt`, `work/wave284/e_refs.txt`.
///
/// # Arguments
/// - `angle`: angle in radians (`f64` in `f1`).
///
/// # Returns
/// The angle in the 16-bit circle unit (`i16` in `r3`).
///
/// # Side effects
/// None; both the `fmod` kernel and the arithmetic are pure. A `NaN`/infinite
/// result makes `fctiwz` write `0x80000000`, which the truncation turns into
/// `0`.
///
/// # Safety
/// Both SDA2 constants (`0x8042DC08`, `0x8042DC10`) must be readable; no
/// caller-supplied pointer is dereferenced.
///
/// # Confidence
/// high - the `fmod` thunk, the constant loads, the `fmuls` operand order, the
/// `fctiwz`/`extsh` pair and the dead `addis` arms are all literal.
pub unsafe fn fn_80161120(angle: f64) -> i16 {
    // observed: `bl 0x802E8614` is the `b 0x802E4E5C` fmod thunk; `f2` = 2*pi.
    let reduced = crate::engine::main_loop::fn_802e8614(angle, W284_D_TAU_5478) as f32;
    let scaled = reduced * platform::read_f32(W284_F32_RAD_TO_S16_5470);
    // observed: `fctiwz` rounds toward zero into the low word, then `extsh`.
    scaled as i32 as i16
}

// Functions moved to one file per class (docs/LAYOUT.md), re-exported so
// their old paths keep working.
#[allow(unused_imports)]
mod moved {}
#[allow(unused_imports)]
pub use crate::bosses::boss_koopa_demo_peach::*;
#[allow(unused_imports)]
pub use crate::bosses::bowser::*;
#[allow(unused_imports)]
pub use crate::bosses::bowser_jr_a::*;
#[allow(unused_imports)]
pub use crate::bosses::bowser_jr_b::*;
#[allow(unused_imports)]
pub use crate::bosses::bowser_jr_c::*;
#[allow(unused_imports)]
pub use crate::bosses::iggy_castle::*;
#[allow(unused_imports)]
pub use crate::bosses::iggy_tower::*;
#[allow(unused_imports)]
pub use crate::bosses::kamek::*;
#[allow(unused_imports)]
pub use crate::bosses::larry_castle::*;
#[allow(unused_imports)]
pub use crate::bosses::larry_tower::*;
#[allow(unused_imports)]
pub use crate::bosses::lemmy_castle::*;
#[allow(unused_imports)]
pub use crate::bosses::lemmy_tower::*;
#[allow(unused_imports)]
pub use crate::bosses::ludwig_castle::*;
#[allow(unused_imports)]
pub use crate::bosses::ludwig_tower::*;
#[allow(unused_imports)]
pub use crate::bosses::morton_castle::*;
#[allow(unused_imports)]
pub use crate::bosses::morton_tower::*;
#[allow(unused_imports)]
pub use crate::bosses::roy_castle::*;
#[allow(unused_imports)]
pub use crate::bosses::roy_tower::*;
#[allow(unused_imports)]
pub use crate::bosses::wendy_castle::*;
#[allow(unused_imports)]
pub use crate::bosses::wendy_tower::*;
#[allow(unused_imports)]
pub use crate::menus::pre_game::*;
#[allow(unused_imports)]
pub use crate::bosses::boss_koopa_demo_cage::*;
#[allow(unused_imports)]
pub use crate::bosses::boss_koopa_demo_kameck::*;
