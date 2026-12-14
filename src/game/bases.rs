//! # Base gameplay - `d_basesNP` (REL module 2)
//!
//! **Synthetic-base warning.** Every address in this module is a *static
//! analysis address* produced by `tools/rel2elf.mjs` with the canonical base
//! **`0x80600000`**. These are **not** runtime addresses: the Wii REL loader
//! chooses the real load address. The REL entry point in this image is
//! `0x806000F0`. Cross-module pointers (`0x8037xxxx`, `0x8042xxxx`) are
//! `main.dol` addresses imported by the REL and keep their absolute values.
//!
//! ## What this module covers
//!
//! `d_basesNP` is the largest NSMBW REL (text `0x806000F0..0x807C60F4`, about
//! 1.86 MB; see `docs/REL.md`). It contains the base-object state registry, the
//! character-change player-select screens, and many reusable stage actors. This
//! file is a semantic slice, not the whole module: 5607 functions across the
//! recorded passes.
//! The wave-2 pass translated 30 functions chosen for explicit class/state
//! names in their strings or for a self-contained call cluster; the wave-3
//! pass added 25 more from the deferred select-screen tails, the
//! `0x806511D0..0x80651910` state/collision helpers, four class-state
//! registration tables, and the registered actor destructor. Wave 4 adds 28
//! functions from four complete stage-actor clusters: `daCannonPipe_c`,
//! `da2DPlayer_c`, `daPowBlock_c`, and `daPropBlock_c`. Wave 5 adds 30
//! functions: the `dNumberOfPeopleChange_c` and `dSelectPlayer_c` select
//! screens, the six-state `daYoshiEgg_c` actor, and the single-state
//! `daShipGear_c` actor. Wave 7 adds 30 functions: the state table, state
//! destructor and constructor of ten water/rotating-pipe/prop actors
//! (`daWaterBubbleCannon_c`, `daWaterMove_c`, `daWireMove_c`,
//! `daWaterAllRail_c`, `daWaterXinfinitMove_c`, `daRotDokan_c`,
//! `daRotDokanCannon_c`, `daElasticKinoko_c`, `daStrongBox_c`, and
//! `daPeachCastleBlock_c`). Wave 9 adds 24 functions: complete state-table,
//! destructor and constructor triples for `daLiftSpinRotationSync_c`,
//! `daLiftWaterWheel_c`, `daPeachCastleSequenceMgrObj_c`, `daHouseLight_c`,
//! `daStand_c`, `daTorchiLight_c`, `daWireCircle_c`, and
//! `daWmYoganPillar_c`. Wave 10 adds 29 functions: the state tables and
//! destructors of three Koopa boss props, `daFireBlitz_c`,
//! `daLiftObjbgVMove_c`, `daLiftScalesStep_c`, `daLiftZenShiroYogan_c`,
//! `daLineTrain_c`, `daMiniGameGunBatteryMgrObj_c` and
//! `daWmSandPillar_c`, plus four actor constructors and four mini-game/model
//! initialisers. Wave 11 adds 30 functions: the
//! `daCastleKokoopaDemo1st_c`, `daCastleLemmyBall_c`, `daJrClownC_c`,
//! `dCollectionCoin_c` and `daMiniGameWireMeshMgrObj_c` state tables, their
//! destructors and state-object helpers, plus three constructors and the
//! constant handler getters. Wave 12 adds 30 functions: the
//! `dCourseClear_c`, `dCourseTimeUp_c`, `dDateFile_c`, `dDemoMessage_c`,
//! `dDrawGame_c`, `dEasyPairing_c`, `dGameOver_c` and `dMessageWindow_c` state
//! tables with their destructors and in-place constructors, the two
//! `dCourseTimeUp_c` array-element helpers, and the
//! `daCastleLemmyThrowBall_c` table, destructor, handler getter and
//! constructor. Wave 13 adds 30 functions: the `dModelPlayDate_c`,
//! `dMultiCourseSelectContents_c`, `dPointResultDateFileFree_c`,
//! `dStaffCreditScore_c`, `dStockItem_c`, `dTheEnd_c`, `dTimeUp_c`,
//! `dScMulti_c`, `dScResult_c` and `dScGameOver_c` state tables, their
//! destructors, the available in-place constructors, and the `dStockItem_c`
//! layout loader. Wave 14 adds 30 functions: complete state-table, destructor
//! and in-place constructor triples for the `dContinue_c`,
//! `dCourseSelectMenu_c`, `dEventOpeningTitle_c`, `dLetterWindow_c`,
//! `dMiniGameCannon_c`, `dModeSelect_c`, `dModelPlayArrow_c`,
//! `dModelPlayBase_c`, `dOtehonClear_c` and `dPointResultDateFile_c` screens.
//! Wave 15 adds 29 functions: the remaining menu and scene state tables
//! (`dCharacterChangeSelectArrow_c`, `dCharacterChangeSelectBase_c`,
//! `dCharacterChangeSelectContents_c`, `dFileSelect_c`, `dMiniGameWire_c`,
//! `dModelPlayManager_c`, `dMultiCourseSelect_c`, `dPointResultMulti_c`,
//! `dOtasukeInfo_c`, `dScWorld9DeMo_c`, `dScCrsin_c`), their registered
//! destructors and the available in-place constructors. Wave 16 adds 30
//! functions: the last two state tables (`dScGameSetup_c` and
//! `dCourseSelectManager_c`), their destructors, the `characterChangeIndicator`
//! helpers, and the remaining untranslated in-place constructors and their
//! allocator wrappers. Wave 17 adds 30 functions: thirteen remaining in-place
//! constructors, eight descriptor-less class registrations, and nine actor
//! model loaders. The class identity of those constructors and registrations
//! is still `// unknown:`; their bodies and every resource string are explicit.
//! Wave 19 adds 30 functions: fifteen heap-allocating actor constructors and
//! the fifteen model loaders that publish their BRRES resources (the
//! `waterbubble`, `MG_kinopio`, `BGM_anim_dummy`, `obj_door_obake`,
//! `Mask_flashlight_obake`, `hashigo`, `lift_huriko`, `noboribou_obake`,
//! `obj_yashi` and `untei_rope` families plus five unnamed classes). The only
//! remaining `StateID` table (`0x807BD110`) is still rejected for its
//! paired-single decompilation failure. Wave 20 adds 28 functions from the
//! `0x8067AE50..0x80696D50` stage-actor range: eleven heap-allocating
//! constructors and seventeen BRRES model loaders (`circle_ground_holeD8`,
//! `obj_dokan`, `circle_ground`, `boss_koopaJr` asiba, `pakkun_water`,
//! `lift_freehole`, `block_ice`, `gabon_rock`, `obj_gear`, `light_search`,
//! `lift_icebox`, `sandpillar` and `I_ship_key`). Wave 21 adds 30 functions
//! continuing above that sweep, `0x806969B0..0x806B1730`: sixteen
//! heap-allocating constructors, six in-place constructors, five BRRES model
//! loaders (`koopa_clown`, `boss_ef_attack`, `kanban_yajirushi`,
//! `lift_katamukiyuka` and `kazan_rock`), plus the `0x806A6230` destructor, the
//! `0x806A6980` model-frame update and the `0x806A74A0` actor start. Wave 22
//! adds 30 functions continuing the sweep from `0x806B1830` to `0x806B4870`:
//! the `kazan_rock` actor's execute, transform, landing, effect, collision and
//! teardown bodies, the `0x510`-byte fire actor built by `0x806B2730` with its
//! `Wm_en_keronpafire` spawn, the `0x1360`-byte array owner and its five
//! inline arrays, plus the `0x398`-byte `0x806B4870` constructor. Wave 23 adds
//! 29 functions continuing the sweep from `0x806B53F0` to `0x806B9930`: the
//! unnamed palette/state family, three vtable/name helpers, the `0x1730`-byte
//! `wendy` boss actor (constructor, BRRES loader, state initialiser, ring
//! update, magic-attack spawn and dispatch) and a `0x6D8`-byte Ludwig
//! magic-attack effect actor (`boss_ef_attack` BRRES, transform, collision,
//! wall/burst effects and attack setup). Wave 24 adds 29 functions continuing
//! the sweep from `0x806B9C60` to `0x806BFB80`: two Koopa effect actors
//! (`boss_ef_attack`/`koopa_attack` model loading, fire-attack spawn and
//! collision points), the `0xC50`-byte jump actor (`wait`/`prov`/`go`/
//! `jump_st`/`jumpA`/`jump_ed`/`shock` state machine) and the `KoopaShip`
//! model actor with its six callback tables. Wave 25 adds 30 functions
//! continuing above that window, `0x806BF2C0..0x806C8AD0`: the `KoopaShip`
//! transform and four-array tail, the Larry boss actor's start-up, attack-bone
//! lookup, burst spawn and two state handlers, the Lemmy axle actor
//! (`boss_lemmy_ashiba` constructors and two BRRES loaders), and the
//! `test_lift`/`lift_dokan` elevator actors with their loaders, transform
//! helpers and frame callbacks. Wave 26 adds 30 functions continuing above
//! that window, `0x806C9080..0x806CD720`: the `lift_zen_yogan_down` elevator
//! constructors, variant initialiser and frame callback, the `lift_huriko`
//! axle actor's constructors, rider-count checks, rope/chain loaders and
//! player-mask queries, the hand (`lift_huriko_tomegu`) destructor, the shared
//! hand/model reset helpers, and five bodies of the unnamed `0x9B38`-byte lift
//! actor. Wave 27 adds 28 functions continuing above that window,
//! `0x806CD210` and `0x806CD760..0x806D0820`: the twin `0x9B38`-byte manager
//! constructor, the `remo_lift_up` actor's constructor, model loader, pose
//! selectors, part attachment helpers, parameter tween, per-frame update and
//! teardown, plus the state-return helpers
//! `0x806CE290`/`0x806CE2D0`/`0x806CE430`, the achievement gate `0x806D05C0`,
//! its effect spawn `0x806D06A0`, the counter `0x806D0720` and the retarget
//! `0x806D0820`. Wave 28 adds 30 functions continuing above that window,
//! `0x806D12F0..0x806E9E90`: the `remo_lift` and `remo_lift_line` rope-lift
//! actors (constructors, BRRES loaders, pose updates, rider-count animations
//! and burst effects), the four-block `lift_suisha` `ashiba` loader, and the
//! single-pane loaders for `lift_number_ship`, `lift_tenbin`,
//! `lift_kinoko_yoko`, `lift_zen_hammer`, `lift_zen_kaihei`, `lift_zen_shiro`,
//! `lift_zen_shiro_yogan`, `lift_zen_suisya`, `block_light` and `cube_kinoko`.
//! Wave 29 adds 30 functions continuing above that window,
//! `0x806EF6A0..0x8071FC40`: the unnamed `manjirou` and `bros_mega` props, the
//! mini-game balloon parts, the mouse-hole / Koopa Jr spike / flashlight /
//! nut loaders, the `boat_light_wood` constructor/loader pair, the Iggy sled
//! and chain-chomp loaders, the `boss_kameck_block` constructor/loader and the
//! Larry / Ludwig / Morton / Roy boss-block loaders, plus the snow
//! environment, magma decoration, bolt, water-screen and otehon loaders.
//! Wave 47 adds 30 functions from the `0x80767D60..0x80769600` block: the
//! `cobKiller`/`cobRotary` projectile's model loader, matrix/animation
//! initialisers and ten-slot detonation array, plus the launcher that owns one
//! projectile pointer at `+0x1B4` (constructor, `g3d_killer.brres` loader,
//! transform, arming, countdown and burst helpers). Wave 48 adds 30 functions
//! from `0x80743BA0..0x80747310`: the `daTorchiLight_c` destructor tail and
//! variant selector, the `0x18C`-byte `obj_chikuwa_block` actor
//! (`g3d/obj_chikuwa_block.brres`) with its `g3d/rail.brres` material pass -
//! constructor, two transform writers, rail parameter/animation binding and
//! destructor - and the neighbouring rail-placement actor's sub-object reset,
//! timer/camera gate, horizontal span scan and 100-record spawner.
//! Wave 49 adds 29 functions from `0x807840F0..0x80786380`: the `togezo` spiny
//! course actor (`g3d/togezo.brres`) - constructor, model loader, transform
//! writer, camera drop, spawn factory and landing handler; the `cobToride`
//! fortress-door object (constructor, per-frame driver, `g3d/model.brres`
//! four-door loader with its `cobTorideOpen` name table, transform writer, door
//! state machine, `Koopa` open-animation binding, `0x280` door factory and
//! stage gate); and the neighbouring `cobTower` and `cobTreasureShip` course
//! objects (constructor, loader and transform writer each) plus the moving
//! platform's event dispatcher, phase/target/restore bodies and packed-id
//! query.
//! Wave 50 adds 30 functions from `0x807001C0..0x80702520`, the helper tail of
//! the same `0xE18`-byte boat-light actor: the two inline object arrays at
//! `+0x574` and `+0x744` (constructors, destructors and the `+0x30` chain
//! walk), the palette block at `+0xA14` (colour init/clear, index fade, the
//! `Wm_en_burst_m` burst and two sound cues), the beam transform writer, and
//! the light-fade / player-switch records at `+0xA2C` and `+0xDAC`.
//! Wave 51 adds 30 functions from `0x806D5110..0x806D6E90`, the number-panel
//! lift actor: the `0xF10`-byte constructor, the three-byte digit records
//! (`0x806D53F0..0x806D5C60`), the eight-byte ridden-slot ring
//! (`0x806D5540..0x806D5E30`), the `+0x3F4` transform writer, the `0x5C`-byte
//! motion-array resets and the per-frame dispatcher `fn_806d6d50`.
//! Wave 52 adds 30 functions from `0x807A1FC0..0x807A47A0`: the `cobfirepillar`
//! course actor (`g3d/firepillar.brres`, `firepillar_loop`, the
//! `Wm_ob_firespillar01/02` bursts and its six state handlers) and an unnamed
//! egg actor that loads `g3d/I_yoshi_egg.brres`, spawns the four
//! `Wm_ob_eggbreak_*` effects and selects its damage state from the attacking
//! player's character byte. Wave 53 adds 30 functions from the `0x80610020`
//! and `0x80617860..0x80618AC0` windows: the `dDateFile_c` animation tail
//! (animations `2`..`6`, the `ActionWait`/`InterruptSaveMarkExit` gate and the
//! button/digit renderer [`fn_80610320`]) and the continuation of the
//! `dFileSelect_c` confirmation/delete state machine, whose copy, confirmation
//! and deletion transitions are named from the descriptors registered by
//! [`fn_80618d00`]. Start with [`fn_80617d70`] for the menu-choice dispatcher
//! and [`fn_80618100`] for the copy/delete split.
//! Wave 54 adds 29 functions from the `0x8072` bucket: the helper tail of the
//! Peach-castle block family (`0x80720230..0x80720A90`, including the freeing
//! destructors and the `0x80162B00` helper publication), the `ship_kyoro` /
//! `ship_find` / `carryaway` actor whose constructor is [`fn_80721030`]
//! (`0x80721140..0x80722110`: destructor, transform writer, `face_1` bone
//! attach, sound cues `0x442`/`0x443`/`0x444`/`0x445`/`0x59A`, the three
//! animation starts, the per-frame update and the target snap), the watch/aim
//! actor tail `0x8072F9D0..0x8072FD20` (lazy direction table, watched-yaw
//! cache and the packed face step), and the rotating-pedestal state helpers
//! `0x8072E7B0..0x8072ED30`.
//! Wave 55 adds 30 functions from the `0x8062` bucket, the member-function body
//! of the mini-game screen built by [`fn_806203d0`]
//! (`0x806204D0..0x80621DC0`): the `miniGameWire` archive/layout/animation
//! loader [`fn_806207a0`], the static record query [`fn_806209d0`], the
//! seven-digit counter writer [`fn_80620b60`], the choice-pane selector
//! [`fn_80620c30`], the full pane reset [`fn_80620d70`], the three-mode pane
//! groups of [`fn_806211e0`], the per-player pane rebuild [`fn_80621630`], and
//! the remaining title/result/turn-over transition handlers that dispatch the
//! descriptors registered by [`fn_80622010`]. The evidence is
//! `work/ghidra/rel-d_basesNP/export/`.
//! Wave 56 adds 26 functions from the `0x8077` bucket. Two clusters: the
//! unnamed `0x5C7F4`-byte manager built by [`fn_80771540`], which owns three
//! fixed-stride inline arrays (element constructors [`fn_807715f0`],
//! [`fn_80771800`], destructors [`fn_80771740`], [`fn_807718b0`]) and the
//! collision queries [`fn_80772180`], [`fn_80772280`] and [`fn_80772300`];
//! and the `cobPeachCastle` / `peach` course actors
//! (`0x807769F0..0x80777670`), whose model loaders [`fn_807769f0`] and
//! [`fn_80777150`] share a `0x38`-stride pane-record array, with the
//! transform writers [`fn_80776b50`] / [`fn_807772a0`], the `FlagA0` /
//! `LeftDoor` pane rebuilds and the door event handler [`fn_80777350`].
//! Wave 57 adds 30 functions from the `0x8067` bucket, the Lemmy-ball actor
//! itself: the 4-player gate [`fn_80670030`], the `0xC20`-byte multi-vtable
//! constructor [`fn_80670640`] and its base/full destructors
//! [`fn_806708e0`]/[`fn_80672390`], the child-chain and name-compare helpers
//! [`fn_80670440`]/[`fn_80670520`], and the animation states
//! [`fn_80671620`]..[`fn_80671cd0`] that bind `wait_ball_big` /
//! `throw_ball_big_ed_wait` and spawn `Wm_ob_ballgrowbig`; the sibling actor
//! constructor [`fn_80673020`] with its three player-event handlers
//! [`fn_806730d0`]/[`fn_80673170`]/[`fn_80673210`]; the `choropoo` model loader
//! [`fn_806744f0`] and transform helpers; and the `Wm_ob_flagget` flag-pole
//! handlers [`fn_806752a0`]/[`fn_806753b0`].
//! Wave 58 adds 28 functions from the `0x806e` bucket, the `daLineTrain_c`
//! helper tail at `0x806E9E10..0x806EFA90`: the `0x5D8`-byte constructor
//! [`fn_806e9e10`], the `lift_torokkoA` / `lift_torokkoB` model loaders
//! [`fn_806ec830`] / [`fn_806eceb0`] with their shared `0x801651F0` /
//! `0x801650D0` material setup, the WaitParent/Move handlers
//! [`fn_806ec190`]..[`fn_806ee8f0`] that drive the `+0x1024` cart-pointer array
//! and its `+0x1393` rider mask, and the `0x801611C0`-adjacent helper family
//! [`fn_806ef350`]..[`fn_806efa90`].
//! Wave 59 adds 29 functions from the `0x8064` bucket. Two clusters: the
//! `dStaffCreditScore_c` helper tail at `0x80640530..0x80641300`
//! (`.arc`/`.brlyt` loader [`fn_80640890`], the four score columns and their
//! `+0x2B4` winner scan [`fn_80640ea0`], the column re-latch
//! [`fn_80640b40`]/[`fn_80640de0`] and the message/animation gates), and the
//! water-bubble / `MG_kinopio` actor bodies at `0x8064B5E0..0x8064CC30`
//! (animation binding [`fn_8064b5e0`], the wrapped-span splitter
//! [`fn_8064b910`]/[`fn_8064baa0`], the timer pair
//! [`fn_8064bc60`]/[`fn_8064bd80`] and the three `MG_kinopio` transform and
//! release bodies [`fn_8064c620`]..[`fn_8064cc30`]).
//! Wave 60 adds 27 functions from the `0x8063` bucket, the member-body tail of
//! the `dMultiCourseSelectContents_c` course-select screen at
//! `0x80630030..0x80631520` plus four neighbouring release wrappers at
//! `0x80632100..0x806321E0`: the `MultiCourseSelectContents_03.brlyt` loader
//! [`fn_80630360`], the decimal-label writer [`fn_80630560`], the pane/name
//! refresh pair [`fn_80630660`]/[`fn_806306c0`], the `Wm_2d_multiclear` spawn
//! [`fn_80630e60`], thirteen small animation/flag/layout gates
//! (`0x80630F40..0x80631520`) and the destructor twins. Start with
//! [`fn_80630360`] for the layout and [`fn_80631410`] for the clear-state
//! transition.
//! Wave 61 adds 29 functions from the `0x8076` bucket. Two clusters: the
//! killer-launcher throw tail at `0x80769620..0x80769FF0` (slot selection and
//! the four-state throw meter, the zone/distance gates [`fn_807698a0`] /
//! [`fn_80769e90`], the pickup effect [`fn_80769f00`] and the charge abort
//! [`fn_80769ff0`]); and the `cobKinopio` Toad carrier at
//! `0x8076A270..0x8076B4A0` - constructor [`fn_8076a270`], start-up
//! [`fn_8076a3a0`], the `cobKinopio.brres` loader [`fn_8076a560`], the
//! transform writer [`fn_8076a6a0`], the player-respawn helpers
//! [`fn_8076a8b0`]/[`fn_8076ae20`], the three type-walk loops
//! [`fn_8076aee0`]/[`fn_8076af60`]/[`fn_8076b0a0`] and the sibling
//! constructor/destructor trio [`fn_8076b210`]/[`fn_8076b3f0`]/
//! [`fn_8076b4a0`]. Start with [`fn_807696d0`] (the arming gate) and
//! [`fn_8076a560`] (the model binding).
//! Wave 62 adds 30 functions from the `0x8060` bucket, the member tails of
//! three course/menu screens whose tables were recorded in waves 12-14: the
//! `dCourseSelectMenu_c` loader [`fn_8060d4f0`], window rebuild
//! [`fn_8060d740`], animation-slot writer [`fn_8060d890`] and confirm/cancel
//! handler [`fn_8060d990`]; the `dCourseTimeUp_c` `timeUpinCourse_01.brlyt`
//! loader [`fn_8060e840`], transform/effect writer [`fn_8060ea50`] and six
//! animation gates; and the `dDateFile_c` `dateFile_09.brlyt` loader
//! [`fn_8060f8b0`], opening reset [`fn_8060fce0`] and transition dispatcher
//! [`fn_8060fe20`], plus six element destructor wrappers. Start with
//! [`fn_8060f8b0`] for the richest loader and [`fn_8060d990`] for the input
//! pattern shared by the three screens.
//! Wave 63 adds 28 functions from the `0x806F` bucket. Three clusters: the
//! `manjirou` lift actor's remaining bodies (`0x806F0BC0..0x806F1560`) - the
//! motion reset/aim writers [`fn_806f0bc0`]/[`fn_806f0d00`], the rolling-wheel
//! angle history [`fn_806f1110`]/[`fn_806f1140`]/[`fn_806f1170`] and the
//! start/exit handlers [`fn_806f1340`]/[`fn_806f1480`]/[`fn_806f1560`]; the
//! respawn spawner (`0x806F1D70..0x806F1FD0`) that turns its `+0x39C` records
//! into `0x20F` actors; the rider-count timer class
//! (`0x806F2460..0x806F2A90`); the `0x768`-byte menu object whose constructor
//! is [`fn_806f52b0`] (`0x806F5220..0x806F5330`); and four `0x806F8A70..0x806F8EB0`
//! helpers. Start with [`fn_806f1340`] (the manjirou state machine) and
//! [`fn_806f1fd0`] (the spawn loop).
//! Wave 64 adds 29 functions from the `0x8074` bucket. Two clusters: the
//! multi-player marker actor at `0x80740160..0x80742800` (the `+0x430`/
//! `+0x4C4` slot-word builders [`fn_80740160`]/[`fn_80741910`], the `+0x480`
//! and `+0x514` 0x20-byte record pipelines [`fn_80740250`]/[`fn_80740290`]/
//! [`fn_807402f0`]/[`fn_80741a30`]/[`fn_807412a0`]/[`fn_80741380`], the
//! transform writer [`fn_80742010`] and the per-player spawn/handle helpers
//! [`fn_80742340`]/[`fn_807423e0`]/[`fn_80742600`]); and the `0xAA0`-byte
//! `W7_shiroboss_bg` course object at `0x80742980..0x80743260`
//! ([`fn_807429c0`] constructor, [`fn_80742b90`] BRRES loader,
//! [`fn_80742ec0`] array teardown and [`fn_80742f70`] transform). Start with
//! [`fn_807412a0`] (the record stepper) and [`fn_80742b90`] (the loader).
//! Wave 65 adds 30 functions from the `0x8069` bucket. Three clusters: the
//! `Mask_flashlight_obake` spawn tail at `0x80690030..0x806909E0` (destructor
//! pair, model reset, the `+0x20..+0x40` spawn record writer
//! [`fn_806905c0`], its two-interface release and the `+0x4C4`/`+0x5BC`
//! snapshot that spawns a child); the `daHandLight_c` bodies at
//! `0x80690C50..0x80692230` (the `+0x3D0`-gated transform update, the nine-block
//! destructor, the class-name getter [`fn_80691160`], the `+0x30` child-chain
//! walk, the `:`-suffix name compare, the `0.0125` clamped up/down steppers
//! [`fn_80691c30`]/[`fn_80691ca0`], the N-frame fast-forward
//! [`fn_80691f90`] and the four `+0x394` state transitions); and the
//! `0x806927A0..0x806948F0` helpers (`+0x7C` transform writer
//! [`fn_80692e80`], the 60-frame velocity arm [`fn_806930f0`], the
//! `0x40`-stride slot stepper [`fn_80693b50`] and three destructors). Start
//! with [`fn_80691f90`] (the fast-forward) and [`fn_80692e80`] (the transform).
//! Wave 66 adds 30 functions from the `0x8078` bucket. Two clusters: the
//! `character_SV` player-model actor tail at `0x80780510..0x80782100` (the
//! per-player scale presets [`fn_80780510`]/[`fn_807805c0`], the anchored
//! position delta [`fn_807806b0`], the chain count/walk helpers
//! [`fn_80780a40`]/[`fn_80780b80`], the animation-table selectors
//! [`fn_807812e0`]/[`fn_80781330`]/[`fn_80781380`], the swap-pair and scene
//! attribute queries [`fn_80781880`]..[`fn_80781c50`], and the `+0x214`
//! 8-byte ring pair [`fn_80782000`]/[`fn_80782050`] with its capacity setter
//! [`fn_80782100`]); and the `cobHatenaSwitch` course object at
//! `0x80782280..0x80783CD0` (constructor [`fn_80782280`], matrix writer
//! [`fn_807828c0`], sub-object release [`fn_807832b0`], the `+0x424`/`+0x450`
//! state setters and the `+0x430` position reader [`fn_80783890`]). Start with
//! [`fn_80781380`] (the table index) and [`fn_807828c0`] (the matrix write).
//! Wave 67 adds 30 functions from the `0x8070` bucket, the remaining bodies of
//! the `0xE18`-byte boat-light actor that wave 50 started: the `+0x744` light
//! position writer [`fn_80701c60`] and colour-record reset
//! [`fn_80702320`], the beam-matrix rebuild [`fn_80702970`] and
//! `Wm_ob_boat` effect [`fn_80702a30`], the five-light release
//! [`fn_80702d90`] with the sixteen colour-record bind/claim pair
//! [`fn_80702e40`]/[`fn_80702ea0`], the six-record player-switch array
//! [`fn_80702f40`]/[`fn_807031e0`]/[`fn_80703230`]/[`fn_80703290`], the
//! fog create/release/tick triple
//! [`fn_80703460`]/[`fn_80703540`]/[`fn_80703640`], the mode machine
//! [`fn_80703750`]/[`fn_80703840`], the two-beam placement and release
//! [`fn_80703b40`]/[`fn_80703c00`], the four sound records
//! [`fn_80703c50`]/[`fn_80703ca0`]/[`fn_80703d70`], and the actor tail:
//! bone-translation writer [`fn_80704130`], full destructor [`fn_80704860`],
//! two registered destructors [`fn_80704ce0`]/[`fn_807053c0`], the
//! `0x3F0`-byte constructor [`fn_80704e60`] and the counter-gated effect
//! [`fn_80705080`]. Start with [`fn_80704860`] (teardown) and
//! [`fn_80703ca0`] (the per-frame switch update).
//! Wave 68 adds 27 functions from the `0x8065` bucket. Three groups: the
//! `0x8065` destructor instantiations and small constructors
//! (`0x80650020`, `0x80650350`, `0x80650390`, `0x80650b00`, `0x80651f60`,
//! `0x806525e0`, `0x806529c0`, `0x80653490`, `0x80653a20` destructors; the
//! `0x430`-byte constructor [`fn_806520e0`] with its adapter tick
//! [`fn_806521f0`], the `0x400`-byte allocator wrapper [`fn_806501a0`] and the
//! two plain `0x398`-byte constructors [`fn_80652760`]/[`fn_806537e0`]); the
//! transform/write helpers at `0x80651990..0x80653c50` (the 40-record spawn
//! ring [`fn_80651990`], the position/angle transform writer [`fn_80652230`],
//! the `g3d/Copyrights.brres` loader [`fn_80652340`], the player-speed height
//! step [`fn_80652410`], the constant getter [`fn_806534f0`], the `+0x30`
//! chain walk [`fn_806535e0`] and the `:`-suffix name compare [`fn_806536c0`]);
//! and the event/query bodies `0x80654240..0x80654700` (the kind-`0x1A2` event
//! handler, the ground-surface gate, the rider-chain scan and the timer reset).
//! Start with [`fn_80652230`] (the transform write) and [`fn_80654240`] (the
//! event dispatch).
//! Wave 69 adds 29 functions from the `0x806D` bucket, the five copies of one
//! unnamed rider-list lift actor between `0x806D39E0` and `0x806DB0B0`: the
//! `0x5C8`, `0x5A0`, `0x590`, `0x5C0` and `0x608` constructors
//! ([`fn_806d44b0`], [`fn_806d7570`], [`fn_806d82c0`], [`fn_806d9260`],
//! [`fn_806db0b0`]), their five registered destructors
//! ([`fn_806d4330`], [`fn_806d73f0`], [`fn_806d8140`], [`fn_806d90e0`],
//! [`fn_806daf30`]) with the two full teardowns [`fn_806d7050`] /
//! [`fn_806d8db0`], the holder/motion resets
//! ([`fn_806d4af0`], [`fn_806d7b00`], [`fn_806d7be0`], [`fn_806d89d0`]), the
//! input-mask state switches ([`fn_806d4b50`], [`fn_806d7b70`],
//! [`fn_806d8a40`]), the two-slot rider cycles ([`fn_806d4c10`],
//! [`fn_806d7c40`]), the rider/load counters and their states
//! ([`fn_806d6b70`], [`fn_806d6e90`], [`fn_806d6f20`], [`fn_806d6fd0`],
//! [`fn_806d8860`]), and the achievement cue pair [`fn_806d39e0`] /
//! [`fn_806d3a60`] with the per-frame rider pass [`fn_806d3b60`]. Start with
//! [`fn_806d44b0`] (the constructor skeleton) and [`fn_806d8860`] (the rider
//! chain walk).
//! Wave 70 adds 29 functions from the `0x8068` bucket: the crumbling-board
//! family that spawns the `Wm_jr_crumble01`/`Wm_jr_crumble02` effects. The
//! base object (vtable `0x807ED3E8`) is built by [`fn_80683750`] and torn down
//! by [`fn_806837d0`]; the derived `0x8A8`-byte *copy adds the in-place
//! constructor [`fn_80684a30`]. Around them sit the two landing-edge reporters
//! ([`fn_80682d30`], [`fn_80682e20`]), the animation-probe registrations
//! ([`fn_80683a60`], [`fn_80684d90`]), the matrix rebuild [`fn_80684e40`], the
//! effect start/stop pair ([`fn_80683b00`], [`fn_80683b80`], [`fn_80683d70`]),
//! the height and edge steppers ([`fn_80684fa0`], [`fn_80684fe0`],
//! [`fn_80685010`], [`fn_80685050`], [`fn_80685090`], [`fn_80685140`],
//! [`fn_80685260`], [`fn_806852c0`], [`fn_806852f0`]), six release
//! instantiations ([`fn_806835a0`], [`fn_80684150`], [`fn_80685530`],
//! [`fn_806858b0`], [`fn_806858f0`], [`fn_80685950`]) and the `0x18`-byte
//! interface-record constructor [`fn_80685b50`] with the owner teardown
//! [`fn_80685db0`].
//! Wave 71 adds 30 functions from the `0x8073` bucket. Three clusters: the
//! rotating-cannon tail at `0x80730440..0x80730610` (the hit-test step, the two
//! state switches to the `0x80830AD8`/`0x80830B18` descriptors registered by
//! [`fn_807306f0`], and the follower updates); an unnamed actor's four-state
//! helper set at `0x80732B90..0x80733240` (the `0x171` child spawn,
//! the halfword angle stepper `+0x448`, the two float accumulators
//! `+0x454`/`+0x450`/`+0x44C` and the release wrapper); and the treasure-box
//! block at `0x8073D4D0..0x8073E360` - the seven-slot item model builder
//! [`fn_8073d4d0`] plus the `daStrongBox_c` state handlers whose descriptors
//! (`0x808312C8..0x80831488`) are registered by [`fn_8073e560`]: the `open` clip
//! rebind, the `Wm_ob_treasurebox` / `Wm_ob_itemteil` /
//! `Wm_ob_treasureboxwait` effects, the coin cue pair, the landing smoke, the
//! collect hand-off and the item rise/close handlers.
//! Wave 72 adds 28 functions from the `0x8072` bucket, four neighbouring actors
//! that sit between the constructors earlier waves already translated. The
//! `0x430`-byte actor built by [`fn_80728260`] gains the two camera-player
//! guards and their `0x28D`/`0x28E` sound cues (`0x80728550..0x807286E0`). The
//! `0x5F8`-byte `remo_lift_soroban` actor gains its constructor
//! [`fn_80728bf0`], release wrapper, transform writer, camera-range test, the
//! player-index cache and recursive player-mask pair
//! ([`fn_80728f20`]..[`fn_807290d0`]), the `change_mark_A` bind
//! [`fn_80729490`] and the height-accumulator update [`fn_80729820`]. The
//! `0x438`-byte `obj_door` actor built by [`fn_80729fb0`] gains its release
//! wrapper and four state handlers, and the `0x5A8`-byte actor built by
//! [`fn_8072a8e0`] gains its release wrapper and the rider-slot flag flip.
//! Wave 73 adds 27 functions from the `0x807a` bucket. Two clusters: the
//! `otasukeInfo` help screen whose state table is [`fn_807a9bc0`]
//! (`0x807A8DB0..0x807A9970`): the `otasukeInfo/otasukeInfo.arc` layout loader
//! [`fn_807a8db0`], its six textbox message writer [`fn_807a9020`], the
//! yes/no and window animations, the mode-`0`/`1`/`4` transitions
//! ([`fn_807a90e0`], [`fn_807a9150`], [`fn_807a9730`]), the button/confirm
//! bodies ([`fn_807a9420`], [`fn_807a95c0`], [`fn_807a98a0`]) and the five
//! release wrappers at the head of the range; and four neighbouring screen
//! helpers at `0x807A6B20..0x807A7A20` (the projected position writer, the
//! model/animation binder, the `0x8081D360` in-place constructor and the
//! global-gated reset). The paired-single exporter at `0x807A84B0` and the two
//! `0x802DCBFC` stubs `0x807A9B60`/`0x807A9B90` stay untranslated.
//! Wave 76 adds 29 functions from the `0x807b` bucket. Three clusters: the
//! course-in screen member bodies at `0x807B1800..0x807B2ED0` (the destructor
//! pair and their `+0x18` variants, the armed-actor step [`fn_807b1af0`], the
//! archive mount [`fn_807b1c20`], the layout-presence query [`fn_807b1ee0`],
//! the `Stage` path restore [`fn_807b1f40`], the player-count publish
//! [`fn_807b22e0`], the four-player archive mask [`fn_807b29a0`], the
//! object-kind effect map [`fn_807b2b10`], the archive re-open
//! [`fn_807b2d40`] and the timer start [`fn_807b2ed0`]); the game-over
//! helper set at `0x807B3A10..0x807B4230` (layer stop, input re-enable, two
//! destructor variants and the scene hand-off); and the movie-scene startup
//! tail at `0x807B4A10..0x807B6D60` (the unmount sequence, archive `0xD`
//! probe, the in-place constructor [`fn_807b4de0`] with its teardown, the
//! minimal `0x8081FD78` screen, the two object-enable handlers and the named
//! archive opener). Start with [`fn_807b1ee0`] for the smallest layout query
//! and [`fn_807b2b10`] for the kind-to-effect map.
//! Wave 77 adds 30 functions from the `0x8062` bucket, two screen member sets
//! that sit between the state tables earlier waves recorded. The
//! `dModeSelect_c` screen (`0x80622EB0..0x80623860`) gains its two destructor
//! pairs, the `modeSelect/modeSelect.arc` loader [`fn_80623170`], the pad-query
//! gate [`fn_80623260`], the text-box scroll clamp [`fn_806233a0`], the row
//! animation swap [`fn_806235b0`], the controller-driven row cursor
//! [`fn_806236b0`] and four `StateID_*` transitions; and the model-play screen
//! (`0x80625560..0x80625FF0`) gains its destructor pairs, the
//! `modelPlayBase/modelPlayBase.arc` loader [`fn_806257e0`], the coin recount
//! [`fn_806258d0`], the `Wm_2d_moviecoinvanish` spawn [`fn_80625ac0`], the
//! coin-spend handler [`fn_80625ed0`] and seven animation/state gates. Start
//! with [`fn_80623170`] for the mode-select layout and [`fn_806257e0`] for the
//! model-play layout.
//! Wave 78 adds 30 functions from the `0x8075` bucket. Three clusters: the
//! `bubble` / `character_SV` model owner's member tail
//! (`0x8075C930..0x8075E530`) with the constructor [`fn_8075cb90`], the
//! `g3d/bubble.brres` + `character_SV` loader [`fn_8075d300`], the ten-slot
//! bubble ring [`fn_8075e430`] / [`fn_8075e530`], the player-box pickup gate
//! [`fn_8075e010`] and its box test [`fn_8075e170`]; the `cobCannon` object
//! (`0x8075E900..0x8075EBF0`) with its constructor, execute, per-frame
//! `g3d/model.brres` loader and transform writer; and the `cobCastle` object
//! (`0x8075EDE0..0x8075F1C0`), whose four-door `cobCastleOpen` loader
//! [`fn_8075f080`] plus constructor and transform writer share the base-actor
//! layout that waves 49 and 56 recorded. Start with [`fn_8075cb90`] for the
//! bubble actor and [`fn_8075f080`] for the castle.
//! Wave 79 adds 30 functions from the `0x8071` bucket. Two clusters: the member
//! tail of the `0x890`-byte Ludwig lift actor whose loader is [`fn_807146f0`]
//! (`0x80714150..0x807151F0`) - the allocating constructor [`fn_80714490`], the
//! constructor [`fn_807144c0`], the curve driver and its ping-pong target
//! [`fn_80714d40`] / [`fn_80714c90`], the latch pair
//! [`fn_80714ce0`]/[`fn_80714cf0`], the transform writer [`fn_80714b20`], the
//! `Wm_lu_liftspark` spawn [`fn_80714f40`], the three per-frame steps
//! [`fn_80715070`]..[`fn_80715170`] and the destructor [`fn_807151f0`]; and the
//! start of the `0x7C8`-byte Morton pillar whose loader is [`fn_80715930`]
//! (`0x80715810..0x807160B0`) - the allocating constructor and constructor
//! [`fn_80715810`]/[`fn_80715840`], the landing handler [`fn_80715a60`], the
//! frame step [`fn_80715c90`], the transform writer [`fn_80715da0`], the
//! `Wm_mo_pillarhit` effect [`fn_80715ed0`], the two-stage pillar spawn
//! [`fn_80715f20`] and the second-pillar variant [`fn_807160b0`]. Start with
//! [`fn_807144c0`] for the lift layout and [`fn_80715840`] for the pillar.
//! Wave 103 adds 30 functions from the `0x807b` bucket, the world-select map
//! screen whose nine per-world panes hang off a pointer array at `+0x248`.
//! The pass covers the `worldSelectMap_worldSelectMap.arc` loader
//! [`fn_807bb510`], the world-index wraparound [`fn_807bb840`], the pane-angle
//! ring writer [`fn_807bb9f0`], the pane-flag loop [`fn_807bbc30`], the
//! screen-finalise body [`fn_807bb630`], the `Wm_cs_w9appear` spawn
//! [`fn_807bbd20`], the back-navigation timer [`fn_807bbca0`], the
//! leave/timer/fade/confirm states [`fn_807bc090`]..[`fn_807bce70`], the two
//! per-world resource tables [`fn_807b92c0`]/[`fn_807b9390`], the map
//! constructor [`fn_807b9e40`], the two-pass material submit [`fn_807ba5d0`],
//! the start-position snapshot [`fn_807bf560`], and six release wrappers
//! ([`fn_807b7500`], [`fn_807bb0c0`], [`fn_807bb0d0`], [`fn_807bb270`],
//! [`fn_807bb2b0`], [`fn_807bb2f0`], [`fn_807bb350`], [`fn_807bdc70`]) plus
//! the two material-cue bodies [`fn_807b5bf0`]/[`fn_807b8c50`].
//! Wave 104 adds 27 functions from the `0x8062` bucket, the state-handler body
//! of the `dMultiCourseSelect_c` course-select screen whose constructor and
//! destructor wave 15 translated. The pass covers the four-arrow movement
//! machine at `0x8062C5F0..0x8062C690` (availability copy, forward scan and
//! the ten-record insertion shift), the page/cursor animation drivers
//! `0x8062D1C0..0x8062D8F0`, the arrow key machine
//! `0x8062DB40`/`0x8062DF50`/[`fn_8062e0e0`], the page-change and next-page
//! handlers `0x8062DCC0..0x8062E830`, the all-idle gates
//! `0x8062D540`/[`fn_8062ddd0`]/[`fn_8062e3a0`]/[`fn_8062e500`]/
//! [`fn_8062e5f0`]/[`fn_8062e740`], the arrow-channel tweens
//! [`fn_8062de90`]/[`fn_8062e440`], the selection-reset body
//! [`fn_8062e990`], and the two save-table lookups
//! [`fn_8062ed60`]/[`fn_8062ed70`]. The record builder `0x8062EA90` and its
//! byte-table companion `0x8062ED90` are deferred because the decompiler
//! hands their object pointer through the `0x802DCD74` save/restore thunk, so
//! the argument order cannot be proven; the indirect-jump stubs
//! `0x8062EFF0`/`0x8062F020` stay untranslated like the other
//! `0x802DCBFC` bodies; see `docs/COVERAGE_WAVE104_BASES.md`.
//! Wave 105 adds 29 functions from the `0x806c` bucket, three clusters. The
//! `hashigo` interface helper group at `0x806C07D0..0x806C1B80` contributes two
//! registered destructors ([`fn_806c07d0`]/[`fn_806c0830`]), the `+0x30` chain
//! walk [`fn_806c0970`], the `:`-suffix name compare [`fn_806c0a50`], the
//! free-only and vtable destructors [`fn_806c0c30`]/[`fn_806c0c70`], the
//! `+0x40C` list count [`fn_806c0ed0`], the `+0x4E4` halfword fill
//! [`fn_806c1020`] and the interface finaliser [`fn_806c1b80`]. The
//! `0x806C40D0..0x806C4AA0` window holds five byte-identical registered
//! destructors (`0x806C40D0`, `0x806C4460`, `0x806C4560`, `0x806C4660`,
//! `0x806C4760`) around four clip starters
//! ([`fn_806c43d0`]/[`fn_806c44d0`]/[`fn_806c45d0`]/[`fn_806c46d0`]) that
//! differ only in their `+0x880..+0x88C` bone word and clip index, plus the
//! per-character ball reset [`fn_806c49e0`] and the floor release
//! [`fn_806c4aa0`]. The `boss_lemmy_ashiba` tail `0x806C59D0..0x806C6770` adds
//! its two registered destructors, the interface getter [`fn_806c5a90`], the
//! second `+0x30` chain walk and `:` compare, the `0x6A8` allocator wrapper
//! [`fn_806c5d80`] over [`fn_806c62d0`], and the two animation releases. The
//! paired-single bodies `0x806C0F00`/`0x806C1040` and the `0x802DCBFC` stubs
//! `0x806C0B10`/`0x806C0B40`/`0x806C5D20`/`0x806C5D50` stay untranslated; see
//! `docs/COVERAGE_WAVE105_BASES.md`.
//! Wave 106 adds 28 functions from the `0x8075` bucket, three clusters. The
//! warp-cannon tail `0x80750000..0x80751F80` contributes the quarter-turn angle
//! handler [`fn_80750000`], the camera/world blend [`fn_80750090`], the model
//! bind [`fn_80750180`], the destructor [`fn_80750220`], three identical
//! release wrappers ([`fn_80750a70`]/[`fn_80751740`]/[`fn_80751f80`]), the
//! partner-handle pair [`fn_80750e10`]/[`fn_80750ea0`], the `0x570`-byte
//! water-rail constructor [`fn_807518c0`], its interface step
//! [`fn_80751b20`] and the water clamp [`fn_80751bd0`]. The water-rail family
//! `0x80754370..0x80754870` adds the shutdown/restart/motion trio, the
//! two-word height publisher and its per-frame writer, the `0x1DC` owner walk
//! with its store/resolve pair, and the two path-advance bodies built on the
//! (untranslated) height-delta body `0x80754620`. The `cobCastle` door tail
//! `0x8075F570..0x8075FD00` adds the timer clear, the `0x29D` open effect with
//! its `Koopa` bone record, the position offsetter and the `0x80814EF8`
//! in-place constructor. See `docs/COVERAGE_WAVE106_BASES.md`.
//! Wave 107 adds 30 functions from the `0x8079` bucket, three clusters. The
//! `0x807900B0..0x807901E0` trio binds and releases the `0x11`- and
//! `0x15`-entry effect tables of a scene actor (handles at `+0x21C` and
//! `+0x260`, the `0x8081AB94` marker compare). The
//! `0x80791CE0..0x80794590` window adds the `0x29E` actor probe, the
//! `skl_root` effect arming, the shared clip constants
//! `0x807D000C`/`0x807D0014`/`0x807D001C`, the `+0x70C`/`+0x784` animation
//! pair with its `+0x74C` follow-up, and the `+0x32C` clear. The course-tree
//! query family `0x807995A0..0x8079A870` adds the
//! `0x80775100`/`0x80775150` node probes, the `0x807995E0` two-hop walk, the
//! flag tests (`4`/`8`/`0x10`/`0x20`/`0x40`, `0x400`, `0x4000`,
//! `0x100000`, `0x200000`, `0x20000000`, `0x40000000`), the name-prefix
//! checks (`Fk`/`Ka`, `F`+lowercase, `W`), the six-way direction classifier
//! `0x8079A3E0`, the position getters `0x8079A310`/`0x8079A330` and the map
//! rebuild `0x8079A870`. The GQR bodies `0x80790280`/`0x80799D70` and the
//! `0x802DCD70` two-word thunk body `0x80799B00` stay untranslated; see
//! `docs/COVERAGE_WAVE107_BASES.md`.
//! Wave 108 adds 29 functions from the `0x8067` bucket, two clusters plus a
//! two-function tail. The multi-pane slide actor tail
//! `0x80676D40..0x80678280` contributes the collision-box tick, the `Wm_en_burst_m`/`Wm_en_burst_s` pane burst spawner
//! [`fn_80676f30`], the camera-window test [`fn_80677090`], the four-entry
//! scale ring and its grow/pulse state machine
//! ([`fn_80677110`], [`fn_80677160`], [`fn_806771c0`]), the `0xB4`-frame burst
//! countdown [`fn_80677390`], the registered destructor [`fn_806775b0`], the
//! clip reset [`fn_80677970`] and the `Wm_en_obakedoor` landing handler
//! [`fn_80677a00`], plus the partner plumbing shared with the `0x80678xxx`
//! handlers (`+0x52F` id scan [`fn_80677eb0`], adoption [`fn_80677f10`],
//! lookup [`fn_80678060`], the left/right approach pair
//! [`fn_806780c0`]/[`fn_806781a0`] and the grounded-player test
//! [`fn_80678280`]). The `0x80678A10..0x806790D0` run continues that machine:
//! the two pane steps, the `(0, -1, 0)` direction and speed derivation, and the
//! eight handlers that resolve the partner handle at `+0x4A4` through
//! `0x80162D00` and select state ids `0x8082A018`..`0x8082A1D8`. Two
//! `daCastleLemmyThrowBall_c` helpers, the five-link chain walk
//! [`fn_80672e20`] and the `:`-trimming name compare [`fn_80672f00`], complete
//! the pass. The `0x802DCBFC` stubs `0x806776D0`/`0x80677700` and the GQR body
//! `0x80678300` (with `0x80678400`, which calls it with a dropped argument)
//! stay untranslated; see `docs/COVERAGE_WAVE108_BASES.md`.
//! Wave 109 adds 30 functions from the `0x806e` bucket, four object families.
//! The `0x806E08A0..0x806E0DC0` tail contributes the `0x708`-byte constructor
//! that scans actor kind `0x1F7`, its loader-guard teardown and the `+0x6FC` key
//! search [`fn_806e0dc0`]. The `0x806E3C50..0x806E4A00` window adds the
//! four-slot rail actor (variant-flagged placement, ride release, rail
//! destructor) and a `lift_zen_kaiten` sibling with its
//! `g3d/lift_zen_kaiten_kanaami.brres` loader and one-part/two-part builders.
//! The `0x806E5AC0..0x806E66A0` run completes the `0x598`-byte lift: its
//! constructor, matrix/animation refresh, the two travel-parameter writers, the
//! three-phase range registration, the callback triple and the two capture
//! handlers that dispatch `daLiftZenShiro_c`'s `Move` (`0x8082E290`) and
//! `Vanish` (`0x8082E2D0`) descriptors. The `0x806E8780..0x806E90E0` run adds
//! the character carrier: state query, rider adoption, yaw step, contact range,
//! the two- and three-contact lift test, the fall update, the ride transfer and
//! the two landing bodies, plus the `0x802DCD70` bracket that copies a source
//! position into every live rider [`fn_806eee20`]. GQR/paired-single bodies (`0x806E26B0`,
//! `0x806E2950`, `0x806E3090`, `0x806E3EB0`, `0x806E3FC0`, `0x806EC2B0`,
//! `0x806EC5F0`..`0x806EC780`, `0x806ED340`, `0x806EDE70`, `0x806EECA0`) and the
//! `0x802DCBFC` stubs stay untranslated; see `docs/COVERAGE_WAVE109_BASES.md`.
//! Wave 110 adds 30 functions from the `0x8071` bucket, two clusters plus a tail.
//! The `magic_boss_kameck_block` block actor (`0x80710120..0x807128A0`)
//! contributes its three range callbacks ([`fn_80710120`], [`fn_807101f0`],
//! [`fn_80710290`]), the pane/attack start [`fn_80710520`], the per-frame and
//! countdown bodies ([`fn_807105c0`], [`fn_807116c0`]), the `Wm_ka_change_*`
//! effect spawn [`fn_80710690`], the model/effect switch [`fn_80711270`], the
//! range release [`fn_80711550`], the object release wrapper [`fn_80711d10`],
//! the four-slot reset triple ([`fn_80712030`], [`fn_80712080`],
//! [`fn_807120e0`]), the player-mask collector [`fn_80712130`], the transform
//! writer [`fn_80712610`] and four getters of the main.dol pointer `0x80377A04`.
//! The following run adds the model/animation writer [`fn_80712ff0`] and the
//! two normalised-interval samplers [`fn_80713690`]/[`fn_807137a0`]. The
//! Morton-pillar tail (`0x80715E20..0x807168F0`) adds the record writer
//! [`fn_80715e20`], the `16.0` lift/restart pair
//! [`fn_80716240`]/[`fn_807162e0`], the height-driven scale [`fn_807164b0`] and
//! the four height clamps
//! [`fn_807166b0`]/[`fn_80716750`]/[`fn_80716860`]/[`fn_807168f0`]. The GQR
//! bodies `0x80711590`/`0x80713250`/`0x80713B00`, the `0x802DCBFC` stubs
//! `0x80711e30`/`0x80711e60`/`0x807157b0`/`0x807157e0`/`0x80717a80`/
//! `0x80717ab0` and the transform helper `0x807103d0` stay untranslated; see
//! `docs/COVERAGE_WAVE110_BASES.md`.
//! Wave 111 adds 25 functions from the `0x8063` bucket. The member tail of the
//! character-change contents screen built by [`fn_80631fe0`]
//! (`0x80632650..0x80634800`, 23 bodies) binds the `characterChange_70.brlyt`
//! layout, its ten position panes and four per-player pane groups: the loader
//! [`fn_80632650`], the readiness gate [`fn_80632950`], the model/pane
//! placement [`fn_80632af0`], the seat bookkeeping
//! ([`fn_80633140`]..[`fn_80633570`]), the confirm test
//! [`fn_806336a0`], the large start-up [`fn_80633730`], the enter/exit and
//! cursor clip handlers (`0x80633B20..0x80634720`) and the close body
//! [`fn_80634800`]. The result-screen tail adds the
//! `pointResultDateFile_29.brlyt` loader [`fn_80636cb0`] and the score-panel
//! writer [`fn_80637050`]. The three paired-single bodies `0x806329E0`,
//! `0x80632DC0` and `0x806333D0` and the two `0x802DCBFC` stubs `0x80634C90`/
//! `0x80634CC0` stay untranslated; see `docs/COVERAGE_WAVE111_BASES.md`.
//!
//! | cluster | addresses | what it does |
//! |---|---|---|
//! | REL bootstrap + registry | `0x806000F0..0x80600180` | push state-name nodes onto a linked list and destroy them |
//! | State-table example | `0x80609B70` | register the three `dCollectionCoinDate_c` states |
//! | Character-change select | `0x80601380..0x80603700` | arrow states, layout loading, slot choice, confirmation, preview cycling, commit |
//! | `daBigShell` and adjacent state helpers | `0x80650980..0x80651910` | state-object destruction, collision probe, spawn-table lookup, timer/state dispatch |
//! | Class-state registrations | `0x80690F70`, `0x806B23F0`, `0x806E6810`, `0x8074EAF0` | `daHandLight_c`, `daKazanRock_c`, `daLiftZenShiro_c`, `daWakiWoodBox_c` state tables |
//! | Stage actor cluster | `0x806501D0..0x806510C0` | `daBgmInterlockingDummyBlockMgr_c` ctor/init and `daBigShell_c` model/state code |
//! | `daCannonPipe_c` actor | `0x8066A040..0x8066B010` | eight-state cannon pipe, its model/update/destructor code and three type getters |
//! | `da2DPlayer_c` actor | `0x80759C60..0x8075ABE0` | eleven-state 2-D player helper, constructor, `cobAnchor` model, colour and spawn setup |
//! | `daPowBlock_c` actor | `0x80725790..0x807262F0` | seven-state POW block, model scaling/collision tick and constructor |
//! | `daPropBlock_c` actor | `0x807276D0..0x807282D0` | four-state prop block, `obj_door` model, constructor and simple state reset |
//! | `dNumberOfPeopleChange_c` screen | `0x80634CF0..0x80635EA0` | eleven-state player-count select, constructor, destructors and three input/exit handlers |
//! | `dSelectPlayer_c` screen | `0x8063F300..0x80640240` | eight-state stage/player select, input handlers, constructor, `sequenceBG` layout and texture setup |
//! | `daYoshiEgg_c` actor | `0x807A4930..0x807A5BC0` | six-state Yoshi egg, two constructors, hit effects, spawn record and rotation tick |
//! | `daShipGear_c` actor | `0x80735030..0x807352C0` | single-state ship gear, destructor and constructor |
//! | Water actors | `0x80751060..0x80756700` | `daWaterBubbleCannon_c`, `daWaterMove_c`, `daWireMove_c`, `daWaterAllRail_c`, `daWaterXinfinitMove_c` state tables, destructors and constructors |
//! | Rotating pipe actors | `0x807306F0..0x807327D0` | `daRotDokan_c` and `daRotDokanCannon_c` state tables, destructors and constructors |
//! | Prop actors | `0x80679200..0x807205D0` | `daElasticKinoko_c` and `daStrongBox_c` state tables plus `daPeachCastleBlock_c` table/destructor/constructor |
//! | Lift and prop actors | `0x806E0FB0..0x80787990` | `daLiftSpinRotationSync_c`, `daLiftWaterWheel_c`, `daPeachCastleSequenceMgrObj_c`, `daHouseLight_c`, `daStand_c`, `daTorchiLight_c`, `daWireCircle_c`, `daWmYoganPillar_c` tables, destructors and constructors |
//! | Boss props, train, mini-game gun | `0x80664BA0..0x807796C0` | `daBossKoopaJrDemo_c`, `daBossKoopaRubble_c`, `daBossKoopaScaffold_c`, `daFireBlitz_c`, `daLiftObjbgVMove_c`, `daLiftScalesStep_c`, `daLiftZenShiroYogan_c`, `daLineTrain_c`, `daMiniGameGunBatteryMgrObj_c`, `daWmSandPillar_c` tables, destructors and constructors/initialisers |
//! | Castle-demo, Lemmy, clown, coin actors | `0x806083B0..0x806FF900` | `daCastleKokoopaDemo1st_c`, `daCastleLemmyBall_c`, `daJrClownC_c`, `dCollectionCoin_c` and `daMiniGameWireMeshMgrObj_c` tables, destructors, state-object helpers, constructors and handler getters |
//! | Course/menu state actors (wave 12) | `0x8060C0F0..0x80673DA0` | `dCourseClear_c`, `dCourseTimeUp_c`, `dDateFile_c`, `dDemoMessage_c`, `dDrawGame_c`, `dEasyPairing_c`, `dGameOver_c` and `dMessageWindow_c` tables, destructors, constructors and array-element helpers, plus `daCastleLemmyThrowBall_c` |
//! | Course/result state actors (wave 13) | `0x80627660..0x807B48F0` | `dModelPlayDate_c`, `dMultiCourseSelectContents_c`, `dPointResultDateFileFree_c`, `dStaffCreditScore_c`, `dStockItem_c`, `dTheEnd_c`, `dTimeUp_c`, `dScMulti_c`, `dScResult_c` and `dScGameOver_c` tables, destructors, constructors and the stock-item layout loader |
//! | Course/menu screens (wave 14) | `0x8060B680..0x8063A120` | `dContinue_c`, `dCourseSelectMenu_c`, `dEventOpeningTitle_c`, `dLetterWindow_c`, `dMiniGameCannon_c`, `dModeSelect_c`, `dModelPlayArrow_c`, `dModelPlayBase_c`, `dOtehonClear_c` and `dPointResultDateFile_c` tables, destructors and constructors |
//! | Remaining menu/scene tables (wave 15) | `0x806017E0..0x807B38F0` | `dCharacterChangeSelectArrow_c`, `dCharacterChangeSelectBase_c`, `dCharacterChangeSelectContents_c`, `dFileSelect_c`, `dMiniGameWire_c`, `dModelPlayManager_c`, `dMultiCourseSelect_c`, `dPointResultMulti_c`, `dOtasukeInfo_c`, `dScWorld9DeMo_c` and `dScCrsin_c` tables, destructors and constructors |
//! | Final state tables + remaining constructors (wave 16) | `0x80600200..0x807C57F0` | `dScGameSetup_c` and `dCourseSelectManager_c` tables and destructors, the character-change indicator helpers, and the remaining in-place constructors/factories |
//! | Remaining constructors, registrations and model loaders (wave 17) | `0x8064A6D0..0x807B1700` | thirteen in-place constructors, eight descriptor-less class registrations and nine actor model loaders |
//! | Stage-actor constructors and model loaders (wave 20) | `0x8067AE50..0x80696D50` | eleven heap-allocating constructors and seventeen BRRES model loaders from the `circle_ground`/`obj_dokan`/`koopaJr`/`block_ice`/`sandpillar` families |
//! | Stage-actor constructors, loaders and lifecycle (wave 21) | `0x806969B0..0x806B1730` | sixteen heap-allocating constructors, six in-place constructors, five BRRES model loaders (`koopa_clown`, `boss_ef_attack`, `kanban_yajirushi`, `lift_katamukiyuka`, `kazan_rock`) and three lifecycle bodies |
//! | `wendy`/Ludwig actors and unnamed palette family (wave 23) | `0x806B53F0..0x806B9930` | unnamed palette/state family, three vtable/name helpers, the `0x1730`-byte `wendy` actor and a `0x6D8`-byte Ludwig magic-attack effect actor |
//! | Koopa attack, jump and ship actors (wave 24) | `0x806B9C60..0x806BFB80` | two effect actors (`boss_ef_attack`/`koopa_attack`/`Wm_ko_fireattack`), the `0xC50`-byte `jump_st`/`jumpA`/`jump_ed` state machine and the `KoopaShip` constructor/BRRES loader |
//! | Ship tail, Larry/Lemmy bosses and lifts (wave 25) | `0x806BF2C0..0x806C8AD0` | `KoopaShip` transform/callback-array tail, the Larry boss start-up/attack/spawn bodies, the Lemmy axle (`boss_lemmy_ashiba`) constructors and loaders, and the `test_lift`/`lift_dokan` elevator actors |
//! | Zen-yogan, huriko lifts and `0x9B38` manager (wave 26) | `0x806C9080..0x806CD720` | `lift_zen_yogan_down` constructors/loader/init/callback, `lift_huriko` axle and hand constructors, rider counts, chain loaders and player-mask queries, plus the first bodies of the unnamed `0x9B38`-byte lift actor |
//! | `remo_lift_up` actor and twin manager (wave 27) | `0x806CD210..0x806D0820` | the twin `0x9B38` manager constructor, the `remo_lift_up` constructor/destructor/model loader, pose and height selectors, three part-attachment helpers, parameter tween, per-frame update and the achievement/effect/retarget helpers |
//! | `remo_lift`/`remo_lift_line` lifts and single-pane loaders (wave 28) | `0x806D12F0..0x806E9E90` | the two rope-lift actors, the four `lift_suisha` `ashiba` sub-blocks and ten single-pane lift loaders |
//! | Props, mini-game parts and boss-block loaders (wave 29) | `0x806EF6A0..0x8071FC40` | `manjirou`, `bros_mega`, balloon, mouse-hole, Koopa Jr spike, flashlight, nut, boat-light, Iggy, Kameck/Larry/Ludwig/Morton/Roy boss-block, snow, magma, bolt, water-screen and otehon bodies |
//! | Box-iron-machine / warp-cannon actors (wave 31) | `0x8074E120..0x8074FF90` | the unnamed actor spawner, the `box_iron_machine` constructor/loader/update/effect bodies, and the warp-cannon constructor, loader, capture checks, player masks and five effect phases |
//! | Cannon-like tail, water float and wire fences (wave 32) | `0x80750BF0..0x80757220` | the `0x528`-byte cannon-like constructor and spawn/find tail, the `obj_waterfloat` constructor/loader pair, and the `kanaami_enkei`/`kanaami_urakabe`/`kanaami2`/`remo_kanaami` constructors, BRRES loaders, transforms, sweep animation, sound and burst helpers |
//! | Bolt actor and `lift_torokko` family (wave 33) | `0x806E9F40..0x806EC080` | the `0x700`-byte `g3d/bolt.brres` actor (player-mask queries, factory, start-up, transform, attack/collision phases, draw, screen range, state dispatch and destructor) and the `lift_torokko` constructor/destructor/loader family |
//! | `dFileSelect` state handlers (wave 38) | `0x80615800..0x80617700` | the `fileSelectBase` layout loader, slot query/pane writer, index-clamp and reset bodies, three input handlers and the remaining pane/animation and state-transition handlers |
//! | Killer projectile and launcher (wave 47) | `0x80767D60..0x80769600` | the `cobKiller`/`cobRotary` model loader, spawn/anchor computation, ten-slot detonation array and the `g3d_killer.brres` launcher with its arming, countdown and burst helpers |
//! | Chikuwa-block rail actor and torch-light tail (wave 48) | `0x80743BA0..0x80747310` | the `daTorchiLight_c` destructor tail, the `obj_chikuwa_block` constructor/transform/destructor bodies, the `g3d/rail.brres` material and animation pass, and the rail-placement actor's reset, camera gate, span scan and record spawner |
//! | `togezo` and `cob` course objects (wave 49) | `0x807840F0..0x80786380` | the `togezo` spiny actor, the `cobToride` fortress-door object with its four-door `cobTorideOpen` loader and door state machine, the `cobTower` and `cobTreasureShip` loaders, and the moving platform's event/phase/target bodies |
//! | Boat-light helper tail (wave 50) | `0x807001C0..0x80702520` | inline-array constructors/destructors, the `+0x30` child-chain walk, palette/colour block, beam transform, light fade and player-switch records |
//! | Number-panel lift actor (wave 51) | `0x806D5110..0x806D6E90` | the `0xF10`-byte panel actor: constructor, three-byte digit-index helpers, eight-byte ridden-slot ring, `+0x3F4` transform writer, `0x5C`-byte motion-array resets and the per-frame dispatcher |
//! | Firepillar and `I_yoshi_egg` actors (wave 52) | `0x807A1FC0..0x807A47A0` | the `cobfirepillar` course actor (`firepillar_loop`, `ef_firepillar` and six state handlers) and an unnamed egg actor (`I_yoshi_egg` model, `Wm_ob_eggbreak_*` bursts, damage-state selector) |
//! | Ship-kyoro actor and pedestal tail (wave 54) | `0x80720230..0x8072ED30` | the Peach-castle block freeing helpers, the `ship_kyoro`/`ship_find`/`carryaway` actor methods, the watch/aim actor tail and the rotating-pedestal state helpers |
//! | mini-game screen body (wave 55) | `0x806204D0..0x80621DC0` | the `miniGameWire` layout loader, record query, digit writer, pane selectors and the title/result/turn-over transition handlers of the screen built by `0x806203d0` |
//! | Giant forest object and Peach-castle actors (wave 56) | `0x807714F0..0x80777670` | the `0x5C7F4`-byte manager with its three inline record arrays and collision queries, plus the `cobPeachCastle` / `peach` actors, their model loaders, transform writers and door/flag pane rebuilds |
//! | Lemmy-ball actor, `choropoo` and flag pole (wave 57) | `0x80670030..0x806753B0` | the `0xC20`-byte Lemmy-ball actor, its animation states and destructors, a `0x6F8`-byte sibling constructor with three player-event handlers, the `choropoo` model loader and transform helpers, and the `Wm_ob_flagget` capture handlers |
//! | `daLineTrain_c` helper tail (wave 58) | `0x806E9E10..0x806EFA90` | the `0x5D8`-byte constructor, the `lift_torokkoA`/`lift_torokkoB` loaders, the cart-array WaitParent/Move handlers, the rider-mask query and the transform/update helpers |
//! | Credit-screen helpers and `MG_kinopio` bodies (wave 59) | `0x80640530..0x8064CC30` | the `dStaffCreditScore_c` column scan, re-latch and message gates, plus the water-bubble animation/span helpers and the `MG_kinopio` transform and release bodies |
//! | Course-select body helpers (wave 60) | `0x80630030..0x806321E0` | the `dMultiCourseSelectContents_c` layout loader, decimal label writer, pane/name refresh, `Wm_2d_multiclear` spawn, animation/flag gates and four release wrappers |
//! | Launcher throw tail and `cobKinopio` actor (wave 61) | `0x80769620..0x8076B4A0` | the launcher slot/meter machine, zone and distance gates, pickup/abort effects, and the `cobKinopio` constructor, BRRES loader, transform, respawn/type-walk helpers and sibling constructor/destructor |
//! | Course-menu member tails (wave 62) | `0x8060D1B0..0x8060FFB0` | the `dCourseSelectMenu_c`, `dCourseTimeUp_c` and `dDateFile_c` layout loaders, pane/animation resets, input handlers, effect writer and element destructors |
//! | `manjirou`, respawn spawner and small helpers (wave 63) | `0x806F0BC0..0x806F8EB0` | the lift actor's aim/wheel/state bodies, the `0x20F` spawn loop and its per-frame driver, the rider-timer class and three constructor/destructor pairs |
//! | Marker actor and `W7_shiroboss_bg` object (wave 64) | `0x80740160..0x80743260` | the four-slot marker actor's record collect/sort/step pipeline and per-player spawn helpers, plus the `0xAA0`-byte `W7_shiroboss_bg` constructor, BRRES loader, array teardown and transform writer |
//! | `Mask_flashlight_obake` tail and `daHandLight_c` (wave 65) | `0x80690030..0x806948F0` | the flashlight effect's spawn record, matrix and release bodies, the hand-light velocity steppers, child-chain walk, N-frame fast-forward and state transitions, and the neighbouring transform/timer/slot helpers |
//! | `character_SV` model tail and `cobHatenaSwitch` (wave 66) | `0x80780510..0x80783CD0` | the per-player scale presets, anchor delta, chain walkers, animation-table selectors, scene attribute probes and the `+0x214` ring pair, plus the `cobHatenaSwitch` constructor, matrix writer, release, state setters and position reader |
//! | Boat-light actor tail (wave 67) | `0x80701C60..0x807053C0` | the light position writer, colour-record bind/claim helpers, beam matrix and `Wm_ob_boat` effect, six-record switch array, fog create/release/tick, mode machine, two-beam writer, four sound records, and the actor's destructor, constructor and counter-gated effect |
//! | `0x8065` destructors and utility bodies (wave 68) | `0x80650020..0x80654700` | nine registered destructor instantiations, the `0x400`/`0x430`/`0x398` constructors and adapter tick, the 40-record spawn ring, the position/angle transform writer, the `Copyrights.brres` loader, the player-speed height step, the chain walk, the `:`-suffix name compare and the event/ground/rider queries |
//! | Crumbling-board family (wave 70) | `0x80682D30..0x80685DB0` | the `Wm_jr_crumble01`/`Wm_jr_crumble02` board: base and derived constructors, full teardowns, two landing-edge reporters, animation-probe registration, the matrix rebuild, effect start/stop, the height/edge steppers, six release instantiations and the `0x18`-byte interface-record pair |
//! | Rotating-cannon tail, unnamed `0x460` actor and treasure-box handlers (wave 71) | `0x80730440..0x8073E360` | the `daRotDokan_c` hit-test/state-switch bodies, the unnamed `0x460`-byte actor's `0x171` spawn and angle/float steppers, and the `daStrongBox_c` item builder, effect emitters, coin cues, landing smoke and rise/close handlers |
//! | `0x8072` actor handlers and `remo_lift_soroban` (wave 72) | `0x80728550..0x8072AE50` | the `0x430`-byte actor's camera-player guards and sound cues, the `0x5F8` `remo_lift_soroban` constructor/release/transform/camera/mask/height bodies, the `0x438` `obj_door` actor's four state handlers, and the `0x5A8` actor's release wrapper and rider-slot flag flip |
//! | `otasukeInfo` help screen and screen helpers (wave 73) | `0x807A6B20..0x807A9970` | the `otasukeInfo` layout loader, six-textbox message writer, yes/no and window animations, mode transitions, confirm/back handlers and five release wrappers, plus a projected position writer, a model/animation binder, an in-place constructor and a global-gated reset |
//! | Ship actor tail and forest-manager dial lists (wave 75) | `0x807700F0..0x807731E0` | the `propellerFront`/`cobKoopaShip` pane rebuild, two state machines and the arrival/warp machine of the ship actor, its `togezo` model loader, matrix writer and range tests, plus three 0xA8-byte dial lists owned by the `0x5C7F4`-byte manager (reset, append, rebuild, empty test and clip bind) |
//! | Course-in screen members and movie-scene tail (wave 76) | `0x807B1800..0x807B6D60` | the course-in destructor variants, armed-actor step, archive mount and re-open, layout-presence query, `Stage` path restore, player-count publish, four-player archive mask, object-kind effect map and timer start, plus the game-over layer/input helpers and the movie-scene unmount, constructor, teardown, minimal screen and archive opener |
//! | Mode-select and model-play screen members (wave 77) | `0x80622EB0..0x80625FF0` | the `dModeSelect_c` destructor pairs, `modeSelect.arc` loader, pad-query gate, text-box scroll clamp, row animation swap, controller-driven row cursor and four `StateID_*` transitions, plus the model-play screen's destructor pairs, `modelPlayBase.arc` loader, coin recount, `Wm_2d_moviecoinvanish` spawn, coin-spend handler and seven animation/state gates |
//! | Bubble actor, `cobCannon` and `cobCastle` (wave 78) | `0x8075C930..0x8075F1C0` | the bubble actor's ring push/age bodies, player-box pickup gate, `g3d/bubble.brres` and `character_SV` model loader, plus the `cobCannon` constructor/execute/loader/transform quartet and the `cobCastle` four-door `cobCastleOpen` loader with its constructor and transform writer |
//! | Ludwig lift and Morton pillar member bodies (wave 79) | `0x80714150..0x807160B0` | the `0x890`-byte Ludwig lift actor's constructor, curve driver, latches, transform writer, `Wm_lu_liftspark` spawn, three per-frame steps and destructor, plus the `0x7C8`-byte Morton pillar's constructor, landing handler, frame step, transform writer, `Wm_mo_pillarhit` effect and two-stage pillar spawn |
//! | Results-screen score table and state handlers (wave 81) | `0x8063B680..0x8063D3F0` | the `pointResultMulti_18.brlyt` loader, the 10 x 42 score-table helpers, the save-data import and profile probe, the pane gate and the state handlers registered by [`fn_8063d7a0`] |
//! | Lemmy-ball helpers, flag-pole tail and Larry effect actor (wave 82) | `0x80670BB0..0x8067A8B0` | two `daCastleLemmyBall_c` member bodies, the flag-pole animation-state tail (`swing`, `swing_sea`, `wait_sea`) with its block binders and collision gate, and the `boss_ef_attack`/`larry_attack` effect actor with its constructor, loader, transform, `Wm_la_magicattack` dispatch and release wrappers |
//! | Rider-platform tail and `0x8065` motion actor (wave 92) | `0x80654600..0x8065A0E0` | the `Wm_en_quicksand` effect, per-slot anchor, occupancy aging, rider pick and three-way landing spawn of the `0x8065` platform, its constructor, driver, release, mover step, re-entry, detach, direction probe, per-player restore and registered callback, plus an unrelated actor's release pair, chain walk, name compare, `0x478`-byte constructor, matrix rebuild, volume test and four motion handlers |
//! | Sled-brake actor and `+0x544` model lift (wave 93) | `0x8070A220..0x8070C7A0` | the sled-brake actor's driver, two transform writers, travel-range reset, `sled_to_L`/`sled_to_R` bind, `Wm_ig_liftbrake` sound pair, phase/anchor queries, brake step, state reset and four releases, plus the rail-colour refresh, reference axis, height limiter, `Wm_en_landsmoke` contact effect, `Wm_ig_bite` tick, `0x564`/`0x565` reports, `Wm_ob_witchcraft` spell and two model binds |
//! | Rider-sensing lift island, three copies (wave 94) | `0x806D9810..0x806DCE40` | the first copy's ramp rebuild, per-player model placement, two-pass and three-rig part placement, contact volumes, rider drop/tick, load classifier, four state handlers and teardown; the second copy's rider recount/board resize, flag clears, frame step, presence query, detach body, motion stop/restart and heading copy; the third copy's `test_lift` loader, contact-scan steering, constant restore, steering clamp, model matrix rebuild, release wrapper and `0x728`-byte constructor |
//! | `hashigo`/axle helper tails and sibling actor family (wave 105) | `0x806C07D0..0x806C6770` | the `hashigo` interface destructors, chain walk and `:` name compare, five registered destructors and four clip starters of the `0x806C40xx` sibling family, the per-character ball reset and floor release, and the `boss_lemmy_ashiba` interface getter, `0x6A8` allocator wrapper and two animation releases |
//! | Warp-cannon tail, water-rail family and castle-door tail (wave 106) | `0x80750000..0x8075FD00` | the warp cannon's quarter-turn angle handler, camera/world blend, model bind, destructor and three release wrappers; the `0x570`-byte water-rail constructor, height publisher, `0x1DC` owner walk and two path-advance bodies; and the `cobCastle` door timer, `0x29D` open effect, `Koopa` bone record, position offsetter and `0x80814EF8` constructor |
//! | Multi-pane slide actor tail (wave 108) | `0x80672E20..0x806790D0` | the chain walk and `:` name compare of the Lemmy throw-ball sibling, then the slide actor's box tick, `Wm_en_burst_m`/`Wm_en_burst_s` pane burst, camera-window test, four-entry scale ring, `0xB4`-frame countdown, `Wm_en_obakedoor` landing handler, `+0x52F` partner scan and adoption, and the six partner-handle handlers that drive the pane positions and state ids `0x8082A018`..`0x8082A1D8` |
//! | `0x806E` object families (wave 109) | `0x806E08A0..0x806EEE20` | the `0x708`-byte kind-`0x1F7` actor constructor/teardown/search, the four-slot rail actor and its two `lift_zen_kaiten_kanaami` builders, the `0x598`-byte lift with its range/callback plumbing and `Move`/`Vanish` capture handlers, and the character carrier's state query, rider adoption, contact lift test, fall update, landing bodies and rider position copy |
//! | Character-change contents tail and result-screen tail (wave 111) | `0x80632650..0x80637050` | the `characterChange_70.brlyt` loader, ten-pane bind, per-player pane placement, seat bookkeeping, confirm/exit/cursor handlers and close body of the screen built by [`fn_80631fe0`], plus the `pointResultDateFile_29.brlyt` loader and four-panel score writer |
//!
//! ## Start here
//!
//! [`fn_80600160`] is the smallest complete entry: it links one registry node.
//! [`fn_80600180`] walks the same list. For gameplay, start with
//! [`fn_80601380`] (arrow state machine) or [`fn_80601d80`] (select-screen
//! constructor), then follow the calls down to [`fn_80602460`]
//! (choose the first free player slot) and [`fn_80603260`] (preview cycling).
//! For the state-object family, start with [`fn_806510c0`] (the one explicit
//! `daBigShell_c::StateID_Wait` registration) and then read
//! [`fn_806511d0`] (its destructor) and [`fn_80651390`] (the adjacent
//! `0x3E0`-byte constructor). For wave 5, start with [`fn_80634cf0`] and
//! [`fn_8063f850`] (the two select-screen tables), then [`fn_807a4930`]
//! (Yoshi-egg states) and [`fn_80735030`] (ship gear). For the wave-4 stage
//! actors, [`fn_8066a820`] (cannon pipe states) and [`fn_80759c60`] (2-D
//! player states) are the two largest state tables; [`fn_80725bc0`] and
//! [`fn_80727d60`] are the POW and
//! prop block tables. For wave 7, start with [`fn_80679200`]
//! (`daElasticKinoko_c`, nine states) or [`fn_8073e560`] (`daStrongBox_c`,
//! eight states); [`fn_807531d0`] and [`fn_807540e0`] are the two largest
//! water-actor constructors and [`fn_80730af0`] shows the rotating-pipe shape.
//! For wave 9, [`fn_806e0fb0`] is the smallest complete table example and
//! [`fn_80787630`] the largest; [`fn_80721030`] and [`fn_80787990`] are the
//! two in-place constructors. For wave 10, start with [`fn_80664ba0`] (five
//! Koopa Jr demo states) or [`fn_80666260`] (the rubble timing block);
//! [`fn_80778c20`] is the largest table (nine sand-pillar states), and
//! [`fn_806f9e20`] shows the recovered in-place model initialiser. For wave 11,
//! [`fn_806a0b30`] is the largest new table (eight clown states) and
//! [`fn_80672500`] shows the only table that also builds an element array.
//! For wave 12, [`fn_8060cbe0`] is the smallest new table example;
//! [`fn_8060f490`] shows the two-array constructor and [`fn_80673830`] the
//! throw-ball table that reuses the Lemmy context/array helpers. For wave 13,
//! [`fn_80627660`] and [`fn_807af240`] are the smallest new tables,
//! [`fn_806441e0`] is the only table with a class-name/configuration prelude,
//! and [`fn_80644b30`] shows the stock-item layout loader. For wave 14,
//! [`fn_80614f40`] is the smallest new table (five `dEventOpeningTitle_c`
//! states) and [`fn_806393f0`] the largest (sixteen `dPointResultDateFile_c`
//! states); [`fn_80636900`] shows the constructor that also builds a
//! four-element helper array. For wave 17, [`fn_8064a6d0`] is the clearest
//! model loader (BRRES, pane, animation), [`fn_806856e0`] the largest new
//! in-place constructor, and [`fn_80764270`] the smallest class registration.
//! For wave 20, [`fn_80680610`] shows the model-pair loop, [`fn_80690850`] the
//! model/clip/animation sequence, and [`fn_80694640`] the largest constructor
//! (ten-entry callback table and three clip blocks). For wave 21, start with
//! [`fn_806969b0`] (`I_ship_key` constructor), then [`fn_8069dce0`] (the
//! `koopa_clown` loader with three clip blocks) and [`fn_806ab6e0`] (the
//! largest new in-place constructor); [`fn_806a6230`] is the matching
//! destructor. For wave 23, start with [`fn_806b6de0`] (the `wendy` actor
//! constructor with six inline arrays) and [`fn_806b8e70`] (the `0x6D8`-byte
//! Ludwig effect actor), then read [`fn_806b9040`] for the model binding. For
//! wave 24, start with [`fn_806babc0`] (the `boss_ef_attack`/`koopa_attack`
//! model loader), then [`fn_806bce60`] (the largest jump-state machine) and
//! [`fn_806bf680`] (the `KoopaShip` constructor with six callback tables).
//! For wave 25, start with [`fn_806c0010`] (the four `KoopaShip` callback
//! arrays), then [`fn_806c5ee0`] (the `boss_lemmy_ashiba` loader) and
//! [`fn_806c85d0`] (the two-part `lift_dokan` loader); [`fn_806c1820`] is the
//! Larry actor's start-up body. For wave 26, start with [`fn_806c9100`] (the
//! `lift_zen_yogan_down` loader), then [`fn_806cae40`] (the `lift_huriko`
//! loader) and [`fn_806cc480`] (the rider count that both lift families use);
//! [`fn_806cd050`] is the unnamed `0x9B38`-byte manager constructor. For wave
//! 27, start with [`fn_806cde60`] (the `0x9B18`-byte `remo_lift_up`
//! constructor), then [`fn_806cf880`] (its BRRES loader) and
//! [`fn_806ceb40`] (the state initialiser that binds the three parts); the twin
//! manager constructor is [`fn_806cd210`]. For wave 28, start with
//! [`fn_806d15a0`] (the `0x560`-byte `remo_lift` constructor) and
//! [`fn_806d1b10`] (its BRRES loader), then [`fn_806d2870`] for the
//! `0x650`-byte `remo_lift_line` actor and [`fn_806d31b0`] for its loader;
//! [`fn_806e2320`] shows the four-block `lift_suisha` hand-off. Wave 30 adds
//! 30 functions from the address window above the wave-29 pass: nine
//! constructors (starting with [`fn_80723c30`], `block_pow`) and twenty-one
//! `g3d/*.brres` loaders and helpers, from the `block_fly` loader
//! [`fn_80726af0`] through the rotating-pedestal family ([`fn_8072e460`],
//! [`fn_80733a40`], [`fn_80731550`]) to the deep-sea light loader
//! [`fn_8073b020`] and the treasure-box loader [`fn_8073d340`]. Wave 31 adds
//! 30 functions from `0x8074E120..0x8074FF90`: the unnamed `0x3A0`-byte actor
//! spawner ([`fn_8074e120`] and its count/respawn methods), the
//! `box_iron_machine` constructor/loader/update/effect pair
//! ([`fn_8074e7d0`], [`fn_8074e8d0`], [`fn_8074e980`], [`fn_8074ea10`]), and
//! the `warp_cannon` constructor and loader ([`fn_8074edb0`],
//! [`fn_8074f1a0`]) with its capture checks, player masks and five effect
//! phases. For wave 31, start with [`fn_8074e120`] (the spawner), then read
//! [`fn_8074e8d0`] (`box_iron_machine`) and [`fn_8074f1a0`]
//! (`warp_cannon`); [`fn_8074f410`] and [`fn_8074f580`] are the capture
//! eligibility and player-count checks. Wave 32 adds 30 functions from the
//! continuing `0x80750BF0..0x80757220` window: the `0x528`-byte cannon-like
//! actor ([`fn_80750bf0`], [`fn_80750d20`], [`fn_80750db0`],
//! [`fn_80750e20`], [`fn_80750f20`]), the `obj_waterfloat` pair
//! ([`fn_80752100`], [`fn_807525e0`]), and the wire-fence family
//! ([`fn_807550e0`], [`fn_80755740`], [`fn_80755820`], [`fn_80755d30`],
//! [`fn_80756830`], [`fn_80756c70`]). Start with [`fn_80750bf0`] and
//! [`fn_807550e0`] for the two actor shapes. Wave 33 adds 30 functions from
//! the `0x806E9F40..0x806EC080` window: the `0x700`-byte `g3d/bolt.brres`
//! actor - its player-mask queries ([`fn_806e9f40`], [`fn_806ea030`]),
//! factory, start-up and transform ([`fn_806eab20`], [`fn_806ea110`],
//! [`fn_806ea330`]), attack and collision phases, draw, screen-range
//! registration, the destructor [`fn_806ea9a0`] and the state-dispatch
//! bodies - plus the `lift_torokko` constructor family ([`fn_806ebc40`]) with
//! its loader [`fn_806ec080`]. Start with [`fn_806eab20`] (the actor shape)
//! and [`fn_806eb880`] (its teardown). Wave 38 adds 30 functions from the
//! `0x80615800..0x80617700` `dFileSelect_c` block: the `fileSelectBase`
//! layout loader ([`fn_80615800`]), the slot query ([`fn_80615b50`]) and
//! pane writer ([`fn_80615bd0`]), the index-clamp helper ([`fn_80615e80`]),
//! the slot-state reset ([`fn_80615f00`]), the three input handlers
//! ([`fn_80616590`], [`fn_80616ea0`], [`fn_80617440`]) and the remaining
//! pane/animation and state-transition handlers. Start with
//! [`fn_80615800`] (the loader) and [`fn_80615e80`] (the shared index
//! walk), then read [`fn_80616590`] for the full input flow. Wave 47 adds the
//! Killer family: start with [`fn_80768800`] (the launcher constructor), then
//! [`fn_80768d70`] (its model loader) and [`fn_80769040`] (the fire/countdown
//! hand-off); [`fn_80767e20`] is the projectile's two-variant model loader.
//! Wave 48 adds the `obj_chikuwa_block` rail actor: start with [`fn_80744b10`]
//! (the `0x18C`-byte constructor), then [`fn_80744dc0`] (the BRRES and
//! animation binding) and [`fn_80745550`] (the `g3d/rail.brres` pass);
//! [`fn_80746560`] is the span scan whose records [`fn_80746890`] fills.
//! Wave 50 continues the same boat-light family: [`fn_80701a00`] and
//! [`fn_80701b10`] are the two inline-array constructors, [`fn_80701c90`] and
//! [`fn_80701d10`] the palette state, [`fn_80702110`] the beam transform, and
//! [`fn_80702520`] the player-switch debounce. Wave 51 opens the number-panel
//! lift actor with [`fn_806d5290`] (the `0xF10`-byte constructor) and
//! [`fn_806d6d50`] (the per-frame dispatcher); read [`fn_806d53f0`] and
//! [`fn_806d5540`] for the two record formats, then [`fn_806d5c60`] for the
//! digit roll that the dispatcher feeds. Wave 54 starts with [`fn_80721140`]
//! (the `ship_kyoro` destructor) and [`fn_80721e20`] (its per-frame update);
//! [`fn_807219f0`] shows the `face_1` bone attach and [`fn_8072f9d0`] the
//! lazy direction table of the watch/aim actor. Wave 71 starts with
//! [`fn_8073d4d0`] (the seven-slot item model builder) and [`fn_8073dc50`]
//! (the coin-wait hand-off), then follows the two collectors
//! [`fn_8073e130`] (the rise counter) and [`fn_8073e280`] (the effect
//! re-emitter); the rotating-cannon cluster opens at [`fn_80730440`].
//! Wave 72 starts with [`fn_80728bf0`] (the `0x5F8` `remo_lift_soroban`
//! constructor) and [`fn_80729820`] (its height-accumulator update), then reads
//! [`fn_80729490`] for the `change_mark_A` bind and [`fn_80728fe0`] for the
//! recursive player mask; the two neighbouring small-actor families open at
//! [`fn_80729e30`] and [`fn_8072a760`]. Wave 76 starts with [`fn_807b1ee0`]
//! (the layout-presence query) and [`fn_807b2b10`] (the object-kind effect
//! map); [`fn_807b1c20`] shows the archive mount and [`fn_807b4de0`] the
//! movie-scene constructor whose teardown is [`fn_807b4ee0`]. Wave 81 starts
//! with [`fn_8063b680`] (the results-screen layout) and [`fn_8063bc90`] (the
//! profile rank lookup), then reads [`fn_8063ca70`] for the reveal grouping and
//! [`fn_8063ce40`] for the rise step. Wave 82 starts with [`fn_80670bb0`]
//! (the Lemmy-ball colour slot) and [`fn_80675c10`] (the flag-pole exit gate),
//! then reads [`fn_8067a1e0`] for the `boss_ef_attack` loader and
//! [`fn_8067a750`] for the magic-attack dispatch.
//!
//! ## Object layouts used below
//!
//! These offsets are `// inferred:` from repeated use in the same cluster; the
//! REL has no debug types.
//!
//! Registry node (8-byte aligned, 12 bytes):
//! `+0x00` next, `+0x04` callback, `+0x08` context argument.
//!
//! Character-change select screen object (`fn_80601D80` allocates `0x2F4`
//! bytes): `+0x60` vtable, `+0x70` NW4R layout, `+0x74` owner/manager,
//! `+0x78` parent screen, `+0x7C` player-view array, `+0x90` second layout,
//! `+0x208`/`+0x228` interface objects, `+0x250..+0x260` arrow states,
//! `+0x278..+0x28C` arrays of four slot pointers/state words, `+0x2D8`
//! selected slot index (-1 = none), `+0x2E0` preview id, `+0x2EC` timer.
//!
//! `daBigShell` actor (the model loader [`fn_80650e60`] reaches fields through
//! `+0x4F4`, so the object is larger than `0x3E0` bytes): `+0x60` vtable,
//! `+0x3D4` resource accessor, `+0x3F0` model holder, `+0x3F4..+0x4F4` five
//! 0x40-byte model-part objects, `+0x5DC` flag.
//!
//! Separate `0x3E0`-byte object built by [`fn_80651390`] (class identity
//! unknown; **not** the `daBigShell` actor): `+0x60` vtable `0x807E5328`,
//! `+0x394` interface vtable installed by the shared base constructor
//! `0x80066FC0`, `+0x3D0` state/flag word, `+0x3D4` float threshold,
//! `+0x3D8` pointer. The handlers [`fn_806513f0`]..[`fn_80651910`] use exactly
//! these offsets; they are grouped with this object, not asserted to be
//! `daBigShell` methods.
//!
//! `daBgmInterlockingDummyBlockMgr_c` (inferred layout):
//! `+0x60` vtable, `+0x394` interface vtable, `+0x3A4` self, `+0x3AC` helper
//! object, `+0x3E0..+0x3F0` state words. The class name comes from the
//! registration string at `0x807E50E4`; the constructor at `0x806501D0` has no
//! direct class string of its own. The destructor registered with that class is
//! [`fn_80650980`].
//!
//! Wave-64 marker actor (inferred layout, `0x80740160..0x80742800`): four
//! 16-byte player-slot records at `+0x394` (`+0x00` slot index or -1, `+0x04`
//! active byte, `+0x08` float); two 0x20-byte record arrays at `+0x480` and
//! `+0x514` (`+0x00..+0x0E` halfwords, `+0x10` word, `+0x14`/`+0x18` floats,
//! `+0x1C` active byte, `+0x1D` slot index); the sixteen-word pointer arrays at
//! `+0x680` and `+0x714` plus their counts at `+0x7ED` and `+0x881`; the
//! halfword slot words at `+0x430` and `+0x4C4`; the effect snapshot at
//! `+0x4D0`; the four-word per-player handle array at `+0x3D0`; and the
//! matrix `+0x7C` / scale `+0xDC` / sub-object `+0x450` transform group.
//!
//! `W7_shiroboss_bg` object (inferred layout, `0xAA0` bytes, built by
//! [`fn_807429c0`]): `+0x60` vtable `0x8080FF80`, `+0x394` interface vtable,
//! `+0x524` resource accessor, `+0x540` resource handle, `+0x544` model,
//! four `0x5C`-byte controllers at `+0x584` and four `0xE4`-byte records at
//! `+0x6F4`. The model file is `g3d/W7_shiroboss_bg_U.brres` with the pane
//! `W7_shiroboss_bg_U`.
//!
//! Wave-31 objects (inferred layouts): the spawner uses `+0x04` flags,
//! `+0x394` retry timer, `+0x398` watched-actor mask and `+0x39C` mode. The
//! box-iron-machine actor uses `+0x3D4` accessor, `+0x3F0` resource, `+0x3F4`
//! model, `+0x518` height and `+0x51C` effect timer. The warp cannon uses
//! `+0x3D0` accessor, `+0x3EC` resource, `+0x3F0` model, `+0x430` clip,
//! `+0x468` language/number pane group, `+0x6A4` player mask and `+0x6A5`
//! phase countdown.
//!
//! Wave-71 objects (inferred layouts): the rotating-cannon tail uses the state
//! object at `+0x394` and the shared descriptor table of [`fn_807306f0`]. The
//! unnamed actor behind `0x80732B90..0x80733240` (a neighbouring constructor,
//! `0x807327D0`, allocates `0x460` bytes) uses `+0x394` state object, `+0x3D0`
//! child-slot array, `+0x38F` spawn-type byte, `+0x430` direction flag, `+0x434`
//! halfword rate index, `+0x438` float rate index, `+0x440` one-shot latch,
//! `+0x448` halfword angle, `+0x44C`/`+0x450` float limits and `+0x454`
//! accumulator. The `daStrongBox_c` handlers use `+0x408` model holder,
//! `+0x410`/`+0x450`/`+0x490` animation blocks, `+0x530`/`+0x658`/`+0x780`
//! effect owners, `+0x8A8..+0x8B8` the item position and rise speed, `+0x8C0`
//! the effect anchor, `+0x8D4` the spawned item handle, `+0x8D8` the ground
//! offset, `+0x8DC` the item index, `+0x8E0` the `open`/`wait` variant, `+0x8E8`
//! the required reader count and `+0x8EC..+0x905` the counters and
//! landing/collect flags.
//!
//! Wave-72 objects (inferred layouts): the `0x5F8`-byte `remo_lift_soroban`
//! actor built by [`fn_80728bf0`] keeps its model holder at `+0x3F0`, the
//! `change_mark_A` clip at `+0x430`, a follow-animation block at `+0x468`
//! (vtable `0x80329548`), a stream helper at `+0x494`, the position driver at
//! `+0x4F4`, and the height group `+0x5E0` (step), `+0x5E4` (offset), `+0x5E8`
//! (height), `+0x5EC`/`+0x5ED` (bind flags), `+0x5EE`/`+0x5EF` (player index and
//! previous index), `+0x5F0` (per-player button mask), `+0x5F1` (countdown) and
//! `+0x5F2` (riding mask). The `0x438`-byte `obj_door` actor built by
//! [`fn_80729fb0`] uses the same `+0x394` interface object, the clip targets
//! `+0x430`/`+0x434` and the interface owner at `+0x560`. The `0x5A8` actor
//! built by [`fn_8072a8e0`] adds four 8-byte records at `+0x584` (`+0x584`
//! candidate word, `+0x588` owner word, flipped through the rider byte
//! `+0x38F`).
//!
//! Wave-74 pass (`0x8061` bucket, `0x80610FF0..0x80614D40`): the member tail of
//! two course screens plus the opening-title animation tail. The first screen
//! is the one constructed by [`fn_80610f40`]; its loader [`fn_80611270`] takes
//! `demoMessage/demoMessage.arc` and `demoMessage_01.brlyt`, keeps the layout at
//! `+0xB0`, the interface at `+0x74`, the pane/textbox handles at
//! `+0x244..+0x25C` and the page state word at `+0x260`, so the class is
//! `// inferred:` to be the demo-message screen whose state table is
//! [`fn_80611960`]. The second is the `draw/draw.arc` screen constructed by
//! [`fn_80611e00`] (layout `+0x70`, interface `+0x208`, art pane `+0x244`,
//! flags `+0x24D..+0x250`). The last cluster holds `dEventOpeningTitle_c`
//! handlers (`openingTitle/openingTitle.arc`, layout `+0x70`, interface
//! `+0x208`, latches `+0x275`/`+0x276`).
//! Wave 75 adds 26 functions from the `0x8077` bucket. Two clusters: the tail of
//! the ship actor whose panes are `propellerFront` and `cobKoopaShip` and whose
//! model is `g3d/togezo.brres` (`0x807700F0..0x807713B0`) - the position step
//! [`fn_807700f0`], the pane rebuild [`fn_807701c0`], the two state machines
//! [`fn_807702a0`] (`+0x478`) and [`fn_807706b0`] (`+0x4A0`), the frame-count
//! helper [`fn_80770620`], the arrival/warp machine [`fn_80770840`] with its
//! side test [`fn_80770970`], the `cobKoopaShip` effect [`fn_807709f0`] and its
//! broadcast [`fn_80770aa0`], the re-activation [`fn_80770b20`], the published
//! position/flag refresh [`fn_80770c50`] and range test [`fn_80770d90`], the
//! constructor [`fn_80770fd0`], the model loader [`fn_80771240`], the matrix
//! writer [`fn_807712f0`] and the scale reset [`fn_807713b0`]; and eight members
//! of the `0x5C7F4`-byte manager built by [`fn_80771540`]
//! (`0x80772AD0..0x807731E0`) - the dial-entry wrap [`fn_80772ad0`], the list
//! reset [`fn_80772d90`], append [`fn_80772e60`] and rebuild
//! [`fn_80772eb0`], the empty test [`fn_807730e0`], the clip bind
//! [`fn_80773120`], the model-table probe [`fn_807731a0`] and the pending-count
//! publish [`fn_807731e0`]. The bad-instruction callee `0x80770BE0` is skipped.
//! Wave 80 adds 28 functions from the `0x806E` bucket. Three clusters: the
//! `lift_suisha` rider-lift tail at `0x806E20B0..0x806E2FD0` - the block
//! reset/destructor pair [`fn_806e20b0`]/[`fn_806e2100`], the stage start
//! [`fn_806e2180`], the four `0xE0`-byte planks at `+0x430` with their
//! offset/reset helpers, the tilt quantiser and driver
//! [`fn_806e27d0`]/[`fn_806e2e10`], the ground probes
//! [`fn_806e2430`]/[`fn_806e2b10`], the transform writer [`fn_806e2d00`] and
//! the stored-position reset [`fn_806e2fd0`]; the `lift_zen_hammer`
//! constructor [`fn_806e44b0`] and its release helper [`fn_806e4330`]; and the
//! `lift_zen_kaihei` member tail `0x806E4E90..0x806E5680` plus the
//! `lift_zen_shiro` kind search [`fn_806e5d60`] and descriptor copy
//! [`fn_806e5dc0`]. The paired-single dispatchers
//! `0x806E26B0`/`0x806E3090` and the unrecoverable jump-table switch
//! `0x806E4F10` stay as address-only calls.
//! Wave 81 adds 30 functions from the `0x8063` bucket, the member tail of the
//! `dPointResultMulti_c` results screen at `0x8063B680..0x8063D3F0`: the
//! `pointResultMulti_18.brlyt` loader [`fn_8063b680`], the score-table helpers
//! (row index [`fn_8063b8d0`], frame counter [`fn_8063bba0`], style writer
//! [`fn_8063bbd0`], rank lookup [`fn_8063bc90`], best-score scan
//! [`fn_8063bd90`], row/column probe [`fn_8063bec0`], discount pass
//! [`fn_8063bf30`]), the save-data import [`fn_8063c160`] and profile probe
//! [`fn_8063c360`], the pane/animation gate [`fn_8063c440`], and the state
//! handlers `0x8063C520..0x8063D3F0` that raise the descriptors registered by
//! [`fn_8063d7a0`]. The two per-player placement writers
//! `0x8063B900`/`0x8063BA50` stay as address-only calls because their
//! paired-single register state is not recoverable.
//! Wave 82 adds 27 functions from the `0x8067` bucket, the three runs wave 57
//! left untranslated. Two `daCastleLemmyBall_c` member bodies open the pass: the
//! `+0x544` colour-slot writer [`fn_80670bb0`] and the ball-size multiplier
//! [`fn_80670f10`]. The flag-pole actor built by [`fn_806749c0`] then gains its
//! animation-state tail at `0x80675620..0x806762a0`: the capture hand-off
//! [`fn_80675620`], the two clip binders [`fn_806756b0`]/[`fn_80675720`], the
//! `swing`/`swing_sea`/`wait_sea` states
//! [`fn_80675790`]/[`fn_806758b0`]/[`fn_80675b60`]/[`fn_80675a60`], their two
//! frame steppers [`fn_80675820`]/[`fn_80675af0`], the collision-gated exit
//! [`fn_80675c10`], and the neighbouring `0x420`-byte actor's release
//! [`fn_806760a0`], constructor [`fn_80676220`] and position publisher
//! [`fn_806762a0`]. The last run is the Larry magic-attack effect actor at
//! `0x80679c60..0x8067a8b0`: its two release wrappers
//! [`fn_80679c60`]/[`fn_80679e80`], the `0x5A8`-byte constructor
//! [`fn_8067a000`], the `boss_ef_attack` + `larry_attack` loader
//! [`fn_8067a1e0`], the transform pair
//! [`fn_8067a3e0`]/[`fn_8067a4d0`], the ice-hit burst [`fn_8067a6b0`], the
//! `Wm_la_magicattack` dispatch [`fn_8067a750`], the timeout gate
//! [`fn_8067a7e0`], the sound record [`fn_8067a840`] and the animation
//! re-emitter [`fn_8067a8b0`].
//! Wave 83 adds 30 functions from the `0x8064` bucket, the member tails of the
//! `dStockItem_c` item window, the `dTheEnd_c` ending screen and the
//! `dTimeUp_c` time-up screen. The first run, `0x80641E10..0x80642510`, holds
//! the shared `0x114`-byte element pair [`fn_80641e10`]/[`fn_80641e50`] that
//! the `0x802DC9A0` array builder installs in five different actors, the
//! `stockItem/stockItem.arc` loader [`fn_80642250`], the one-shot
//! initialiser [`fn_806420b0`] with its `0x807C8264` item-id table, the
//! ownership probe helper [`fn_80642340`], the per-frame driver
//! [`fn_80642380`] and the pane-alpha reset [`fn_80642470`]. The second run,
//! `0x80642CC0..0x806437B0`, covers the slot writer [`fn_80642cc0`], the
//! reopen [`fn_80643300`], the four-player seeding [`fn_80643350`], the
//! first-owned-slot scan [`fn_80643560`], the highlight mover
//! [`fn_80643710`] and the commit [`fn_806437b0`]. The third run,
//! `0x80645200..0x806455E0`, is the `dTheEnd_c` body: the
//! `TheEnd/TheEnd.arc` loader [`fn_80645200`], the out-animation reset
//! [`fn_806453e0`], the two draw starts
//! [`fn_80645480`]/[`fn_806455a0`] and the two finished gates
//! [`fn_806454e0`]/[`fn_806455e0`]. The last run,
//! `0x80645F90..0x806463B0`, is the `dTimeUp_c` body: the
//! `timeUp/timeUp.arc` loader [`fn_80645f90`], the free-slot probe
//! [`fn_80646050`], the four player labels [`fn_80646180`], the open restart
//! [`fn_80646240`], the two transition gates
//! [`fn_806462a0`]/[`fn_806463b0`] and the `0x364` sound cue
//! [`fn_80646310`], plus the array-owning destructor [`fn_80646cd0`].
//! Wave 84 adds 29 functions from the `0x806F` bucket, all in the mini-game
//! object family. The behavioural core is the nine-body state machine at
//! `0x806F8EE0..0x806F9410` that drives the `0x398`-byte manager built by
//! [`fn_806f8a70`]/[`fn_806f8ad0`]: the four per-player count credits
//! [`fn_806f8ee0`], the shared timeout gate [`fn_806f8f70`] and its setter
//! [`fn_806f8fc0`], the reset [`fn_806f9010`], the five-state driver
//! [`fn_806f9060`], the terminal setup [`fn_806f9250`] with its `0x8015F140`
//! tween [`fn_806f92f0`], the restart [`fn_806f93b0`] and the four-state driver
//! [`fn_806f9410`]. Around it the pass takes six identical
//! `0x8015F800`+`0x802B9280` state destructors ([`fn_806f2cd0`],
//! [`fn_806f50a0`], [`fn_806f5f00`], [`fn_806f7280`], [`fn_806f8d50`],
//! [`fn_806f8d90`]), two heap-allocating wrappers
//! ([`fn_806f7400`]/[`fn_806fc9c0`]), six `0x802DCBFC` in-place forwarders
//! ([`fn_806f51c0`]/[`fn_806f51f0`], [`fn_806f8a10`]/[`fn_806f8a40`],
//! [`fn_806f9860`]/[`fn_806f9890`]) and five balloon/vehicle members: the two
//! mirror toggles [`fn_806f68f0`]/[`fn_806f6990`], the frame-change gate
//! [`fn_806f7940`], the position-to-mover writer [`fn_806f7a40`], the
//! mover-to-position reader [`fn_806f7ab0`] and the handle-gated release
//! [`fn_806f4b10`]. The class layout this pass relies on is documented in the
//! section comment above [`fn_806f2cd0`].
//!
//! Wave 85 adds 29 functions from the `0x8076` bucket, two neighbouring actor
//! families. The `WS` class built by [`fn_80765d90`] loads the `WS_W_X` /
//! `WS_Select` models into three animation slots and runs nine variants: the
//! three slot loaders [`fn_80766250`]/[`fn_80766340`]/[`fn_80766430`], the
//! `WS_Select` loader with its variant switch [`fn_807665a0`], the pane
//! selector [`fn_807667c0`], the material refresh [`fn_807668b0`], the frame
//! save/restore pair [`fn_80766be0`]/[`fn_80766d20`], the paused-frame driver
//! [`fn_80766df0`] and the ladder transform [`fn_80766f20`] with its two
//! trigonometric offsets [`fn_807669b0`]/[`fn_80766a70`] and the blend helpers
//! [`fn_80766b30`]/[`fn_80766b70`]; the five-pane release is [`fn_80765ba0`].
//! The item class is the `0x210`-byte `I_kinoko` actor: allocator
//! [`fn_80767210`], constructor [`fn_80767240`], destructor [`fn_80767300`],
//! start [`fn_80767390`], the nine-variant model loader [`fn_807675a0`], the
//! `stok_wait*` selector [`fn_80767840`] and the transform writer
//! [`fn_807678c0`]; the neighbouring constructor [`fn_80767a60`] has no
//! reachable string and stays `// unknown:`. The pass also takes the randomised
//! layout of the course object at `0x807656B0..0x80765960` (at least `0xE04`
//! bytes): four
//! transform rebuilds, the 200-record three-float array at `+0x484` and the
//! cached-position copy.
//!
//! Wave 86 adds 30 functions from the `0x8060` bucket, two screen families.
//! The world-collection-coin screen (`0x80606EC0..0x80607680`, 12 bodies) loads
//! `worldCollectionCoin_21.brlyt` in [`fn_80606ec0`], then places its three pane
//! records ([`fn_80607120`]), marks the nine unlocked coin columns
//! ([`fn_806072e0`]) and drives the column cursor ([`fn_80607380`] previous,
//! [`fn_80607430`] next) and the open animations ([`fn_806074e0`],
//! [`fn_80607590`]); [`fn_80607680`] rebuilds all 24 column records through
//! [`fn_80607620`], and [`fn_80606fb0`]/[`fn_80606ff0`]/[`fn_806070c0`] are its
//! query, teardown and readiness gates. The `dContinue_c` member bodies
//! (`0x8060A350..0x8060B440`, 18 bodies) load `continue.arc` in
//! [`fn_8060a350`], recompute the four per-player availability records
//! ([`fn_8060a840`]), bind their count panes ([`fn_8060a720`],
//! [`fn_8060a7b0`]), publish the counts ([`fn_8060b330`]) and run the
//! count-up transition ([`fn_8060ad60`], [`fn_8060af20`]) with the timer gate
//! [`fn_8060b1e0`]; the remaining state gates forward to the `0x8082xxxx`
//! descriptors recorded by wave 14. [`fn_8060a950`] is deferred (see
//! `docs/COVERAGE_WAVE86_BASES.md`) and is called by address.
//!
//! Wave 87 adds 29 functions from the `0x8074` bucket, two screen-rectangle
//! actor families plus four small allocator constructors. The first family
//! (`0x80749510..0x8074A390`) caches a player's screen-space rectangle with
//! `0x8008E890` in [`fn_80749510`], tests points against it ([`fn_80749650`]),
//! asks whether any active player overlaps it ([`fn_807495b0`]), keeps the
//! five-entry slot history ([`fn_807496b0`]) with its nibble-derived timers
//! ([`fn_807496e0`], [`fn_80749710`]), de-duplicates the five slot indices
//! ([`fn_807498c0`]), and copies a player's position by slot
//! ([`fn_80749c00`]); [`fn_8074e380`] counts a child chain, [`fn_8074a380`]/
//! [`fn_8074a390`] return the shared `0x80377A04` constant, and
//! [`fn_8074a1b0`] is the family's release helper. The second family
//! (`0x8074B1F0..0x8074D940`) repeats that shape with the rectangle at
//! `+0x408`/`+0x433`: [`fn_8074b770`] and [`fn_8074c280`] are the overlap
//! queries, [`fn_8074ba10`] the slot-distance test, [`fn_8074c350`] the slot
//! compaction, and [`fn_8074c1f0`]/[`fn_8074d940`] the duplicate-character
//! gates. [`fn_8074b390`] walks a five-link child chain, [`fn_8074b470`]
//! compares a class name after its last colon, and
//! [`fn_8074b590`]/[`fn_8074c0b0`]/[`fn_8074d1c0`]/[`fn_8074d6a0`] are the
//! four small allocators of the family. [`fn_8074d9d0`] returns the camera-
//! relative height difference and [`fn_8074db10`] an eight-step counter. The
//! paired-single (GQR) neighbours of both families are deferred; see
//! `docs/COVERAGE_WAVE87_BASES.md`.
//!
//! Wave 88 adds 30 functions from the `0x8069` bucket: the sand-pillar actor at
//! `0x80694A70..0x806960F0` and its release/RTTI neighbours. The actor owns a
//! ten-entry target ring at `+0x548` (stride `0x154`) whose live count is
//! `+0x544`; [`fn_80695170`] rejects duplicates, [`fn_80695260`] appends, and
//! [`fn_806950f0`] walks the `+0x12AC` target list. [`fn_80694dc0`] rebuilds
//! the model transform and [`fn_80694eb0`] snapshots the `ef_sandpillar`
//! effect alias. The sign effect is seeded by [`fn_80695b20`] and
//! [`fn_80696050`], spawned by [`fn_80695830`], ticked by
//! [`fn_80695a20`]/[`fn_806960f0`], and resized by
//! [`fn_80695700`]/[`fn_80695760`]/[`fn_806957b0`]; [`fn_80695c20`] drives the
//! climb and the two `Wm_ob_sandpillar` bursts, while
//! [`fn_806955d0`]/[`fn_80695990`] retire the target and the effect holder.
//! Seven identical two-argument release wrappers
//! ([`fn_80693530`], [`fn_80696830`], [`fn_80697550`], [`fn_80698ee0`],
//! [`fn_80698f40`], [`fn_8069d7b0`], [`fn_8069d810`]) and seven twelve-byte
//! name/type getters ([`fn_80698fa0`], [`fn_80698fb0`], [`fn_80698fc0`],
//! [`fn_8069d870`], [`fn_8069d880`], [`fn_8069d890`], [`fn_8069d8a0`]) close
//! the pass. The paired-single neighbours of the ring updater are deferred;
//! see `docs/COVERAGE_WAVE88_BASES.md`.
//!
//! Wave 89 adds 30 functions from the `0x8078` bucket. Three clusters: the
//! shared teardown [`fn_80787ae0`] of the [`fn_80787990`] actor plus its six
//! release wrappers ([`fn_8078b620`], [`fn_8078b840`], [`fn_8078ba60`],
//! [`fn_8078bc80`], [`fn_8078beb0`], [`fn_8078c0d0`]); the `character_SV`
//! object at `0x8078C260..0x8078C990` (the in-place constructor
//! [`fn_8078c260`], the animation binder [`fn_8078c6d0`], the attach helper
//! [`fn_8078c790`], the class-name table search [`fn_8078c840`] and the
//! offset effect spawn [`fn_8078c990`]); and the player-notice state family at
//! `0x8078E680..0x8078F1F0`, whose members share the `+0x1A8`/`+0x1AC`
//! latch, the `+0x1B0` phase byte, the `+0x1B4` countdown, the `+0x1C8`/`+0x1CC`
//! mode pair and the `+0x1D0` test latch, with the four sub-state setters at
//! `0x807982A0..0x807984F0` closing the pass. The paired-single class
//! registrations interleaved with the release wrappers are deferred; see
//! `docs/COVERAGE_WAVE89_BASES.md`.
//!
//! Wave 90 adds 30 functions from the `0x8079` bucket, the opening five
//! `character_SV`-derived actor families of that bucket: the cloud platform
//! (`g3d/jugem.brres`; constructor [`fn_80790470`], loader [`fn_80790840`],
//! release [`fn_807907b0`]); the Koopa-castle door (`g3d/model.brres` with the
//! `cobKoopaCastle`/`cobKoopaCastleOpen` names; constructor [`fn_807911f0`],
//! loader [`fn_807914d0`], start-up [`fn_80791330`], transform writer
//! [`fn_80791610`], state selector [`fn_807916c0`], state clear
//! [`fn_807918b0`] and the `Koopa0` sound [`fn_80791c60`]); the Goomba
//! (`g3d/kuribo.brres`; constructor [`fn_80791e60`], loader [`fn_80792110`],
//! pose update [`fn_807922c0`], variant binding [`fn_80792320`] and animation
//! start [`fn_80792520`]); the walking piranha plant
//! (`g3d/pakkun_walk.brres`; constructor [`fn_80793030`], destructor
//! [`fn_80793110`], loader [`fn_807932f0`], model select [`fn_80793470`],
//! animation attach [`fn_80793570`] and animation start [`fn_80793630`]); and
//! the ivy/vine actor (`g3d/model.brres` with `cobTsuta`; constructor
//! [`fn_80793d60`], destructor [`fn_80793e90`], loader [`fn_80794190`], pose
//! reset [`fn_80794400`], transform attach [`fn_80794480`], start-up
//! [`fn_80794540`] and placement offset [`fn_80794630`]). The paired-single
//! bodies of the same window (`0x80790280`, `0x80792570`, `0x807946D0`) and the
//! model descriptors that precede the loaders were not attempted; see
//! `docs/COVERAGE_WAVE90_BASES.md`.
//!
//! Wave 91 adds 30 functions continuing the `0x8079` bucket from `0x807948A0`:
//! the placement-record start-up [`fn_807948a0`] that shares the
//! `0x8081B4F0` record table; the four-slot `character_SV` player panel at
//! `0x80795140..0x80796180` (in-place constructor [`fn_80795140`], start-up
//! [`fn_807954c0`], the `0x295` child chain [`fn_80795550`] and its teardown
//! [`fn_807955d0`], the presence-mask refresh [`fn_80795620`], the per-slot
//! arm/disable pair [`fn_807957b0`]/[`fn_80795850`], the character refresh
//! [`fn_80795920`], the state guard [`fn_80795a20`], the model writer
//! [`fn_80795c40`], the layout dispatcher [`fn_80795d00`], the two label
//! builders [`fn_80795fe0`]/[`fn_80796180`]); the course-record enemy tail
//! `0x80798510..0x80798D40` (spawn and glow writers, the six-query target scan,
//! wall-name gate, course-tree lookup and the two name accessors); three
//! siblings at `0x8079E4E0..0x8079EDD0`; the three small layout/state bodies
//! `0x8079F260..0x8079F320`; and the `g3d/fugu.brres` actor
//! (`character_SV`; constructor [`fn_8079fbd0`], destructor
//! [`fn_8079fc50`], loader [`fn_8079fe20`]). The truncated body `0x80794BF0`
//! (Ghidra prints only `halt_baddata`) and the state machine `0x80794980` that
//! consumes its result were deferred; see `docs/COVERAGE_WAVE91_BASES.md`.
//! Wave 92 adds 30 functions from the `0x8065` bucket, two clusters. The
//! `0x8065` rider-platform actor tail at `0x80654600..0x806556B0` continues the
//! wave-68 family: the `Wm_en_quicksand` effect body [`fn_80654600`], the
//! per-slot anchor writer [`fn_80654880`], the occupancy aging loop
//! [`fn_80654960`], the two-triple anchor [`fn_806549a0`], the rider pick
//! [`fn_80654a50`], the `0x282`/`0x283`/`0x284` landing spawner
//! [`fn_80654b90`], the constructor [`fn_80654e30`], the per-frame driver
//! [`fn_80654f60`], the release [`fn_80655060`], the mover step
//! [`fn_806551d0`], the re-entry [`fn_80655270`], the detach
//! [`fn_80655300`], the direction/velocity probe [`fn_80655360`], the
//! per-player restore [`fn_806555a0`] and the registered callback
//! [`fn_806556b0`]. The `0x806590B0..0x8065A0E0` group is an unrelated actor:
//! two release instantiations [`fn_806590b0`]/[`fn_80659110`], the constant
//! getter [`fn_80659170`], the `+0x30` chain walk [`fn_80659260`], the
//! `:`-suffix name compare [`fn_80659340`], the `0x478`-byte constructor
//! [`fn_80659460`], the matrix rebuild [`fn_80659730`], the volume test
//! [`fn_806598c0`] and the four motion handlers
//! [`fn_806599d0`]/[`fn_80659b60`]/[`fn_80659d30`]/[`fn_80659ea0`] with the
//! spin clamp [`fn_8065a0e0`], plus the `0x408`-byte allocator
//! [`fn_80655f20`] and the in-place header constructor [`fn_80657150`]. The
//! `0x802DCBFC` stubs (`0x80655EC0`, `0x80655EF0`, `0x80656C90`, `0x80656CC0`,
//! `0x80659400`, `0x8065A810`, `0x8065A840`) stay untranslated; see
//! `docs/COVERAGE_WAVE92_BASES.md`.
//! Wave 93 adds 30 functions from the `0x8070` bucket, two contiguous runs. The
//! sled-brake actor at `0x8070A220..0x8070B3A0` contributes its per-frame driver
//! [`fn_8070a220`], the transform writer [`fn_8070a3b0`] and the adjusted
//! variant [`fn_8070bce0`], the travel-range reset [`fn_8070a4b0`], the
//! `sled_to_L`/`sled_to_R` model bind [`fn_8070a570`] with the
//! `Wm_ig_liftbrake` sound pair [`fn_8070a610`]/[`fn_8070a680`], the phase
//! query [`fn_8070a6e0`], the anchor probe [`fn_8070a740`], the brake step
//! [`fn_8070a7c0`], the animation/state reset [`fn_8070aab0`], the full
//! destructor [`fn_8070ac80`] and the three registered releases
//! [`fn_8070af20`]/[`fn_8070b300`]/[`fn_8070b340`]/[`fn_8070b3a0`]. The second
//! actor at `0x8070BAD0..0x8070C7A0` contributes the rail-colour refresh
//! [`fn_8070bad0`], the reference-point/axis rebuild [`fn_8070bde0`], the height
//! limiter [`fn_8070beb0`] with its target drop [`fn_8070be60`], the
//! `Wm_en_landsmoke` contact effect [`fn_8070c340`], the `Wm_ig_bite` frame tick
//! [`fn_8070c410`], the `0x564`/`0x565` report pair
//! [`fn_8070c4f0`]/[`fn_8070c590`], the `Wm_ob_witchcraft` spell
//! [`fn_8070c600`], the blend stepper [`fn_8070c6d0`], the column offset
//! [`fn_8070c720`] and the two model binds [`fn_8070c060`]/[`fn_8070c7a0`]. The
//! `0x802DCBFC` stubs of this bucket and the paired-single body `0x8070B550`
//! stay untranslated; see `docs/COVERAGE_WAVE93_BASES.md`.
//! Wave 94 adds 29 functions from the `0x806d` bucket, three adjacent copies of
//! the rideable-lift island. The first copy `0x806D9810..0x806DA9B0` contributes
//! the ramp-length rebuild [`fn_806d9810`], the per-player model placement
//! [`fn_806d9870`] with its two-slot wrapper [`fn_806d9990`], the two-pass part
//! placement [`fn_806d99d0`], the three-rig rebuild [`fn_806d9bf0`], the
//! contact-volume requests [`fn_806d9e80`], the rider drop-and-tick pair
//! [`fn_806d9f70`]/[`fn_806da050`], the rider-load classifier
//! [`fn_806da120`], the four state handlers
//! [`fn_806da220`]/[`fn_806da2e0`]/[`fn_806da410`]/[`fn_806da890`] and the
//! teardown [`fn_806da9b0`]. The second copy `0x806DB6E0..0x806DBBD0` adds the
//! rider recount and board resize [`fn_806db6e0`], the four flag clears
//! [`fn_806db9d0`], the player frame step [`fn_806db9f0`], the presence query
//! [`fn_806dba30`], the detach body [`fn_806dbae0`], the motion stop/restart
//! pair [`fn_806dbb20`]/[`fn_806dbb80`] and the heading copy [`fn_806dbbd0`].
//! The third copy `0x806DC5B0..0x806DCE40` adds the `test_lift` loader
//! [`fn_806dc5b0`], the contact-scan steering [`fn_806dc660`], the constant
//! restore [`fn_806dc7e0`], the steering clamp [`fn_806dc850`], the model matrix
//! rebuild [`fn_806dc9e0`], the release wrapper [`fn_806dccc0`] and the
//! `0x728`-byte constructor [`fn_806dce40`]. The paired-single bodies
//! `0x806D9FC0`/`0x806DA520`/`0x806DB340` and the `0x802DCBFC` stubs of this
//! bucket stay untranslated; see `docs/COVERAGE_WAVE94_BASES.md`.
//! Wave 95 adds 30 functions from the `0x806a` bucket. The first cluster is the
//! mounted-rider actor built by [`fn_806a2e00`] (`0x806A2CA0..0x806A5810`): the
//! step/damage dispatch [`fn_806a2ca0`], its destructor [`fn_806a2ec0`], the
//! start-up [`fn_806a3100`], the hit reaction [`fn_806a33e0`], the per-character
//! radius copy [`fn_806a3570`], the `getin` mount [`fn_806a3700`] with its
//! detach twin [`fn_806a3960`]/[`fn_806a4c20`], the orientation rebuild
//! [`fn_806a3a50`], the 224-unit tether [`fn_806a3be0`], the two knock-off
//! queries [`fn_806a3d60`]/[`fn_806a3dd0`], the `ply_change` animation
//! [`fn_806a4030`], the overlap scan and box test
//! [`fn_806a4110`]/[`fn_806a42c0`], the two mounted-state steps
//! [`fn_806a4410`]/[`fn_806a44a0`], the reset [`fn_806a5340`] and the roar cue
//! [`fn_806a5810`]. The second is the destructor [`fn_806a9870`] of the
//! `0x860`-byte actor built by [`fn_806a9740`]. The third is the target seeker
//! at `0x806AF9F0..0x806AFE38`: the two profile walks
//! [`fn_806af9f0`]/[`fn_806afa50`], their combiner [`fn_806afab0`], the pointer
//! and heading writers [`fn_806afaf0`]/[`fn_806afb00`], the re-read
//! [`fn_806afb10`], the adoption [`fn_806afb70`], the follow-state step
//! [`fn_806afd00`] and the helper release [`fn_806afe10`].
//! Wave 96 adds 30 functions from the `0x8066` bucket. Six clusters: the
//! `0x490`-byte four-player placement actor built by [`fn_806629f0`] with its
//! position sort [`fn_80662d30`], the slot/bit queries
//! [`fn_80663180`]/[`fn_80663210`]/[`fn_80663290`], the reset
//! [`fn_806632d0`]/[`fn_80664050`] and the start-up [`fn_80664580`]; the
//! `0x530`-byte transform actor built by [`fn_80665440`] with its writer
//! [`fn_80665750`]; the `0x528`-byte sibling built by [`fn_80666a60`] with its
//! offset writer [`fn_80666d00`] and timer start [`fn_80666e40`]; the
//! ground-state actor's probe [`fn_80667d00`], emitter [`fn_80667de0`],
//! material reset [`fn_80667e20`], frame driver [`fn_80667f60`] and destructor
//! [`fn_80668300`]; the `lift_zen_kaiten` actor (`0x3D8` bytes) with its
//! constructor [`fn_80668480`], matrix writer [`fn_80668720`], variant
//! initialiser [`fn_806687a0`] and destructor [`fn_80668840`]; and the
//! contiguous `0x80669230..0x80669530` rider/board tail (player mask, contact
//! gate, element activate/release/deactivate and its `0x60`-byte array).
//! Wave 97 adds 29 functions from the `0x8068` bucket: the `lift_freehole`,
//! `block_ice` and `gabon_rock` helper tails. The `lift_freehole` `0x470`-byte
//! actor (`0x80689B60..0x80689F40`) contributes the variant lookup
//! [`fn_80689b60`], the target snapshot [`fn_80689bc0`] with the `0x2F0` effect
//! spawn [`fn_80689c10`], the resolve/claim pair
//! [`fn_80689ce0`]/[`fn_80689d40`] and the model transform writer
//! [`fn_80689f40`]. The `block_ice` `0xDA8`-byte actor
//! (`0x8068A290..0x8068AB60`) contributes the release wrapper
//! [`fn_8068a290`], the teardown/rebuild pair
//! [`fn_8068a790`]/[`fn_8068a980`], the `0x69`-kind event gate
//! [`fn_8068aa60`] and the 60-frame launch [`fn_8068ab60`]. The `gabon_rock`
//! `0x720`-byte actor (`0x8068C030..0x8068D510`) contributes the two
//! state-descriptor gates [`fn_8068c030`]/[`fn_8068d330`], the scene-bounds
//! test [`fn_8068c080`], the landing state [`fn_8068c140`] with its radius
//! helper [`fn_8068c400`] and player-colour aim [`fn_8068c450`], the
//! `Wm_en_iron` and landing-smoke emitters
//! [`fn_8068c6b0`]/[`fn_8068c720`], the `throw_rock` clip rebind
//! [`fn_8068c820`], the spawn restore [`fn_8068c8b0`], the attack setup
//! [`fn_8068ca80`] with the duplicated death effect
//! [`fn_8068cc90`]/[`fn_8068ce50`], the two fall updates
//! [`fn_8068cd70`]/[`fn_8068cf30`], the player-slot snapshot [`fn_8068cf90`]
//! and the angle steppers [`fn_8068d450`]/[`fn_8068d510`]. The paired-single
//! body `0x8068C5A0` is called by address only and `0x8068AB10`, which the
//! export truncates with `halt_baddata()`, stays untranslated; see
//! `docs/COVERAGE_WAVE97_BASES.md`.
//! Wave 98 adds 27 functions from the `0x8072` bucket. Two clusters: the
//! carried `block_fly` prop-block state bodies at `0x807263D0..0x80727A30`
//! (the state initialiser that loads `g3d/block_fly.brres` through
//! [`fn_80726af0`], the throw-velocity selectors, the collision-record
//! refresh, the per-frame fall/land updates and the three state transitions),
//! and the rotating-pedestal helper tail at `0x8072DD00..0x8072FE10` (the
//! `0x438`-relative five-effect block, the five bone positions, the arm-tween
//! state machine, the `0x8007FA40` range registrar and the destructor
//! wrapper). The paired-single body `0x8072E520` and the integer-parsing
//! target copier `0x8072FBA0` are called by address only; see
//! `docs/COVERAGE_WAVE98_BASES.md`.
//! Wave 99 adds 28 functions from the `0x807a` bucket, three groups. The
//! `cobSurrender` prop at `0x807A13B0..0x807A1B30` contributes the constructor
//! [`fn_807a13b0`], the model/animation loader [`fn_807a1610`] that binds
//! `g3d/model.brres` and the two `cobSurrenderAppear` clip slots, the start
//! [`fn_807a14e0`], the transform writer [`fn_807a17f0`], the player-state
//! predicate [`fn_807a18a0`] and the appear/flap effect pair
//! [`fn_807a1a90`]/[`fn_807a1b30`]. The lifecycle and motion-set entries at
//! `0x807A61E0..0x807A7550` add a registered destructor and two release
//! wrappers, the mirrored motion records [`fn_807a6430`]/[`fn_807a6640`],
//! two class-table stores, the animation-counter refresh and the state-clearing
//! [`fn_807a7550`]. The camera/player-scan tail at
//! `0x807A7860..0x807A80D0` adds the three state seams, the player-list walk
//! [`fn_807a7d70`]/[`fn_807a7df0`], the counter reset and re-baseline
//! [`fn_807a7e60`]/[`fn_807a7eb0`], the event dispatch
//! [`fn_807a7f10`]/[`fn_807a7f80`] and the four-timer query [`fn_807a7fb0`].
//! The stack-overlapped setup `0x807A7C40` is left
//! untranslated; see `docs/COVERAGE_WAVE99_BASES.md`.
//! Wave 100 adds 30 functions from the `0x8077` bucket, the member half of the
//! `character_SV` player-model actor whose tail wave 66 translated, spanning
//! `0x8077CD80..0x8077FD80`. The in-place constructor [`fn_8077d960`] (vtables
//! `0x80818518`/`0x808185A0`) and the heap constructor [`fn_8077e150`]
//! (`character_SV`, `g3d/model.brres`, the 21-entry `+0x28C` handle array)
//! frame the `+0x1D0` state machine: the idle/rebound pair
//! [`fn_8077e570`]/[`fn_8077e5e0`], the landing resolver [`fn_8077e760`] with
//! its state-`1` seam [`fn_8077e9d0`], the respawn chain
//! [`fn_8077cd80`]/[`fn_8077ce20`]/[`fn_8077cf60`]/[`fn_8077ede0`], the
//! six-step sub-machine [`fn_8077d7b0`] with its two trivial virtuals, the
//! climb/fly pair [`fn_8077d580`]/[`fn_8077cfe0`], the fall and throw bodies
//! [`fn_8077f270`]/[`fn_8077f4a0`]/[`fn_8077f5b0`], the direction-offset
//! writers [`fn_8077f670`]/[`fn_8077f7e0`]/[`fn_8077f830`], the anchor
//! recorder [`fn_8077f910`] and its driver [`fn_8077fa10`], and the three
//! terminal transitions [`fn_8077fb20`]/[`fn_8077fd50`]/[`fn_8077fd80`]. The
//! paired-single bodies `0x8077DC80`, `0x8077E250` and `0x8077E410` and the
//! stack-frame pair `0x8077CED0` stay untranslated; see
//! `docs/COVERAGE_WAVE100_BASES.md`.
//! Wave 101 adds 28 functions from the `0x8073` bucket, the per-frame and
//! collision half of an unnamed character-id-driven actor whose only global
//! identity is the `0x8083` name objects it plays. The main window is
//! `0x80738050..0x80739950`: the teardown pair
//! [`fn_80738050`]/[`fn_807380c0`], the player bind [`fn_807383f0`], the two
//! collision-record builders [`fn_80738580`]/[`fn_80738690`] (three 16-byte
//! records at `+0x46C`, `+0x47C`, `+0x48C`, `4096.0` fixed point), the clip
//! restarter [`fn_80738780`] and the three callback slots
//! [`fn_80738950`]/[`fn_80738a40`]/[`fn_80738b30`] that share the
//! "both clips idle" query with their hit tests [`fn_807387a0`] /
//! [`fn_80738890`] / [`fn_807388a0`]. The rest of the window is the mounted
//! state machine: the child-list scan [`fn_80738d40`], the landing latch
//! [`fn_80738f00`], the flat reset [`fn_80738ff0`], the character rebind
//! [`fn_80739080`], the pose reset [`fn_80739300`], the sound drivers
//! [`fn_807394b0`]/[`fn_807395b0`], the release pair
//! [`fn_80739650`]/[`fn_80739880`]/[`fn_80739950`] and the direction-toggling
//! twins [`fn_807396f0`]/[`fn_807397e0`]; plus four standalone helpers at
//! `0x8073A170..0x8073AB90` (two release wrappers, the transform copy
//! [`fn_8073a6e0`] and the `0x398`-byte constructor [`fn_8073ab90`]). The
//! paired-single bodies `0x807382F0`/`0x80738460`, the `0x802DCD74` frame
//! bodies `0x80738DB0`/`0x807390D0` and the `0x8073` collision writer
//! `0x807373B0` stay untranslated; see `docs/COVERAGE_WAVE101_BASES.md`.
//! Wave 102 adds 30 functions from the `0x8061` bucket, the member tails of
//! three screens. The `dFileSelect_c` copy/delete confirmation tail at
//! `0x806181B0..0x80618AC0` contributes the two animation starters, the
//! save-file-manager setup [`fn_80618330`] with its completion poll
//! [`fn_80618420`], the end-message text writers
//! [`fn_80618560`]/[`fn_80618600`] and the five clip-driven transitions that
//! leave the now-copying and now-deleting rows. The `dLetterWindow_c` member
//! tail at `0x8061C310..0x8061CEC0` contributes the two layout loaders
//! [`fn_8061c310`]/[`fn_8061c8a0`], the message writer [`fn_8061cae0`], the
//! four clip starts/stops
//! [`fn_8061cc40`]/[`fn_8061cce0`]/[`fn_8061cdb0`]/[`fn_8061ce80`], the five
//! idle transitions and the three element destructor wrappers. The neighbouring
//! `dMessageWindow_c` handlers at
//! `0x8061DE40..0x8061DFE0` add the two idle transitions, the start-animation
//! body and the container append helper [`fn_8061dfe0`]. The truncated
//! `0x80615CC0`/`0x80615CF0`/`0x80615D90` trio and the indirect-jump stubs
//! `0x8061D0B0`/`0x8061D0E0`/`0x80618CA0`/`0x80618CD0` stay untranslated; see
//! `docs/COVERAGE_WAVE102_BASES.md`.
//! Wave 112 adds 30 functions from the `0x8064` bucket, the rest of the
//! item-window middle and its two neighbours: the `dStaffCreditScore_c` member
//! tail at `0x80642DF0..0x80643F30` (`Wm_2d_stockitem` spawners, the pad-driven
//! column cursor, the five confirmation cues and the clip gates), the
//! `dStockItem_c` colour/redraw pair `0x80644C40`/`0x80644CF0`, the unnamed
//! `0x1A500`-byte UI actor's pitch bodies at `0x80647B50..0x806485C0`, the
//! `block_arrow` variant and matrix writers `0x8064A290`/`0x8064A5F0`, seven
//! deleting-destructor instantiations, and the index-wrap and colour-reset
//! utilities `0x8064E180`/`0x8064E7D0`. Paired-single, `halt_baddata` and
//! dropped-receiver bodies stay out; see `docs/COVERAGE_WAVE112_BASES.md`.
//!
//! Wave 113 adds 29 functions from the `0x806F` bucket, the mini-game panel
//! window that owns the `Wm_mg_itemget_*` / `Wm_mg_panelmiss*` effects and the
//! `uWm_mg_cursor_2d` pane: the 0x908-byte constructor
//! [`fn_806fab30`], its destructor [`fn_806fc360`], the per-player panel
//! capture [`fn_806fb130`] and the 19-slot match loop [`fn_806fcff0`], the
//! three state handlers [`fn_806fa310`]..[`fn_806fa500`], the angle/timer
//! steppers [`fn_806fba90`]/[`fn_806fc020`], the miss/item effect spawns
//! [`fn_806fbeb0`]/[`fn_806fbf90`], the panel-fade `+0x6A1`/`+0x6A2` pair
//! [`fn_806fd440`]/[`fn_806fd6e0`], the cursor recolour [`fn_806fd510`] and
//! ten small setters, counters and release wrappers. Paired-single steppers
//! and the `0x806F3350`/`0x806F7BB0`/`0x806FD820` bodies stay out; see
//! `docs/COVERAGE_WAVE113_BASES.md`.
//!
//! Wave 114 adds 29 functions from the `0x8076` bucket, the World-7 course
//! props at `0x80760070..0x80762B30`. Three clusters: the `CS_W7` cloud lift
//! (`0x80760070` model loader, `0x807601A0` transform writer, its reset pair
//! and the twenty-entry `group01..` clip scan `0x80760340`/`0x807603D0`); the
//! `cobCourse` / `cobCourseClear` door object (`0x807605C0` constructor,
//! `0x80760B90` loader with its three `0x2C`-byte animation slots, the
//! `0x80761040` cue handler, the `0x80761310` open sequence and the
//! `0x80761930` World-2 gate); and the `pakkun` actor (`0x80761A60`
//! constructor, `0x80761B40` destructor, `0x80761EB0` BRRES loader and the
//! `0x80762890` per-frame body). The paired-single bodies `0x80761510`,
//! `0x807616E0` and `0x80761880` and the `halt_baddata` stub `0x80761670` stay
//! out; see `docs/COVERAGE_WAVE114_BASES.md`.
//!
//! Wave 115 adds 26 functions from the `0x8078` bucket, continuing the wave-66
//! sweep. Three clusters: the second `cobfirepillar` object at
//! `0x807866A0..0x807873A0` (its `g3d_model.brres` loader
//! [`fn_80786cf0`], transform/matrix pair [`fn_80786980`]/[`fn_80786c00`],
//! animation arm [`fn_80786e10`], the two effect spawns
//! [`fn_80787330`]/[`fn_807873a0`] and four release wrappers); the
//! `cobHatenaSwitch` variant setup [`fn_80783400`] with the `skl_root` bind
//! [`fn_807836f0`] and the two state-machine halves
//! [`fn_807839d0`]/[`fn_80783ce0`]; and the `broom` ride object at
//! `0x807883E0..0x8078A410` (mode setters, the ride placement
//! [`fn_807885d0`], the placement-table query [`fn_80789b10`], the two
//! animation drivers [`fn_80789b80`]/[`fn_80789c60`], the lean integrator
//! [`fn_8078a170`] and the destructor [`fn_8078a410`]). The
//! `character_SV` GQR bodies `0x80780010..0x80782050`, the truncated
//! `0x8078B5B0`/`0x8078BE30`/`0x8078C060` family and the ABI-mangled broom
//! placement `0x8078B120`/`0x8078B1D0` stay out; see
//! `docs/COVERAGE_WAVE115_BASES.md`.
//!
//! Wave 116 adds 29 functions from the `0x8060` bucket, filling three screen
//! tails. The character-change select screen at `0x80603860..0x80604170`
//! (preview placement, the sound/state transitions, pane visibility and the
//! four animation gates); the `dCharacterChangeSelectContents_c` tail at
//! `0x806057B0..0x80606300` (the `characterChangeSelectContents_05` layout
//! loader, three counter rows, the row refresh and three state gates); and the
//! `dDateFile_c` coin-date bodies at `0x80607740..0x80608090` (the 9x12 unlock
//! table build, the twelve-pane refresh, the input/state transitions and the
//! animation gates). The fourteen delete wrappers at
//! `0x80600990..0x80600B70`, `0x80601D10..0x80601F50` and
//! `0x80605500..0x806055A0` and the `0x802DCBFC` thunks stay out; see
//! `docs/COVERAGE_WAVE116_BASES.md`.
//!
//! Wave 117 adds 27 functions from the `0x8074` bucket, a contiguous sweep
//! through two neighbouring spawner objects and the player-selection helpers
//! they share. The rectangle-gated spawner at `0x807476B0..0x80747E20`
//! (destructor twin, `0x3F0`-byte constructor, `0x8008E890` rectangle refresh,
//! the point test, the flag-driven timer and the per-frame gate); the
//! character-matched child spawner at `0x80747FA0..0x80748D50` (`0x3A0`-byte
//! constructor, character lookup, the `0xE0` spawn, the `+0x398` child handle,
//! the four-slot release scan and the sound-`0x1BD` proximity cue); the
//! `0x420`-byte owner's destructor, constructor and virtual tail at
//! `0x80749000..0x80749250`; and the eight-way selection switch
//! [`fn_807499d0`] with its three axis probes [`fn_80749d00`] /
//! [`fn_80749de0`] / [`fn_80749e90`] and the per-frame driver
//! [`fn_80749f60`]. The paired-single bodies `0x80740370`, `0x80747B30`,
//! `0x807485D0`, `0x80748B20` and `0x80749750`, the receiver-less fragments
//! `0x807481B0`/`0x807492B0`/`0x80749310` and the `0x802DCBFC` thunks
//! `0x807477D0`/`0x80747800`/`0x80747F40`/`0x80747F70`/`0x80749120`/
//! `0x80749150` stay out; see `docs/COVERAGE_WAVE117_BASES.md`.
//!
//! Wave 118 adds 30 functions from the `0x806b` bucket. Four clusters: the
//! collision-spawner state machine at `0x806B00F0..0x806B0C90` (release wrapper,
//! the table-driven `0x15A` spawn [`fn_806b04e0`], the stage-rectangle scans
//! [`fn_806b05a0`] / [`fn_806b06b0`], the gate/countdown pair
//! [`fn_806b07e0`] / [`fn_806b0900`], the two ring initialisers
//! [`fn_806b0a60`] / [`fn_806b0c20`] and the sixteen-column table walk
//! [`fn_806b0c90`]); the `0x135C` actor's record lookup and rebind helpers
//! `0x806B3B50..0x806B42D0`; the five vtable constant getters
//! `0x806B4D70..0x806B4DA0` and `0x806B4F40`; the four packed-nibble flag
//! queries `0x806B77D0..0x806B7860`; and the `wendy` ring actor's child-chain
//! walk [`fn_806be930`], trimmed-name compare [`fn_806bea10`], exit body
//! [`fn_806beeb0`] and transform writer [`fn_806bef30`]. The `0x802DCBFC`
//! thunks and the paired-single/GQR bodies (`0x806B2BB0`, `0x806B2D10`,
//! `0x806B3770`, `0x806B4F90`, `0x806B5E00`, `0x806B7340`, `0x806B7690`,
//! `0x806B7890`, `0x806B7B70`, `0x806B7CD0`, `0x806B9A30`) stay out, as do the
//! receiver-less `0x802DCD74`/`0x802DCD68` fragments; see
//! `docs/COVERAGE_WAVE118_BASES.md`.
//!
//! Wave 119 adds 26 functions from the `0x8069` bucket, the remaining helper
//! bodies of the `0xEB0`-byte `koopa_clown` actor family whose constructor is
//! [`fn_8069dbc0`]. Three windows: the state helpers at
//! `0x8069A140..0x8069A940` (the drop/height test [`fn_8069a140`], the player
//! queries and state switches [`fn_8069a230`] / [`fn_8069a290`] /
//! [`fn_8069a300`] / [`fn_8069a370`], the pane/count writer [`fn_8069a430`],
//! the slot query [`fn_8069a680`], the count blend [`fn_8069a7d0`], the zero
//! test [`fn_8069a8f0`], the countdown [`fn_8069a910`] and the character-scale
//! writer [`fn_8069a940`]); the per-frame transitions and spawn gates
//! `0x8069B200..0x8069EAE0` ([`fn_8069b200`], [`fn_8069b650`],
//! [`fn_8069bce0`], the `0x130` count and gate [`fn_8069e370`] /
//! [`fn_8069e3d0`], the mode selector [`fn_8069e6c0`], the neighbour placement
//! [`fn_8069e880`], the transform spawn [`fn_8069e9b0`], the name-driven state
//! [`fn_8069ea30`] and the two-target slide [`fn_8069eae0`]); and the arming
//! pair [`fn_8069f080`] / [`fn_8069feb0`]. The release wrapper
//! [`fn_8069dc70`] closes the constructor, and the child-walk and name-compare
//! twins [`fn_8069d990`] / [`fn_8069da70`] complete the `+0x30` helper group.
//! The `0x802DCBFC` thunks `0x8069DB30`/`0x8069DB60` and the receiver-less
//! `0x802DCD70` body `0x8069E5F0` stay out; see
//! `docs/COVERAGE_WAVE119_BASES.md`.
//! Wave 120 adds 28 functions from the `0x8065` bucket, `0x80655DA0..0x8065C210`.
//! Five clusters: the `+0x394`/`+0x5F8` interface helpers ([`fn_80656040`],
//! [`fn_806561b0`], [`fn_80657390`] and [`fn_806573b0`]); the `+0x30` child
//! walk and colon-trimmed name compare twins [`fn_8065b320`] /
//! [`fn_8065bc80`] and [`fn_8065b400`] / [`fn_8065bd60`]; the notify-plus-
//! rebuild pair [`fn_8065b7d0`] / [`fn_8065b820`] with the `+0x3F0` slot
//! wrapper [`fn_8065b8c0`] and the lerp clamp [`fn_8065c210`]; the destructors
//! and constant getters [`fn_80655da0`], [`fn_8065a6f0`],
//! [`fn_8065b160`]/[`fn_8065b1c0`]/[`fn_8065bb40`], [`fn_806571a0`] and
//! [`fn_80656f50`]/[`fn_8065b220`]/[`fn_8065b230`]/[`fn_8065b590`]; and the
//! constructors [`fn_8065a870`], [`fn_8065b520`], [`fn_80656f60`] and
//! [`fn_8065be80`] with the `0x128`-byte element constructor
//! [`fn_8065bf50`] and element destructor [`fn_80657200`]. The six 12-byte
//! vtable getters `0x8065BFB0..0x8065C000` and the `0x802DCBFC` thunks
//! `0x8065B4C0`/`0x8065B4F0`/`0x8065BE20`/`0x8065BE50` stay out; see
//! `docs/COVERAGE_WAVE120_BASES.md`.
//! Wave 121 adds 30 functions from the `0x8070` bucket, the sled actor built by
//! [`fn_80708450`] (`0x5C0` bytes) and its immediate neighbours. Three windows:
//! the clip binds and state bodies `0x8070C880..0x8070E1B0` (five animation-set
//! binds, the two cached-height selectors [`fn_8070cd30`] /
//! [`fn_8070d0d0`], the holder steps [`fn_8070ceb0`] / [`fn_8070d000`] /
//! [`fn_8070e1b0`], the four state entry points [`fn_8070cf90`],
//! [`fn_8070d6a0`], [`fn_8070d9e0`] and [`fn_8070dbd0`], the three-state
//! landing body [`fn_8070da40`] and the sound bodies [`fn_8070e120`] /
//! [`fn_8070cda0`]); the actor's constructor, transform writer and destructor
//! [`fn_80708450`] / [`fn_80708860`] / [`fn_807089d0`]; and the two neighbour
//! groups `0x807045B0..0x80704710` (record reset and two interface reports) and
//! `0x80707040..0x80707E20` (sound gate, one-shot latch, two destructors, the
//! `0x3F0`-byte allocator and the enter-state body). The `0x802DCBFC` thunks
//! `0x80700F90`/`0x80700FC0`/`0x807017C0`/`0x807017F0`/`0x80704E00`/
//! `0x80704E30`/`0x807054E0`/`0x80705510`/`0x80706CF0`/`0x80706D20`/
//! `0x80707CE0`/`0x80707D10`/`0x807083F0`/`0x80708420` and the
//! paired-single/GQR bodies `0x80702AA0`, `0x80702BC0`, `0x80702CE0`,
//! `0x80704050` and `0x807040C0` stay out, as do the two long per-frame tails
//! `0x8070D1F0`/`0x8070DC70` and the `0x8070D790` contact body, which need a
//! separate pass; see `docs/COVERAGE_WAVE121_BASES.md`.
//! Wave 122 adds 30 functions from the `0x806D` bucket, `0x806D1670..0x806DFF70`.
//! Four clusters: the `lift_spin_kinoko` actor (`0x806DEC80..0x806DFF70`), whose
//! `0x700`-byte constructor [`fn_806dec80`] installs vtable `0x807FC428` and the
//! `+0x3D4`/`+0x3F4`/`+0x434`/`+0x474`/`+0x6AC` holders, and which is completed
//! by the two resource binders [`fn_806df4b0`]/[`fn_806df570`], the three
//! transform writers [`fn_806df1c0`]/[`fn_806df2c0`]/[`fn_806df3b0`], the
//! presence sweep [`fn_806df770`], the facing stepper [`fn_806dfc40`] and the
//! two state bodies [`fn_806dfcc0`]/[`fn_806dff70`]; the `0x806DDA70..0x806DEB00`
//! `bolt`/gear object (the child-query [`fn_806dda70`], the plane rebuilds
//! [`fn_806ddba0`]/[`fn_806ddaf0`], the presence rebase [`fn_806ddd40`], the two
//! phase steppers [`fn_806ddf50`]/[`fn_806de1c0`], the plane placer
//! [`fn_806dd510`] and the teardown pair [`fn_806de400`]/[`fn_806deb00`]); the
//! rider-counter actor `0x806D3680..0x806D3900` (the list count
//! [`fn_806d3680`], the steering angle [`fn_806d37d0`], the heading step
//! [`fn_806d3840`], the height window [`fn_806d3890`] and the slot latch
//! [`fn_806d3900`]); and the panel/table remainder (the two `0x58`-record
//! initialisers [`fn_806d5970`]/[`fn_806d5a90`], the two-plane rider placement
//! [`fn_806d9fc0`], the effect spawn [`fn_806d3510`] and the two release helpers
//! [`fn_806d1670`]/[`fn_806db2c0`]). The `0x802DCBFC` thunk pairs
//! `0x806D1410`/`0x806D1440`, `0x806DBE70`/`0x806DBEA0` and
//! `0x806DEC20`/`0x806DEC50` stay out, as do the `halt_baddata` bodies
//! `0x806D1ED0`, `0x806D21A0`, `0x806D38D0` and `0x806D3AC0`, the
//! paired-single conversions `0x806D6530`, `0x806D65A0`, `0x806DDA10`,
//! `0x806DE0B0`, `0x806DE320` and `0x806DF630`, and the long per-frame tails
//! `0x806D3C20`, `0x806DD730` and `0x806DED20`; see
//! `docs/COVERAGE_WAVE122_BASES.md`.
//! Wave 123 adds 30 functions from the `0x8068` bucket, the previously untried
//! `0x80688610..0x8068FDA0` block plus two isolated bodies. Four clusters: the
//! rider actor at `0x80688610..0x80689110` (the `+0x544` matrix writer
//! [`fn_80688610`], the release wrapper [`fn_80688820`], the guarded forwarder
//! [`fn_80688860`], the band stepper [`fn_806888c0`], the handle copy
//! [`fn_80688920`], the interface reset [`fn_80688990`], the per-frame rise
//! [`fn_80688a40`], the settle transition [`fn_80688d50`], the state reset
//! [`fn_80688f80`], the ground probe [`fn_80689000`] and the effect submit
//! [`fn_80689110`]), closed by its release helper [`fn_806898c0`]; the
//! `+0x3F0`-context actor at `0x8068B860..0x8068BC40` (target-matrix writer,
//! twelve-word copy, attachment publish, lift probe, fixed-height report and the
//! `Wm_en_hit` contact body); the `0xE4`-record owner at
//! `0x8068E6A0..0x8068EB80` (slot mark, type lookup, target latch, yaw snap);
//! and the `0x8068F810..0x8068FDA0` tail (two extra axis rotations, the ground
//! ceiling test and fall, the timer/offset drift, the motion reset and the
//! spinning effect). The isolated pair is the divide-by-three helper
//! [`fn_806809c0`] and the `0x4F8`-byte `circle_ground` board constructor
//! [`fn_80681600`]. The paired-single bodies `0x80680720`, `0x80680E80`,
//! `0x80681C50`, `0x80688BA0`, `0x80688E10`, `0x8068E0B0`, `0x8068E440` and
//! `0x8068EA10`, the `0x802DCBFC` forwarders (`0x806815A0`, `0x806815D0`,
//! `0x806820C0`, `0x806820F0`, `0x806899E0`, `0x80689A10`) and the duplicate
//! release twins `0x80681480`/`0x80681FA0` stay out; see
//! `docs/COVERAGE_WAVE123_BASES.md`.
//! Wave 124 adds 30 functions from the `0x806A` bucket,
//! `0x806A13C0..0x806AE9D0`. That bucket is dominated by the per-class helper
//! set every registered stage actor carries, so the pass takes the copies of
//! that set it repeats (the five-link `+0x30` child-chain walks [`fn_806a13c0`],
//! [`fn_806a2090`] and [`fn_806a8360`], the `:`-suffix name compares
//! [`fn_806a14a0`], [`fn_806a2170`] and [`fn_806a8440`], the registered
//! destructor [`fn_806a1f40`] and the class-name getter [`fn_806a1fa0`]); the
//! `Wm_jr_misshit` effect ladder [`fn_806a22c0`]/[`fn_806a2300`] with the
//! `Wm_en_landsmoke` burst of [`fn_806a1850`]; the four-slot bit container of
//! [`fn_806a6b10`]/[`fn_806a7cc0`]/[`fn_806a7f30`], its occupancy test
//! [`fn_806a70c0`] and the three-way landing dispatch [`fn_806a72e0`]; the
//! `Wm_jr_fireplace` actor at `0x806A8980..0x806A8EE0` (slot spawn, slot index,
//! contact, burst death and the per-frame model/animation step); the `0x860`
//! actor's state setter, getter and holder release
//! [`fn_806a9990`]/[`fn_806a99f0`]/[`fn_806a9ea0`]; and five `0x968`/`0x6E0`
//! tail helpers ([`fn_806aa190`], [`fn_806ac260`], [`fn_806ac430`],
//! [`fn_806addf0`] and [`fn_806ae9d0`]). The `0x802DCBFC` forwarders
//! (`0x806A1560`, `0x806A1590`, `0x806A2230`, `0x806A2260`, `0x806A6080`,
//! `0x806A60B0`, `0x806A9550`, `0x806A9580`, `0x806A9670`, `0x806A96A0`,
//! `0x806AF150`, `0x806AF180`, `0x806AF860`, `0x806AF890`), the two
//! `halt_baddata` bodies `0x806A6A70`/`0x806A6A80`, the paired-single
//! conversions `0x806A23B0`, `0x806A4CA0`, `0x806A53E0`, `0x806A75B0` and
//! `0x806A8AA0`, and the long container sweep `0x806A6C50` stay out; see
//! `docs/COVERAGE_WAVE124_BASES.md`.
//! Wave 125 adds 30 functions from the remaining `0x8072` bucket. Four
//! clusters: the `0x5D0`-byte Peach ship actor (`0x80722900..0x80723360`:
//! allocator, in-place constructor, `g3d/peach.brres` loader, player-model
//! copy, facing-scale getter and the `ship_helpme2` clip start); the
//! `daPowBlock_c` state handlers (`0x80724020..0x80725830`, ending with the
//! `Shock`/`Shock2` collision probes, the two steer/turn steps, the
//! `0x80725270` drop probe with its three effect tiers, and the
//! `Wm_ob_powdown` impact pair); the fire-rotating-cannon tail
//! (`0x8072BA10..0x8072BF60`: finish, collision free, two clip releases, bone
//! read and the 0xA4-byte array builder); and the underground-pori companion
//! constructor plus destructor (`0x8072C9B0`/`0x8072D450`), the `cube_kinoko`
//! start (`0x8072D3B0`) and the unnamed `+0x3D0`/`+0x3F0`/`+0x430` actor's
//! transform writer and destructor (`0x8072D6C0`/`0x8072D8F0`).
//! Wave 126 adds 30 functions from the `0x8066` bucket, its largest remaining
//! untranslated block. Two clusters plus five tails: the key
//! actor at `0x8066BB30..0x8066CD70` (destructor, five-link `+0x30` child walk,
//! `:`-suffix name compare, contact handler, in-place constructor, leave body,
//! and the action half that emits `Wm_ob_keyfall`/`Wm_ob_keywait`/
//! `Wm_ob_keyget01`/`Wm_ob_keyget02` with sounds `0x2FE`/`0x2FF`/`0x300`); the
//! `0x590`-byte key-gate actor at `0x8066D410..0x8066E3A0` (destructor,
//! constructor, the 668-byte start body with its four spawns and 0x1C-stride
//! table at `0x807E97D8`, the activity gate, the number-sprite push, the two
//! global-mask helpers, the per-variant height read and the two list walks);
//! and three isolated tails ([`fn_80669dc0`]/[`fn_80669f70`] closing the
//! `0x80669230` rider/board cluster, plus [`fn_8066f9d0`], [`fn_8066fc10`] and
//! [`fn_8066fd60`]).
//! Wave 127 adds 28 functions from the remaining `0x807A` bucket. Three
//! clusters: the deferred head of the `0x807A` ground actor
//! (`0x807A06B0..0x807A10B0`: event dispatch, start reset, the effect spawn
//! with its two `0x8081BEC4`/`0x8081BED8` rows, the landing probe, the contact
//! setup and the model move); the shared hint-screen prologue/epilogue
//! (`0x807AA310..0x807AB2D0`: display-list reset, three release templates, the
//! four-player screen copy, the nine-slot message mask, the factory-mask fill
//! and the two `+0x74` descriptor pushes); and the course-setup scene tail
//! (`0x807ACCA0..0x807AD8C0`: prologue, the `0x2BD`/`0x2E3`/`0x2C0` key test,
//! the `0x2CF` resource, two release templates, the 10x10 grid capture and the
//! two menu handlers). The remaining `0x807A` bodies (effect variation,
//! selection overlays and the paired-single float converters) stay out;
//! see `docs/COVERAGE_WAVE127_BASES.md`.
//! Wave 128 adds 30 functions from the remaining `0x8073` bucket, its largest
//! untranslated block. Four clusters: the `0xA08`
//! rotating-dokan actor's state machine (`0x80730BE0..0x80732230`: the arm
//! rebuild after construction, the shared scale clamp, the camera-visibility
//! test, the countdown handler for descriptor `0x80830CA0` and the two
//! `0x200`-step arm sweeps that end on `0x80830CE0`/`0x80830C60`); the
//! `+0x438`/`+0x51C` release pair and a registered-state delete
//! (`0x80733790..0x807347D0`); the `0x468`-byte board actor
//! (`0x8073B5C0..0x8073C700`: constructor, start reset, transform build, rider
//! gate, spawn reset, camera-follow update, position sound emit, box vector
//! and model release); and the tile board at `0x8073F7D0..0x8073FDD0` (the
//! four `0xC`-byte lane records at `+0x450`, the sixteen `0x20`-byte tiles at
//! `+0x480`, plus the `g3d/tarzantsuta.brres` loader `0x8073F8E0`). The
//! `0x802DCBFC` forwarders `0x80730A90`/`0x80730AC0`/`0x80732770`/
//! `0x807327A0`/`0x80733360`/`0x80733390`/`0x807348F0`/`0x80734920`/
//! `0x80735260`/`0x8073A290`/`0x8073A2C0`/`0x8073AB30`/`0x8073AB60`/
//! `0x8073B560`/`0x8073B590`/`0x8073C240`/`0x8073C270`/`0x8073ECB0`/
//! `0x8073ECE0` and the receiver-less `0x80731FB0` stay out; the truncated
//! `0x8073DA10` tail was later recovered from its raw words in wave 167; see
//! `docs/COVERAGE_WAVE128_BASES.md` and `docs/COVERAGE_WAVE167_BASES.md`.
//! Wave 129 adds 25 functions: the twelve class-B bodies decoded by the
//! wave-128 specification (`0x80642540` pane/transform synchroniser,
//! `0x80686550` fourteen-slot height probe, `0x8069B750` carried-object update,
//! `0x8069F640`/`0x8069FAB0`/`0x806A0290`/`0x806B5E00` launch and stomp
//! actors, `0x806F3350` field-pane rebuild, `0x806F7BB0` oscillation driver,
//! `0x806FD820` player-cursor quad, `0x8070D1F0` digit selector and
//! `0x806822B0` spawn unpacker) plus thirteen `0x8077` sound-layer bodies (two
//! `0x800Fxxxx` slot-query bodies, three three-word position writers, the
//! `cobSandpillar`/`cobStart` pane loaders, the binding-state selector, the
//! vector-placement body and three height-gauge bodies).
//! The `_savegpr`-only bodies `0x80772BD0`, `0x80773D70`, `0x80774A60`,
//! `0x80774BD0`, `0x80775730` and `0x80775BB0` and the multi-argument helper
//! `0x8077E410` stay out; see `docs/COVERAGE_WAVE129_BASES.md`.
//! Wave 130 adds 22 functions: the twelve class-B bodies decoded by the wave-129
//! specification (`0x8070DC70` six-way arm/fade update, `0x806A53E0`
//! carried-object two-state update, `0x80684680` carried-contact and
//! `0x130`/`0x135` replies, `0x8068E0B0` spawn-word unpacker, `0x806FE480`
//! four-state tutorial gate, `0x80632DC0` pane-transform synchroniser,
//! `0x806D3C20` steering-rate ladder, `0x806A6C50` intrusive-list erase walk,
//! `0x807813F0` three-point arc solver, `0x806DED20` flipper initialiser,
//! `0x807807E0` rider pose/attachment selector and `0x80724CD0` facing update)
//! plus the ten-body `+0xA80` nine-row board family from the `0x8062` bucket
//! (`0x80628770` row index, `0x80628740` cell finish, `0x80628940` row adjust,
//! `0x80629770` row select, `0x806298E0` cell clear, `0x80629980` cell resolve,
//! `0x80628F20` pane release, `0x80628EA0` completion message, `0x806291A0`
//! delay reset and `0x8062BA30` descriptor getter); see
//! `docs/COVERAGE_WAVE130_BASES.md`.
//! Wave 131 adds 26 functions. The twelve class-B bodies come from the wave-130
//! specification: `0x8072FE10` cross-hair box drawer, `0x80642A20` four-player
//! model refresh, `0x80673F50` grid burst emitter, `0x806B5180` stomp-actor
//! initialiser, `0x8070D790` carried-trail step, `0x807247D0` menu-gated facing
//! flip, `0x80781DB0` horizontal cosine probe, `0x80740370` ring-buffer trail
//! builder, `0x806FDD50` six-state timer machine, `0x80748B20` score-popup
//! placer, `0x80780FA0` enemy-distance blend and `0x80647E60` packed-descriptor
//! spawner. The other fourteen are the `dMiniGameCannon_c` player-select screen
//! from the `0x8061` planner bucket (`0x8061EC00..0x8061F8C0`: pane transform
//! copy, occupancy rows, message selection, animation start/stop and the three
//! row re-binders). See `docs/COVERAGE_WAVE131_BASES.md`.
//!
//! Wave 132 adds 28 functions. The fifteen class-B bodies come from the wave-131
//! specification (`0x806333D0` pane/transform synchroniser, `0x80656310` sample
//! cue selector, `0x80656D20` event-`0x12A` push-apart, `0x8066FA10` player-order
//! resampler, `0x8069AB00` launch-rate splitter, `0x806A4CA0` stomp tick,
//! `0x806A75B0` two-state lift driver, `0x806B7340` per-entry emitter,
//! `0x806B7B70` ground-probe impact, `0x80749750` player height ranking,
//! `0x807616E0` door-driver dispatch, `0x80762CE0` spawn placement,
//! `0x80780010` respawn initialiser, `0x807816B0` spread sample evaluator and
//! `0x807819B0` proximity/pending test). The other thirteen are the `Wm_mr_`
//! runner family from the `0x8075` planner bucket (`0x80758A70..0x80759860`:
//! the snap-and-stop arm, two spin-sequence starts, the angle ramp, the two
//! height clamps, the flag reset, the state setter, the landing-smoke emitter and
//! the normalspin pane driver). See `docs/COVERAGE_WAVE132_BASES.md`.
//!
//! Wave 133 adds 26 functions. The twelve class-B bodies come from the wave-132
//! specification (`0x80761510` ring-burst scale pass, `0x8078B1D0` two-pane slot
//! emitter, `0x806B7890` four-slot ring-burst updater, `0x806B7690`
//! `Wm_we_ringburst` emitter, `0x806A23B0` one-axis push-apart, `0x806DF630`
//! three-beam builder, `0x80722180` face/hair yaw offset, `0x80780BD0` rotated
//! placement wrapper, `0x80780E20` pane level/scale refresh, `0x80702AA0` and
//! `0x80702BC0` twin five-entry initialisers and `0x80724460` attached-player
//! placement). Four more are the wave-132 hand-off bodies (`0x80780D00` path
//! placement, `0x80711590` crossing message, `0x80643D40` pane flag clear and
//! `0x806B39B0` occupied-seat mask). The last ten fill the `0x807B` planner
//! bucket (`0x807B0280` shared-object reset, `0x807B02D0` layout-name select,
//! `0x807B03B0` prompt gate, `0x807B0840` layout load, `0x807B15D0` layout
//! registration, `0x807B83B0` non-zero probe, `0x807BA810`/`0x807BA830`/
//! `0x807BA850` door-manager flag accessors and `0x807BFBE0` lazy-update
//! wrapper). See `docs/COVERAGE_WAVE133_BASES.md`.
//!
//! Wave 134 adds 25 functions. The eight remaining ready bodies of the wave-133
//! specification are `0x806329E0` highest-slot probe copy, `0x8065C100` and
//! `0x8065C260` moving-sub-object submissions, `0x806FCDF0` cursor reset,
//! `0x806FFB50` four-array constructor, `0x807241C0` two-axis emitter setup,
//! `0x807485D0` stage-rectangle point test and `0x807811D0` 45-degree angular
//! predicate. The other seventeen fill the `0x806C` planner bucket:
//! `0x806C0CD0` release wrapper, `0x806C2E10` five-link probe walk,
//! `0x806C2EF0` name-tail comparison, `0x806C3710` crossing notifier,
//! `0x806C7360` `0x4A0`-byte constructor, `0x806C8810` two-string selector,
//! `0x806C9940` list accumulator, `0x806CA470` two-call reset,
//! `0x806CAC40` motion record, `0x806CB270` pickup chain, `0x806CCA70`
//! input-mask gate, `0x806CFE60`/`0x806CFF20` angle clamps, `0x806CFED0`
//! flash timer, `0x806C17E0`/`0x806C3920` descriptor getters and `0x806CC620`
//! effect dispatch. See `docs/COVERAGE_WAVE134_BASES.md`.
//!
//! Wave 135 adds 25 functions: the thirteen class-B bodies decoded by the
//! wave-134 bases specification plus twelve `0x8079` planner-bucket bodies.
//! The specification batch is `0x80608DF0` twelve-record render copy,
//! `0x80642D20` four-pane position submit, `0x80643470` channel reset,
//! `0x8068E440` pane regroup, `0x8069A6E0` 128-unit player proximity test,
//! `0x8069E5F0`/`0x8069F560`/`0x8069F9D0` 3x3 basis rebuild-and-normalise
//! family, `0x806B4F90` `Wm_en_landsmoke_s` emitter, `0x807268C0` `plp`
//! yaw/scale helper, `0x80747B30` effect-282 position override, `0x80780A90`
//! chain-distance selector and `0x80781B60` mode-selected position copy. The
//! bucket batch is `0x80793E50` two-argument wrapper, `0x807972E0`/`0x8079AF60`
//! state-to-id selectors, `0x80798CC0` halfword copy, `0x8079B060` state-gated
//! float apply, `0x8079B0C0`/`0x8079B240`/`0x8079B700` flag predicates,
//! `0x8079B120`/`0x8079B160` activity probes, `0x8079BAC0` five-entry table
//! scan and `0x8079ED20` variant-sound picker. See
//! `docs/COVERAGE_WAVE135_BASES.md`.
//!
//! Wave 136 adds 28 functions. The twelve class-B bodies come from the wave-135
//! specification: `0x806FB540` damped lean factor, `0x80725170` ride pose reset,
//! `0x8069A170` ±pi/8 sector classifier, `0x806A8AA0` counted aim point,
//! `0x80761880` peer-timer gate, `0x80656260` quantised height residual,
//! `0x807481B0` twelve-slot spawn-ring driver, `0x80702CE0` five-light rebuild,
//! `0x8078B120` broom variant bind, `0x80781D10` spawn-state entry,
//! `0x80716590` jump initialiser and `0x80608D10` render-flag tick. Eleven are
//! the wave-135 hand-off bodies: `0x806B3AC0` staged render copy, `0x80608C40`
//! collection-coin layout load, `0x8066B0F0` four-slot virtual dispatch,
//! `0x80681480`/`0x80681FA0` release twins, `0x806FF3F0` mesh release and the
//! five `0x80600990..0x80600A90` delete wrappers. The last five fill the
//! `0x8067` planner bucket: `0x80670FA0`/`0x80671060` landsmoke emitters,
//! `0x8067AF10` world-map actor initialiser, `0x8067DC50` masked-player scan and
//! `0x8067DD60` mode query. See `docs/COVERAGE_WAVE136_BASES.md`.
//!
//! Wave 137 adds 27 functions. Ten close the class-B pool listed in
//! `docs/SPEC_WAVE136_BASES.md`: `0x806FCCA0` `+0x18` sub-object teardown (the
//! only address wave 136 left unwritten), the seven release wrappers
//! `0x806FCC60`, `0x806FCD70`, `0x806FCDB0`, `0x80600AD0`, `0x80601D10`,
//! `0x80601EB0` and `0x80605500`, `0x8069ACA0` id-stamp tail dispatch and
//! `0x806FF700` sub-object reset wrapper. The other seventeen fill the
//! `0x806E` planner bucket: `0x806E3380` float-triple copy,
//! `0x806E6FB0`/`0x806E6FE0` lane-float latch and add pair, `0x806E7F20`
//! sub-object reset, `0x806E4F10` gated tail dispatch, six
//! `0x806511D0`-shape release destructors (`0x806E0720`, `0x806E1600`,
//! `0x806E5940`, `0x806E6A90`, `0x806E9A60`, `0x806EFD70`), `0x806E81F0`
//! transform promote, `0x806E7010` flag-selected model swap, `0x806E7A30`
//! spawn reset, `0x806E9250` state reset, `0x806E6450` landing-smoke update
//! and `0x806E9CF0` colon-suffix compare. See
//! `docs/COVERAGE_WAVE137_BASES.md`.
//!
//! Wave 138 adds 26 functions. Three are the class-C bodies of
//! `docs/SPEC_WAVE137_BASES.md`, the first `qr3`-dependent translations in this
//! module: `0x806B7CD0`, the `0x1048`-byte `wendy_ring` initialiser (frame-rate
//! cell, five slot remainders, 120 pose slots, ring direction at `+0xE8`);
//! `0x806DD730`, the 348-step pose/offset re-select with its eight zero-fill
//! descriptors; and `0x80680720`, the two mount-transform groups. Their
//! `psq_l ...,qr3,w1` loads are written as `(s16)half / 256`, which is the
//! S16/scale-8 descriptor that `main.dol`'s `OSInitFastCast` must install (see
//! `docs/REL_ELF_MAPPING.md`). The other 23 fill the `0x8063` planner bucket,
//! taking it from 86 to 63 untranslated addresses: sixteen registered
//! destructors from `0x806369D0` to `0x8063E950` in two shapes (a plain
//! `0x802B9280` release and a `+0x18` sub-object clear first), the four NW4R
//! animation finish-notifiers `0x80638050`/`0x8063EE90`/`0x8063EF10`/
//! `0x8063F4E0`, the two animation-slot clears `0x80638000`/`0x8063EE20`, and
//! the `0x8042A040` teardown pair `0x8063D3B0`. See
//! `docs/COVERAGE_WAVE138_BASES.md`.
//!
//! Wave 139 adds 30 functions. Nine implement the ready class-C `qr3`
//! specifications of `docs/SPEC_WAVE138_BASES.md` with the now-pinned
//! `GQR3 = 0x00050005` (type 5 = `u16`, scale 0): the gated pivot pairs
//! `0x80681C50`/`0x8068EA10`, the bob twins `0x80688BA0`/`0x80688E10`, the
//! limp-timer update `0x806B2BB0`, the rotating actor `0x806B9A30`, and the
//! three `0x8072` emitter transforms `0x8072BC40`, `0x8072C000`, `0x8072E520`.
//! Their `psq_l ...,qr3,w1` loads are `read_u16(..) as f32 * 1/256`; the
//! 256-step period of the trig helpers makes the unsigned wrap equal to the
//! signed reading, which is why the wave-138 `(s16)`-based bodies remain
//! numerically identical. The other 21 fill the `0x8071` planner bucket, taking
//! it from 85 to 64 untranslated addresses: the four-slot sound-channel
//! records `0x8071BF20`/`0x8071BF70`/`0x8071BFC0`/`0x8071BFE0` with their
//! steppers `0x8071C2B0`/`0x8071C300`/`0x8071C380`/`0x8071C6A0` and the
//! transform refresh `0x8071C620`, the three 0x60-byte record loops
//! `0x8071F290`/`0x8071F2E0`/`0x8071F340`, the mount/transform helpers
//! `0x8071F050`/`0x80717C10`/`0x80717C80`, the frame-id refresh
//! `0x8071B730`, the four environment-mode installers
//! `0x80718120`/`0x80718330`/`0x80718540`/`0x80718750` and the per-frame reset
//! `0x8071FAA0`. See `docs/COVERAGE_WAVE139_BASES.md`.
//!
//! Wave 140 adds 27 functions. Twelve implement the last class-C `qr3`
//! specifications of `docs/SPEC_WAVE139_BASES.md`, and with them every `qr3`
//! body in this module is translated: the two rail-endpoint writers
//! `0x806B3770` (gate/door pivot pair) and `0x806FB610` (segmented slot), the
//! per-slot spawner `0x80680E80`, the `Wm_ob_keywait` step `0x8066C9A0`, the
//! swinging-base initialiser `0x806B2D10`, the twin effect-timer bodies
//! `0x806DE0B0`/`0x806DE320`, the four oscillators
//! `0x806D65A0`/`0x807040C0`/`0x80704050`/`0x806D6530` and the damped height
//! term `0x806DDA10`. Their `psq_l ...,qr3,w1` loads are `read_u16(..) as f32`,
//! the pinned `GQR3 = 0x00050005`. The other fifteen fill the `0x8062` planner
//! bucket, taking it from 83 to 68 untranslated addresses: eight deleting
//! destructors in two shapes (`0x80624150`/`0x806268C0`/`0x80627D70`/
//! `0x8062B420` release only, `0x806241D0`/`0x80626940`/`0x80627DB0`/
//! `0x8062B460` also clear `+0x18`), the `Wm_2d_movieopen` record builder
//! `0x80627080`, the layer close `0x80627BC0`, the nine-slot count
//! `0x80628790`, the pane release `0x806291F0`, the row-mode install
//! `0x80629460`, the release/message body `0x8062A040` and the interface gate
//! `0x80624810`. See `docs/COVERAGE_WAVE140_BASES.md`.
//!
//! Wave 141 adds 11 functions. Four are the remaining large "ready" bodies of
//! `docs/SPEC_WAVE140_BASES.md`: the sixteen-state Koopa Jr airship sequence
//! `0x8076DA30`, the four-state airship departure `0x8065F910`, the nineteen-
//! state Toad/kinopio sequence `0x8076C900` and the world-map spawner
//! `0x807108B0` with its `0x80805EA0` enemy rows, 10-entry bounds table and coin
//! burst. The other seven fill the `0x8067` planner bucket: the four pad-mask
//! refreshers `0x8067E320`/`0x8067EAF0`/`0x8067DE40`/`0x8067DFD0` around the
//! `0x802DD1EC` query and the `0x800E41C0` handler, the stage-rectangle overlap
//! test `0x8067E500`, the balloon-scale stepper `0x80671D70` and the three-pane
//! projection build `0x80676A20`. That takes the bucket from 82 to 75
//! untranslated addresses. Two timer constants in the wave-140 prose were wrong
//! against the shipped image and are corrected in the bodies: `+0x3D0` in
//! `0x8065F910` is compared with `5`/`165`, `330` and the float `850.0`, not
//! `475`, `30` and `20`. See `docs/COVERAGE_WAVE141_BASES.md`.
//!
//! Wave 142 adds 17 functions. Four are the remaining "ready" rows of
//! `docs/SPEC_WAVE141_BASES.md`: the `dWorldSelect_c` constructor
//! `0x807BD110` (thirteen state objects, the 17-float/9-halfword layout block
//! and the 13 x 9-word payload rotation), the world-select cell initialiser
//! `0x8062C8E0`, the world-9 water-level sequence `0x8071D500` (six states) and
//! the water-surface actor `0x8067FC80` (eight wave segments, eight node
//! records and 24 render-node pairs from the `0x807ECB48` triple table). The
//! other thirteen fill the `0x8077` planner bucket, taking it from 82 to 69
//! untranslated addresses: the `"W<S><n>S"` spawner `0x80774750` and its
//! `0x80773A40`/`0x80773A60` zone-step pair, the `0x80774090` kind test, the
//! three zone-table getters `0x80775030`/`0x80775100`/`0x80775150`, the course
//! actor constructor `0x807760B0`, the pose reset `0x80776360`, the clamp
//! stepper `0x80777F60`, the `+0x1F4` clear `0x80779F90` and the twin deleting
//! destructors `0x80777910`/`0x80777950`. Three wave-141 claims are corrected
//! from the raw words: the cell banks of `0x8062C8E0` live in the course object
//! (`*(void**)0x80429F7C`), not in `this`; `+0x3724` in `0x8067FC80` is
//! `400.0 - 48.0`; and its altitude ring is built from bits 24-27 of the
//! parameter word. See `docs/COVERAGE_WAVE142_BASES.md`.
//!
//! Wave 143 adds 10 functions. Six are the "ready" rows of
//! `docs/SPEC_WAVE142_BASES.md`: the `remo_lift_up` per-frame execute
//! `0x806D09B0`, the `wendy` ring-trail tick `0x806B8380`, the thirteen-state
//! transition `0x80664610`, the world-map node start-up `0x80792A20`, the
//! seven-bit layer gate `0x8067E640` and the twenty-pane
//! `Layout_MultiCourseSelectContents` bind `0x8062B5C0`. The other four fill the
//! `0x807B` planner bucket, taking it from 81 to 77 untranslated addresses: the
//! pane rect initialiser `0x807B08B0`, the row/audio selector `0x807B23B0`, the
//! player-slot mode table `0x807B27A0` and the child-record spawner `0x807B7080`.
//! Four wave-142 prose claims are corrected from the raw words: `0x8067E640`
//! reads its layer nibble and active bit from `+0x3E0` and its two mask words
//! from `+0x3D0`/`+0x3D4`; `0x80664610` has no `+0x3D0` gate in state 7;
//! `0x80792A20` uses the export's `0x80162590` guard and the `+0x704` sub-object
//! (not `0x80792EE0`/`+0x770`); and `0x8062B5C0` resolves
//! `Layout_MultiCourseSelectContents` (length `18`), not `_ef_attack`. See
//! `docs/COVERAGE_WAVE143_BASES.md`.
//!
//! Wave 144 adds 16 functions. Six are the "ready" rows of
//! `docs/SPEC_WAVE143_BASES.md`: the help-screen backdrop rebuild
//! `0x807A84B0`, the three-pass 0x16518-stride area scan `0x80772370`, the
//! five-state player-contact machine `0x806639A0`, the four-slot join panel
//! `0x8074C540`, the ten-pane layout pass `0x8075D5C0` and the world-map event
//! handler `0x80763E50`. Two are the spec's "conditional" rows, both written
//! from the raw words: the `houdai` placement initialiser `0x806765B0` (the one
//! open input, the halfword read at `0x807C92C0`, is transcribed verbatim) and
//! the 0x807BE screen rebuild `0x807BEF60`. The other eight fill the `0x8075`
//! planner bucket, taking it from 79 to 70 untranslated addresses: the
//! release/free helper `0x80757900`, the `+0x188` initialiser `0x8075B6B0`, the
//! two flag setters `0x8075B8B0`/`0x8075B8D0`, the two clamp wrappers
//! `0x80752CA0`/`0x80752D10`, the `+0x1A498` timer `0x80753B20` and the
//! `+0x514`/`+0x1A4B8` refresh `0x80753780`. Five spec claims are corrected from
//! the raw words: `0x80772370`'s pass 3 runs two independent `if`s (no `else`);
//! `0x806639A0` tests `[0x80162D00(+0x3D8)] + 0x360`, not `this + 0x360`;
//! `0x8074C540` puts the draw flag in bit 31 and returns `0` from the draw path
//! after the nine-slot LCG read; `0x8075D5C0`'s `0x800F6910` call takes
//! `(this, 0x80814798, -40.0, 0.8)`; and `0x807A84B0`'s pool index `0x807D0678`
//! is `1.0` with `0x807D067C` the `20000.0` depth. See
//! `docs/COVERAGE_WAVE144_BASES.md`.
//!
//! Wave 145 adds 17 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE144_BASES.md`: the message-screen pane refresher
//! `0x80609440`, the `remo_kanaami` rider-seat controller `0x80757320`, the
//! first-active point-token driver `0x80741510`, the point-result command
//! handler `0x8077AC30`, the date-file model update `0x80786EA0`, its command
//! handler `0x807886E0`, the `0x9CE8` animation-table copy `0x8065C370` and the
//! 65-entry course/date-file table builder `0x80628A00`. The other nine fill the
//! `0x8061` planner bucket, taking it from 78 to 69 untranslated addresses: the
//! `0x10`-stride table getter `0x8061EBD0`, the list-link helper `0x8061CF40`,
//! the two "count == 1" interface show calls `0x806149A0`/`0x8061B630`, the
//! layout teardown `0x8061B450`, the layout reset `0x8061B790`, the two
//! pointer/size release wrappers `0x80612C50`/`0x80614430` and the pane-show
//! `0x8061B6D0`. Four spec claims are corrected from the raw words:
//! `0x80741510` multiplies by the constant `10.0` (not by `y`) and zeroes the
//! band on `y < 0 && x >= 0` / `y >= 0 && x <= 0`; `0x80786EA0`'s pool words are
//! `0x807CF9E4 = 90.0` and `0x807CF9E8 = 270.0` with frame table B `{2, 3, 2}`;
//! and `0x80757320`'s no-input arm has no `slot >= 0` guard before the rider
//! query. See `docs/COVERAGE_WAVE145_BASES.md`.
//!
//! Wave 146 adds 13 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE145_BASES.md`: the multi-course-select texture/banner
//! refresher `0x80630820`, the course-tree node update `0x80797D30`, the
//! eight-state scene controller `0x8077DC80`, the `"s0"`/`"s1"` child respawn
//! gate `0x8077A4B0`, the twelve-state cursor machine `0x8077C670`, the rotated
//! shadow-quad builder `0x80669560`, the `Wm_ob_witchcraft` slot sweep
//! `0x8070FAB0` and the world-map bounds rebuild `0x807BFFA0`. The other five
//! fill the `0x8064` planner bucket, taking it from 77 to 72 untranslated
//! addresses: the two release wrappers `0x80645E10`/`0x80645080`, the angle
//! nibble refresh `0x80649010`, the `+0x704` motion start `0x8064AC90` and the
//! `0x418`-byte constructor `0x8064D5E0`. Three wave-145 prose claims are
//! corrected from the raw words: `0x80797D30`'s failed-`0x400`-probe arm closes
//! with `0x807984F0` (not `0x80798310`) and never stores the BSS record id, and
//! `0x8077DC80`'s `0x80100CA0` second argument is the `fmr f2,f1` copy of the
//! `0x80168080` result rather than a 64-bit integer. See
//! `docs/COVERAGE_WAVE146_BASES.md`.
//!
//! Wave 147 adds 16 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE146_BASES.md`: the `cobCourse` door enter/attach handler
//! `0x80760700`, the `lift_zen_kaihei` clip state machine `0x806E4F30`, the
//! world-map enemy burst emitter `0x807318F0`, the moving-collision actor's
//! spawn/configure body `0x80699380`, the bouncing-actor height driver
//! `0x80648CB0`, the carried-object per-frame body `0x8069C2C0`, the
//! stage/world-map scene teardown `0x807B77E0` and the two-point trail updater
//! `0x807BEC10`. The other eight are small `0x8076`-bucket bodies: the
//! `0.01`-scale reset `0x8076D8B0`, the `0x807CF238` mode setter `0x8076DA10`,
//! the `0x808327E0` state predicate `0x8076FE40`, the flag setters
//! `0x80762C40`/`0x80765200`/`0x80765290`/`0x8076C6B0` and the handle
//! invalidator `0x8076D8A0`, which tail-branches into `0x8076D8B0`. That takes
//! the `0x8076` planner bucket from 77 to 68 untranslated addresses. Three
//! wave-146 prose claims are corrected from the raw words: `0x807318F0`'s
//! `0x80064610` first argument is the literal `0x15B` (not `id + 0x15B`);
//! `0x807B77E0`'s `0x8042A21E` byte is `v == 4` (the `cntlzw(v - 4) >> 5`
//! idiom, not a `< 0` test); and `0x80699380` copies `+0x750..+0x758` into
//! `+0x768..+0x770`. See `docs/COVERAGE_WAVE147_BASES.md`.
//!
//! Wave 148 adds 16 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE147_BASES.md`: the `+0x544`-rider per-frame body
//! `0x8069BE20`, the 16x16 tile-run painter `0x807373B0`, the `obj_nut`
//! post-load initialiser `0x80705C60`, the `teresa` model/animation loader
//! `0x80782F60`, the world-map route-record installer `0x80775190`, the
//! course-route node toggle `0x8079A930`, the world-map cue picker `0x807A7220`
//! and the stage/world-map scene setup `0x807B84C0`. The other eight fill small
//! `0x8079`-bucket bodies: the constant predicate `0x8079EF10`, the timer
//! re-seed `0x807982B0`, the `0x291`-chain nibble scan `0x80793BC0`, the
//! world-map reset `0x8079BCE0`, the `+0x64` follow-up `0x8079C2C0`, the
//! `+0x18C`/`+0x228` leave body `0x80796A10`, the chain flag query
//! `0x8079BDF0` and the `0x2A` cue poster `0x80799C20`. That takes the
//! `0x8079` planner bucket from 75 to 66 untranslated addresses (the eight small
//! bodies plus `0x8079A930` live in that bucket). Three
//! wave-147 prose claims are corrected from the raw words: `0x80705C60` stores
//! `1` (not `0xFFFF4001`) at `+0x428` and computes `0` for both `+0x420` and
//! `+0x434` (the `fsubs` operands are identical in both arms); `0x807B84C0`'s
//! `base + 300` test is bit 30 of the `subf` result (`rlwinm r0,r0,1,31,31`),
//! not its sign bit, so it is reachable; and `0x807A7220` clears `r25` only,
//! overwriting `r26` (the flag) with the world byte inside the spawn test.
//! See `docs/COVERAGE_WAVE148_BASES.md`.
//!
//! Wave 149 adds 16 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE148_BASES.md`: the `daLiftScales_c` rider-tilt integrator
//! `0x806DA520`, the `daObjWendy_c` rail-height handler `0x8071E130`, the broom
//! ride state machine `0x80788CB0`, the World-6/World-7 course-node ramp means
//! `0x80763290`/`0x80794C00` (one shared `course_ramp_mean` helper), the
//! `cobCastle` gate state entry `0x8075F270`, the `daCastleBossKey_c`
//! per-player key placement `0x8066DDC0` and the forest-manager course sync
//! `0x807727D0`. The other eight fill `0x806C`-bucket bodies: the three
//! constant getters `0x806C17F0`/`0x806C1800`/`0x806C1810`, the four release
//! wrappers `0x806C84C0`/`0x806C8500`/`0x806C8560`/`0x806C2CD0`, and the
//! four-character model loop `0x806C12F0`. That takes the `0x806C` planner
//! bucket from 74 to 66 untranslated addresses. Two wave-148 prose claims are
//! corrected from the raw words: `0x806DA520` runs its main body when the
//! presence word `+0x5B4` is **zero** (the rider drop `0x806D9F70` plus the
//! `0x8082D9E8` message is the `+0x5B4 != 0 && no mask hit` arm), and its
//! `load == 1`/`load == 2` arms are the `-0.0207`/`+0.0207` rate steps, so the
//! `else` decay arm covers `load` values `0` and `3`. In `0x807727D0` the cell
//! write `0x800BBBD0`, the `0x292` clear and the message `0x800F2A00` all stay
//! inside the "message selected" arm (`0x807728EC` returns to the slot
//! increment when no message was selected).
//! See `docs/COVERAGE_WAVE149_BASES.md`.
//!
//! Wave 150 adds 17 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE149_BASES.md`: the world-9 water object's fill/hold arm
//! `0x8071DCC0`, the world-map pose scheduler `0x80798F10`, the
//! `daJrClownB_c` no-timer per-frame body `0x8069C780`, the
//! `daLiftWaterWheel_c` per-frame driver `0x806E3090`, the world-map
//! course-type message dispatcher `0x80796DC0`, the `Wm_ob_cmnsparkloop`
//! initialiser `0x806D29C0`, the one-shot course-id selector `0x8079A040` and
//! the `daBgmInterlockingDummyBlock_c` animation bind/clip poll `0x8064F0A0`.
//! The other nine fill the `0x8074` planner bucket: the list-unlink reset
//! `0x8074E7A0`, the recursive child counter `0x8074E3F0`, the `0x4A8`-byte
//! actor allocator `0x8074A330`, the ten-entry float table getter `0x8074F3C0`
//! and five release wrappers `0x8074BF30`/`0x8074D040`/`0x8074D520`/
//! `0x8074DFA0`/`0x8074B250` (the last one keeps a redundant second null test).
//! That takes the `0x8074` planner bucket from 74 to 65 untranslated addresses.
//! Three spec-prose claims are corrected from the raw words:
//! `0x80796DC0`'s default arm multiplies the world index by **`0x16518`**
//! (`lis r3,1` + `addi r0,r3,0x6518`, at `0x8079700C..0x80797014`), not
//! `0x6518`; `0x8064F0A0`'s first sub-state sends byte `+0x3F4` **clear** to the
//! `+0x584` handle and message `0x808282F8` (the spec had the two arms
//! swapped); and `0x8079A040` switches on the byte at **`0x8042A24D`**, not
//! `0x8043A24D` (`lbz r0,-0x5DB3(r3)` with `lis r3,0x8043`).
//! See `docs/COVERAGE_WAVE150_BASES.md`.
//!
//! Wave 151 adds 15 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE150_BASES.md`: the world-map castle pop-in state `0x80775D00`,
//! the model-play-date counter/icon ticker `0x80626DB0`, the
//! `boss_kameck_block` placement body `0x8070F370`, the
//! `daLiftRemoconSeesaw_c` pointer-angle stepper `0x806D1EF0`, the
//! `dWorldSelect_c` select-state body `0x807BC310`, the `CS_W5` pad-mode mapper
//! `0x8078FC80`, the `dCsSeqMng_c` layer/fade writer `0x807A6BE0` and
//! `daFloorDokanEight_c::StateID_Move` `0x80680FD0`. The other seven are
//! `0x8067`-bucket bodies: the two `0x80353F0C` constant getters
//! `0x8067C3A0`/`0x8067D200`, the twin sub-object initialiser `0x8067F5D0`, its
//! release wrapper `0x8067F610`, the attached-mover thunk `0x8067B140`, the
//! class-message body `0x8067B200` and the point-in-box test `0x8067DCF0`.
//! That takes the `0x8067` planner bucket from 72 to 65 untranslated addresses.
//! Four spec-prose claims are corrected from the raw words: `0x80680FD0`'s
//! pipe call uses `0.0` for `f2`/`f4` (`0x807C9664`) and the same `0.0` as the
//! per-player neutral weight (the `48.0` the spec cites lives unused at
//! `0x807C9668`); `0x8070F370` has `16.0` at `0x807CCA84` and `0.5` at
//! `0x807CCA88` (swapped in the spec); and `0x806D1EF0` stores the *selected*
//! quantum index (`r31`, `0` on the already-moving path) at `+0x550`, not the
//! target index. The new `0x8067DCF0` body also corrects its Ghidra export,
//! which prints both y inequalities reversed (`y <= top && top - h <= y`).
//! See `docs/COVERAGE_WAVE151_BASES.md`.
//!
//! Wave 152 adds 10 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE151_BASES.md`, the 676-to-648-byte band: the triangular-weight
//! window filter `0x806C1040`, the attack/charge tick `0x806C7C20`, the
//! round-obstacle vertex builder `0x8070B550`, the radius sweep `0x8065DA00`, the
//! scene bring-up `0x807B87F0`, the two-pane orbiter `0x80682AA0`, the
//! record-table spawner `0x8068F220` and the four-slot sequence tick
//! `0x80638120`. The other two are `0x807b`-bucket bodies: the four-slot selected-bit
//! refresher `0x807BE160` and the frame-timer advance `0x807BC660`. Two
//! spec-prose claims are corrected from the raw words: `0x806C7C20`'s section-4b
//! limit is `-(raw + 128.0)` (`neg r3,r0` runs before `addis r0,r3,-8`), not
//! `(raw - 0x80000) / 4096`; and `0x8065DA00` calls `0x8011EBB0` only when
//! `+0x60C` is zero **and** the `+0x61C` chain is absent, which is the inverse of
//! the spec's Rust sketch and agrees with its own prose caveat. That takes the
//! `0x807b` planner bucket from 71 to 69 untranslated addresses. See
//! `docs/COVERAGE_WAVE152_BASES.md`.
//!
//! Wave 153 adds 10 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE152_BASES.md` (the 648-to-628-byte band): the `dGameOver_c`
//! save-image round trip `0x8061B890`, the `dMultiCourseSelect_c` cursor step
//! `0x8062BE20`, the boat-light band histogram `0x80703DC0`, the four-slot
//! join-panel tick `0x8074CBA0`, the `obj_waterfloat` transform `0x80752730`, the
//! `cobKinoko` model/clip binder `0x8076B710`, the Kameck ride/flight binder
//! `0x8078A8F0` and the map-enemy appear/fly machine `0x80792570`. The other two
//! are `0x8064`-bucket bodies: the 64-bit mask shifter `0x80648770` and the
//! `I_kinoko` variant model loader `0x8064CD60`, which takes that planner bucket
//! from 70 to 68 untranslated addresses. Two spec prose claims are corrected
//! from the raw words: `0x8074CBA0` takes the `+0x3F8` refresh branch when
//! `d < 0.0` (the `cror 2,1,2` test that Ghidra prints as `d < 0.0`), and
//! `0x80792570`'s state-2 particle call passes `f2 = 35.0` (`10.0 * 3.5`), not
//! `3.5`. `0x8076B710`'s clip loop also contains the `0x801651F0` binding call
//! that the spec's sketch omitted but its callee table listed. See
//! `docs/COVERAGE_WAVE153_BASES.md`.
//!
//! Wave 154 adds 13 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE153_BASES.md` (the 624-to-604-byte band): the `daRotDokan_c`
//! two-anchor pose `0x807310C0`, the `cobTsuta` growth machine `0x80794980`, the
//! World-7 Koopa create tail `0x80787BD0`, the player-link table rebuild
//! `0x807B2050`, the four-record `{0,1,3,2}` permutation `0x80637A40`, the
//! `lift_zen_shiro_yogan` spawn selector `0x806E7080`, the four-player result
//! wheel `0x80741010` and the `+0x2CC` record builder `0x8063A960`. The ninth is
//! the 12-byte height leaf `0x80794BF0` that `0x80794980` calls twice. The last
//! four are `0x806f`-bucket bodies: the resource release `0x806F1B30` and the
//! countdown trio `0x806FDC50`/`0x806FDCA0`/`0x806FDCB0`, which takes that
//! planner bucket from 69 to 65 untranslated addresses. Three spec-prose claims
//! are corrected from the raw words: `0x80794980`'s common tail seeds `+0x264`
//! with **`0.0`** (`0x807D0058`), not `1.0`; `0x806E7080` slices the flag word as
//! `(>>12)&0xF`, `(>>24)&3`, `(>>16)&0xF`, `(>>20)&0xF`, `(>>8)&3`, not the
//! `>>8`/`>>22`/`>>6` map of the sketch; and `0x807B2050`'s body is 624 bytes
//! even though its TSV extent is 620 (the final `blr` lies outside the extent).
//! See `docs/COVERAGE_WAVE154_BASES.md`.
//!
//! Wave 155 adds 11 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE154_BASES.md` (the 604-to-588-byte band): the `gabon_rock`
//! ground-contact body `0x8068D060`, the world-map course-node resolver
//! `0x80799340`, the `Wm_jr_electric*` four-node emitter `0x807005C0`, the
//! rotating fire cannon create body `0x8072B670`, the `dEasyPairing_c` four-slot
//! panel advance `0x80613680`, the `houdai_slope` create body `0x80733490`, the
//! rail-placement record builder `0x80746640` and the world-map node proximity
//! gate `0x8079BF00`. The other three are `0x8060`-bucket bodies: the
//! stop-1/start-2 channel pair `0x8060C910` and the two identical 16-word
//! release wrappers `0x8060A040`/`0x8060F630`, which takes that planner bucket
//! from 68 to 65 untranslated addresses. One spec-prose claim is corrected from
//! the raw words: `0x8072B670`'s `flip == 0` arm gets the second motion range
//! `(-8, 24, 8, 8)` and the flipped arm gets `(-8, 8, 8, -8)`, the reverse of
//! the spec table. See `docs/COVERAGE_WAVE155_BASES.md`.
//!
//! Wave 156 adds 17 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE155_BASES.md` (the 584-to-576-byte band): the
//! `daIntermittent_c` Splush climb `0x80695E00`, the `CS_W5_Ibara` model/clip
//! loader `0x8078F880`, the world `RouteInfo` CSV reader `0x807BAC40`, the
//! `dWorldSelect_c::StateID_OnStageWait` execute body `0x807BBE20`, the
//! `hanachan` four-segment plus head loader `0x807649B0`, the world-map ribbon
//! create body `0x807BE750`, the `cobBoard` loader `0x8075C6F0` and the
//! world-map request dispatcher `0x807C22C0`. The other nine are `0x8064`-bucket
//! bodies: the `Wm_ob_treasureboxwait`/`treasureboxtail` emitter `0x8064CF50`,
//! its per-frame caller `0x8064D0A0`, the cursor grid-extent calculator
//! `0x8064DE60` and the six release wrappers
//! `0x80649FD0`/`0x8064B040`/`0x8064B270`/`0x8064C220`/`0x8064D460`/`0x8064E470`,
//! which takes that planner bucket from 68 to 59 untranslated addresses. One
//! spec-prose claim is corrected from the raw words: `0x80695E00`'s
//! `0.95`-crossing test is an `if`/`else` whose upward arm is the *else*, so a
//! NaN height writes the limit instead of skipping both arms. See
//! `docs/COVERAGE_WAVE156_BASES.md`.
//!
//! Wave 157 adds 16 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE156_BASES.md` (the 572-to-560-byte band): the `daLiftScalesStep_c`
//! constructor `0x806DB340`, the `boat_light_wood` create body `0x807041B0`, the
//! `untei_rope` lift create body `0x80745DC0`, the world-map walker frame driver
//! `0x8077D340`, the World-7 Koopa model/part binder `0x80788090`, the XZ node
//! cosine `0x8079B7C0`, the `lift_spin_kinoko` player-occupancy handler
//! `0x806DF820` and the nine-row board screen handler `0x80628F70`. The other
//! eight are `0x8065`-bucket bodies of one `Wm_jr_bomb` family: the three-effect
//! burst `0x806587B0`, the two per-frame halves `0x80658280`/`0x806584B0`, the
//! contact/explosion state machine `0x806566F0`, the fuse re-arm and emit
//! `0x80657B30`, the `Wm_en_landsmoke` puff `0x80657BB0`, the wall bounce
//! `0x80657EA0` and the fuse-radius helper `0x80657FE0`, which takes that
//! planner bucket from 68 to 60 untranslated addresses. See
//! `docs/COVERAGE_WAVE157_BASES.md`.
//!
//! Wave 158 adds 13 functions. Eight are the "ready" rows of
//! `docs/SPEC_WAVE157_BASES.md` (the 560-to-544-byte band): the `cobGhost`
//! model-load state/cue body `0x80763C20`, the world-map rail-vehicle
//! position/aim update `0x807A0090`, the world-map route actor's target/heading
//! picker `0x8077C440`, the marker actor's 16-slot angle tape `0x80741A70`, the
//! course actor's character-heading/mount body `0x807390D0`, the world-map
//! actor's 60-frame target/idle handler `0x80776440`, the archive-name collector
//! `0x807B2550` and the rider-carrying actor's clamp/release body `0x806D8B90`.
//! The other five are `0x8061`-bucket bodies of the `dEasyPairing_c` screen: the
//! destructor wrapper `0x80612D30`, the layout load `0x80612EC0`, the per-player
//! occupancy scan `0x806131D0`, the state-apply body `0x80613380` and the
//! animation-gated exit `0x80613A30`, which takes that planner bucket from 67 to
//! 62 untranslated addresses. One spec-prose claim is corrected from the raw
//! words: `0x80776440`'s distance test materialises `|d| >= eps` through
//! `cror 2,1,2`, so the 60-frame countdown is armed when the remaining distance
//! is *below* the epsilon, not above it. See `docs/COVERAGE_WAVE158_BASES.md`.
//!
//! Wave 159 adds 39 functions from the dense small-body clusters ranked by
//! `docs/ANALYSIS_WAVE158_BASES.md`. Rank 1 is the `0x807C39D0..0x807C3B60`
//! state-flag machine over `+0x4EC..+0x540` (12 bodies), rank 2 the three
//! `0x807AC26x` vtable tail calls, rank 3 the `0x806A6A70..0x806A6AA0`
//! factory/velocity/interface trio, ranks 4-8 the five destructor families
//! (ten `free`-wrappers and five wrappers that also run the `+0x18`
//! destructor), rank 9 the `0x8071FB10..0x8071FB70` interface/transform trio,
//! and rank 10 the `0x80699F80..0x80699FE0` height predicates and state
//! chooser. Two export artifacts are corrected from the raw words:
//! `0x806A6A70`/`0x806A6A80` end in plain tail branches (their
//! `halt_baddata` is not truncation), and `0x8071FB10`/`0x807AC26x` are
//! `bctr` tail calls, not the exported `return 1` or jump-table warnings.
//! See `docs/COVERAGE_WAVE159_BASES.md`.
//!
//! Wave 160 adds 33 functions (1,872 bytes) from the next ranked clusters: the
//! `0x80721270`/`0x80721290` stores, the `0x80781C80`/`0x80781C90` name/effect
//! tail calls, the `0x8066B440`/`0x8066B470` reset and float copy, the
//! `0x8069ACD0`/`0x8069ACE0` timer arming, the `0x80615CC0..0x80615E40`
//! animation-table cluster, the `0x806BA630`/`0x806BA660` ground sequence, the
//! `0x8071F780`/`0x8071F7B0` interface pair, the `0x807571C0`/`0x807571E0`
//! scale-and-clamp pair, the `0x806BC610`/`0x806BC640` allocation pair, and
//! twelve destructor/flag singles including `0x8060D6F0`'s pane selector.
//! `0x8060D6F0` keeps a shipped no-op `+0x274` store, and the four 100-byte
//! destructor bodies keep the compiler's redundant `this` re-test. See
//! `docs/COVERAGE_WAVE160_BASES.md`.
//!
//! Wave 161 adds 55 twelve-byte constant getters (660 bytes). Each body is one
//! `lis`/`addi`/`blr` returning a shared object address, dominated by
//! `0x80377A04` (39 of the 55). Five getters need a negative-displacement
//! recompute (`0x8083` base with `-0x34BC`/`-0x34FC` wraps to
//! `0x8082CB44`/`0x8082CB04`) and `0x806E9B20` wraps `0x8036 - 0x7EFC` to
//! `0x80358104`. See `docs/COVERAGE_WAVE161_BASES.md`.
//!
//! Wave 162 adds 29 short bodies (368 bytes): the remaining eight-byte,
//! twelve-byte, sixteen-byte and twenty-byte singles. Highlights are the two
//! `0x80097170` aim-and-speed-`1.0` pairs, the two `0x800B8250` flag clears,
//! the `0x800F6D60` name-table calls at `0x807CFAF0`/`0x807D00A0`, the
//! `0x801662E0` query, the `0x80169020` object dispatch pair, the `0x807422D0`
//! RNG fallback, and the seven identical `mr r3,r4; b 0x801648B0` forwarders.
//! `0x807C1470` is an exact `value == 3` test through `cntlzw`/`rlwinm`. See
//! `docs/COVERAGE_WAVE162_BASES.md`.
//!
//! Wave 163 adds 35 bodies (580 bytes) from the 4-36 byte band: eleven empty
//! `blr` bodies, seven four-byte thunks (four to translated REL functions, two
//! to `main.dol` and one to `0x80773210`), and seventeen 24-36 byte singles
//! including the `0x800B3980` scale, the three `0x800D8B00` effect spawns, the
//! `0x800F6710`/`0x8016C890` table calls and the `1.0f32` triple store. See
//! `docs/COVERAGE_WAVE163_BASES.md`.
//!
//! Wave 164 adds the last ten 36-40 byte singles (384 bytes): the
//! `0x8005Cxxx` effect dispatch pair, the `0x80754570` global-latch + slot-`0x20`
//! call, the `0x80759A20`/`0x807BE130` interface refreshes, the two
//! `0x8007F950` member resets, the ground-threshold drop test, the
//! `0x801006E0` table call and the two `0x80162A20` zero predicates. See
//! `docs/COVERAGE_WAVE164_BASES.md`.
//!
//! Wave 165 adds 39 bodies (2,208 bytes) from the 44-64 byte band: 21
//! byte-identical A-type destructors through `0x802B9280`, eight registered
//! class-release dispatchers over `0x800F29F0`/`0x800F2A00`, and ten
//! `0x801628C0` allocator-plus-constructor factories. See
//! `docs/COVERAGE_WAVE165_BASES.md`.
//!
//! Wave 166 adds 28 bodies (1,556 bytes) from the rest of the 44-64 byte band:
//! ten `lwzu` virtual-slot wrappers, two more A-type destructors, four
//! base-constructor-plus-vtable installers, and twelve one-offs (the
//! `0x8078CFA0` result forward, the `0x800E0380`/`0x800CE190` global rebuild,
//! the `+0x530` double latch and the `0x80429FC0` flag test). See
//! `docs/COVERAGE_WAVE166_BASES.md`.
//!
//! Course/menu screen objects built by the wave-12 constructors share a layout:
//! `+0x60` class vtable, `+0x70`/`+0x74` NW4R layout, `+0x208..+0x21C` the
//! interface vtable group, `+0x220` the NW4R interface wrapper, and
//! class-specific flag bytes at `+0x24C..+0x2E0`. `dCourseTimeUp_c` is larger
//! and uses `+0xD9C..+0xDB4` for the same interface group.
//!
//! State descriptor used by the tables and handlers (0x30 bytes):
//! `+0x00` name-object vtable, `+0x04` name C string, `+0x08` unique name id,
//! `+0x0C..+0x2C` nine parameter words. [`fn_80600160`] is normally called with
//! the 12-byte link node at `descriptor - 0x10`; the `daHandLight_c` table at
//! `0x80690F70` uses `descriptor - 0x0C` instead.
//!
//! ## Calls that stay unknown
//!
//! Only addresses survive in the REL. A call such as `0x800C92F0` is emitted as
//! `abi_call3!(0x800C92F0, ...)` (a thin `platform::call3` wrapper) with an
//! `// unknown:` comment on first use. No Nintendo symbol is invented. Pure
//! compiler save/restore thunks in
//! the `0x802DCD70` family are documented and omitted because they have no
//! Rust-visible effect; see `docs/COVERAGE_r80260_802ed.md` for that trap.
//! The wave-3 pass also leaves `0x802DCBFC` (an unresolved indirect-jump stub),
//! `0x80651640` (a rejected paired-single reconstruction), and `0x80651590`
//! (truncated by bad instruction data) as address-only calls with explicit
//! `// unknown:`/`// partial:` notes.
//!
//! Deferred candidates are listed in `docs/COVERAGE_REL_d_basesNP.md`,
//! `docs/COVERAGE_WAVE3_BASES.md`, `docs/COVERAGE_WAVE4_BASES.md`,
//! `docs/COVERAGE_WAVE5_BASES.md`, `docs/COVERAGE_WAVE12_BASES.md`, and
//! `docs/COVERAGE_WAVE15_BASES.md`.

pub(crate) use crate::platform;

// The `interface_call_desc*` family takes the already-resolved descriptor
// address. It is a distinct type from the receiver so the two can never be
// passed in the wrong order (wave 248 shipped that reversal; see the type's
// doc comment in `runtime::cpp`).
pub(crate) use crate::runtime::cpp::Descriptor;

// The PowerPC ABI in this image passes pointers as 32-bit values. These thin
// wrappers keep the call sites close to the C while converting Rust `usize`
// object addresses at the boundary.
macro_rules! abi_call1 {
    ($addr:expr, $a:expr $(,)?) => {
        platform::call1($addr, $a as u32)
    };
}
#[allow(unused_imports)]
pub(crate) use abi_call1;
macro_rules! abi_call2 {
    ($addr:expr, $a:expr, $b:expr $(,)?) => {
        platform::call2($addr, $a as u32, $b as u32)
    };
}
#[allow(unused_imports)]
pub(crate) use abi_call2;
macro_rules! abi_call3 {
    ($addr:expr, $a:expr, $b:expr, $c:expr $(,)?) => {
        platform::call3($addr, $a as u32, $b as u32, $c as u32)
    };
}
#[allow(unused_imports)]
pub(crate) use abi_call3;
macro_rules! abi_call4 {
    ($addr:expr, $a:expr, $b:expr, $c:expr, $d:expr $(,)?) => {
        platform::call4($addr, $a as u32, $b as u32, $c as u32, $d as u32)
    };
}
#[allow(unused_imports)]
pub(crate) use abi_call4;
macro_rules! abi_call5 {
    ($addr:expr, $a:expr, $b:expr, $c:expr, $d:expr, $e:expr $(,)?) => {
        platform::call5($addr, $a as u32, $b as u32, $c as u32, $d as u32, $e as u32)
    };
}
#[allow(unused_imports)]
pub(crate) use abi_call5;
macro_rules! abi_call6 {
    ($addr:expr, $a:expr, $b:expr, $c:expr, $d:expr, $e:expr, $f:expr $(,)?) => {
        platform::call6(
            $addr, $a as u32, $b as u32, $c as u32, $d as u32, $e as u32, $f as u32,
        )
    };
}
#[allow(unused_imports)]
pub(crate) use abi_call6;

/// Calls a target function that takes no arguments and returns `u32`.
///
/// # Original
/// Host-side helper; no binary address. [`platform::call0`] discards the return
/// value, but several REL routines are declared `int f(void)`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call0_ret(addr: usize) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn() -> u32);
    function()
}

/// Calls a target with three `f32` and one `u32` argument.
///
/// # Original
/// Host-side ABI wrapper; models the PowerPC prototype of `0x801C0BD0`, which
/// builds a transform from three position floats and a matrix pointer. The
/// call sites in `8064c620_FUN_8064c620.c` and `80688610_FUN_80688610.c` load
/// `f1`/`f2`/`f3` with `lfs`, so the arguments are single precision even though
/// Ghidra prints `(double)` for the unprototyped callee.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the instruction stream.
#[inline]
pub(crate) unsafe fn call_f32x3_u32(addr: usize, a: f32, b: f32, c: f32, d: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, u32) -> u32);
    function(a, b, c, d)
}

/// Calls a target with four `f32` and two `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper; models the PowerPC prototype of `0x8007FBF0` as it
/// appears in `80725790_FUN_80725790.c` and `807259e0_FUN_807259e0.c`
/// (`work/ghidra/rel-d_basesNP/export/`, synthetic base `0x80600000`). The
/// instructions load `f1`..`f4` with `lfs`, so the four arguments are single
/// precision; Ghidra's `(double)` casts come from the missing prototype.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the instruction stream.
#[inline]
pub(crate) unsafe fn call_f32x4_u32x2(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: u32,
    f: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, f32, u32, u32) -> u32);
    function(a, b, c, d, e, f)
}

// ---------------------------------------------------------------------------
// Bootstrap and registry (0x806000F0..0x80600180)
// ---------------------------------------------------------------------------

/// Analysis address of the function-table pointer passed to the REL prolog.
/// `// observed:` `PTR_FUN_807c60f4` in `806000f0_entry.c`.
pub(crate) const PTR_FUN_807C60F4: usize = 0x807C_60F4;

/// Four-byte REL helper at `0x806001E0` (Ghidra size 4; effectively a `blr`).
pub(crate) const FUN_806001E0: usize = 0x8060_01E0;

/// Head of the global state-name linked list in BSS (`DAT_80822900`).
pub(crate) const STATE_LIST_HEAD: usize = 0x8082_2900;

/// REL entry point (`entry` in the export).
///
/// Calls the module initialiser at `0x80160A20` with a pointer to the module's
/// function table, then calls the four-byte thunk at `0x806001E0`.
///
/// # Original
/// `entry`, `0x806000F0`, 44 bytes,
/// `work/ghidra/rel-d_basesNP/export/806000f0_entry.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None. The PowerPC EABI entry function has no prototype.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x80160A20` (unknown) may register global constructors or the module's
/// prolog table. The second call is a no-op thunk in the analysed image.
///
/// # Safety
/// Must run on the target with the REL loaded at the analysis image's layout.
///
/// # Confidence
/// high - the body is two explicit calls and the addresses come from the
/// relocation table.
pub unsafe fn fn_806000f0() {
    // unknown: 0x80160A20 is a main.dol routine that consumes the REL's
    // function/ctor table at 0x807C60F4.
    abi_call1!(0x8016_0A20, crate::platform::rel(PTR_FUN_807C60F4) as u32);
    platform::call0(crate::platform::rel(FUN_806001E0));
}

/// Pushes one node onto the global registry list.
///
/// The node is three words: `next`, a callback, and a context value. The
/// callback is later invoked as `callback(context, 0xFFFFFFFF)` during
/// [`fn_80600180`].
///
/// # Original
/// `FUN_80600160`, `0x80600160`, 28 bytes,
/// `work/ghidra/rel-d_basesNP/export/80600160_FUN_80600160.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `context` - value stored at `node + 0x08` (passed back to the callback).
/// * `callback` - function pointer stored at `node + 0x04`.
/// * `node` - writable 12-byte registry node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three node words and replaces `DAT_80822900` with `node`.
///
/// # Safety
/// `node` must be a writable, aligned 12-byte block that outlives the list.
///
/// # Confidence
/// high - all three stores and the head update are visible.
pub unsafe fn fn_80600160(context: u32, callback: u32, node: usize) {
    let previous_head = platform::read_u32(crate::platform::rel(STATE_LIST_HEAD));
    platform::write_u32(node, previous_head);
    platform::write_u32(node + 4, callback);
    platform::write_u32(node + 8, context);
    platform::write_u32(crate::platform::rel(STATE_LIST_HEAD), node as u32);
}

/// Destroys every node in the global registry list.
///
/// For each node it reads the callback and context first, unlinks the node,
/// then calls `callback(context, 0xFFFFFFFF)`. The list is empty when the
/// function returns.
///
/// # Original
/// `FUN_80600180`, `0x80600180`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/80600180_FUN_80600180.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None; the head is the BSS word `DAT_80822900`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls every registered callback with `0xFFFFFFFF` and clears the list head.
///
/// # Safety
/// All list nodes and callbacks must still be valid when this runs; a callback
/// must accept `(u32, u32)`.
///
/// # Confidence
/// high - the loop and indirect call are fully explicit.
pub unsafe fn fn_80600180() {
    let mut node = platform::read_u32(crate::platform::rel(STATE_LIST_HEAD)) as usize;
    while node != 0 {
        let next = platform::read_u32(node) as usize;
        let callback = platform::read_u32(node + 4) as usize;
        let context = platform::read_u32(node + 8);
        platform::write_u32(crate::platform::rel(STATE_LIST_HEAD), next as u32);
        abi_call2!(callback, context, 0xFFFF_FFFF);
        node = next;
    }
}

// ---------------------------------------------------------------------------
// Shared object helpers
// ---------------------------------------------------------------------------

/// Reads a pointer-sized word from `addr`.
///
/// # Original
/// Host-side helper; models the `*(int *)(...)` loads used by the export.
///
/// # Safety
/// `addr..addr+4` must be readable.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn ptr_at(addr: usize) -> usize {
    platform::read_u32(addr) as usize
}

/// Calls `*(*(obj) + slot)` with `this = obj` and no extra arguments.
///
/// # Original
/// Host-side helper for the C pattern
/// `(**(code **)(*obj + slot))(obj)`.
///
/// # Safety
/// `obj` must point to a live object whose first word is a vtable containing a
/// valid function at `slot`.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn vmethod0(obj: usize, slot: usize) -> u32 {
    let vtable = ptr_at(obj);
    let function = ptr_at(vtable + slot);
    abi_call1!(function, obj as u32)
}

/// Calls `*(*(obj) + slot)` with `this = obj` and one extra argument.
///
/// # Original
/// Host-side helper for the C pattern
/// `(**(code **)(*obj + slot))(obj, arg)`.
///
/// # Safety
/// Same as [`vmethod0`]; `arg` must be valid for the callee.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn vmethod1(obj: usize, slot: usize, arg: u32) -> u32 {
    let vtable = ptr_at(obj);
    let function = ptr_at(vtable + slot);
    abi_call2!(function, obj as u32, arg)
}

/// Returns the player actor object for a slot index.
///
/// `// inferred:` the main.dol table at `0x8042A028` holds manager pointers at
/// `+4 + index * 4`; each manager exposes a factory at vtable `+0x5C`, and the
/// factory's virtual `+0x28` returns the actor/player view.
///
/// # Original
/// Host-side reconstruction of the inline expression in `FUN_80602460` and
/// `FUN_80602DB0` (`work/ghidra/rel-d_basesNP/export/80602460_FUN_80602460.c`
/// and `80602db0_FUN_80602db0.c`).
///
/// # Safety
/// Requires the main.dol player table and managers to be initialised.
///
/// # Confidence
/// medium - table/factory meaning is inferred from the expression shape.
#[inline]
pub(crate) unsafe fn player_actor(index: usize) -> usize {
    let table = ptr_at(0x8042_A028);
    let manager = ptr_at(table + 4 + index * 4);
    vmethod0(manager + 0x5C, 0x28) as usize
}

// A 17-byte stack result: four words plus one trailing byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct LayoutTransform {
    pub(crate) words: [u32; 4],
    pub(crate) tail: u8,
}

// The guest fills it in place: words at +0x00, the byte at +0x10.
impl platform::GuestPod for LayoutTransform {
    type Elem = LayoutTransform;
    const SIZE: usize = 17;
    unsafe fn store(&self, addr: usize) {
        self.words.store(addr);
        self.tail.store(addr + 16);
    }
    unsafe fn load(&mut self, addr: usize) {
        self.words.load(addr);
        self.tail.load(addr + 16);
    }
}

// ---------------------------------------------------------------------------
// Shared helpers for the wave-3 pass
// ---------------------------------------------------------------------------

/// Computes `base + index * stride` with C-style signed index arithmetic.
///
/// # Original
/// Host-side helper; models the `base + index * element_size` expressions in
/// `80602c20_FUN_80602c20.c`, `80602ee0_FUN_80602ee0.c`, and
/// `80603260_FUN_80603260.c`. A negative index is preserved as a negative byte
/// offset instead of wrapping through a Rust `usize` cast.
///
/// # Safety
/// The caller is responsible for the resulting address being mapped; this
/// helper performs no bounds check.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) fn elem(base: usize, index: i32, stride: usize) -> usize {
    (base as isize + index as isize * stride as isize) as usize
}

/// Reads a big-endian IEEE-754 double from `addr`.
///
/// # Original
/// Host-side helper; models the `double` load in
/// `80651830_FUN_80651830.c` (the `CONCAT44(0x43300000, value)` conversion and
/// the `DAT_807c8770` subtrahend).
///
/// # Safety
/// `addr..addr+8` must be readable in the target address space.
///
/// # Confidence
/// high - mechanical wrapper over [`platform::read_u32`].
#[inline]
pub(crate) unsafe fn read_f64(addr: usize) -> f64 {
    let high = platform::read_u32(addr) as u64;
    let low = platform::read_u32(addr + 4) as u64;
    f64::from_bits((high << 32) | low)
}

/// Builds and links one 0x30-byte state descriptor with the family template.
///
/// The nine parameter words are read from `params` in address order. The
/// name object at `desc` is then constructed from the `name` C string, the
/// class/shared vtable is installed at `desc + 0`, and the parameters are
/// copied to `+0x0C..+0x2C` in the fixed order `6,7,8,3,4,5,0,1,2`. Finally the
/// `{next, callback, context}` node at `node` is pushed with
/// [`fn_80600160`].
///
/// # Original
/// Host-side helper; generalises the identical bodies in `FUN_80609B70`,
/// `FUN_806E6810`, `FUN_806B23F0`, and `FUN_8074EAF0`
/// (`work/ghidra/rel-d_basesNP/export/80609b70_FUN_80609b70.c`,
/// `806e6810_FUN_806e6810.c`, `806b23f0_FUN_806b23f0.c`, and
/// `8074eaf0_FUN_8074eaf0.c`). Synthetic base `0x80600000`.
///
/// # Arguments
/// * `desc` - writable 0x30-byte state descriptor.
/// * `name` - address of the `da<Class>_c::StateID_<Name>` C string.
/// * `vtable` - vtable installed at `desc + 0`.
/// * `params` - base of the nine-word read-only parameter block.
/// * `callback` - per-state callback passed to [`fn_80600160`].
/// * `node` - 12-byte link node (usually `desc - 0x10`).
///
/// # Side effects
/// Writes the descriptor, the name-object header, and the registry list.
///
/// # Safety
/// All addresses must be mapped; `desc`, `node`, and `params` must be readable
/// or writable as described, and `0x8015F7C0` must be callable.
///
/// # Confidence
/// high - the descriptor layout is repeated identically by every selected table.
pub(crate) unsafe fn register_state_desc(
    desc: usize,
    name: usize,
    vtable: u32,
    params: usize,
    callback: u32,
    node: usize,
) {
    let p0 = platform::read_u32(params);
    let p1 = platform::read_u32(params + 0x04);
    let p2 = platform::read_u32(params + 0x08);
    let p3 = platform::read_u32(params + 0x0C);
    let p4 = platform::read_u32(params + 0x10);
    let p5 = platform::read_u32(params + 0x14);
    let p6 = platform::read_u32(params + 0x18);
    let p7 = platform::read_u32(params + 0x1C);
    let p8 = platform::read_u32(params + 0x20);

    // unknown: 0x8015F7C0 is the main.dol state-name constructor; it writes
    // the name vtable, the string pointer, and a unique id at desc +0/+4/+8.
    abi_call2!(0x8015_F7C0, desc, name);

    platform::write_u32(desc, vtable);
    platform::write_u32(desc + 0x0C, p6);
    platform::write_u32(desc + 0x10, p7);
    platform::write_u32(desc + 0x14, p8);
    platform::write_u32(desc + 0x18, p3);
    platform::write_u32(desc + 0x1C, p4);
    platform::write_u32(desc + 0x20, p5);
    platform::write_u32(desc + 0x24, p0);
    platform::write_u32(desc + 0x28, p1);
    platform::write_u32(desc + 0x2C, p2);

    fn_80600160(desc as u32, callback, node);
}

// ---------------------------------------------------------------------------
// Wave 4: da2DPlayer_c stage actor (0x80759C60..0x8075ABE0)
// ---------------------------------------------------------------------------
//
// `da2DPlayer_c` is the 2-D player proxy used by a side-scrolling stage. The
// class name and eleven state names come from `fn_80759c60`; the registration
// callback is the destructor `0x8075A5A0`. The object layout below is
// `// inferred:` from this cluster: `+0x60` vtable, `+0x7C` matrix, `+0xAC`
// position, `+0xDC` colour/scale, `+0x100..+0x104` halfword source angles,
// `+0x128..+0x134` previous position, `+0x184` state id, `+0x188` model
// instance, `+0x1A4` BRRES resource, `+0x1A8` animation object, `+0x1B4`
// animation slot, `+0x1F0` a reset word.

// ---------------------------------------------------------------------------
// `daYoshiEgg_c` actor (0x807A4930..0x807A5BC0)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Wave 6: shared float/ABI wrappers
// ---------------------------------------------------------------------------

/// Calls a target with one `f32` and one `u32` argument.
///
/// # Original
/// Host-side ABI wrapper for `0x80168FE0` and `0x801680E0`, whose C prototypes
/// are hidden by the missing debug types and print `(double)` for a value the
/// instruction stream loads with `lfs`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the callers.
#[inline]
pub(crate) unsafe fn call_f32_u32(addr: usize, a: f32, b: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32) -> u32);
    function(a, b)
}

/// Calls a target with one `f32` and two `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x80169F80`; the C prints
/// `(double)DAT_807cde1c` for the first argument, but the constant is loaded
/// as a single-precision value.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the callers.
#[inline]
pub(crate) unsafe fn call_f32_u32x2(addr: usize, a: f32, b: u32, c: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32, u32) -> u32);
    function(a, b, c)
}

/// Calls `*(*(obj) + slot)` and returns a single-precision result.
///
/// # Original
/// Host-side helper for the C pattern
/// `(double)(**(code **)(*obj + slot))(obj)` in
/// `80787bd0_FUN_80787bd0.c`; the cast is Ghidra's rendering of a `float`
/// return, not a real double result.
///
/// # Safety
/// `obj` must point to a live object whose first word is a vtable containing a
/// valid function at `slot`.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn vmethod0_f32(obj: usize, slot: usize) -> f32 {
    let vtable = ptr_at(obj);
    let function = ptr_at(vtable + slot);
    let method = crate::platform::guest_fn!(function, fn(u32) -> f32);
    method(obj as u32)
}

// ---------------------------------------------------------------------------
// Wave 22: `kazan_rock` actor behaviour (0x806B1830..0x806B2370)
// ---------------------------------------------------------------------------
//
// [`fn_806b1500`] builds the `0x480`-byte object whose vtable is `0x807F50E8`
// and [`fn_806b1730`] loads its `kazan_rock` BRRES. The bodies below are that
// object's per-frame behaviour: transform sync, landing check and sound,
// dust/smoke effects, collision response and the two execute variants.
//
// The class attribution `daKazanRock_c` is `// inferred:` from the adjacent
// state table [`fn_806b23f0`], which registers
// `daKazanRock_c::StateID_Fall` and `daKazanRock_c::StateID_BigFall` against
// the same actor range. The object layout used here is: `+0x60` vtable,
// `+0x7C` model transform, `+0xAC` position (x,y,z floats), `+0xB0` height,
// `+0xDC` scale (three floats), `+0x100`/`+0x102`/`+0x104` rotation
// (`s16` x/y/z), `+0x394` interface vtable, `+0x3F0` model holder,
// `+0x430` clip/collision helper, `+0x464` variant selector,
// `+0x468` latched landing flag and `+0x46C` dust-already-spawned flag.

/// Calls a target with two `f32` and two `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x80075270`, which the C prints with `(double)`
/// casts for two single-precision loads. Both `u32` arguments are the byte at
/// `actor + 0x38F` and a pointer to the returned float.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the callers.
#[inline]
pub(crate) unsafe fn call_f32x2_u32x2(addr: usize, a: f32, b: f32, c: u32, d: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32, u32) -> u32);
    function(a, b, c, d)
}

// ---------------------------------------------------------------------------
// Wave 23: next actor families (0x806B53F0..0x806B9930)
// ---------------------------------------------------------------------------
//
// This pass continues the address-ordered sweep above the wave-22 window and
// covers three groups:
//
// * `0x806B53F0..0x806B5CE0` - five bodies of an unnamed actor class, plus
//   three small vtable/name helpers at `0x806B6AA0..0x806B6CC0`. No class
//   string survives in this range, so the object layout is only what the
//   bodies touch: palette words at `+0x414..+0x432`, transform pointers at
//   `+0x5BC..+0x5DC`, the transform block at `+0x5E0`, the variant byte at
//   `+0x348`, the state word at `+0x360`, and speed/scale floats at
//   `+0x6C8..+0x6D8`. The owning constructor is outside this range.
// * `0x806B6DE0..0x806B7AD0` - the `wendy` boss actor. `0x806B6DE0`
//   allocates `0x1730` bytes, installs vtable `0x807F5E80`, and creates six
//   inline arrays; `0x806B7170` loads `s_g3d_wendy_brres_807F5DE8` and binds
//   the `s_wendy_ring_807F5E00` models. `0x806B6F10` is the state initialiser
//   and `0x806B7AD0` the per-frame dispatch. Layout: `+0x60` vtable,
//   `+0xAC` position, `+0xDC` scale, `+0x100..+0x104` three `s16` angles,
//   `+0x120` flags, `+0x318..+0x32C` speed words, `+0x348` variant byte,
//   `+0x360` state, `+0x394` interface vtable, `+0x3D0` accessor, `+0x3EC`
//   resource, `+0x3F0` five `0x40`-byte model holders, `+0x53C` ring count,
//   `+0x540` 120 x `0xC` position array, `+0xAE0` 120 speed floats, `+0xCC0`
//   five indices, `+0xCD4` five `0xA4`-byte effect objects, `+0x104C` four
//   `0x114`-byte objects, `+0x14AC` four `0xC`-byte periods and `+0x14DC` two
//   `0x128`-byte spawners.
// * `0x806B8E70..0x806B9930` - a second `0x6D8`-byte boss-effect actor with
//   vtable `0x807F61F0`, built from the `boss_ef_attack` BRRES and the
//   `ludwig_attack` pane (`s_boss_ef_attack_807F6148`, `s_ludwig_attack_807F6158`,
//   `s_Wm_lu_magicattack_807F61A8`). Layout: `+0x60` vtable, `+0x7C` matrix,
//   `+0xAC` position, `+0xDC` scale, `+0xE8`/`+0xEC` horizontal speeds,
//   `+0x100..+0x104` angles, `+0x10C` base speed, `+0x148` animation state,
//   `+0x1EC` collision block, `+0x348` variant byte, `+0x394` interface,
//   `+0x3D0` accessor, `+0x3EC` resource, `+0x3F0` model holder, `+0x430`
//   animation, `+0x434` animation binding, `+0x440` helper, `+0x464` offset
//   transform, `+0x470` timer, `+0x47C`/`+0x47E` target/current angle,
//   `+0x480` remaining ticks, `+0x484` player index, `+0x488` and `+0x5B0`
//   transform blocks, and `+0x6C4..+0x6D4` effect state.
//
// `0x806B7340`, `0x806B7690`, `0x806B7890` and `0x806B9800` are still rejected
// for their `ldexpf`/`unaff_GQR*` paired-single reconstructions; they are called
// by address where a selected body needs them.

/// Calls the virtual slot at `obj + 0x60` with `this = obj` and no extra
/// arguments.
///
/// # Original
/// Host-side helper for the C pattern
/// `(**(code **)(*(int *)(obj + 0x60) + slot))(obj)`. The actors in this
/// section keep their vtable pointer at `+0x60`, so [`vmethod0`] (which reads
/// the vtable from offset zero) cannot be used.
///
/// # Safety
/// `obj + 0x60` must hold a vtable with a valid function at `slot`.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn actor_method0(obj: usize, slot: usize) -> u32 {
    let vtable = platform::read_u32(obj + 0x60) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    abi_call1!(function, obj as u32)
}

/// Calls the virtual slot at `obj + 0x60` and returns a single-precision
/// result.
///
/// # Original
/// Host-side helper for the C pattern
/// `(double)(**(code **)(*(int *)(obj + 0x60) + slot))(obj)`, where the cast is
/// Ghidra's rendering of a `float` return in `f1`.
///
/// # Safety
/// `obj + 0x60` must hold a vtable with a valid function at `slot`.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn actor_method0_f32(obj: usize, slot: usize) -> f32 {
    let vtable = platform::read_u32(obj + 0x60) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    let method = crate::platform::guest_fn!(function, fn(u32) -> f32);
    method(obj as u32)
}

/// Calls a target with one `u32` argument and returns a `f32`.
///
/// # Original
/// Host-side helper for `0x80C3DFA0`, which the C prints as `(double)` but the
/// instruction stream returns in `f1`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f32_1(addr: usize, a: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(u32) -> f32);
    function(a)
}

// ---------------------------------------------------------------------------
// Wave 24: Koopa attack / jump / ship actors (0x806B9C60..0x806BFB80)
// ---------------------------------------------------------------------------
//
// This pass continues the address-ordered sweep above the wave-23 window. It
// covers three adjacent actor families whose class strings do not survive:
//
// * `0x806B9C60..0x806BB230` - a `0x3D8`-byte actor built by `0x806BA300`
//   (vtable `0x807F6440`) plus a second `0x718`-byte object built by
//   `0x806BA9A0` (vtable `0x807F66C8`). The model loader `0x806BABC0` opens
//   `s_g3d_boss_ef_attack_brres_807F65F4` and binds `s_koopa_attack_807F6620`;
//   `0x806BB230` spawns `s_Wm_ko_fireattack_807F6630`. Shared layout: `+0x60`
//   vtable, `+0x7C` matrix, `+0xAC` position, `+0xDC` scale, `+0x100..+0x104`
//   angles, `+0x1EC` collision block, `+0x348` variant byte, `+0x360` state,
//   `+0x38C`/`+0x390` player flags, `+0x394` interface, `+0x3D0` accessor,
//   `+0x3EC` resource, `+0x3F0` model holder, `+0x430`/`+0x434` animation,
//   `+0x5B0` transform, `+0x6C4..+0x710` effect/collision words.
// * `0x806BC410..0x806BE160` - the `0xC50`-byte jump actor allocated by
//   `0x806BC610` (vtable `0x807F6A00`). Its animation strings are `wait`,
//   `prov`, `go`, `jump_st`, `jumpA`, `jump_ed`, `prov2` and `shock`
//   (`0x807F69B4..0x807F69F8`). Layout: `+0x60` vtable, `+0x7C` matrix,
//   `+0xAC` position, `+0xE8`/`+0xEC` speeds, `+0x102` angle, `+0x114` gravity
//   step, `+0x1EC` collision block, `+0x348` variant byte, `+0x360` state,
//   `+0x544` interface, `+0x600` model accessor, `+0x604`/`+0x644` animation
//   pair, `+0xC3C`/`+0xC40`/`+0xC44`/`+0xC48` jump bookkeeping and `+0x780`
//   the platform height.
// * `0x806BF680..0x806BFB80` - the `KoopaShip` model actor. `0x806BF680`
//   builds the object and six `0x802DC9A0` callback tables; `0x806BFB80`
//   opens `s_g3d_KoopaShip_brres_807F746C` and binds `s_KoopaShip_807F7480`.
//   The remaining `Position_Peach`/`Position_Jr` helpers are left for a later
//   pass because they are called with a dropped `this` through `0x802DCD74`.
//
// Every selected body has a complete control-flow graph. `0x806BA630`,
// `0x806BAEB0`, `0x806B9720` and the paired-single bodies below this window
// remain untranslated; none of the selected bodies depends on them except by
// address calls that are documented at the call site.

/// Calls a target with two `f32` and one `u32` argument.
///
/// # Original
/// Host-side ABI wrapper. `FUN_806BA5E0` calls `0x80070BA0` with two
/// single-precision loads and a zero selector; the C prints `(double)` because
/// the callee has no prototype.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the caller.
#[inline]
pub(crate) unsafe fn call_f32x2_u32(addr: usize, a: f32, b: f32, c: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32) -> u32);
    function(a, b, c)
}

/// Calls `*(*(obj + 0x60) + slot)` with `this = obj` and one extra argument.
///
/// # Original
/// Host-side helper for the C pattern
/// `(**(code **)(*(int *)(obj + 0x60) + slot))(obj, arg)`. The actors in this
/// section keep their vtable pointer at `+0x60`.
///
/// # Safety
/// `obj + 0x60` must hold a vtable with a valid function at `slot`.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn actor_method1(obj: usize, slot: usize, arg: u32) -> u32 {
    let vtable = platform::read_u32(obj + 0x60) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    abi_call2!(function, obj as u32, arg)
}

// ---------------------------------------------------------------------------
// Wave 25: KoopaShip tail, boss actors and `lift_dokan` (0x806BF2C0..0x806C8AD0)
//
// This pass continues the address sweep above the wave-24 window. It completes
// two clusters and opens a third:
//
// * the tail of the `KoopaShip` actor from wave 24 - its transform helpers
//   (`0x806BF2C0`, `0x806BF340`), the shared matrix update (`0x806BFD50`), the
//   `Position_Peach` bone lookup (`0x806BFDF0`) and the four 4-entry callback
//   arrays built by `0x806C0010`;
// * the boss-actor family at `0x806C1820..0x806C3F00`, which drives the Larry
//   fight: actor start-up, the attack-bone lookup, the burst/fire-snake spawn,
//   the reset-and-sound body, two state handlers and the frame-callback
//   registration;
// * the Lemmy axle actor (`boss_lemmy_ashiba`) with its two constructors and
//   two BRRES loaders, and the `test_lift` / `lift_dokan` elevator actors with
//   their loaders, transform helpers and frame callbacks.
//
// The class attributions are `// inferred:` from the BRRES, pane and state
// strings named in each function; the REL itself carries no class names here.
// ---------------------------------------------------------------------------

/// Calls a target with one `f32` and one `u32` argument and returns `f64`.
///
/// # Original
/// Host-side ABI wrapper for `0x800E85A0`, whose C prototype is hidden and
/// prints `(double)` for a value the call sites load with `lfs`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f64_u32(addr: usize, a: f64, b: u32) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(f64, u32) -> f64);
    function(a, b)
}

/// Calls a target with two `f32` and three `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x800E23C0`, which the C calls with two
/// `(double)`-printed single-precision values followed by three words.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the callers.
#[inline]
pub(crate) unsafe fn call_f32x2_u32x3(addr: usize, a: f32, b: f32, c: u32, d: u32, e: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32, u32, u32) -> u32);
    function(a, b, c, d, e)
}

/// Calls a target with three `f32` and seven `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x8007FB80`, the frame-callback registration in
/// `806c3f00_FUN_806c3f00.c`. The instruction stream loads `f1`..`f3` and
/// `r3`..`r9`, so the mixed argument list is explicit.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the call site.
#[inline]
pub(crate) unsafe fn call_f32x3_u32x7(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
    j: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h, i, j)
}

// ---------------------------------------------------------------------------
// Wave 26: `lift_zen_yogan_down`, `lift_huriko` and the `0x9B38` lift manager
// (0x806C9080..0x806CD720)
//
// This pass continues the address-ordered sweep above wave 25. It covers the
// `lift_zen_yogan_down` elevator family (`0x806C9080..0x806C9B70`), the
// `lift_huriko` axle actor and its hand (`tomegu`) loader
// (`0x806CA130..0x806CC990`), and the first bodies of the unnamed
// `0x9B38`-byte lift actor (`0x806CD050..0x806CD720`).
//
// The class attributions are `// inferred:` from the BRRES, pane and variant
// strings named in each function; the REL itself carries no class names here.
// ---------------------------------------------------------------------------

/// Calls a target with no arguments and returns a single-precision value.
///
/// # Original
/// Host-side ABI wrapper for `0x800B2F50`, which
/// `806ca300_FUN_806ca300.c` calls twice without arguments and then promotes
/// to `double`. The export shows no argument setup, so the result is modelled
/// as `f32` in `f1`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// medium - no prototype survives; the return register is inferred from the
/// `(double)` cast in the caller.
#[inline]
pub(crate) unsafe fn call0_f32(addr: usize) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn() -> f32);
    function()
}

/// Frame callback that advances the `0x9B38` actor's model while inactive.
///
/// # Original
/// `FUN_806CD6E0`, `0x806CD6E0`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cd6e0_FUN_806cd6e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; idle byte `+0x9B34`, model `+0x3D4`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// `// inferred:` calls `0x800BE550` on the model when `+0x9B34` is zero; the
/// operation of that routine is `// unknown:`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the one branch and the constant return are explicit.
pub unsafe fn fn_806cd6e0(actor: usize) -> u32 {
    if platform::read_u8(actor + 0x9B34) == 0 {
        abi_call1!(0x800B_E550, actor + 0x3D4);
    }
    1
}

/// Frame callback that advances the `0x9B38` actor's model and callback block.
///
/// # Original
/// `FUN_806CD720`, `0x806CD720`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cd720_FUN_806cd720.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; model `+0x3D4`, callback block `+0x9A0C`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// `// inferred:` calls `0x800BE5F0` on the model and `0x8007F950` on the
/// callback block; both routines are `// unknown:` in detail.
///
/// # Safety
/// `actor` must be live and both sub-objects constructed.
///
/// # Confidence
/// high - both calls and the constant return are explicit.
pub unsafe fn fn_806cd720(actor: usize) -> u32 {
    abi_call1!(0x800B_E5F0, actor + 0x3D4);
    abi_call1!(0x8007_F950, actor + 0x9A0C);
    1
}

/// Calls a target with nine `u32`-sized words.
///
/// # Original
/// Host-side ABI wrapper for `0x800DF860`, which the C of
/// `806ceb40_FUN_806ceb40.c` calls with a pointer and eight halfword values
/// (`0x40`, `0x20`, `2`, `0x800`, `0`, `0`, `8`, `0x80`). The callee's own
/// export (`800df860_FUN_800df860.c`) types the eight values as `undefined2`,
/// so the extra bits of the words are discarded by the callee.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the callee's export.
#[inline]
pub(crate) unsafe fn call_u32x9(
    addr: usize,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h, i)
}

/// Calls a target with five `f64` and five `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x800DB180`, called by
/// `806ceb40_FUN_806ceb40.c` with five constants printed as `(double)` and
/// five words. The constants live as single-precision words at
/// `0x807CB450..0x807CB45C` and are widened exactly as the C shows.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// medium - the call prints doubles, but the export does not include the
/// callee, so the prototype is taken from the C rather than from instructions.
#[inline]
pub(crate) unsafe fn call_f64x5_u32x5(
    addr: usize,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
    j: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, f64, f64, f64, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h, i, j)
}

// ---------------------------------------------------------------------------
// Wave 29: `manjirou`/`bros_mega` props, mini-game balloons, boss blocks and
// the remaining stage model loaders (0x806EF6A0..0x8071FC40)
// ---------------------------------------------------------------------------

/// Calls a target with one `f32` and three `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper; models `0x801656C0`, called by
/// `806f03e0_FUN_806f03e0.c` (`work/ghidra/rel-d_basesNP/export/`, synthetic
/// base `0x80600000`) with a float constant, a pointer, an index and a second
/// pointer. The `lfs` load in the export makes the first argument single
/// precision even though Ghidra prints `(double)`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the call site.
#[inline]
pub(crate) unsafe fn call_f32_u32x3(addr: usize, a: f32, b: u32, c: u32, d: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32, u32, u32) -> u32);
    function(a, b, c, d)
}

/// Calls a target with two `f32` and four `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper; models `0x800E7970`, called by
/// `80712b90_FUN_80712b90.c` (`work/ghidra/rel-d_basesNP/export/`, synthetic
/// base `0x80600000`) with the clip length in `f1`/`f2`, two objects and a
/// stack word. The two `(double)` casts are Ghidra's rendering of single
/// precision `lfs` arguments.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the call site.
#[inline]
pub(crate) unsafe fn call_f32x2_u32x4(addr: usize, a: f32, b: f32, c: u32, d: u32, e: u32, f: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f)
}

/// Calls a target with six `f32` and one `u32` argument.
///
/// # Original
/// Host-side ABI wrapper; models `0x800D80B0`, called by
/// `806f0140_FUN_806f0140.c` (`work/ghidra/rel-d_basesNP/export/`, synthetic
/// base `0x80600000`) with six `lfs` constants and the destination matrix.
/// Ghidra prints every float as `(double)` because the callee has no
/// prototype in the export.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the call site.
#[inline]
pub(crate) unsafe fn call_f32x6_u32(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: f32,
    g: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, f32, f32, f32, u32) -> u32);
    function(a, b, c, d, e, f, g)
}

// ---------------------------------------------------------------------------
// Wave 33: bolt actor and adjacent lift_torokko constructor (0x806E9F40..0x806EC080)
// ---------------------------------------------------------------------------

/// Calls a target with four `f64` and eight `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper; models `0x8007FA40`, the range/callback registrar
/// called by `806ea110_FUN_806ea110.c` (`work/ghidra/rel-d_basesNP/export/`,
/// synthetic base `0x80600000`) with four float limits, the primary block, the
/// owner object, three callback words and three trailing controls. The four
/// `(double)` arguments are single-precision constants widened by the callee
/// prototype.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// medium - the argument order follows the C, whose callee prototype is
/// untyped; the same call shape is reconstructed in `game::enemies`.
#[inline]
pub(crate) unsafe fn call_f64x4_u32x8(
    addr: usize,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: u32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
    j: u32,
    k: u32,
    l: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, f64, f64, u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h, i, j, k, l)
}

/// Calls a target with one `f32` and four `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper; models `0x800C10F0`, called by
/// `806ea110_FUN_806ea110.c` with a float constant, the mover block, an
/// eight-byte position pair, a table word and a zero. The `lfs` load at the
/// call site makes the first argument single precision.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - the call site prints exactly one scalar and four words.
#[inline]
pub(crate) unsafe fn call_f32_u32x4(addr: usize, a: f32, b: u32, c: u32, d: u32, e: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e)
}

// ---------------------------------------------------------------------------
// Wave 49: `togezo` course actor and the `cob` fortress course objects
// ---------------------------------------------------------------------------
//
// The three actors below are all `dBase_c` derivations: they share the base
// constructor `0x800F5FD0`, store their vtable at `+0x60`, own a
// `m3d::mdl_c` at a fixed offset and are driven through the uniformly shaped
// `0x8016xxxx` NW4R model API. Only the model file and the number of panes
// differ, so the cluster is documented once here and each body keeps its own
// literal evidence.

/// Calls a target with three `f32` and five `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x800F69F0`, the actor-spawn/factory routine called
/// by [`fn_80784650`]. The `f1`..`f3` / `r3`..`r7` split comes from the C
/// prototype shape (`(double)x3` widened by Ghidra plus five word arguments);
/// single precision is inferred from the surrounding `lfs`-style float loads
/// used by the other wrappers in this file.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// medium - argument count and positions are literal; the float width is
/// inferred from the unprototyped `(double)` casts.
#[inline]
pub(crate) unsafe fn call_f32x3_u32x5(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
    h: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h)
}

// ---------------------------------------------------------------------------
// Wave 52: firepillar and `I_yoshi_egg` course actors (0x807A1FC0..0x807A47A0)
// ---------------------------------------------------------------------------
//
// Two `dBase_c` derivations that share the `0x807A` code island. The first
// installs `g3d/firepillar.brres` and drives two `Wm_ob_firespillar*` effect
// panes; the second loads `g3d/I_yoshi_egg.brres` and spawns the four
// `Wm_ob_eggbreak_*` effects. Neither class name survives in the export, so
// the bodies keep addresses and describe only literal strings and offsets.

/// Calls a target with one `f64` argument and returns a `f32`.
///
/// # Original
/// Host-side ABI wrapper for `0x800B2F10`, which the C prints as `(double)`.
/// The same routine is used by `src/game/enemies.rs` as a `f64`-argument,
/// `f32`-returning jitter/sine helper, so the argument is widened before the
/// call and the single-precision result is used directly.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// medium - the C shows the `(double)` argument and the `(float)` result; the
/// exact width split is taken from the sibling caller in `game::enemies`.
#[inline]
pub(crate) unsafe fn call_f64_f32(addr: usize, a: f64) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(f64) -> f32);
    function(a)
}

/// Looks up a key in the current tree record and reports whether it was found.
///
/// # Original
/// - Ghidra: `FUN_80772280` at `0x80772280` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772280_FUN_80772280.c`
///
/// # Arguments
/// * `this` - manager; `+0x338C` selects one of the four inline arrays.
/// * `_dropped` - present in the signature, unused by the body.
/// * `key` - lookup key passed to `0x800F3270`.
///
/// # Returns
/// `1` when the lookup returns a non-null record, `0` otherwise. The export
/// computes this as `(-result | result) >> 31`.
///
/// # Side effects
/// Calls `0x800F56B0` to resolve the current array element and `0x800F3270`
/// to query it.
///
/// # Safety
/// `this` must be live and `+0x338C` must be a valid array index.
///
/// # Confidence
/// medium - the arithmetic is literal; the meaning of the key and the callee
/// roles are inferred.
pub unsafe fn fn_80772280(this: usize, node: u32, key: u32) -> u32 {
    let index = platform::read_u32(this + 0x338C) as usize;
    let element = abi_call2!(0x800F_56B0, this + index * 0x16518 + 0x3394, node);
    let result = abi_call3!(
        0x800F_3270,
        this + index * 0x3F08 + 0x5C7F4,
        element,
        key
    );
    // observed: `(-result | result) >> 31` yields 1 for any nonzero result.
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Queries the current tree record without the boolean result.
///
/// # Original
/// - Ghidra: `FUN_80772300` at `0x80772300` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772300_FUN_80772300.c`
///
/// # Arguments
/// * `this` - manager; `+0x338C` selects one of the four inline arrays.
/// * `_dropped` - present in the signature, unused by the body.
/// * `key` - lookup key passed to `0x800F3270`.
///
/// # Returns
/// Nothing; the query result is discarded.
///
/// # Side effects
/// Calls `0x800F56B0` then `0x800F3270`, exactly like [`fn_80772280`].
///
/// # Safety
/// `this` must be live and `+0x338C` must be a valid array index.
///
/// # Confidence
/// high - both calls and the index arithmetic are literal.
pub unsafe fn fn_80772300(this: usize, node: u32, key: u32) -> u32 {
    let index = platform::read_u32(this + 0x338C) as usize;
    let element = abi_call2!(0x800F_56B0, this + index * 0x16518 + 0x3394, node);
    abi_call3!(
        0x800F_3270,
        this + index * 0x3F08 + 0x5C7F4,
        element,
        key
    )
}

/// Calls a target with four `f32` and one `u32` argument.
///
/// # Original
/// Host-side ABI wrapper; models the PowerPC prototype of `0x8015F140` as it
/// appears in `806ec420_FUN_806ec420.c`
/// (`work/ghidra/rel-d_basesNP/export/`, synthetic base `0x80600000`). The
/// export prints `(double)` for the four arguments because the callee has no
/// prototype, but the caller loads them with `lfs`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the call site.
#[inline]
pub(crate) unsafe fn call_f32x4_u32(addr: usize, a: f32, b: f32, c: f32, d: f32, e: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, f32, u32) -> f32);
    function(a, b, c, d, e)
}

// ---------------------------------------------------------------------------
// `dMultiCourseSelectContents_c` body helpers (0x80630030..0x80631520)
//
// These are the member bodies of the multi-course-select screen whose state
// table is [`fn_80631950`] and whose in-place constructor is [`fn_80631fe0`].
// The object keeps the NW4R layout at `+0x70`, the interface wrapper at
// `+0x208`, the hurdle/preview pane array at `+0x284`, the selected course
// index at `+0x298`, the mode at `+0x29C`, the pending sound/effect kind at
// `+0x2A4`, the clear-state timer at `+0x2A8`, and per-pane visibility bytes
// at `+0xBB` inside each pane object. Pane pointers live at `+0x248..+0x280`
// and the loaded TPL name table at `0x807DD420`.
// ---------------------------------------------------------------------------

/// Sets or clears bit 0 of an NW4R pane's `+0xBB` flag byte.
///
/// # Original
/// Host-side helper for the repeated C pattern
/// `*(byte *)(pane + 0xbb) = *(byte *)(pane + 0xbb) & 0xfe | 1`.
///
/// # Safety
/// `pane` must point to a live NW4R pane with a writable `+0xBB` byte.
///
/// # Confidence
/// high - mechanical wrapper around the literal bit operations.
#[inline]
pub(crate) unsafe fn pane_selected(pane: usize, on: bool) {
    let flags = platform::read_u8(pane + 0xBB);
    platform::write_u8(pane + 0xBB, if on { flags | 1 } else { flags & 0xFE });
}

// ---------------------------------------------------------------------------
// Wave 63: `0x806F` bucket - manjirou lift, respawn spawner and helpers
// ---------------------------------------------------------------------------
//
// Three unrelated slices of the `0x806F` bucket:
//
// 1. `manjirou`, the four-wheel lift the players ride. Its constructor
//    `0x806EFEF0`, model loader [`fn_806f03e0`] and transform writer
//    [`fn_806f0c10`] were recorded earlier. The bodies below are the rest of the
//    class: two `0x5C`-byte motion records at `+0x610`, four wheel-distance
//    accumulators at `+0x718`, a 256-entry angle history at `+0x752`, the
//    per-frame position deltas at `+0x700..+0x714`, and the state word `+0x360`.
// 2. An unnamed respawn spawner: `+0x398` counts 16-byte records at `+0x39C`,
//    each `[x, y, z, flags]`; the per-frame driver re-arms `+0x394` and spawns
//    actor id `0x20F` at every record.
// 3. Small menu/object helpers: a `0x768`-byte screen constructed by
//    [`fn_806f52b0`], a `0x398`-byte object that registers a global manager at
//    `0x8082ED60`, and two record writers.
//
// The float constants cited below were checked against the raw
// `work/rels/elf/d_basesNP.elf` word, not just the decompiler's decimal print.

/// Calls a target that takes one `f32` and returns the integer in `r3`.
///
/// # Original
/// Host-side ABI wrapper for `0x802DCC4C`, which the exports call as
/// `func_0x802dcc4c((double)(float)...)` and store straight into an `int`
/// (`work/ghidra/rel-d_basesNP/export/806f1170_FUN_806f1170.c`). The PowerPC
/// call passes the value in `f1`, so an `f32` parameter is correct; Ghidra
/// prints `double` only because the callee has no prototype.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f32_i32(addr: usize, a: f32) -> i32 {
    let function = crate::platform::guest_fn!(addr, fn(f32) -> i32);
    function(a)
}

// ---------------------------------------------------------------------------
// Wave 79: Ludwig lift member tail (0x80714150..0x807151F0) and Morton pillar
// start (0x80715810..0x807160B0)
// ---------------------------------------------------------------------------

/// Calls a target with three `f32` and two `u32` arguments.
///
/// # Original
/// Host-side helper for the C pattern `func(a, b, c, ptr, count)` whose three
/// float arguments arrive in `f1..f3`.
///
/// # Safety
/// `addr` must be the entry point of a function with that exact prototype.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f32x3_u32x2(addr: usize, a: f32, b: f32, c: f32, d: u32, e: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, u32, u32) -> u32);
    function(a, b, c, d, e)
}

// ---------------------------------------------------------------------------
// `WS` ship actor and the `I_kinoko` item actor (0x807656B0..0x80767A60)
// ---------------------------------------------------------------------------
//
// This section covers two neighbouring classes of the `0x8076` bucket.
//
// * The course object at `0x807656B0..0x80765960` (at least `0xE04` bytes) owns
//   four
//   randomised three-float transforms (`+0x454`, `+0x460`, `+0x46C` and the
//   live position `+0xAC`) and a 200-record array of three-float offsets at
//   `+0x484`. Its generators live at `0x807657F0`/`0x80765860` and call the
//   paired-single sampler `0x807658D0`, which is *not* translated here.
// * The `WS` actor built by [`fn_80765d90`] loads the `WS_W_X` / `WS_Select`
//   character models into three animation objects (`+0x1BC`, `+0x1E8`,
//   `+0x214`) and drives nine variants selected by its `+0x27C` word.
// * The `0x210`-byte item actor built by [`fn_80767240`] loads the
//   `I_kinoko_*` family (table `0x80815C98`), its clips (`0x80815CC8`), the
//   `SI_kinoko_*` overlay (`0x80815D38`) and the `stok_wait*` clips
//   (`0x80815DB0`), all indexed by the spawn-parameter nibble `+0x20C`.

/// Calls a target that takes one `f32` and returns `f32`.
///
/// # Original
/// Host-side ABI wrapper for `0x80237BD0`/`0x80237C40`, which the export
/// declares `double` because the REL has no prototype. The call sites load
/// `f1` with `lfs`, so the argument and result are single precision.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn f32_of_f32(addr: usize, a: f32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(f32) -> f32);
    function(a)
}

/// Calls a target with two `u32` arguments and returns `f32`.
///
/// # Original
/// Host-side ABI wrapper for `0x80167B30`/`0x80166300`/`0x801680C0`, which the
/// export declares `double` for the same missing-prototype reason.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_u32x2_f32(addr: usize, a: u32, b: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32) -> f32);
    function(a, b)
}

/// Calls a target with one `f32`, two `u32` and one `i16` argument.
///
/// # Original
/// Host-side ABI wrapper for [`fn_807669b0`]; the export prints the angle as
/// `short` because the two-byte value is a degree quantity, not a pointer.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f32_u32x2_i16(addr: usize, a: f32, b: u32, c: u32, d: i16) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32, u32, i16) -> u32);
    function(a, b, c, d)
}

// ---------------------------------------------------------------------------
// Screen-rectangle actors (0x80749510..0x8074DB10)
// ---------------------------------------------------------------------------

/// Returns the stage/view object used by the screen-space queries.
///
/// `// observed:` the expression is
/// `0x80429E98[stage_info[0x120E]] + 0x3B0 * index`; when the record's `+0x2C`
/// is zero the C substitutes a null pointer but keeps reading the rectangle
/// fields, so the zero is returned unchanged.
///
/// # Original
/// Host-side reconstruction of the inline expression in
/// `80749510_FUN_80749510.c`, `8074b770_FUN_8074b770.c` and
/// `8074c280_FUN_8074c280.c` (`work/ghidra/rel-d_basesNP/export/`, synthetic
/// base `0x80600000`).
///
/// # Safety
/// The stage tables at `0x80429E98` and `0x8042A1C8` must be initialised.
///
/// # Confidence
/// high - the same three-instruction expression appears literally in each
/// translated body.
#[inline]
pub(crate) unsafe fn stage_view() -> usize {
    let index = platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let view = platform::read_u32(0x8042_9E98) as usize + index * 0x3B0;
    if platform::read_i32(view + 0x2C) == 0 {
        0
    } else {
        view
    }
}

// ---------------------------------------------------------------------------
// Wave 91: `0x8079` bucket continuation (0x807948A0..0x8079FE20)
// ---------------------------------------------------------------------------

/// Calls a target with four `f64` arguments.
///
/// # Original
/// Host-side ABI wrapper; models `0x800F6810` as printed in
/// `80795c40_FUN_80795c40.c` (`work/ghidra/rel-d_basesNP/export/`), where the
/// four arguments are loaded into `f1`..`f4` before the call.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f64x4(addr: usize, a: f64, b: f64, c: f64, d: f64) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, f64, f64) -> u32);
    function(a, b, c, d)
}

/// Calls a target with two `f64` and four `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper; models `0x800F6110` as printed in
/// `80798510_FUN_80798510.c` (`work/ghidra/rel-d_basesNP/export/`).
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f64x2_u32x4(
    addr: usize,
    a: f64,
    b: f64,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f)
}

/// Calls a target with one `f64` and four `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper; models `0x80105060` as printed in
/// `807986b0_FUN_807986b0.c`, `807987e0_FUN_807987e0.c`,
/// `8079ee70_FUN_8079ee70.c` and `8079e4e0_FUN_8079e4e0.c`
/// (`work/ghidra/rel-d_basesNP/export/`).
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f64_u32x4(addr: usize, a: f64, b: u32, c: u32, d: u32, e: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e)
}

// ---------------------------------------------------------------------------
// `character_SV` player-model actor state machine (0x8077CD80..0x8077FD80)
// ---------------------------------------------------------------------------
//
// Wave 66 translated the tail of the same actor at `0x80780510..0x80782100`:
// the object builds a `character_SV` / `g3d/model.brres` player model
// ([`fn_8077e150`] is its constructor) and keeps a 21-entry animation-handle
// array at `+0x28C`. The bodies below are the member half of that class, i.e.
// the `+0x1D0` state word and the handlers it selects:
//
// * `0` idle, `1` re-baseline, `2`/`3` ground/air drift, `4`/`5` respawn,
//   `6` land, `7`/`8` climb, `9` fall, `10`/`11` throw, `12`/`13` dead.
//
// Shared fields used by every body: `+0x60` inline class vtable, `+0x1CC` the
// player view (its `+4` word is the NW4R model), `+0x1D0` the state,
// `+0x1D8..+0x1E0` the target position, `+0x1F4`/`+0x1F8` the current and
// pending animation ids, `+0x200` the variant/direction selector, `+0x214` the
// eight-byte record ring, `+0x2AC..+0x2B4` the working target vector,
// `+0x2C0` a frame countdown, `+0x294` the per-player parameter block and
// `0x8042A1A0` the global player manager. Roles that only the call sites prove
// are marked `// inferred:`.

/// Calls a target with three `f32` and two word arguments, returning `f64`.
///
/// # Original
/// Host-side ABI wrapper; models `0x80160AE0` as printed in
/// `8077fa10_FUN_8077fa10.c` (`work/ghidra/rel-d_basesNP/export/`), where the
/// three float constants arrive in `f1..f3`, the actor and the output vector in
/// `r4`/`r5`, and the result is compared as a `double`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, argument order taken from the call site.
#[inline]
pub(crate) unsafe fn call_f32x3_u32x2_f64(addr: usize, a: f32, b: f32, c: f32, d: u32, e: u32) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, u32, u32) -> f64);
    function(a, b, c, d, e)
}

/// Calls a target with one `f64` and three word arguments.
///
/// # Original
/// Host-side ABI wrapper; models `0x8077E410`, which every state body in this
/// region enters with a float constant in `f1` and three integers in
/// `r4..r6` (`8077e570_FUN_8077e570.c`).
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f64_u32x3(addr: usize, a: f64, b: u32, c: u32, d: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, u32, u32, u32) -> u32);
    function(a, b, c, d)
}

// ---------------------------------------------------------------------------
// Wave 106 - warp-cannon tail, the water-rail `0x1A4xx` family and the
// `cobCastle` door-flag tail (0x80750000..0x8075FD00)
// ---------------------------------------------------------------------------

/// Calls a target that takes one word and returns a `f64`.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// Host-side ABI wrapper; models `0x80754620`, whose only argument is the
/// water-rail actor pointer and whose result is the per-frame height delta
/// (`work/ghidra/rel-d_basesNP/export/80754620_FUN_80754620.c`). The export
/// prints the argument as `int` and the result as `double`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the two call sites.
#[inline]
pub(crate) unsafe fn call_u32_f64(addr: usize, a: u32) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(u32) -> f64);
    function(a)
}

// ---------------------------------------------------------------------------
// Wave 108: the multi-pane slide actor (0x80676D40..0x806790D0) and two
// Lemmy-ball helpers (0x80672E20, 0x80672F00)
// ---------------------------------------------------------------------------

/// Installs a state id on the state-machine interface at `actor + 0x394`.
///
/// # Original
/// Host-side helper; generalises the identical three-instruction sequence
/// `(**(code **)(*(int *)(actor + 0x394) + 0x18))(actor + 0x394, id)` that
/// appears in `80677f10_FUN_80677f10.c`, `80678a10_FUN_80678a10.c`,
/// `80678bb0_FUN_80678bb0.c`, `80678d50_FUN_80678d50.c`,
/// `80678e90_FUN_80678e90.c`, `80678f90_FUN_80678f90.c` and
/// `806790d0_FUN_806790d0.c` (`work/ghidra/rel-d_basesNP/export/`).
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - object whose interface pointer lives at `+0x394`.
/// * `id` - 0x30-byte state descriptor installed through the slot at `+0x18`.
///
/// # Side effects
/// One virtual call; the state machine owns the resulting transition.
///
/// # Safety
/// `actor + 0x394` must hold a live interface object with a valid vtable.
///
/// # Confidence
/// high - the receiver and the slot offset are identical at every cited site.
pub(crate) unsafe fn set_actor_state(actor: usize, id: u32) {
    let interface = platform::read_u32(actor + 0x394) as usize;
    abi_call2!(
        platform::read_u32(interface + 0x18) as usize,
        actor + 0x394,
        id
    );
}

/// Tests whether the actor's state machine currently equals `id`.
///
/// # Original
/// Host-side helper; generalises the five-instruction sequence
/// `p = (*(code**)(*(int*)(a + 0x394) + 0x28))(a + 0x394);`
/// `(*(code**)(*p + 0x14))(p, id) != 0` in `80677f10_FUN_80677f10.c`,
/// `80678280_FUN_80678280.c`, `80678d50_FUN_80678d50.c`,
/// `80678e90_FUN_80678e90.c`, `80678f90_FUN_80678f90.c` and
/// `806790d0_FUN_806790d0.c` (`work/ghidra/rel-d_basesNP/export/`).
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - object whose interface pointer lives at `+0x394`.
/// * `id` - state descriptor compared by the machine's `+0x14` query.
///
/// # Returns
/// `true` when the query returns a non-zero word. The exports test the result
/// with `(int)(-r | r) < 0`, which is "not zero".
///
/// # Side effects
/// Two virtual calls, no stores.
///
/// # Safety
/// `actor + 0x394` must hold a live interface object with a valid vtable.
///
/// # Confidence
/// high - receiver, slot offsets and the non-zero test are identical at every
/// cited site.
pub(crate) unsafe fn actor_state_is(actor: usize, id: u32) -> bool {
    let interface = platform::read_u32(actor + 0x394) as usize;
    let machine =
        abi_call1!(platform::read_u32(interface + 0x28) as usize, actor + 0x394) as usize;
    let vtable = platform::read_u32(machine) as usize;
    abi_call2!(platform::read_u32(vtable + 0x14) as usize, machine, id) != 0
}

/// Tests the character-select panel override flag.
///
/// Reads the byte at `+0x120D` of the player table at `0x8042A1C8` and reports
/// whether it equals `0x26`.
///
/// # Original
/// Host-side helper factored out of `FUN_806fa3d0`
/// (`work/ghidra/rel-d_basesNP/export/806fa3d0_FUN_806fa3d0.c`, synthetic base
/// `0x80600000`); the C inlines this test three times.
///
/// # Arguments
/// None.
///
/// # Returns
/// `true` when the player-table byte is `0x26` (`'&'`).
///
/// # Side effects
/// Reads `0x8042A1C8` and the byte 0x120D bytes into that object.
///
/// # Safety
/// The player table pointer must be initialised.
///
/// # Confidence
/// high - the comparison is literal.
#[inline]
pub(crate) unsafe fn is_special_panel_character() -> bool {
    platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120D) == 0x26
}

// ---------------------------------------------------------------------------
// Wave 115, group 1: the second `cobfirepillar` object and its player table
// (0x807866A0..0x807873A0)
//
// The class loads `g3d_model.brres` and the `cobfirepillar` pane, exactly like
// the `0x807A1FC0` object of wave 52, but its per-player constants are indexed
// by `*(this + 4) & 0xFF` and it owns one `0x1C`-byte and one `0x40`-byte
// runtime object at `+0x2B4`/`+0x2B8`. The class name is inferred from those
// strings; offsets, sizes and pool addresses are literal.
// ---------------------------------------------------------------------------

/// Calls a target with three `f32` and four `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x80788B50`; the export prints three `(double)`
/// casts because the callee has no prototype, but every caller loads the three
/// values with `lfs`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f32x3_u32x4(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g)
}

/// Calls a target with two `f32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x801611C0`, whose range arguments are printed as
/// `(double)` in `80783ce0_FUN_80783ce0.c`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f32x2(addr: usize, a: f32, b: f32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32) -> u32);
    function(a, b)
}

/// Calls a target that takes no arguments and returns one `f32`.
///
/// # Original
/// Host-side ABI wrapper; models the two probes `0x800B30C0`/`0x800B30E0`
/// whose results Ghidra prints as `(double)` in
/// `80749d00_FUN_80749d00.c` and `80749de0_FUN_80749de0.c`
/// (`work/ghidra/rel-d_basesNP/export/`, synthetic base `0x80600000`).
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// medium - the zero-argument shape is literal; the `f32` result is inferred
/// from the casts the export applies around each call.
#[inline]
pub(crate) unsafe fn call_f32_0(addr: usize) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn() -> f32);
    function()
}

/// Runs the "leave current state" virtual at `+0x1C` of the state interface.
///
/// # Original
/// Host-side helper; generalises the two-instruction sequence
/// `(**(code **)(*(int *)(a + 0x394) + 0x1c))(a + 0x394)` that follows
/// [`set_actor_state`] in `806b07e0_FUN_806b07e0.c`, twice in
/// `806b0900_FUN_806b0900.c`, in `806beeb0_FUN_806beeb0.c` and in
/// `806b96f0`'s tail (`work/ghidra/rel-d_basesNP/export/`).
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - object whose interface pointer lives at `+0x394`.
///
/// # Side effects
/// One virtual call; the state machine performs the transition.
///
/// # Safety
/// `actor + 0x394` must hold a live interface object with a valid vtable.
///
/// # Confidence
/// high - the receiver and the slot offset are identical at every cited site.
pub(crate) unsafe fn actor_state_leave(actor: usize) {
    let interface = platform::read_u32(actor + 0x394) as usize;
    abi_call1!(
        platform::read_u32(interface + 0x1C) as usize,
        actor + 0x394
    );
}

/// Calls a routine that takes two `f64` and one pointer-like word.
///
/// # Original
/// Host-side helper; `0x800E81A0` is declared
/// `void f(double, double, void *)` at every call site in this module.
///
/// # Arguments
/// * `addr` - target function.
/// * `a`, `b` - the two floating-point arguments.
/// * `c` - the trailing pointer, kept as a 32-bit word.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f64x2_u32(addr: usize, a: f64, b: f64, c: u32) {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, u32));
    function(a, b, c);
}

// ---------------------------------------------------------------------------
// Wave 129: the remaining ready bodies of the wave-128 specification
//
// `docs/SPEC_WAVE128_BASES.md` decoded twelve class-B addresses instruction by
// instruction. They are the pane/transform synchroniser `0x80642540`, the
// four-state launch family `0x8069B750`/`0x8069F640`/`0x8069FAB0`/
// `0x806A0290`/`0x806B5E00`, the three-mode oscillation driver `0x806F7BB0`,
// the field-pane rebuild `0x806F3350`, the spawn unpacker `0x806822B0`, the
// player-cursor quad `0x806FD820`, the six-entry digit selector `0x8070D1F0`
// and the fourteen-slot height probe `0x80686550`. Every constant is read back
// from the shipped image, so the bodies stay byte-verifiable.
// ---------------------------------------------------------------------------

/// Calls a target with ten `u32`-sized words.
///
/// # Original
/// Host-side ABI wrapper for `0x8007FAD0`, which
/// `806822b0_FUN_806822b0.c` calls with eight register words and two stack
/// words (the `+0x38F` byte and the `{1.0, 1.0, 1.0}` scale triple).
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the call site.
#[inline]
pub(crate) unsafe fn call_u32x10(
    addr: usize,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
    j: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h, i, j)
}

/// Calls a target with five `f64` and seven `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x800DB740`, the twelve-argument spawn
/// constructor called by `806822b0_FUN_806822b0.c`. The instruction stream
/// loads `f1`..`f5` and `r3`..`r9`, so the mixed argument list is explicit.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the raw call site
/// (`0x80682418`: `addi r3,r18,2348`, `mr r4,r18`, `extsh r5`, `lwz r6`, `lwz r7`,
/// `li r8,1`, `li r9,1`).
#[inline]
pub(crate) unsafe fn call_f64x5_u32x7(
    addr: usize,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
    j: u32,
    k: u32,
    l: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, f64, f64, f64, u32, u32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h, i, j, k, l)
}

/// Scans the flag bytes of the inline array object at `base` and returns the
/// first index whose low bit is set.
///
/// The scan stops at `base[1]` (the count), notifying the object at `base+0xC`
/// through its `+0x18` slot whenever the index leaves `base[4]`.
///
/// # Original
/// Host-side extraction of the four identical loops in
/// `80686550_FUN_80686550.c` (`work/ghidra/rel-d_basesNP/export/`,
/// synthetic base `0x80600000`).
///
/// # Safety
/// `base` must be the live inline-array object; `base+0x14` must point at the
/// flag bytes.
///
/// # Confidence
/// high - the four loops are byte-identical in the export.
pub(crate) unsafe fn scan_collision_flags(base: usize, start: i32) -> i32 {
    let mut index = start;
    while index < platform::read_i32(base + 4) {
        if !(-1 < index && index < platform::read_i32(base + 0x10)) {
            let notify = ptr_at(ptr_at(base + 0xC) + 0x18);
            abi_call1!(notify, base + 0xC);
        }
        let flags = platform::read_u32(base + 0x14) as usize;
        if platform::read_u8(flags + index as usize) & 1 != 0 {
            break;
        }
        index += 1;
    }
    index
}

/// Advances past one flagged element of the inline array object at `base`.
///
/// Skips indices from `from + 1` until either the count `base[1]` is reached or
/// a flag byte with the low bit set is found.
///
/// # Original
/// Host-side extraction of the two identical advances in
/// `80686550_FUN_80686550.c` (`work/ghidra/rel-d_basesNP/export/`,
/// synthetic base `0x80600000`).
///
/// # Safety
/// Same as [`scan_collision_flags`].
///
/// # Confidence
/// high - the two advances are byte-identical in the export.
pub(crate) unsafe fn advance_collision_flags(base: usize, from: i32) -> i32 {
    let mut index = from;
    loop {
        index += 1;
        if platform::read_i32(base + 4) <= index {
            break;
        }
        if !(-1 < index && index < platform::read_i32(base + 0x10)) {
            let notify = ptr_at(platform::read_u32(base + 0xC) as usize + 0x18);
            abi_call1!(notify, base + 0xC);
        }
        let flags = platform::read_u32(base + 0x14) as usize;
        if platform::read_u8(flags + index as usize) & 1 != 0 {
            break;
        }
    }
    index
}

// ---------------------------------------------------------------------------
// Wave 130 helpers
// ---------------------------------------------------------------------------

/// Reads a sign-extended `s16` from `base + 2 * index`.
///
/// # Original
/// Host-side helper for the `lhax r4, base, r0*2` form that the REL uses for its
/// small angle tables (`0x807CC908`, `0x807CC910`, `0x807C9BF6`). No binary
/// address; the multiply-and-add is the instruction's own effective address.
///
/// # Safety
/// `base + 2 * index` must be a readable `s16`.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn s16_table(base: usize, index: i32) -> i32 {
    let address = base.wrapping_add((index as isize * 2) as usize);
    platform::read_u16(address) as i16 as i32
}

/// Calls a target with two `f32` and five `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x807816B0`, called by
/// `807813f0_FUN_807813f0.c` as
/// `FUN_807816b0((float)delta, angle, &out, this, vec_a, vec_b, i)`: `f1`/`f2`
/// are loaded with `lfs`/`fmr` and `r3..r7` with `addi`/`or`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - the call site at `0x80781620..0x80781648` sets exactly these seven
/// registers (`r7 = i`, no eighth argument).
#[inline]
pub(crate) unsafe fn call_f32x2_u32x5(
    addr: usize,
    a: f32,
    b: f32,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g)
}

// ---------------------------------------------------------------------------
// Wave 131: the twelve class-B bodies from docs/SPEC_WAVE130_BASES.md
// (0x80642A20..0x80781DB0) and the 0x8061 mini-game cannon select cluster
// ---------------------------------------------------------------------------

/// Emits one screen-space line through `0x80077860`.
///
/// # Original
/// Host-side helper for the four identical call sites in
/// `8072fe10_FUN_8072fe10.c` and `80673f50_FUN_80673f50.c`: the callee takes
/// `(gfx, (u16)x, (u16)y, 0, (u16)id)`. No binary address; the truncations are
/// the caller's own `rlwinm ... 0,16,31` masks.
///
/// # Safety
/// `gfx` must be the live graphics singleton accepted by `0x80077860`.
///
/// # Confidence
/// high - mechanical wrapper, argument order taken from the call sites.
#[inline]
pub(crate) unsafe fn draw_screen_line(gfx: u32, x: i32, y: i32, line_id: u32) {
    abi_call5!(
        0x8007_7860,
        gfx,
        (x as u16) as u32,
        (y as u16) as u32,
        0,
        line_id & 0xFFFF
    );
}

// ---------------------------------------------------------------------------
// Wave 132: the fifteen class-B bodies of docs/SPEC_WAVE131_BASES.md
// (0x806333D0..0x807819B0) and the Wm_mr_ runner family from the `0x8075`
// planner bucket (0x80758A70..0x80759860)
// ---------------------------------------------------------------------------

/// Calls virtual slot `slot` of `obj` with three `f32` and one `u32` argument.
///
/// # Original
/// Host-side helper for the `Wm_mr_` runner family, whose shared animation
/// object at `*(this + 0x128) + 4` is driven through slot `+0x5C` with
/// `f1`/`f2`/`f3` and one integer selector
/// (`80758a70_FUN_80758a70.c`, `80758e00_FUN_80758e00.c`).
///
/// # Safety
/// `obj` must point to a live object whose first word is a vtable containing a
/// valid function at `slot`.
///
/// # Confidence
/// high - the register set is `f1..f3` plus `r4`, with `r3 = obj`.
#[inline]
pub(crate) unsafe fn vmethod_f32x3_u32(obj: usize, slot: usize, a: f32, b: f32, c: f32, arg: u32) -> u32 {
    let vtable = ptr_at(obj);
    let function = ptr_at(vtable + slot);
    call_f32x3_u32x2(function, a, b, c, obj as u32, arg)
}

// ---------------------------------------------------------------------------
// Wave 133: wave-132 specification bodies and the 0x807B planner bucket.
//
// The twelve bodies decoded by `docs/SPEC_WAVE132_BASES.md`, its four
// hand-off bodies (section 13) and ten small `0x807B` addresses. Every call is
// still address-only and every field role that the REL cannot prove carries an
// `// unknown:` note.
// ---------------------------------------------------------------------------

/// Calls a target with five `f32` and five `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x800DB180`, the ten-argument beam builder used by
/// [`fn_806df630`]. The five float arguments live in `f1..f5` and the five
/// integers in `r3..r7`; Ghidra prints the floats as `(double)` because the
/// callee has no prototype in this REL.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the three call sites in
/// `806df630_FUN_806df630.c`.
#[inline]
pub(crate) unsafe fn call_f32x5_u32x5(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
    j: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, f32, f32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h, i, j)
}

// ---------------------------------------------------------------------------
// Wave 134: the eight remaining ready bodies of the wave-133 specification
//
// `docs/SPEC_WAVE133_BASES.md` decoded twelve class-B addresses; the wave-133
// translation lane took four of them, so this wave lands the other eight
// (`0x806329E0`, `0x8065C100`, `0x8065C260`, `0x806FCDF0`, `0x806FFB50`,
// `0x807241C0`, `0x807485D0`, `0x807811D0`). The same pass fills seventeen
// still-untranslated bodies of the `0x806C` planner bucket: the release
// wrapper `0x806C0CD0`, the recursive chain walk `0x806C2E10`, the name test
// `0x806C2EF0`, the facing helper `0x806C3710`, the `0x4A0`-byte constructor
// `0x806C7360`, the two-string selector `0x806C8810`, the list accumulator
// `0x806C9940`, the two-call reset `0x806CA470`, the motion record
// `0x806CAC40`, the pickup chain `0x806CB270`, the input gate `0x806CCA70`,
// the angle clamps `0x806CFE60`/`0x806CFF20`, the flash timer `0x806CFED0`,
// two 12-byte descriptor getters (`0x806C17E0`, `0x806C3920`) and the effect
// dispatch `0x806CC620`. Every constant below was re-read from
// `work/rels/elf/d_basesNP.elf` at `(address - 0x80600000) + 0x1000`.
// ---------------------------------------------------------------------------

/// Calls a target with one `f32`, two `u32` and returns `f32`.
///
/// # Original
/// Host-side ABI wrapper for `0x8065C210`, the clamped lerp used by
/// [`fn_8065c100`]: the two integer arguments are the addresses of the `-16.0`
/// and `0.0` clamp bounds.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f32_u32x2_f32(addr: usize, a: f32, b: u32, c: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32, u32) -> f32);
    function(a, b, c)
}

/// Calls a target with one object pointer and returns `f32`.
///
/// # Original
/// Host-side ABI wrapper for the `0x800E7E20`/`0x800E7E30`/`0x800E7E40`/
/// `0x800E80B0` scalar accessors used by [`fn_8065c100`] and
/// [`fn_8065c260`]; each takes the sub-object at `this+0x9C20` in `r3`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn f32_of_obj(addr: usize, object: usize) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(u32) -> f32);
    function(object as u32)
}

/// Calls a target with four `f32` and eight `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x8007FA40`, the effect builder called by
/// [`fn_807241c0`] with `f1..f4` and `r3..r10`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f32x4_u32x8(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: u32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
    j: u32,
    k: u32,
    l: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, f32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h, i, j, k, l)
}

// ---------------------------------------------------------------------------
// Wave 135: wave-134 class-B specification bodies (0x80608DF0..0x80781B60)
// ---------------------------------------------------------------------------

/// Calls a target with one `f32` argument and returns `f32`.
///
/// # Original
/// Host-side ABI wrapper for `0x802BE470`, the single-precision square root used
/// by [`fn_80780a90`]; the argument and the result both travel in `f1`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f32_f32(addr: usize, a: f32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(f32) -> f32);
    function(a)
}

/// Calls a target with two `f32` and six `u32` arguments and returns `u32`.
///
/// # Original
/// Host-side ABI wrapper for the two `+0xA0` effect virtuals called from
/// `0x806B7CD0`: `f1`/`f2` carry the ring axis, `r3..r8` the sub-object, the
/// effect name, two zero arguments, the effect record and the position vector.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f32x2_u32x6(
    addr: usize,
    a: f32,
    b: f32,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
    h: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h)
}

/// Calls a target with three word arguments and returns `f32`.
///
/// # Original
/// Host-side ABI wrapper; models `0x806601B0`, the timer helper that
/// [`fn_8065f910`] calls as `(int*, float*, int*) -> f32`.
///
/// # Safety
/// `addr` must point to a function with this ABI and the three pointers must
/// remain valid for the duration of the call.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_u32x3_f32(addr: usize, a: u32, b: u32, c: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32, u32) -> f32);
    function(a, b, c)
}

// ---------------------------------------------------------------------------
// World select: dWorldSelect_c constructor (0x807BD110)
// ---------------------------------------------------------------------------

/// State name table owned by [`fn_807bd110`]; one C string per registered
/// `dWorldSelect_c::StateID`.
///
/// # Original
/// Host-side table; the 13 name pointers are the `s_...` operands of
/// `func_0x8015f7c0` in
/// `work/ghidra/rel-d_basesNP/export/807bd110_FUN_807bd110.c`.
///
/// # Confidence
/// high - every pointer is read from the `.data` block at
/// `0x8082108C..0x80821284` of the shipped REL.
pub(crate) const WORLD_SELECT_STATE_NAMES: [u32; 13] = [
    0x8082_108C, // dWorldSelect_c::StateID_OnStageWait
    0x8082_10B0, // dWorldSelect_c::StateID_OpenAnimeEndWait
    0x8082_10DC, // dWorldSelect_c::StateID_SelectExpand
    0x8082_1104, // dWorldSelect_c::StateID_Select
    0x8082_1124, // dWorldSelect_c::StateID_IsLandSizeDown
    0x8082_114C, // dWorldSelect_c::StateID_IslandMove
    0x8082_1170, // dWorldSelect_c::StateID_IslandAgainMoveWait
    0x8082_119C, // dWorldSelect_c::StateID_ExitAnimeEndWait
    0x8082_11C8, // dWorldSelect_c::StateID_DecisionAnimeEndWait
    0x8082_11F8, // dWorldSelect_c::StateID_SceneChangeWait
    0x8082_1220, // dWorldSelect_c::StateID_World9OnStageStartWait
    0x8082_1250, // dWorldSelect_c::StateID_World9OnStageAnimeEndWait
    0x8082_1284, // dWorldSelect_c::StateID_World9DeMoEndWait
];

// ---------------------------------------------------------------------------
// World 9: water-level sequence (0x8071D500)
// ---------------------------------------------------------------------------

/// Creates a named object at a position through the `+0xA0` slot of an embedded
/// world-map sub-object.
///
/// # Original
/// Host-side helper for the C pattern
/// `(**(code **)(*obj + 0xA0))(obj, name, 0, &vec, 0, 0)` as emitted by
/// `FUN_8071d500` at `0x8071D654` and friends
/// (`work/ghidra/rel-d_basesNP/export/8071d500_FUN_8071d500.c`).
///
/// # Arguments
/// - `obj`: address of the embedded sub-object whose first word is its vtable.
/// - `name`: pointer to the ASCII object name.
/// - `vec`: three `f32` components passed by address.
///
/// # Returns
/// Nothing; the callee's result is discarded.
///
/// # Safety
/// `obj` must be a live sub-object and `name`/`vec` must stay valid for the
/// duration of the call.
///
/// # Confidence
/// high - mechanical wrapper, confirmed at three call sites.
#[inline]
pub(crate) unsafe fn worldmap_create(obj: usize, name: u32, vec: &[f32; 3]) {
    // The game reads these through their addresses: guest copies.
    let vec = crate::platform::GuestLocal::new(*vec);
    let create = ptr_at(ptr_at(obj) + 0xA0);
    abi_call6!(create, obj, name, 0, vec.as_ptr() as u32, 0, 0);
}

/// Normalises the 2-D engine time and plays one world-map sound id.
///
/// # Original
/// Host-side helper for the repeated block
/// `8006a3f0(&dst, &(800B30C0(), 800B30E0())); 80199390(sound, id, this[0], &dst, 0)`
/// in `FUN_8071d500`
/// (`work/ghidra/rel-d_basesNP/export/8071d500_FUN_8071d500.c`).
///
/// # Safety
/// `this` must be the live world-map object and `*(void**)0x80429D60` the
/// sound manager.
///
/// # Confidence
/// high - the two calls and their argument order are literal at all three
/// sites (`0x8071D6B4`/`0x8071D6CC`, `0x8071D824`/`0x8071D83C`,
/// `0x8071D948`/`0x8071D960`).
#[inline]
pub(crate) unsafe fn play_worldmap_sound(this: usize, id: u32) {
    let mut source = crate::platform::GuestLocal::new( [call_f32_0(0x800B_30C0), call_f32_0(0x800B_30E0)]);
    let mut normalised = crate::platform::GuestLocal::new( [0.0f32; 2]);
    abi_call2!(
        0x8006_A3F0,
        normalised.as_mut_ptr() as u32,
        source.as_mut_ptr() as u32
    );
    let sound = platform::read_u32(0x8042_9D60);
    abi_call5!(
        0x8019_9390,
        sound,
        id,
        platform::read_u32(this),
        normalised.as_ptr() as u32,
        0
    );
}

/// Calls a target with five `f32` and seven `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x800DB740`, which `FUN_8067fc80` calls with
/// `f1..f5 = 400, 0, -400, 0, -400` and `r3..r9 = segment, this, phase, 0,
/// 7456, 1, 1`
/// (`work/ghidra/rel-d_basesNP/export/8067fc80_FUN_8067fc80.c`, call site
/// `0x8067FE18`).
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper; the seven integer registers are set explicitly
/// before the `bl`.
#[inline]
pub(crate) unsafe fn call_f32x5_u32x7(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
    j: u32,
    k: u32,
    l: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, f32, f32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h, i, j, k, l)
}

/// Three-pass crossing test over the 0x16518-stride area records, keyed by two
/// opaque 4-byte words.
///
/// `0x800F56B0` builds the "one past the last area" sentinel; `0x800F3270`
/// resolves the key to a second word stored at `+4`. The three passes then walk
/// every element list of every area block and compare each element's two key
/// words (`element + 1` and `element + 5`) against the sentinel and the resolved
/// key. The two ground predicates `0x80774BD0` / `0x80774D00` are only consulted
/// when a comparison matched.
///
/// # Original
/// - Ghidra: `FUN_80772370` at `0x80772370` (1,108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772370_FUN_80772370.c`
///
/// # Arguments
/// * `this` - the area owner: count `+0x338C`, outer rows `+0x3390`, first
///   block `+0x3394` (stride `0x16518`), parallel records `+0x5C7F4`
///   (stride `0x3F08`).
/// * `_unused` - the export's `param_2`; `r4` is dead on entry.
/// * `key_a` - the first key word, forwarded to `0x800F3270` and `0x80774D00`.
///
/// # Returns
/// `1` when any record crosses, `0` otherwise.
///
/// # Side effects
/// Reads only; the five `0x800F5xxx` accessors and the two predicates are
/// unclaimed but pure at their call sites.
///
/// # Safety
/// `this` must be a live area owner whose `+0x16518` blocks are initialised, and
/// `[0x...]`-free: no global is dereferenced. The blocks are walked with the
/// literal strides.
///
/// # Confidence
/// medium - every branch, offset and both keys are literal; the accessors
/// `0x800F56B0` / `0x800F3270` / `0x800F57F0` / `0x800F5810` / `0x800F5930` are
/// named by address and argument shape only. The wave-143 prose claimed pass 3
/// had an `else` between its two sub-passes; the raw words show two independent
/// `if`s, which is what this body implements.
pub unsafe fn fn_80772370(this: usize, node: u32, key_a: u32) -> u32 {
    let count = platform::read_i32(this + 0x338C) as usize;
    let end = abi_call2!(0x800F_56B0, this + 0x3394 + count * 0x16518, node) as usize;
    let hit = abi_call3!(
        0x800F_3270,
        this + 0x5C7F4 + count * 0x3F08,
        end,
        key_a
    ) as usize;
    if hit == 0 {
        return 0;
    }
    let key_b = hit + 4;
    let memcmp4 = |left: usize, right: usize| -> bool {
        abi_call3!(0x802E_1BD0, left, right, 4u32) == 0
    };
    let mut result = 0u32;
    let rows = platform::read_i32(this + 0x3390);

    // Pass 1: the element's two key words match the sentinel/key pair in either
    // order.
    for row in 0..rows {
        let block = this + 0x3394 + row as usize * 0x16518;
        let elements = platform::read_i32(block + 0x14);
        for index in 0..elements {
            let element = abi_call2!(0x800F_57F0, block, index) as usize;
            let ordered = memcmp4(element + 1, end) && memcmp4(element + 5, key_b);
            let swapped = memcmp4(element + 5, end) && memcmp4(element + 1, key_b);
            if (ordered || swapped)
                && abi_call2!(crate::platform::rel(0x8077_4BD0), this, element) != 0
                && abi_call3!(crate::platform::rel(0x8077_4D00), this, end, key_b) != 0
            {
                result = 1;
            }
        }
    }

    // Pass 2: element lists with more than one entry must contain both keys.
    for row in 0..rows {
        let block = this + 0x3394 + row as usize * 0x16518;
        let elements = platform::read_i32(block + 0x14);
        for index in 0..elements {
            if abi_call2!(0x800F_5930, block, index) > 1 {
                let base = abi_call2!(0x800F_57F0, block, index) as usize;
                let mut flags = 0u32;
                // observed: the bound is re-read from the accessor every pass.
                let total = abi_call2!(0x800F_5930, block, index);
                for sub in 0..total {
                    let entry = abi_call3!(0x800F_5810, block, index, sub) as usize;
                    if memcmp4(entry, end) {
                        flags |= 1;
                    }
                    if memcmp4(entry, key_b) {
                        flags |= 2;
                    }
                }
                if flags == 3
                    && abi_call2!(crate::platform::rel(0x8077_4BD0), this, base) != 0
                    && abi_call3!(crate::platform::rel(0x8077_4D00), this, end, key_b) != 0
                {
                    result = 1;
                }
            }
        }
    }

    // Pass 3: two independent sub-passes on opposite key/sentinel guards.
    for row in 0..rows {
        let block = this + 0x3394 + row as usize * 0x16518;
        let elements = platform::read_i32(block + 0x14);
        for index in 0..elements {
            let total = abi_call2!(0x800F_5930, block, index);
            if total == 0 {
                continue;
            }
            let element = abi_call2!(0x800F_57F0, block, index) as usize;

            // 3a: the sentinel sits at element+1 or element+5; look for the key.
            if memcmp4(element + 1, end) || memcmp4(element + 5, end) {
                let count = abi_call2!(0x800F_5930, block, index);
                for sub in 0..count {
                    let entry = abi_call3!(0x800F_5810, block, index, sub) as usize;
                    if memcmp4(entry, key_b)
                        && abi_call2!(crate::platform::rel(0x8077_4BD0), this, element) != 0
                        && abi_call3!(crate::platform::rel(0x8077_4D00), this, end, key_b) != 0
                    {
                        result = 1;
                    }
                }
            }

            // 3b: the key sits at element+1 or element+5; look for the sentinel.
            if memcmp4(element + 1, key_b) || memcmp4(element + 5, key_b) {
                let count = abi_call2!(0x800F_5930, block, index);
                for sub in 0..count {
                    let entry = abi_call3!(0x800F_5810, block, index, sub) as usize;
                    if memcmp4(entry, end)
                        && abi_call2!(crate::platform::rel(0x8077_4BD0), this, element) != 0
                        && abi_call3!(crate::platform::rel(0x8077_4D00), this, end, key_b) != 0
                    {
                        result = 1;
                    }
                }
            }
        }
    }

    result
}

/// Calls a target with one `f32` and one `u32` argument and returns `f32`.
///
/// # Original
/// Host-side ABI wrapper for `0x807537D0`, whose raw call sets `f1` and `r3` and
/// whose result is read back from `f1`. Ghidra prints `(double)` because the
/// callee has no prototype in the export.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the call site.
#[inline]
pub(crate) unsafe fn call_f32_ret_u32(addr: usize, a: f32, b: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32) -> f32);
    function(a, b)
}

// ---------------------------------------------------------------------------
// Wave 146: the eight "ready" rows of `docs/SPEC_WAVE145_BASES.md` and five
// `0x8064` planner-bucket bodies (0x80630820..0x807BFFA0 and 0x80645080..
// 0x8064D5E0)
//
// The eight specification bodies are the 0.9-1.0 KB band of `d_basesNP`. Every
// field offset, pool word and argument register below was re-read from
// `work/rels/elf/d_basesNP.elf` at `(address - 0x80600000) + 0x1000` and
// cross-checked against the Ghidra export in
// `work/ghidra/rel-d_basesNP/export/`. Where the export and the wave-145 prose
// disagreed, the raw words were decoded and the body follows them; the three
// corrections are listed in `docs/COVERAGE_WAVE146_BASES.md`. The bucket bodies
// are the `0x8064` helpers that are not `0x802DCBFC` indirect-jump forwarders
// (those stay open, exactly as in wave 145).
// ---------------------------------------------------------------------------

/// Calls a target with three `f32` and six `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper for `0x800DB210`, the shadow/decal record submit used by
/// [`fn_80669560`]. The call site at `0x8066965c..0x8066967c` sets
/// `r3 = record`, `r4 = owner`, `r5 = &position`, `f1..f3` with `lfs`/`fmr`,
/// `r6 = angle` (`extsh`), `r7 = 1` and `r8 = 0`, so the mixed list is exact.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the instruction stream.
#[inline]
pub(crate) unsafe fn call_f32x3_u32x6(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, u32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g, h, i)
}

/// Copies the position into the source vector and the controller's target into
/// the destination vector, publishes the span and stores the next state.
///
/// # Original
/// Host-side helper for the state-2/state-8 body of [`fn_8077c670`]; the two
/// copies and the `0x80160E80` call are `0x8077C718..0x8077C75C` and
/// `0x8077C860..0x8077C8A8` in
/// `work/ghidra/rel-d_basesNP/export/8077c670_FUN_8077c670.c`.
///
/// # Arguments
/// * `this` - cursor object.
/// * `controller` - `*(u32*)0x8042A1A0`; its `+0x1FC..+0x204` is the target.
/// * `next` - state stored at `+0x274` afterwards.
///
/// # Safety
/// `this` and `controller` must be live.
///
/// # Confidence
/// high - six word copies, one two-argument call and one store per state.
#[inline]
pub(crate) unsafe fn snapshot_source_and_target(this: usize, controller: usize, next: i32) {
    platform::write_u32(this + 0x278, platform::read_u32(this + 0xAC));
    platform::write_u32(this + 0x27C, platform::read_u32(this + 0xB0));
    platform::write_u32(this + 0x280, platform::read_u32(this + 0xB4));
    platform::write_u32(this + 0x1D8, platform::read_u32(controller + 0x1FC));
    platform::write_u32(this + 0x1DC, platform::read_u32(controller + 0x200));
    platform::write_u32(this + 0x1E0, platform::read_u32(controller + 0x204));
    let span = abi_call2!(
        0x8016_0E80,
        (this + 0xAC) as u32,
        (this + 0x1D8) as u32
    ) as u16;
    platform::write_u16(this + 0x108, span);
    platform::write_u16(this + 0x102, span);
    platform::write_i32(this + 0x274, next);
}

/// Spawns an actor through `0x800F2A00` with the three-float zero vector.
///
/// # Original
/// Host-side helper for the four `func_0x800f2a00(id, parent, variant, &pos, 0)`
/// call sites in `80760700_FUN_80760700.c`. Each site rebuilds the vector from
/// `main.dol` BSS `0x80377DC8..0x80377DD0` (three `f32` zeros).
///
/// # Safety
/// `parent` must be a live actor and `id` a spawnable actor id.
///
/// # Confidence
/// high - the argument registers are fixed by the export.
#[inline]
pub(crate) unsafe fn door_spawn_800f2a00(id: u32, parent: usize, variant: u32, slot: u32) -> usize {
    // observed: each site passes its own `addi r6,r1,<slot>` in 0x80760700's
    // frame; 0x800F2A00 keeps that address in `0x80429D98`.
    let zero = crate::platform::GuestLocal::at_frame(slot, [
        platform::read_f32(0x8037_7DC8),
        platform::read_f32(0x8037_7DCC),
        platform::read_f32(0x8037_7DD0),
    ]);
    abi_call5!(
        0x800F_2A00,
        id,
        parent,
        variant,
        zero.as_ptr() as u32,
        0u32
    ) as usize
}

/// Posts one cue id on the global cue manager at `0x8042A1AC`.
///
/// # Original
/// Host-side helper for `func_0x801016b0(_DAT_8042a1ac, id, 0, 0, 200)` in
/// `80760700_FUN_80760700.c`. The manager pointer is `main.dol` BSS.
///
/// # Safety
/// `0x8042A1AC` must hold a live cue-manager pointer.
///
/// # Confidence
/// high - every argument is an immediate in the export.
#[inline]
pub(crate) unsafe fn cue_801016b0(id: u32) {
    abi_call5!(
        0x8010_16B0,
        platform::read_u32(0x8042_A1AC),
        id,
        0u32,
        0u32,
        200u32
    );
}

/// Copies a spawned actor's position onto the world-map marker at `0x8042A1A0`.
///
/// # Original
/// Host-side helper for the three `*(_DAT_8042a1a0 + 0xAC/B0/B4) = ...` stores in
/// `80760700_FUN_80760700.c`.
///
/// # Safety
/// `source` must be a live actor and `0x8042A1A0` a live object pointer.
///
/// # Confidence
/// high - the three offsets are literal.
#[inline]
pub(crate) unsafe fn marker_copy_position(source: usize) {
    let marker = platform::read_u32(0x8042_A1A0) as usize;
    platform::write_f32(marker + 0xAC, platform::read_f32(source + 0xAC));
    platform::write_f32(marker + 0xB0, platform::read_f32(source + 0xB0));
    platform::write_f32(marker + 0xB4, platform::read_f32(source + 0xB4));
}

/// Calls a target with two `u32` arguments and returns a `f64`.
///
/// # Original
/// Host-side ABI wrapper for `0x801C1650`, which the export declares `void`
/// because the REL has no prototype; the squared distance is returned in `f1`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_u32x2_f64(addr: usize, a: u32, b: u32) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32) -> f64);
    function(a, b)
}

/// Calls a target that takes one `f64` and returns `f64`.
///
/// # Original
/// Host-side ABI wrapper for `0x802BE470`'s argument/return register pair when
/// the caller passes a true double (the `0x801C1650` squared distance).
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_f64_f64(addr: usize, a: f64) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(f64) -> f64);
    function(a)
}

/// Calls the virtual slot at `obj + 0x60` and returns a double.
///
/// # Original
/// Host-side helper for the orientation slots `+0x34C..+0x358` in
/// `8069c2c0_FUN_8069c2c0.c`, whose `f1` results feed the two
/// `0x8015F470` double arguments.
///
/// # Safety
/// `obj + 0x60` must hold a vtable with a valid function at `slot`.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn actor_method0_f64(obj: usize, slot: usize) -> f64 {
    let vtable = platform::read_u32(obj + 0x60) as usize;
    let function = platform::read_u32(vtable + slot) as usize;
    let method = crate::platform::guest_fn!(function, fn(u32) -> f64);
    method(obj as u32)
}

/// Calls a target that takes two `u32` arguments and one `f32` argument.
///
/// # Original
/// Host-side ABI wrapper for `0x801662F0`, the clip-time setter. The raw call at
/// `0x806E5018..0x806E5020` loads `r3 = this + 0x3FC`, `r4 = 0` and `f1 = time`,
/// so the float is the *third* argument; the export prints it first only because
/// the REL has no prototype.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the call site.
#[inline]
pub(crate) unsafe fn call_u32x2_f32_arg(addr: usize, a: u32, b: u32, c: f32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32, f32) -> u32);
    function(a, b, c)
}

/// Advances the `+0x1A4EC` phase counter of [`fn_80648cb0`] at the two sine
/// limits.
///
/// # Original
/// The identical `fcmpu`/`fcmpu` pair at `0x80648EA0`/`0x80648EC0` (state 2) and
/// `0x80648F8C`/`0x80648FAC` (state 3) in
/// `work/ghidra/rel-d_basesNP/export/80648cb0_FUN_80648cb0.c`.
///
/// # Safety
/// `this` must be live through `+0x1A4EC`.
///
/// # Confidence
/// high - both comparisons and both `& 0x7F` masks are literal.
#[inline]
pub(crate) unsafe fn bob_update_counter(this: usize) {
    let offset = platform::read_f32(this + 0x1A4B8);
    let counter = platform::read_u16(this + 0x1A4EC);
    if offset == platform::read_f32(crate::platform::rel(0x807C_850C)) {
        platform::write_u16(this + 0x1A4EC, counter.wrapping_sub(1) & 0x7F);
    } else if offset == platform::read_f32(this + 0x1A4B0) {
        platform::write_u16(this + 0x1A4EC, counter.wrapping_add(1) & 0x7F);
    }
}

/// Calls a target with two `u32` and two `f32` arguments.
///
/// # Original
/// Host-side ABI wrapper for the camera-track key helpers `0x800F0090`,
/// `0x800F0630` and `0x800F09E0`, which take the track and name pointers in `r3`
/// and `r4` and two floats in `f1`/`f2`. Ghidra prints the floats first because
/// the callees have no prototype.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the instruction stream in
/// `80775190_FUN_80775190.c`.
#[inline]
pub(crate) unsafe fn call_u32x2_f32x2(addr: usize, a: u32, b: u32, c: f32, d: f32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32, f32, f32) -> u32);
    function(a, b, c, d)
}

/// Spawns the world-map message actor `0x284` at `(-10000.0, 0.0, 0.0)`.
///
/// # Original
/// Host-side helper for the `func_0x800f2a00(0x284, this, 0, &local_38, 0)` site
/// at `0x807A7328` in `807a7220_FUN_807a7220.c`, where `local_38..local_30` is
/// built from `0x807D0658` (`-10000.0f`) and `0x807D065C` (`0.0f`).
///
/// # Safety
/// `parent` must be a live actor.
///
/// # Confidence
/// high - the three floats and the argument registers are literal.
#[inline]
pub(crate) unsafe fn spawn_message_actor_284(parent: usize) -> u32 {
    // observed: `addi r6,r1,8` in 0x807A7220's frame (its only caller);
    // 0x800F2A00 keeps this slot's address in `0x80429D98`.
    let position = crate::platform::GuestLocal::at_frame(8, [
        platform::read_f32(crate::platform::rel(0x807D_0658)),
        platform::read_f32(crate::platform::rel(0x807D_065C)),
        platform::read_f32(crate::platform::rel(0x807D_065C)),
    ]);
    abi_call5!(
        0x800F_2A00,
        0x284u32,
        parent,
        0u32,
        position.as_ptr() as u32,
        0u32
    )
}

/// Returns the scaled mean of an `n`-step ramp stored in a course-node record.
///
/// Shared by [`fn_80763290`] (World 6) and [`fn_80794c00`] (World 7): the node's
/// kind byte at `+4` selects a record, the record's scale is at `+0x10`, and
/// `a`, `b`, `n` are three consecutive `i16`s at `value_offset`, `+2` and `+4`.
/// The seed is `((b - a) - n) * scale` and each of the `n` loop steps adds
/// `(1 - k/n) * scale`.
///
/// # Original
/// Host-side helper; no binary address. It folds the identical bodies of
/// `FUN_80763290` and `FUN_80794c00`
/// (`work/ghidra/rel-d_basesNP/export/80763290_FUN_80763290.c` and
/// `80794c00_FUN_80794c00.c`), which differ only in table base, stride and the
/// `a`/`b`/`n` offsets.
///
/// # Safety
/// `table + (kind & 0xFF) * stride .. + 0x1C` must be readable, and the record
/// must only be indexed by the byte the actor supplies.
///
/// # Confidence
/// high - both record tables and all four scale/`a`/`b`/`n` values were read
/// from the image; the eight-way unrolled arm of the shipped loop adds its terms
/// to the accumulator one at a time (`fadds f1,f1,f2` after each `fmuls`), so
/// this single loop is bit-identical.
pub(crate) unsafe fn course_ramp_mean(kind: u32, table: usize, stride: usize, value_offset: usize) -> f32 {
    let record = table + (kind & 0xFF) as usize * stride;
    let n = platform::read_u16(record + value_offset + 4) as i16 as i32;
    let a = platform::read_u16(record + value_offset) as i16 as i32;
    let b = platform::read_u16(record + value_offset + 2) as i16 as i32;
    let scale = platform::read_f32(record + 0x10);

    // observed: the subtraction and the multiply are all `fadds`/`fsubs`/
    // `fmuls` in single precision; the `0x43300000` pairs are the `2^52 + 2^31`
    // integer-to-float idiom, so the conversion is a plain `as f32`.
    let mut acc = (((b - a) as f32) - (n as f32)) * scale;
    if n <= 0 {
        return acc;
    }

    let count = n as u32;
    let divisor = count as f32;
    let mut k = 0u32;
    if n > 8 {
        let groups = (count - 1) >> 3;
        let mut group = 0u32;
        while group < groups {
            let mut step = 0u32;
            while step < 8 {
                acc += (1.0 - (k as f32) / divisor) * scale;
                k += 1;
                step += 1;
            }
            group += 1;
        }
    }
    while k < count {
        acc += (1.0 - (k as f32) / divisor) * scale;
        k += 1;
    }
    acc
}

// ---------------------------------------------------------------------------
// Wave 150: world-9 water fill, world-map pose/dispatch/route selection,
// daJrClownB_c per-frame, daLiftWaterWheel_c driver, Wm_ob_cmnsparkloop and
// daBgmInterlockingDummyBlock_c bind, plus nine 0x8074-bucket bodies
// (0x8064F0A0..0x8079A040 and 0x8074A330..0x8074F3C0)
// ---------------------------------------------------------------------------

/// Calls a target with five `f64` and five `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper; models `0x800DB180` as `0x806D29C0` calls it: the
/// five floats arrive in `f1..f5` (`lfs` at `0x806D2A64`/`0x806D2A68`, `lfd`
/// plus `fneg`/`fsub`/`frsp` at `0x806D2A74..0x806D2A84` set `f5` first and
/// `f4 = -f5`) and the five words in
/// `r3..r7` (`addi r3,r29,0x3D0`, `mr r4,r29`, `li r5,0`, `li r6,1`,
/// `li r7,0`). Ghidra prints the call as four doubles plus five words; it does
/// not include the callee, whose `+0x5C` store at `0x800DB19C` proves the fifth
/// float.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// medium - the five-plus-five split is read from the register loads at the
/// call site, but the callee prototype itself is unexported.
#[inline]
pub(crate) unsafe fn call_f64x4_u32x5(
    addr: usize,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e2: f64,
    e: u32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, f64, f64, f64, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e2, e, f, g, h, i)
}

/// Binds the player's animation into one of the two dummy-block handles.
///
/// # Original
/// Host-side helper for the repeated six-call arm of `0x8064F0A0`
/// (`work/ghidra/rel-d_basesNP/export/8064f0a0_FUN_8064f0a0.c`, synthetic base
/// `0x80600000`): `0x801651F0(target, model, &anim, 1)`,
/// `0x80169F80(model, target, f1 = 0.0)`, `0x80168FE0(target, f1 = weight)`,
/// the `f32` copy to `this + 0x5FC`, `0x801680E0(target)` and the class message
/// through vtable slot `+0xD4`.
///
/// # Safety
/// `this` must be a live dummy-block actor, `handle`/`0x544` must be live
/// animation nodes and the animation id word must be readable.
///
/// # Confidence
/// high - every call, offset and the by-pointer animation id are literal in
/// the four arms of the caller.
#[inline]
pub(crate) unsafe fn bind_block_animation(
    this: usize,
    handle: usize,
    anim_id: u32,
    weight: f32,
    speed: f32,
    message: u32,
) {
    let mut id = crate::platform::GuestLocal::new( anim_id);
    abi_call4!(
        0x8016_51F0,
        this + handle,
        this + 0x544,
        (id.as_mut_ptr() as *mut u32),
        1u32
    );
    call_f32_u32x2(0x8016_9F80, 0.0, (this + 0x544) as u32, (this + handle) as u32);
    call_f32_u32(0x8016_8FE0, weight, (this + handle) as u32);
    platform::write_f32(this + 0x5FC, speed);
    abi_call1!(0x8016_80E0, this + handle);
    actor_method1(this, 0xD4, message);
}

// ---------------------------------------------------------------------------
// Wave 151: the eight ready rows of docs/SPEC_WAVE150_BASES.md
// (0x80626DB0..0x807BC310) plus 0x8067-bucket bodies
// ---------------------------------------------------------------------------

/// `main.dol` timing table read by the world-map pop state (bytes/shorts).
///
/// The state-1 delay at `+0x54`, the two 20-frame lengths at `+0x56`/`+0x58`
/// and the `1.0` numerators at `+0x5C`/`+0x60` are all inside this block.
pub(crate) const WM_POP_TIMING: usize = 0x8031_C9B0;

/// Stores the inverted hold flag into the world-select screen's `+0x2B5`.
///
/// # Original
/// Host-side helper for the two identical `xori`/`srawi`/`and`/`subf`/`rlwinm`
/// sequences at `0x807BC4F4..0x807BC514` and `0x807BC568..0x807BC588` of
/// `FUN_807bc310` (synthetic base `0x80600000`).
///
/// # Safety
/// `this` must be the live world-select screen.
///
/// # Confidence
/// high - both sites use the same five words on `+0x284`.
#[inline]
pub(crate) unsafe fn write_hold_bit(this: usize) {
    let x = platform::read_u32(this + 0x284);
    let a = x ^ 1;
    let diff = ((a as i32) >> 1).wrapping_sub((a & x) as i32);
    platform::write_u8(this + 0x2B5, ((diff >> 31) & 1) as u8);
}

/// Calls a target with five `f32` and two `u32` arguments.
///
/// # Original
/// Host-side ABI wrapper; models `0x800DB7D0` as `FUN_80680fd0` calls it: the
/// five limits arrive in `f1..f5` (`lfs 64(r31)` = `400.0`, `lfs 68(r31)` =
/// `0.0`, the two negations and the copy) and the pipe node plus its 16-bit
/// index in `r3`/`r4` (`addi r3,r28,0`, `add r4,r29,r0`). The older
/// `call_f32x5_u32x5` wrapper in this file has three different word arguments.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - the five-plus-two split is read from the register loads at
/// `0x8068115C..0x8068119C`.
#[inline]
pub(crate) unsafe fn call_f32x5_u32x2(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: u32,
    g: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, f32, f32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g)
}

/// Calls `*(*(obj) + slot)` with `this = obj` and two extra arguments.
///
/// # Original
/// Host-side helper for the C pattern
/// `(**(code **)(*obj + slot))(obj, a, b)`; `0x8067B140` tail-branches into
/// the `+0x08` slot of its `+0x3EC` member with `(member, this + 0x3D0, 2)`.
///
/// # Safety
/// `obj` must point to a live object whose first word is a vtable containing a
/// valid function at `slot`.
///
/// # Confidence
/// high - mechanical wrapper, the same shape as [`vmethod0`]/[`vmethod1`].
#[inline]
pub(crate) unsafe fn vmethod2(obj: usize, slot: usize, a: u32, b: u32) -> u32 {
    let vtable = ptr_at(obj);
    let function = ptr_at(vtable + slot);
    abi_call3!(function, obj as u32, a, b)
}

/// Tests the two availability sub-objects of one course-select cell.
///
/// # Original
/// Host-side helper; no binary address. `FUN_8062be20` repeats this test at
/// `0x8062BE70`, `0x8062BECC`, `0x8062C040` and in its five early returns: bit 0
/// of the byte at `+0xBB` of the objects reached through the cell's `+0x248`
/// and `+0x24C` pointers.
///
/// # Safety
/// `cell` and both sub-objects must be readable.
///
/// # Confidence
/// high - the two dereferences and both bit-0 masks are literal.
#[inline]
pub(crate) unsafe fn course_cell_present(cell: u32) -> bool {
    let left = platform::read_u32(cell as usize + 0x248) as usize;
    let right = platform::read_u32(cell as usize + 0x24C) as usize;
    platform::read_u8(left + 0xBB) & 1 != 0 || platform::read_u8(right + 0xBB) & 1 != 0
}

/// Reads the signed kind byte reached through an actor's `+0x6C` vtable slot.
///
/// # Original
/// Host-side helper; no binary address. `FUN_80703dc0` repeats the sequence
/// `lwz r12,96(actor); lwz r12,108(r12); bctrl; lbz; extsb` at `0x80703E58`,
/// `0x80703E98`, `0x80703ECC` and `0x80703F68`.
///
/// # Safety
/// `actor` must point at a live actor whose vtable is readable and whose `+0x6C`
/// slot returns a readable byte pointer.
///
/// # Confidence
/// high - the two loads, the indirect call and the sign-extended byte are literal.
#[inline]
pub(crate) unsafe fn actor_kind_byte(actor: usize) -> i32 {
    let vtable = platform::read_u32(actor + 0x60) as usize;
    let slot = platform::read_u32(vtable + 0x6C) as usize;
    let kind = abi_call1!(slot, actor) as usize;
    (platform::read_u8(kind) as i8) as i32
}

/// Calls a target with one `u32` and one `f32` argument and returns `f32`.
///
/// # Original
/// Host-side ABI wrapper for `0x80102DB0`, which `FUN_80794bf0` tail-calls with
/// the handle in `r3` and the value in `f1` and whose result arrives in `f1`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub(crate) unsafe fn call_u32_f32_ret_f32(addr: usize, a: u32, b: f32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(u32, f32) -> f32);
    function(a, b)
}

/// Copies one `0x3C`-byte player record field-wise.
///
/// # Original
/// Host-side helper for the compiler-generated record move in
/// `FUN_80637a40` (`work/ghidra/rel-d_basesNP/export/80637a40_FUN_80637a40.c`).
/// The byte at `+0x00`, the nine words `+0x04..+0x24`, the three bytes
/// `+0x28..+0x2A` and the four words `+0x2C..+0x38` are copied; the three
/// padding bytes `+0x01..+0x03` are not.
///
/// # Safety
/// Both pointers must be readable/writable for `0x3C` bytes.
///
/// # Confidence
/// high - the field list is the export's own store list.
#[inline]
pub(crate) unsafe fn copy_player_record(dst: usize, src: usize) {
    platform::write_u8(dst, platform::read_u8(src));
    for off in [0x04usize, 0x08, 0x0C, 0x10, 0x14, 0x18, 0x1C, 0x20, 0x24] {
        platform::write_u32(dst + off, platform::read_u32(src + off));
    }
    for off in [0x28usize, 0x29, 0x2A] {
        platform::write_u8(dst + off, platform::read_u8(src + off));
    }
    for off in [0x2Cusize, 0x30, 0x34, 0x38] {
        platform::write_u32(dst + off, platform::read_u32(src + off));
    }
}

/// Copies one `0x1C`-byte player record field-wise.
///
/// # Original
/// Host-side helper for the compiler-generated move in `FUN_8063a960`
/// (`work/ghidra/rel-d_basesNP/export/8063a960_FUN_8063a960.c`). The byte at
/// `+0x00`, the five words `+0x04..+0x14` and the bytes `+0x18`/`+0x19` are
/// copied; `+0x01..+0x03` and `+0x1A`/`+0x1B` are not.
///
/// # Safety
/// Both pointers must be readable/writable for `0x1C` bytes.
///
/// # Confidence
/// high - the field list is the export's own store list.
#[inline]
pub(crate) unsafe fn copy_player_record_short(dst: usize, src: usize) {
    platform::write_u8(dst, platform::read_u8(src));
    for off in [0x04usize, 0x08, 0x0C, 0x10, 0x14] {
        platform::write_u32(dst + off, platform::read_u32(src + off));
    }
    platform::write_u8(dst + 0x18, platform::read_u8(src + 0x18));
    platform::write_u8(dst + 0x19, platform::read_u8(src + 0x19));
}

// ---------------------------------------------------------------------------
// Wave 155: the 604-to-588-byte band (0x8068D060..0x8079BF00)
// ---------------------------------------------------------------------------

/// Calls `*(*(obj) + slot)` with `this = obj` and five extra word arguments.
///
/// # Original
/// Host-side helper for the C pattern
/// `(**(code **)(*obj + slot))(obj, a, b, c, d, e)`, the element `+0xA0`
/// "emit named effect at position" dispatch of `0x807005C0`
/// (`work/ghidra/rel-d_basesNP/export/807005c0_FUN_807005c0.c`, synthetic base
/// `0x80600000`). It is [`vmethod1`] with the remaining argument registers.
///
/// # Safety
/// Same as [`vmethod0`]; the five trailing arguments must be valid for the
/// callee.
///
/// # Confidence
/// high - mechanical wrapper, the registers are `r3..r8` at all three `bctrl`
/// sites.
#[inline]
pub(crate) unsafe fn vmethod5(
    obj: usize,
    slot: usize,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
) -> u32 {
    let vtable = ptr_at(obj);
    let function = ptr_at(vtable + slot);
    let call = crate::platform::guest_fn!(function, fn(u32, u32, u32, u32, u32, u32) -> u32);
    call(obj as u32, a, b, c, d, e)
}

// ---------------------------------------------------------------------------
// Wave 157: spec rows of `docs/SPEC_WAVE156_BASES.md` (0x80628F70..0x8079B7C0)
// ---------------------------------------------------------------------------

/// Calls a target with seven `u32`-sized words.
///
/// # Original
/// Host-side ABI wrapper for `0x800D9130`, the world-map placement-record
/// builder called by [`fn_807041b0`] with `r3..r9` (record, spawn id, position,
/// velocity, area, angle and mirror flag). None of the seven arguments is a
/// float register.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper, the arguments are `r3..r9` at the single call
/// site.
#[inline]
pub(crate) unsafe fn call_u32x7(
    addr: usize,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32, u32, u32, u32, u32, u32) -> u32);
    function(a, b, c, d, e, f, g)
}

// ---------------------------------------------------------------------------
// Wave 158: cobGhost model-load cue, world-map rail vehicle/route actors,
// marker angle tape, course mount body and rider clamp (0x806D8B90..0x807B2550)
// ---------------------------------------------------------------------------

/// Calls a target with three `f32` and two `u32` arguments and returns `f32`.
///
/// # Original
/// Host-side helper for `FUN_80776440`'s `0x80160AE0` call, whose three float
/// arguments arrive in `f1..f3` (`step`, `max`, `min`), the two pointers in
/// `r3`/`r4`, and whose result is the remaining distance in `f1`.
///
/// # Safety
/// `addr` must be the entry point of a function with that exact prototype.
///
/// # Confidence
/// high - mechanical wrapper, cross-checked against the call site.
#[inline]
pub(crate) unsafe fn call_f32x3_u32x2_f32(addr: usize, a: f32, b: f32, c: f32, d: u32, e: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, f32, u32, u32) -> f32);
    function(a, b, c, d, e)
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_806001e0` at `0x806001E0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806001e0_FUN_806001e0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the raw word is `4E800020`.
pub unsafe fn fn_806001e0() {}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_806001f0` at `0x806001F0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806001f0_FUN_806001f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the raw word is `4E800020`.
pub unsafe fn fn_806001f0() {}

/// Shared body of [`fn_807c2a00`] and [`fn_807c2e50`].
///
/// # Safety
/// Same as [`fn_807c2a00`].
pub(crate) unsafe fn fn_807c2a_like(this: usize, descriptor: u32) {
    let sub = platform::read_u32(this + 0x530) as usize;
    if platform::read_u8(sub + 0x297) != 0 {
        return;
    }
    let world = platform::read_u32(0x8042_9F50) as usize;
    let index = platform::read_u32(0x8042_A464) as usize;
    let record = platform::read_u32(world + index * 4 + 4) as usize;
    let flags = platform::read_u32(record + 0x1C);
    if flags & 8 != 0 {
        platform::write_u32(sub + 0x284, 1);
        return;
    }
    if flags & 4 != 0 {
        platform::write_u32(sub + 0x284, 0);
        return;
    }

    let allocator = platform::read_u32(0x8042_A468) as usize;
    let allocated = vmethod1(allocator, 0x20, 0x900);
    if allocated != 0 {
        platform::write_u8(sub + 0x296, 1);
        vmethod1(this + 0x70, 0x18, descriptor);
        if platform::read_u32(sub + 0x284) != 1 {
            platform::write_u8(sub + 0x29A, 1);
            let frame = call0_ret(0x8010_9340) as usize;
            platform::write_u32(frame + 0x1D8, platform::read_u32(frame + 0x1D8) | 0x20);
            let handle = call0_ret(0x8010_7F10);
            abi_call2!(0x8010_8160, handle, 1);
        }
    } else if abi_call1!(0x800B_53A0, 0u32) != 0 {
        // observed: `li r3,0` before the call; 0x800B53A0 indexes by r3.
        platform::write_u8(sub + 0x299, 1);
        platform::write_u32(sub + 0x284, 1);
        vmethod1(this + 0x70, 0x18, descriptor);
    }
}

// ---------------------------------------------------------------------------
// 0x800CD710 - base initialiser: vtable, +0x128 triple, +0x134 zero
// ---------------------------------------------------------------------------

/// `0x80317918`: vtable installed at `+0x60` by [`fn_800cd710`].
///
/// The image words are `0`, `0`, `0x80161D80`, `0x800CD7D0`; the fourth slot
/// is the body at `0x800CD7D0`, two entries above this initialiser in the
/// `0x800CD7xx` band.
pub(crate) const W284_VT_80317918: u32 = 0x8031_7918;

/// `0x80377DC8`: first of the three words copied to `+0x128..+0x130` by
/// [`fn_800cd710`]. The area is inside BSS, so the words are read at run time
/// (the same block [`crate::engine::dsys::fn_800f2710`] copies).
pub(crate) const W284_VEC_80377DC8: usize = 0x8037_7DC8;

/// `0x8042C998` (`r2 - 0x66E8`): the `f32` `0.0` stored at `+0x134`.
pub(crate) const W284_F32_ZERO_66E8: usize = 0x8042_C998;

/// Runs the base constructor, installs `0x80317918`, and seeds the three-word
/// + `0x134` block.
///
/// In plain English: `0x8006C6D0(this)`, store the vtable at `+0x60`, copy
/// `[0x80377DC8]`, `[0x80377DCC]`, `[0x80377DD0]` to `+0x128`, `+0x12C`,
/// `+0x130` (in that order), and store `0.0f` at `+0x134`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CD710`.
/// - Extent: `0x800CD710..0x800CD770` (96 bytes, 24 words), ending at the
///   `blr` at `0x800CD76C`; the next body starts at `0x800CD770`.
/// - Reach: no `b`/`bl` and no data word in the main image; `d_basesNP` calls
///   it from `0x806F2E78` inside [`fn_806f2e50`], which now calls this body
///   directly.
/// - Observed: `9421FFF0 stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `mr r31,r3`; `bl 0x8006C6D0`;
///   `3C608031 lis r3,0x8031`; `3CA08037 lis r5,0x8037`;
///   `38637918 addi r3,r3,31000` (`0x80317918`);
///   `907F0060 stw r3,0x60(r31)`; `lfs f0,-0x66E8(r2)`; `mr r3,r31`;
///   `84857DC8 lwzu r4,0x7DC8(r5)` (`0x80377DC8`); `lwz r0,4(r5)`;
///   `stw r0,0x12C(r31)`; `stw r4,0x128(r31)`; `lwz r0,8(r5)`;
///   `stw r0,0x130(r31)`; `stfs f0,0x134(r31)`; epilogue.
/// - Decoder note: the `lwzu` page is `0x8037` plus `0x7DC8` = `0x80377DC8`;
///   the store order is `+0x12C` first, then `+0x128`, then `+0x130`, exactly
///   as the two loads are sequenced. This is the same triple and store order
///   as [`crate::engine::dsys::fn_800f2710`], with a different vtable.
/// - Evidence: `work/wave284/e_dis.txt`, `work/wave284/e_refs.txt`.
///
/// # Arguments
/// - `this`: object base (`r3`); writable for `0x138` bytes.
///
/// # Returns
/// Nothing; the constructor's integer result is dropped.
///
/// # Side effects
/// One base-constructor call, one vtable store, three word copies and one
/// float store. The derived factory [`fn_806f2e50`] then overwrites `+0x60`
/// with its REL vtable.
///
/// # Safety
/// `this` must be writable and the `0x80377DC8` block readable at run time.
///
/// # Confidence
/// high - the call, the vtable page/offset pair, the three-word copy order and
/// the `0.0f` store are literal; the meaning of the triple is unknown (the
/// block is written by `0x80170BF0`'s twelve-float basis).
pub unsafe fn fn_800cd710(this: usize) {
    let _ = crate::platform::in_frame(0x8006_C6D0, || crate::game::player::fn_8006c6d0(this));
    platform::write_u32(this + 0x60, W284_VT_80317918);
    platform::write_u32(this + 0x12C, platform::read_u32(W284_VEC_80377DC8 + 4));
    platform::write_u32(this + 0x128, platform::read_u32(W284_VEC_80377DC8));
    platform::write_u32(this + 0x130, platform::read_u32(W284_VEC_80377DC8 + 8));
    platform::write_f32(this + 0x134, platform::read_f32(W284_F32_ZERO_66E8));
}

/// Models the shipped `0x802DCBFC` interface dispatcher from `main.dol`.
///
/// The dispatcher reads a descriptor at `interface + offset`:
///
/// * `+0x00` - `self_adjust`, added to `object` before the call;
/// * `+0x04` - slot index; when zero the `+0x08` word is called directly;
/// * `+0x08` - vtable offset (index != 0) or function address (index == 0).
///
/// With a non-zero index it performs `*(*(object + table) + index)` and tail
/// calls that address. Only the two register arguments are modelled; callers
/// that pass stack arguments are documented per thunk.
///
/// # Original
/// - Ghidra: `d_basesNP` thunks branch to `0x802DCBFC` in `main.dol`
/// - Evidence: `work/dol/main.elf` at `0x802DCBFC` (word dump in
///   `docs/REL_ELF_MAPPING.md`)
///
/// # Arguments
/// * `interface` - object whose embedded descriptor is read.
/// * `object` - receiver passed in `r3`/`r4` by the thunk.
/// * `offset` - descriptor offset from `interface`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Safety
/// The descriptor and the object's vtable chain must be live.
///
/// # Confidence
/// high - the two indirections, the `index == 0` shortcut and the
/// `self_adjust` addition are read directly from the shipped dispatcher.
pub(crate) unsafe fn interface_call(interface: usize, object: u32, offset: u32) -> u32 {
    interface_call_desc(Descriptor::new(interface + offset as usize), object)
}

/// Same dispatcher as [`interface_call`], but the descriptor address is
/// already known.
///
/// # Original
/// - Ghidra: `main.dol` `0x802DCBFC` with a literal `r12` descriptor
/// - Evidence: `work/dol/main.elf` at `0x802DCBFC`
///
/// # Arguments
/// * `descriptor` - address of the `{self_adjust, index, table}` triple. It is a
///   [`Descriptor`], not a plain `usize`, so it cannot be confused with
///   `object`.
/// * `object` - receiver passed in `r3`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Safety
/// The descriptor and its vtable chain must be live.
///
/// # Confidence
/// high - identical to the shipped dispatcher body.
/// Delegates to [`crate::runtime::cpp::fn_802dcbfc`], the canonical owner of this address.
pub(crate) unsafe fn interface_call_desc(descriptor: Descriptor, object: u32) -> u32 {
    // canonical: crate::runtime::cpp::fn_802dcbfc owns this address. Its Rust
    // parameters are `(this, pmf)`: the receiver stays first and the `r12`
    // descriptor, which Rust cannot place in `r12`, is passed as the second
    // argument. Passing them the other way round reads the object's first word
    // as the descriptor's `this_delta`.
    crate::runtime::cpp::fn_802dcbfc(object as usize, descriptor)
}

/// Same dispatcher as [`interface_call`], with one extra register argument.
///
/// The shipped dispatcher ends in `mtctr`/`bctr`, so every integer argument
/// register it does not build itself (`r4..r7`) reaches the dispatched method
/// unchanged. [`interface_call`] can only forward `r3`, so a thunk that puts a
/// value in `r4` cannot use it. This variant resolves the descriptor with
/// [`crate::runtime::cpp::fn_802dcbfc_target`] and calls the entry point with
/// the adjusted receiver in `r3` and `a` in `r4`, which is exactly the
/// register assignment the original tail call produces.
///
/// # Original
/// - Ghidra: `main.dol` `0x802DCBFC` entered with `r4` already loaded
/// - Evidence: `work/dol/main.elf` at `0x802DCBFC`; the four shapes
///   `mr r5,r3` / `mr r3,r4` / `addi r12,r5,K` / `bl 0x802DCBFC` are
///   disassembled in `work/wave250/a_dis.txt`
///
/// # Arguments
/// * `interface` - object whose embedded descriptor is read.
/// * `object` - receiver; adjusted by the descriptor's first word.
/// * `offset` - descriptor offset from `interface`.
/// * `a` - value forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3` (or `f1`, if `R` is `f32`).
///
/// # Safety
/// The descriptor and the object's vtable chain must be live, and the resolved
/// method must accept one extra word in `r4`.
///
/// # Confidence
/// high - the resolve is the canonical dispatcher's arithmetic and the extra
/// register is the one the thunk loads before the branch.
pub(crate) unsafe fn interface_call2<R: crate::platform::GuestRet>(
    interface: usize,
    object: u32,
    offset: u32,
    a: u32,
) -> R {
    interface_call_desc2(Descriptor::new(interface + offset as usize), object, a)
}

/// [`interface_call2`] with the descriptor address already known.
///
/// The first parameter is a [`Descriptor`], so the descriptor and the receiver
/// cannot be transposed.
///
/// # Safety
/// Same as [`interface_call2`].
pub(crate) unsafe fn interface_call_desc2<R: crate::platform::GuestRet>(descriptor: Descriptor, object: u32, a: u32) -> R {
    let (target, receiver) = crate::runtime::cpp::fn_802dcbfc_target(object as usize, descriptor);
    let call = crate::platform::guest_fn!(target, fn(usize, u32) -> R);
    call(receiver, a)
}

/// Same dispatcher as [`interface_call`], with two extra register arguments.
///
/// This is the shape of the 48-byte `0x802DCBFC` thunks: they do
/// `mr r5,r3`, `mr r3,r4`, `addi r12,r5,K`, `bl 0x802DCBFC`, so the dispatched
/// method receives `(r3, r4, r5) = (object, object, interface)`. The helper
/// forwards `a` in `r4` and `b` in `r5`.
///
/// # Original
/// - Ghidra: `main.dol` `0x802DCBFC` entered with `r4`/`r5` loaded
/// - Evidence: `work/wave250/a_dis.txt` lists all 39 thunks and their `K`
///
/// # Arguments
/// * `interface` - object whose embedded descriptor is read.
/// * `object` - receiver; adjusted by the descriptor's first word.
/// * `offset` - descriptor offset from `interface`.
/// * `a` - value forwarded in `r4`.
/// * `b` - value forwarded in `r5`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Safety
/// The descriptor and the object's vtable chain must be live, and the resolved
/// method must accept two extra words in `r4`/`r5`.
///
/// # Confidence
/// high - every converted thunk was disassembled and its `K` recorded.
pub(crate) unsafe fn interface_call3<R: crate::platform::GuestRet>(
    interface: usize,
    object: u32,
    offset: u32,
    a: u32,
    b: u32,
) -> R {
    interface_call_desc3(Descriptor::new(interface + offset as usize), object, a, b)
}

/// [`interface_call3`] with the descriptor address already known.
///
/// The first parameter is a [`Descriptor`], so the descriptor and the receiver
/// cannot be transposed.
///
/// # Safety
/// Same as [`interface_call3`].
pub(crate) unsafe fn interface_call_desc3<R: crate::platform::GuestRet>(
    descriptor: Descriptor,
    object: u32,
    a: u32,
    b: u32,
) -> R {
    let (target, receiver) = crate::runtime::cpp::fn_802dcbfc_target(object as usize, descriptor);
    let call = crate::platform::guest_fn!(target, fn(usize, u32, u32) -> R);
    call(receiver, a, b)
}

/// Calls the 48-byte `0x802DCBFC` thunk shape `mr r5,r3` / `mr r3,r4` /
/// `addi r12,r5,K` / `bl 0x802DCBFC`.
///
/// The dispatcher is a tail branch (`bctr`), so every register the thunk set
/// survives into the selected method: it receives
/// `(r3, r4, r5) = (object, object, interface)`. [`interface_call`] can only set
/// `r3`, so a body that dropped `r4`/`r5` would call the method with the
/// caller's stale words there. All 301 checked sites of this shape in `src/`
/// were confirmed against their own listing.
///
/// # Safety
/// Same as [`interface_call`].
pub(crate) unsafe fn interface_call_thunk<R: crate::platform::GuestRet>(
    interface: usize,
    object: u32,
    offset: u32,
) -> R {
    interface_call3(interface, object, offset, object, interface as u32)
}

/// Same dispatcher as [`interface_call`], with three extra register arguments.
///
/// This is the `r3..r6` window of the one shipped site so far converted:
/// `0x80746810` in `d_basesNP` `fn_80746640`, which loads `r4 = &probe`,
/// `r5 = name`, `r6 = 50` and `r12 = 0x807CE410 + 12*index` before the branch,
/// with `r3 = actor`.
///
/// # Original
/// - Ghidra: `main.dol` `0x802DCBFC` entered from `d_basesNP` `0x80746810`
/// - Evidence: `work/dol/main.elf` at `0x802DCBFC`; the `r4..r6` setup is
///   disassembled in `work/wave251/f_dis.txt` and `work/wave251/LANE_F.md`
///
/// # Arguments
/// * `interface` - object whose embedded descriptor is read.
/// * `object` - receiver; adjusted by the descriptor's first word.
/// * `offset` - descriptor offset from `interface`.
/// * `a` - value forwarded in `r4`.
/// * `b` - value forwarded in `r5`.
/// * `c` - value forwarded in `r6`.
///
/// # Safety
/// The descriptor and the object's vtable chain must be live, and the resolved
/// method must accept three extra words in `r4..r6`.
///
/// # Confidence
/// high - the register assignment is the dispatcher's tail call plus the
/// `0x80746810` caller's `r4..r6` setup.
pub(crate) unsafe fn interface_call4<R: crate::platform::GuestRet>(
    interface: usize,
    object: u32,
    offset: u32,
    a: u32,
    b: u32,
    c: u32,
) -> R {
    interface_call_desc4(Descriptor::new(interface + offset as usize), object, a, b, c)
}

/// [`interface_call4`] with the descriptor address already known.
///
/// Its only caller is [`interface_call4`], for the `0x80746810` site. Before
/// wave 252 it had no caller at all: the sole shipped `r3..r6` dispatch
/// (`0x80746810`) resolved its descriptor inline instead of using this branch.
/// There is still no shipped site that reaches it with a literal `r12`; keep it
/// so the family stays symmetric, but note that it is not independently
/// evidenced.
///
/// # Safety
/// Same as [`interface_call4`].
pub(crate) unsafe fn interface_call_desc4<R: crate::platform::GuestRet>(
    descriptor: Descriptor,
    object: u32,
    a: u32,
    b: u32,
    c: u32,
) -> R {
    let (target, receiver) = crate::runtime::cpp::fn_802dcbfc_target(object as usize, descriptor);
    let call = crate::platform::guest_fn!(target, fn(usize, u32, u32, u32) -> R);
    call(receiver, a, b, c)
}

/// Same dispatcher as [`interface_call`], with four extra register arguments.
///
/// This is the `r3..r7` window the world-map search predicates
/// `0x800D9940`/`0x800D9A30` and the untranslated bodies `0x800D7880` and
/// `0x800D9B80` use: the caller loads the whole integer argument window and the
/// dispatcher only injects the descriptor and the adjusted receiver. The two
/// converted predicates resolve a literal `0x80371810` descriptor, so they call
/// [`interface_call_desc5`]; `interface_call5` is for the same window when the
/// descriptor is `interface + offset`.
///
/// # Arguments
/// * `interface` - object whose embedded descriptor is read.
/// * `object` - receiver; adjusted by the descriptor's first word.
/// * `offset` - descriptor offset from `interface`.
/// * `a` - value forwarded in `r4`.
/// * `b` - value forwarded in `r5`.
/// * `c` - value forwarded in `r6`.
/// * `d` - value forwarded in `r7`.
///
/// # Safety
/// The descriptor and the object's vtable chain must be live, and the resolved
/// method must accept four extra words in `r4..r7`.
///
/// # Confidence
/// high - the `r4..r7` window is the one loaded before the `0x800D7900`
/// dispatch and before the three
/// `0x800D9BF4`/`0x800D9C38`/`0x800D9C74` dispatches (`work/wave251/LANE_F.md`).
/// No converted body calls this variant yet;
/// the two that do exist go through [`interface_call_desc5`].
pub(crate) unsafe fn interface_call5<R: crate::platform::GuestRet>(
    interface: usize,
    object: u32,
    offset: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) -> R {
    interface_call_desc5(Descriptor::new(interface + offset as usize), object, a, b, c, d)
}

/// [`interface_call5`] with the descriptor address already known.
///
/// The first parameter is a [`Descriptor`], so the descriptor and the receiver
/// cannot be transposed.
///
/// # Safety
/// Same as [`interface_call5`].
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn interface_call_desc5<R: crate::platform::GuestRet>(
    descriptor: Descriptor,
    object: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) -> R {
    let (target, receiver) = crate::runtime::cpp::fn_802dcbfc_target(object as usize, descriptor);
    let call = crate::platform::guest_fn!(target, fn(usize, u32, u32, u32, u32) -> R);
    call(receiver, a, b, c, d)
}

/// Same dispatcher as [`interface_call`] with a floating-point extra argument.
///
/// The shipped dispatcher never touches `f1`, so a caller that loads `f1`
/// before branching keeps that value in the dispatched method. The two
/// register arguments are `r3` (the adjusted receiver) and `r4`.
///
/// # Arguments
/// * `interface` - object whose embedded descriptor is read.
/// * `object` - receiver; adjusted by the descriptor's first word.
/// * `offset` - descriptor offset from `interface`.
/// * `x` - value forwarded in `f1`.
/// * `a` - value forwarded in `r4`.
///
/// # Safety
/// The descriptor and the object's vtable chain must be live, and the resolved
/// method must accept `f1` plus one word in `r4`.
///
/// # Confidence
/// high - `0x8006EF40` loads `lfs f1,...` and `r4` immediately before the
/// branch, with `r12 = 0x80355F14`.
pub(crate) unsafe fn interface_call_f32_1<R: crate::platform::GuestRet>(
    interface: usize,
    object: u32,
    offset: u32,
    x: f32,
    a: u32,
) -> R {
    let descriptor = Descriptor::new(interface + offset as usize);
    let (target, receiver) = crate::runtime::cpp::fn_802dcbfc_target(object as usize, descriptor);
    let call = crate::platform::guest_fn!(target, fn(usize, f32, u32) -> R);
    call(receiver, x, a)
}

// ===========================================================================
// Wave 277 lane E (`_E277`) - gap batch 7, bases-band bodies
// ===========================================================================
//
// Two untabled gap bodies from the wave-266 candidate set, re-verified against
// `work/dol/main.elf` with the current documented extents. Selection:
// `work/wave277/e_pick.mjs`; ELF re-walk and disassembly: `e_verify.mjs` and
// `e_verify_stdout.txt`. Both start with `9421`, end on exactly one `blr`,
// overlap no documented extent and are named by no pointer-run word.

/// Returns the sign-extended ownership byte of one item of the course record.
///
/// The record set is the `0x800E0380(read_u32(0x8042A040), -1)` array that
/// `src/engine/display.rs` reads as the current course/map records
/// (`r13 - 0x5640`, printed as `lwz r3,-0x5640(r13)`). `item` is added to the
/// returned record base, so the result is the byte at `record + item + 0x09`:
/// the seven `0..=6` ids from the table `0x807C8264` select the seven
/// ownership bytes `+0x09..+0x0F`. The caller [`fn_806420b0`] consumes the
/// `char` through an `int` store, which matches the trailing `extsb`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800BB380`.
/// - Extent: `0x800BB380..0x800BB3C0` (64 bytes, 16 words), ending at the
///   `blr` at `0x800BB3BC`; one zero word precedes it at `0x800BB37C` and the
///   next prologue starts at `0x800BB3C0`.
/// - Reach: no `b` or `bl` in the executable segments targets it and no data
///   word names it. The documented caller is the REL body [`fn_806420b0`],
///   which reaches it through a relocated `abi_call2!` site, not a main-DOL
///   branch.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0x0C(r1)`; `mr r31,r4`; `li r4,-1`;
///   `lwz r3,-0x5640(r13)`; `bl 0x800E0380`; `add r3,r3,r31`;
///   `lwz r31,0x0C(r1)`; `lbz r0,9(r3)`; `extsb r3,r0`; `lwz r0,0x14(r1)`;
///   `mtlr r0`; `addi r1,r1,0x10`; `4E800020 bclr 20,0` (blr).
/// - Constant: `r13 - 0x5640` = `0x8042A040`, the course record set that
///   `src/engine/display.rs` names `G_COURSE_5640`.
///
/// # Arguments
/// - `item`: item slot `0..=6`; not bounds-checked.
///
/// # Returns
/// The `+0x09` byte of record `item`, sign-extended to `i32`.
///
/// # Side effects
/// None beyond the `0x800E0380` lookup.
///
/// # Safety
/// `0x8042A040` must hold a live record set and `0x800E0380` must return a
/// record array with at least `item + 0x0A` readable bytes.
///
/// # Confidence
/// high - the record-set load, the index add, the `+0x09` byte and the sign
/// extension are literal; only the "ownership" reading is `// inferred:` from
/// [`fn_806420b0`]'s seven-entry loop.
pub unsafe fn fn_800bb380(item: u32) -> i32 {
    let records = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF) as usize;
    platform::read_u8(records + item as usize + 9) as i8 as i32
}

/// Stores the rider distance at `+0x2528` and clears its `0x2C` channel.
///
/// The first call removes pad/event channel `0x2C` from the object
/// (`0x80056C70(object, id)`), then the incoming float is written to
/// `+0x2528`, the word after the `+0x2520` halfword that [`fn_806eae50`]
/// compares. The caller is the wave-52 bolt/rider scan, which passes the
/// distance it just measured.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80128E60`.
/// - Extent: `0x80128E60..0x80128EA0` (64 bytes, 15 instructions), ending at
///   the `blr` at `0x80128E9C`; three zero words precede it at
///   `0x80128E54..0x80128E60` and the next prologue starts at `0x80128EA0`.
/// - Reach: no `b` or `bl` in the main DOL targets it and no data word names
///   it; the three call sites are REL branches in `d_basesNP` at `0x806DF8F0`,
///   `0x806EAEFC` and `0x8071C22C` (the wave-52 bolt/rider scan above).
/// - Observed: `stwu r1,-0x20(r1)`; `mflr r0`; `li r4,0x2C`;
///   `stw r0,0x24(r1)`; `stfd f31,0x18(r1)`; `fmr f31,f1`;
///   `stw r31,0x14(r1)`; `mr r31,r3`; `bl 0x80056C70`;
///   `stfs f31,0x2528(r31)`; `lfd f31,0x18(r1)`; `lwz r31,0x14(r1)`;
///   `lwz r0,0x24(r1)`; `mtlr r0`; `addi r1,r1,0x20`;
///   `4E800020 bclr 20,0` (blr).
/// - FP decode note: `FFE00890` is `fmr f31,f1` (opcode 63, XO 72), not
///   `fcmpu`; the wave-276 decoder bug is corrected here.
///
/// # Arguments
/// - `this`: rider object; writable through `+0x252B`.
/// - `distance`: `f32` written to `+0x2528`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Removes pad/event channel `0x2C` and overwrites `+0x2528`.
///
/// # Safety
/// `this` must be a live rider object accepted by `0x80056C70`.
///
/// # Confidence
/// medium - the channel id, the store and the call are literal; the field
/// meaning is `// inferred:` from the `+0x2520` comparison in [`fn_806eae50`].
pub unsafe fn fn_80128e60(this: usize, distance: f32) {
    platform::call2(0x8005_6C70, this as u32, 0x2C);
    platform::write_f32(this + 0x2528, distance);
}

// ===========================================================================
// Wave 278 lane E (`_E278`) - gap batch 8, bases-band body
// ===========================================================================
//
// One untabled gap body from the wave-266 candidate set, re-verified against
// `work/dol/main.elf`. Selection: `work/wave278/e_pick.mjs`; ELF re-walk and
// disassembly: `e_verify.mjs` and `e_verify_stdout.txt`. It starts with
// `9421FFF0`, its recursive descent ends on exactly one `blr`, it overlaps no
// documented extent and no pointer-run word names it.

/// Deleting destructor of the object whose table starts at `0x80350068`.
///
/// The word at `0x80350070` is slot 0 of that table. This is the release entry
/// that [`fn_802be880`] and its siblings reach through the same object family.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x802BE7C0`.
/// - Extent: `0x802BE7C0..0x802BE800` (64 bytes, 15 instructions), ending at
///   the `blr` at `0x802BE7FC`; two zero words precede it at
///   `0x802BE7B8..0x802BE7C0` and the next body starts at `0x802BE800`.
/// - Reach: no `b` or `bl` in the executable segments targets it. The one data
///   word naming it, `0x80350070`, is slot 0 (`+0x08`) of the `0x80350068`
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpi cr0,0,r3,0`;
///   `stw r0,0x14(r1)`; `stw r31,0x0C(r1)`; `mr r31,r3`;
///   `41820010 bc 12,2,+0x10` (beq); `cmpi cr0,0,r4,0`;
///   `40810008 bc 4,1,+0x08` (ble); `4BFFAA9D bl 0x802B9280`; `mr r3,r31`;
///   `lwz r31,0x0C(r1)`; `lwz r0,0x14(r1)`; `mtlr r0`; `addi r1,r1,0x10`;
///   `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `this`: object to release, or `0`.
/// - `release`: positive to free the allocation.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May free `this` through `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live heap object of the `0x80350068` family.
///
/// # Confidence
/// high - the double guard, the one call and the `this` return are literal.
pub unsafe fn fn_802be7c0(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Installs the class table at `0x8081D290` in an object's first word.
///
/// # Original
/// - Ghidra: `FUN_807a6780` at `0x807a6780` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6780_FUN_807a6780.c`
///
/// # Arguments
/// * `object` - writable object; its first word becomes a vtable/table pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x8081D290` at `+0x00`.
///
/// # Safety
/// `object` must be a writable, aligned word.
///
/// # Confidence
/// high - a single store, literal in the export.
pub unsafe fn fn_807a6780(object: usize) {
    platform::write_u32(object, crate::platform::rel(0x8081_D290));
}

/// Releases an object through `0x802B9280` when a positive free flag is given.
///
/// # Original
/// - Ghidra: `FUN_807a6790` at `0x807a6790` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6790_FUN_807a6790.c`
///
/// # Arguments
/// * `object` - object to release, or `0`.
/// * `free` - free flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(object)` when `object != 0` and `free > 0`.
///
/// # Safety
/// `object` must be null or a live heap object.
///
/// # Confidence
/// high - the guard and the release call are literal; the export loses the
/// callee argument, which r3 supplies.
pub unsafe fn fn_807a6790(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}


/// Allocates `0x384` bytes and constructs a two-body actor.
///
/// # Original
/// `FUN_807A67D0`, `0x807A67D0`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a67d0_FUN_807a67d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Requests `0x384` bytes from `0x801628C0` and calls [`fn_807a6800`] on
/// success.
///
/// # Safety
/// The allocator must be initialised and the resulting block writable.
///
/// # Confidence
/// medium - allocation and constructor call are explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_807a67d0() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by the family.
    let object = abi_call1!(0x8016_28C0, 0x384) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of the constructor.
        let _ = crate::platform::in_frame(crate::platform::rel(0x807A_6800u32), || fn_807a6800(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Constructs the two-body actor allocated by [`fn_807a67d0`].
///
/// Runs the actor base constructor, installs class vtable `0x8081D2A0`, builds
/// the base sub-object at `+0x70` with `0x802D0CC0`, and fills three frame
/// blocks at `+0xF8`, `+0x1E0` and `+0x2C8`. Each block starts with the tag
/// `0x80350078` and copies the shared words `0x807D0580`, `0x807D0584` and
/// `0x807D0588`; the third block also copies `0x807D058C` into `+0x1CC` and
/// `+0x2B4`. The frame sub-objects at `+0x180` and `+0x268` are constructed
/// with `0x802BF3D0`.
///
/// # Original
/// `FUN_807A6800`, `0x807A6800`, 316 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a6800_FUN_807a6800.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x802D0CC0` and two `0x802BF3D0` constructors; writes
/// the frame blocks at `+0xF8`, `+0x15C..+0x17C`, `+0x1C8`, `+0x1CC`,
/// `+0x1E0`, `+0x244..+0x264`, `+0x2B0`, `+0x2B4`, `+0x2C8` and
/// `+0x32C..+0x374`.
///
/// # Safety
/// `actor` must point to at least `0x384` writable bytes and the base/frame
/// constructors must be initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn fn_807a6800(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_D2A0));
    abi_call1!(0x802D_0CC0, actor + 0x70);

    // observed: shared frame defaults at 0x807D0580..0x807D0588.
    let first = platform::read_u32(crate::platform::rel(0x807D_0580));
    let second = platform::read_u32(crate::platform::rel(0x807D_0584));
    let third = platform::read_u32(crate::platform::rel(0x807D_0588));
    platform::write_u32(actor + 0xF8, 0x8035_0078);
    platform::write_u32(actor + 0x15C, first);
    platform::write_u32(actor + 0x160, second);
    platform::write_u32(actor + 0x164, first);
    platform::write_u32(actor + 0x168, first);
    platform::write_u32(actor + 0x16C, first);
    platform::write_u32(actor + 0x170, first);
    platform::write_u32(actor + 0x174, first);
    platform::write_u32(actor + 0x178, third);
    platform::write_u32(actor + 0x17C, first);
    abi_call1!(0x802B_F3D0, actor + 0x180);

    let first = platform::read_u32(crate::platform::rel(0x807D_0580));
    let second = platform::read_u32(crate::platform::rel(0x807D_0584));
    let third = platform::read_u32(crate::platform::rel(0x807D_0588));
    platform::write_u32(actor + 0x1E0, 0x8035_0078);
    platform::write_u32(actor + 0x244, first);
    platform::write_u32(actor + 0x248, second);
    platform::write_u32(actor + 0x24C, first);
    platform::write_u32(actor + 0x250, first);
    platform::write_u32(actor + 0x254, first);
    platform::write_u32(actor + 0x258, first);
    platform::write_u32(actor + 0x25C, first);
    platform::write_u32(actor + 0x260, third);
    platform::write_u32(actor + 0x264, first);
    abi_call1!(0x802B_F3D0, actor + 0x268);

    let first = platform::read_u32(crate::platform::rel(0x807D_0580));
    let second = platform::read_u32(crate::platform::rel(0x807D_0584));
    let third = platform::read_u32(crate::platform::rel(0x807D_0588));
    let fourth = platform::read_u32(crate::platform::rel(0x807D_058C));
    platform::write_u32(actor + 0x2C8, 0x8035_0078);
    platform::write_u32(actor + 0x32C, first);
    platform::write_u32(actor + 0x330, second);
    platform::write_u32(actor + 0x334, first);
    platform::write_u32(actor + 0x338, first);
    platform::write_u32(actor + 0x33C, first);
    platform::write_u32(actor + 0x340, first);
    platform::write_u32(actor + 0x344, first);
    platform::write_u32(actor + 0x348, third);
    platform::write_u32(actor + 0x34C, first);
    platform::write_u32(actor + 0x354, first);
    platform::write_u32(actor + 0x358, first);
    platform::write_u32(actor + 0x35C, third);
    platform::write_u32(actor + 0x36C, first);
    platform::write_u32(actor + 0x370, third);
    platform::write_u32(actor + 0x374, first);
    platform::write_u32(actor + 0x1C8, third);
    platform::write_u32(actor + 0x1CC, fourth);
    platform::write_u32(actor + 0x2B0, third);
    platform::write_u32(actor + 0x2B4, fourth);
    actor
}

// ---------------------------------------------------------------------------
// Wave 73 - `0x807a` bucket
//
// Two clusters from the tail of the REL:
//
// 1. `0x807A6B20..0x807A7A20` - four helpers of the screen that owns the
//    global object pointers `0x80429E00` (camera view), `0x8042A008` (stage
//    origin) and `0x8042A1AC` (published instance). The bodies write projected
//    positions into `+0x354..+0x380`, bind three animation holders, install the
//    `0x8081D360` vtable and run the global-gated reset.
// 2. `0x807A8DB0..0x807A9970` - the `dOtasukeInfo_c` help screen whose state
//    table is [`fn_807a9bc0`] and whose in-place constructor is [`fn_807a8a90`].
//    The layout is `otasukeInfo/otasukeInfo.arc` with the `otasukeInfo_18.brlyt`
//    root, six message textboxes at `+0x248`, two yes/no panes at `+0x260`, a
//    pane handle at `+0x244` and the interface/state object at `+0x208`.
//
// `0x807A84B0` (1124) is rejected: its export starts with the paired-single
// block (`unaff_GQR0`, `ldexpf`, `CONCAT44`) that earlier waves also rejected
// for `0x80728CC0` and `0x80730360`. `0x807A9B60`/`0x807A9B90` (48 each) are
// the `0x802DCBFC` indirect-jump stubs, untranslated for the same reason as in
// waves 3, 71 and 72.
// ---------------------------------------------------------------------------

/// Writes the two projected position triples of the info screen.
///
/// The first triple `+0x354..+0x35C` is the camera-relative point: the camera
/// x (`0x80429E00 + 0x38`) plus the stage origin x (`0x8042A008 + 0x28`) plus
/// `scale * camera width` (`0x807D05A0 * +0x40`) on x, and the matching
/// y/z combination on y. The second triple `+0x378..+0x380` is the same point
/// with the vertical offset added.
///
/// # Original
/// - Ghidra: `FUN_807a6b20` at `0x807A6B20` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6b20_FUN_807a6b20.c`
///
/// # Arguments
/// * `offset` - vertical offset added to the base constant `0x807D0580`
///   (single precision even though the C prints `double`).
/// * `object` - writable screen object; the six float slots start at `+0x354`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the floats `+0x354`, `+0x358`, `+0x35C`, `+0x360`, `+0x364`,
/// `+0x368`, `+0x378`, `+0x37C` and `+0x380`.
///
/// # Safety
/// The camera pointer `0x80429E00` and the stage pointer `0x8042A008` must be
/// live, and `object` must have at least `0x384` writable bytes.
///
/// # Confidence
/// medium - every load, product and store is literal; the roles of the two
/// globals and of `0x807D05A0`/`0x807D0580` are `// inferred:` from the
/// camera/world arithmetic used by [`fn_80728ed0`] and [`fn_807a8440`].
pub unsafe fn fn_807a6b20(offset: f32, object: usize) {
    // inferred: 0x80429E00 holds the camera view record (left edge +0x38,
    // width +0x40, near/far pair +0x3C/+0x44) and 0x8042A008 the stage origin
    // (+0x28/+0x2C).
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let stage = platform::read_u32(0x8042_A008) as usize;
    let scale = platform::read_f32(crate::platform::rel(0x807D_05A0));
    let base = platform::read_f32(crate::platform::rel(0x807D_0580)) as f64;

    let x = platform::read_f32(camera + 0x38)
        + platform::read_f32(stage + 0x28)
        + scale * platform::read_f32(camera + 0x40);
    let y = platform::read_f32(stage + 0x2C)
        + (platform::read_f32(camera + 0x3C) - platform::read_f32(camera + 0x44))
        + scale * platform::read_f32(camera + 0x44);
    let lifted = (base + offset as f64) as f32;

    platform::write_f32(object + 0x368, base as f32);
    platform::write_f32(object + 0x364, y);
    platform::write_f32(object + 0x358, y);
    platform::write_f32(object + 0x360, x);
    platform::write_f32(object + 0x354, x);
    platform::write_f32(object + 0x35C, lifted);
    platform::write_f32(
        object + 0x378,
        // observed 0x807A6B9C..0x807A6BAC: f4 is reloaded as `camera+0x38`
        // before `fadds f0,f4,f0`.
        platform::read_f32(camera + 0x38) + scale * platform::read_f32(camera + 0x40),
    );
    platform::write_f32(object + 0x380, lifted);
    platform::write_f32(
        object + 0x37C,
        platform::read_f32(camera + 0x3C) - scale * platform::read_f32(camera + 0x44),
    );
}

/// Writes the cut-scene sequence manager's two 3D layer screens and fade rects.
///
/// The per-frame layout writer for the `dCsSeqMng_c` pair of 3D screens at
/// `+0x180` and `+0x268`. It copies the nine-float source pose `+0x354` into
/// the published pose `+0x15C`, derives a camera-relative quad from
/// `[0x80429E00] + 0x40/+0x44` and the `0.5` half-extent, builds the NW4R
/// matrix at `+0x70` through the dSys stack, pushes the two layer transforms,
/// writes the five-word fade rect at `+0x244` and the cached layer vector at
/// `+0x32C`, and marks the object dirty (`+0xA4 |= 1`).
///
/// # Original
/// - Ghidra: `FUN_807a6be0` at `0x807A6BE0` (680 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6be0_FUN_807a6be0.c`
///
/// # Arguments
/// * `this` - the sequence manager; matrix `+0x70`, translation `+0x78`,
///   layer words `+0x98`, dirty flags `+0xA4`, camera y `+0xB4`, pose
///   `+0x15C`/`+0x354`, screens `+0x180`/`+0x268`, fade rects
///   `+0x244`/`+0x32C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the published pose, the layer translation, the fade rect, the
/// cached layer vector and the dirty halfword, updates three NW4R nodes and may
/// initialise the BSS layer cache `0x808333A0`.
///
/// # Safety
/// `this` must be a live sequence manager whose `+0xF8`/`+0x1E0`/`+0x2C8`
/// node vtables are valid and whose camera pointer at `0x80429E00` is live.
///
/// # Confidence
/// medium - every store, both `0x802BF420` calls and the four constants at
/// `0x807D0580` are literal, and the body contains no data-side `psq` at all
/// (only the `qr0` scalar spill of `f31..f28`). The two words `0x800E2580`
/// returns are kept as floats because `0x800E26F0` re-reads them, but their
/// dSys meaning is `// unknown:`.
pub unsafe fn fn_807a6be0(this: usize) {
    /// `dCsSeqMng_c` resource/literal block: `+0x00` 0.0, `+0x20` 0.5,
    /// `+0x24` 100.0, `+0x28` 512.0, `+0x2C` -640.0.
    const SEQ_BLOCK: usize = 0x807D_0580;
    /// BSS layer cache: `+0x00` flag, `+0x04..+0x0C` three floats.
    const LAYER_CACHE: usize = 0x8083_33A0;

    let camera = platform::read_u32(0x8042_9E00) as usize;

    // 1. Publish the nine-float source pose.
    for i in 0..9 {
        platform::write_f32(
            this + 0x15C + i * 4,
            platform::read_f32(this + 0x354 + i * 4),
        );
    }

    // 2. Update the first screen node (the `lwzu` hidden-`this` form).
    vmethod0(this + 0xF8, 0x14);

    // 3. Camera-relative quad: 0.5 * (cy, -cx) and its negations.
    let half = platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x20); // 0.5
    let cx = platform::read_f32(camera + 0x40);
    let cy = platform::read_f32(camera + 0x44);
    let f31 = half * cy;
    let f29 = half * -cx;
    let f30 = -f31;
    let f28 = -f29;
    call_f32x6_u32(
        0x802C_6AE0,
        f31,
        f30,
        f29,
        f28,
        platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x08),
        platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x0C),
        (this + 0x70) as u32,
    );

    // 4. dSys matrix stack: push, transform, pop. `0x800E2580` returns two
    // floats in `r3:r4`; the body keeps both and `0x800E26F0` writes three
    // more at `r1+0x18`.
    let pair = platform::call_u64(0x800E_2580);
    let pair_r3 = f32::from_bits((pair >> 32) as u32);
    let pair_r4 = f32::from_bits(pair as u32);
    let mut quad = crate::platform::GuestLocal::new( [0f32; 3]);
    call_f32x4_u32(
        0x800E_26F0,
        f31,
        f30,
        f29,
        f28,
        (quad.as_mut_ptr() as *mut [f32; 3]) as u32,
    );
    let camera_y = call0_f32(0x800E_27C0);

    // 5. Layer translation, dirty flag and the fade-rect constants.
    let zero = platform::read_f32(crate::platform::rel(SEQ_BLOCK)); // 0.0
    platform::write_f32(this + 0xB4, camera_y);
    platform::write_f32(this + 0x78, pair_r3);
    platform::write_f32(this + 0x7C, pair_r4);
    platform::write_f32(this + 0x98, quad[0]);
    platform::write_f32(this + 0x9C, quad[1]);
    platform::write_f32(this + 0xA0, quad[2]);
    platform::write_u16(this + 0xA4, platform::read_u16(this + 0xA4) | 1);
    let offset = platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x24); // 100.0
    let plane_z = platform::read_f32(this + 0x36C);
    let plane_y = platform::read_f32(this + 0x370);
    let plane_x = platform::read_f32(this + 0x374);
    for i in 0..5 {
        platform::write_f32(this + 0x244 + i * 4, zero);
    }
    platform::write_f32(this + 0x258, zero - offset); // -100.0
    platform::write_f32(this + 0x25C, plane_z);
    platform::write_f32(this + 0x260, plane_y);
    platform::write_f32(this + 0x264, plane_x);

    // 6. Update the matrix node and push screen A.
    vmethod0(this + 0x1E0, 0x14);
    let fade = platform::read_f32(0x8042_A0F0);
    call_f32x4_u32(
        0x802B_F420,
        fade,
        0.0,
        0.0,
        fade,
        (this + 0x180) as u32,
    );

    // 7. One-time global layer cache.
    if platform::read_u8(crate::platform::rel(LAYER_CACHE)) == 0 {
        platform::write_f32(crate::platform::rel(LAYER_CACHE) + 4, platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x28)); // 512.0
        platform::write_f32(crate::platform::rel(LAYER_CACHE) + 8, platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x2C)); // -640.0
        platform::write_f32(crate::platform::rel(LAYER_CACHE) + 0x0C, zero);
        platform::write_u8(crate::platform::rel(LAYER_CACHE), 1);
    }

    // 8. Cached layer vector, its z - 100 tail and screen B.
    let a = platform::read_f32(crate::platform::rel(LAYER_CACHE) + 4);
    let b = platform::read_f32(crate::platform::rel(LAYER_CACHE) + 8);
    let c = platform::read_f32(crate::platform::rel(LAYER_CACHE) + 0x0C);
    for i in 0..3 {
        platform::write_f32(this + 0x32C + i * 4, [a, b, c][i]);
    }
    platform::write_f32(this + 0x338, a);
    platform::write_f32(this + 0x33C, b);
    platform::write_f32(
        this + 0x340,
        c - platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x24),
    );
    platform::write_f32(this + 0x344, platform::read_f32(this + 0x36C));
    platform::write_f32(this + 0x348, platform::read_f32(this + 0x370));
    platform::write_f32(this + 0x34C, platform::read_f32(this + 0x374));
    vmethod0(this + 0x2C8, 0x14);
    let fade = platform::read_f32(0x8042_A0F0);
    call_f32x4_u32(
        0x802B_F420,
        fade,
        0.0,
        0.0,
        fade,
        (this + 0x268) as u32,
    );
}

/// Binds the three animation holders of the info screen from resource ids.
///
/// # Original
/// - Ghidra: `FUN_807a6e90` at `0x807A6E90` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6e90_FUN_807a6e90.c`
///
/// # Arguments
/// * `actor` - screen object; model holder `+0x350`, layout at `+0x70` with its
///   vtable word at `+0xA8`, animation blocks `+0x180` and `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `0x80164B20` for the id at `+0x350` and for the literal ids `1` and
/// `2`; stores each result with `0x802BE880` into `+0xF8`, `+0x1E0` and
/// `+0x2C8`; and forwards the first two through the layout slot `+0x10` and the
/// `+0x180` slot `+0x28`.
///
/// # Safety
/// `+0x350` must hold a valid resource id, the layout at `+0x70` must be
/// constructed and its vtable must expose slot `+0x10`.
///
/// # Confidence
/// medium - every call, slot and store is literal; the role of `0x80164B20`
/// (resource id to animation handle) is `// inferred:` from the call shape.
pub unsafe fn fn_807a6e90(actor: usize) {
    // unknown: 0x80164B20 maps a resource id to an animation handle.
    let first = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, platform::read_u32(actor + 0x350)));
    abi_call2!(0x802B_E880, actor + 0xF8, (first.as_ptr() as *const u32) as u32);

    // observed: the layout object starts at +0x70 but its vtable word is at
    // +0xA8, so the slot is read from there while `this` stays +0x70.
    let layout_vtable = platform::read_u32(actor + 0xA8) as usize;
    let set_animation = platform::read_u32(layout_vtable + 0x10) as usize;
    abi_call2!(set_animation, actor + 0x70, (first.as_ptr() as *const u32) as u32);

    let second = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, 1));
    vmethod1(actor + 0x180, 0x28, (second.as_ptr() as *const u32) as u32);
    abi_call2!(0x802B_E880, actor + 0x1E0, (second.as_ptr() as *const u32) as u32);

    let third = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, 2));
    vmethod1(actor + 0x268, 0x28, (third.as_ptr() as *const u32) as u32);
    abi_call2!(0x802B_E880, actor + 0x2C8, (third.as_ptr() as *const u32) as u32);
}

/// Detaches an object (`0x8006C490`) and then frees it when asked.
///
/// # Original
/// - Ghidra: `FUN_807a6f50` at `0x807a6f50` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6f50_FUN_807a6f50.c`
///
/// # Arguments
/// * `object` - object to detach, or `0`.
/// * `free` - free flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// When `object != 0`, calls `0x8006C490(object, 0)`; when `free > 0`, then
/// calls the allocator release `0x80162920(object)`.
///
/// # Safety
/// `object` must be null or a live object.
///
/// # Confidence
/// high - the C's comma expression keeps the detach call outside the free
/// guard, and both calls are literal.
pub unsafe fn fn_807a6f50(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8006_C490, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}


/// Allocates `0x29C` bytes and constructs a smaller two-body actor.
///
/// # Original
/// `FUN_807A8110`, `0x807A8110`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a8110_FUN_807a8110.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Requests `0x29C` bytes from `0x801628C0` and calls [`fn_807a8140`] on
/// success.
///
/// # Safety
/// The allocator must be initialised and the resulting block writable.
///
/// # Confidence
/// medium - allocation and constructor call are explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_807a8110() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by the family.
    let object = abi_call1!(0x8016_28C0, 0x29C) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of the constructor.
        let _ = crate::platform::in_frame(crate::platform::rel(0x807A_8140u32), || fn_807a8140(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Constructs the two-body actor allocated by [`fn_807a8110`].
///
/// Runs the actor base constructor, installs class vtable `0x8081D3D8`, builds
/// the base sub-object at `+0x70` with `0x802D0CC0`, and fills two frame blocks
/// at `+0xF8` and `+0x1E0`. Each block starts with the tag `0x80350078` and
/// copies the shared words `0x807D0670`, `0x807D0674` and `0x807D0678`; the
/// second block also copies `0x807D067C` into `+0x1CC`.
///
/// # Original
/// `FUN_807A8140`, `0x807A8140`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a8140_FUN_807a8140.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x802D0CC0` and `0x802BF3D0`; writes `+0xF8`,
/// `+0x15C..+0x17C`, `+0x1C8`, `+0x1CC`, `+0x1E0`, `+0x244..+0x28C`.
///
/// # Safety
/// `actor` must point to at least `0x29C` writable bytes and the base/frame
/// constructors must be initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn fn_807a8140(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_D3D8));
    abi_call1!(0x802D_0CC0, actor + 0x70);

    // observed: shared frame defaults at 0x807D0670..0x807D0678.
    let first = platform::read_u32(crate::platform::rel(0x807D_0670));
    let second = platform::read_u32(crate::platform::rel(0x807D_0674));
    let third = platform::read_u32(crate::platform::rel(0x807D_0678));
    platform::write_u32(actor + 0xF8, 0x8035_0078);
    platform::write_u32(actor + 0x15C, first);
    platform::write_u32(actor + 0x160, second);
    platform::write_u32(actor + 0x164, first);
    platform::write_u32(actor + 0x168, first);
    platform::write_u32(actor + 0x16C, first);
    platform::write_u32(actor + 0x170, first);
    platform::write_u32(actor + 0x174, first);
    platform::write_u32(actor + 0x178, third);
    platform::write_u32(actor + 0x17C, first);
    abi_call1!(0x802B_F3D0, actor + 0x180);

    let first = platform::read_u32(crate::platform::rel(0x807D_0670));
    let second = platform::read_u32(crate::platform::rel(0x807D_0674));
    let third = platform::read_u32(crate::platform::rel(0x807D_0678));
    let fourth = platform::read_u32(crate::platform::rel(0x807D_067C));
    platform::write_u32(actor + 0x1E0, 0x8035_0078);
    platform::write_u32(actor + 0x244, first);
    platform::write_u32(actor + 0x248, second);
    platform::write_u32(actor + 0x24C, first);
    platform::write_u32(actor + 0x250, first);
    platform::write_u32(actor + 0x254, first);
    platform::write_u32(actor + 0x258, first);
    platform::write_u32(actor + 0x25C, first);
    platform::write_u32(actor + 0x260, third);
    platform::write_u32(actor + 0x264, first);
    platform::write_u32(actor + 0x26C, first);
    platform::write_u32(actor + 0x270, first);
    platform::write_u32(actor + 0x274, third);
    platform::write_u32(actor + 0x284, first);
    platform::write_u32(actor + 0x288, third);
    platform::write_u32(actor + 0x28C, first);
    platform::write_u32(actor + 0x1C8, third);
    platform::write_u32(actor + 0x1CC, fourth);
    actor
}

/// Seeds the two information panes from a player position and a fixed depth.
///
/// # Original
/// - Ghidra: `FUN_807a8440` at `0x807A8440` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8440_FUN_807a8440.c`
///
/// # Arguments
/// * `offset` - vertical offset added to the constant `0x807D0670`.
/// * `object` - writable screen object; the two triples start at `+0x26C` and
///   `+0x278`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x26C..+0x274` and `+0x278..+0x280` from the source object
/// `0x8042A1B8` (`+0x184`/`+0x188`) plus the stage origin `0x8042A008`
/// (`+0x28`/`+0x2C`), with the depth constant at `+0x274`/`+0x280`; also writes
/// the depth into `+0x290`/`+0x294` and the lifted depth into `+0x298`.
///
/// # Safety
/// Both global pointers must be live and `object` must have at least `0x29C`
/// writable bytes.
///
/// # Confidence
/// medium - every load and store is literal; the two globals are `// inferred:`
/// to be the player view and the stage origin from the same arithmetic as
/// [`fn_807a6b20`].
pub unsafe fn fn_807a8440(offset: f32, object: usize) {
    let source = platform::read_u32(0x8042_A1B8) as usize;
    let stage = platform::read_u32(0x8042_A008) as usize;
    let depth = platform::read_f32(crate::platform::rel(0x807D_0670));
    let lifted = (depth as f64 + offset as f64) as f32;

    let x = platform::read_f32(source + 0x184) + platform::read_f32(stage + 0x28);
    let y = platform::read_f32(source + 0x188) + platform::read_f32(stage + 0x2C);

    platform::write_f32(object + 0x278, x);
    platform::write_f32(object + 0x27C, y);
    platform::write_f32(object + 0x280, depth);
    platform::write_f32(object + 0x26C, x);
    platform::write_f32(object + 0x270, y);
    platform::write_f32(object + 0x274, lifted);
    platform::write_f32(object + 0x290, depth);
    platform::write_f32(object + 0x294, depth);
    platform::write_f32(object + 0x298, lifted);
}

/// Rebuilds the `otasukeInfo` help-screen backdrop: samples the two BG colours
/// and the camera depth, snaps the texel counts to a multiple of four in "wide"
/// mode, republishes the transform block and re-runs both layout owners.
///
/// The quad extents are `w = depth * 0.5 * K1` and `h = depth * 0.5 * K2`, where
/// `K1`/`K2` are the two stage BG colours at `0x8042A0F0`/`0x8042A0EC`. The
/// "narrow" arm (`0x800B54B0` returns non-zero) publishes the raw screen
/// rectangle; the "wide" arm divides it down by the frame counter and rounds
/// both counts up to a multiple of four with the `{0, 3, 2, 1}` table.
///
/// # Original
/// - Ghidra: `FUN_807a84b0` at `0x807A84B0` (1,124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a84b0_FUN_807a84b0.c`
///
/// # Arguments
/// * `this` - the backdrop object; transform source `+0x26C..+0x28C`, published
///   copy `+0x15C..+0x17C`, quad `+0x70`, counts `+0x78`/`+0x7C`, UV steps
///   `+0x98..+0xA0`, flags `+0xA4`, top snap `+0xB4`, rect `+0x180`, owners
///   `+0xF8` and `+0x1E0`.
///
/// # Returns
/// Nothing; the export's `void` is accurate.
///
/// # Side effects
/// Writes the quad, the nine-word transform copy, the count/UV block, the five
/// zero slots `+0x244..+0x254`, `-100.0` at `+0x258`, the rect at `+0x180`, and
/// calls the two owner slots `+0xF8[0x14]` / `+0x1E0[0x14]`.
///
/// # Safety
/// `this` and `[0x8042A1B8]` must be live; the quad builder `0x802C6AE0`
/// writes eight floats at `this + 0x70`.
///
/// # Confidence
/// medium - the arithmetic and both arms are literal in the image;
/// `0x802C6AE0` is unclaimed and is described by its six arguments only.
pub unsafe fn fn_807a84b0(this: usize) {
    let camera = platform::read_u32(0x8042_A1B8) as usize;
    let depth = platform::read_f32(camera + 0x18C);
    let half = platform::read_f32(crate::platform::rel(0x807D_06A0)); // 0.5
    let w = depth * (half * platform::read_f32(0x8042_A0F0));
    let h = depth * (half * platform::read_f32(0x8042_A0EC));

    // observed: nine words +0x26C..+0x28C copied verbatim to +0x15C..+0x17C.
    for index in 0..9usize {
        let word = platform::read_u32(this + 0x26C + index * 4);
        platform::write_u32(this + 0x15C + index * 4, word);
    }

    // observed: the +0xF8 owner is ticked before the new extents are published.
    let vtable = platform::read_u32(this + 0xF8) as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0xF8);

    // observed: quad builder (w, -w, -h, h, 1.0, 20000.0) writing +0x70.
    // unknown: 0x802C6AE0 is unclaimed; only its six argument slots are known.
    call_f32x6_u32(
        0x802C_6AE0,
        w,
        -w,
        -h,
        h,
        platform::read_f32(crate::platform::rel(0x807D_0678)), // 1.0
        platform::read_f32(crate::platform::rel(0x807D_067C)), // 20000.0
        (this + 0x70) as u32,
    );

    // observed: the fixed-point screen rectangle from main.dol BSS, widened with
    // the 0x43300000 unsigned ladder.
    let a = platform::read_u16(0x8035_04E0) as f32;
    let b = platform::read_u16(0x8035_04E2) as f32;
    let c = platform::read_u16(0x8035_04EC) as f32;
    let d = platform::read_u16(0x8035_04EE) as f32;

    let settings = call0_ret(0x800B_54B0) as u8;
    let mut s58 = c;
    let mut s5c = d;
    let mut s60 = (2.0 * h).abs() / c;
    let mut s64 = (2.0 * w).abs() / d;
    let mut top = None;
    if settings == 0 {
        // "wide" arm: shrink the rectangle by the frame-counter ratio.
        let holder = platform::read_u32(0x8042_A480) as usize;
        let frame = platform::read_u32(holder) as usize;
        let e = platform::read_u16(frame + 4) as f32;
        let ratio = e / c;
        let n = (d * ratio) as i32;
        let m = (half * (b - b * ratio)) as i32;
        let n_even = n & !1;
        let round = |value: i32| -> f32 {
            let table = crate::platform::rel(0x807D_0690usize);
            let adjust = platform::read_u32(table + ((value & 3) as usize) * 4) as i32;
            value as f32 + adjust as f32
        };
        s58 = round(a as i32);
        s5c = round(n_even);
        s60 = (2.0 * h).abs() / s58;
        s64 = (2.0 * w).abs() / s5c;
        top = Some(m as f32 + (m & 1) as f32);
    }

    let zero = platform::read_f32(crate::platform::rel(0x807D_0670)); // 0.0
    platform::write_f32(this + 0x78, s58);
    platform::write_f32(this + 0x7C, s5c);
    platform::write_f32(this + 0x98, s60);
    platform::write_f32(this + 0x9C, s64);
    platform::write_f32(this + 0xA0, platform::read_f32(crate::platform::rel(0x807D_0678))); // 1.0
    let flags = platform::read_u16(this + 0xA4);
    platform::write_u16(this + 0xA4, flags | 1);
    if let Some(value) = top {
        platform::write_f32(this + 0xB4, value);
    }

    for index in 0..5usize {
        platform::write_f32(this + 0x244 + index * 4, zero);
    }
    platform::write_f32(
        this + 0x258,
        zero - platform::read_f32(crate::platform::rel(0x807D_06A4)), // 0.0 - 100.0
    );
    for index in 0..3usize {
        let word = platform::read_u32(this + 0x284 + index * 4);
        platform::write_u32(this + 0x25C + index * 4, word);
    }

    // observed: the +0x1E0 owner is ticked last, with the object as `r3`.
    let vtable = platform::read_u32(this + 0x1E0) as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x1E0);

    // observed: four-float rectangle (K1, 0.0, 0.0, K1) at +0x180.
    let k1 = platform::read_f32(0x8042_A0F0);
    call_f32x4_u32(0x802B_F420, k1, zero, zero, k1, (this + 0x180) as u32);
}

/// Binds the layout, the two model holders and the textbox animation.
///
/// # Original
/// - Ghidra: `FUN_807a8920` at `0x807A8920` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8920_FUN_807a8920.c`
///
/// # Arguments
/// * `actor` - screen object; layout at `+0x70` (vtable word `+0xA8`), model
///   holders `+0xF8`, `+0x180` and `+0x1E0`, resource id `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `0x80164B20` for the id at `+0x268` and for id `1`, stores the
/// handles at `+0xF8`/`+0x1E0`, and starts the layout slot `+0x10` and the
/// `+0x180` slot `+0x28`.
///
/// # Safety
/// `+0x268` must hold a valid resource id and the layout must be constructed.
///
/// # Confidence
/// medium - every call and slot is literal; `0x80164B20` is `// unknown:` and
/// the class identity is not recoverable from this body.
pub unsafe fn fn_807a8920(actor: usize) {
    // unknown: 0x80164B20 maps a resource id to an animation handle.
    let first = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, platform::read_u32(actor + 0x268)));
    abi_call2!(0x802B_E880, actor + 0xF8, (first.as_ptr() as *const u32) as u32);

    // observed: the layout vtable sits at +0xA8 while `this` is +0x70.
    let layout_vtable = platform::read_u32(actor + 0xA8) as usize;
    let set_animation = platform::read_u32(layout_vtable + 0x10) as usize;
    abi_call2!(set_animation, actor + 0x70, (first.as_ptr() as *const u32) as u32);

    let second = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, 1));
    vmethod1(actor + 0x180, 0x28, (second.as_ptr() as *const u32) as u32);
    abi_call2!(0x802B_E880, actor + 0x1E0, (second.as_ptr() as *const u32) as u32);
}

/// Releases one `otasukeInfo` sub-object with `0x80162920`.
///
/// # Original
/// - Ghidra: `FUN_807a89b0` at `0x807A89B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a89b0_FUN_807a89b0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the storage must be freed.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// When non-null runs `0x8006C490(object, 0)` unconditionally; when `free > 0`
/// also runs `0x80162920(object)`.
///
/// # Safety
/// `object` must be zero or a live sub-object whose vtable matches the
/// `0x8006C490` destructor.
///
/// # Confidence
/// high - the comma expression, the two guards and the returned pointer are
/// literal.
pub unsafe fn fn_807a89b0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8006_C490, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}
// Functions moved to one file per class (docs/LAYOUT.md), re-exported so
// their old paths keep working.
#[allow(unused_imports)]
mod moved {}
#[allow(unused_imports)]
pub use crate::bosses::bomb_jr_c::*;
#[allow(unused_imports)]
pub use crate::bosses::boss_koopa_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::boss_koopa_jr_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::castle_boss_door::*;
#[allow(unused_imports)]
pub use crate::bosses::castle_boss_key::*;
#[allow(unused_imports)]
pub use crate::bosses::castle_kokoopa_demo1st::*;
#[allow(unused_imports)]
pub use crate::bosses::castle_kokoopa_demo2nd::*;
#[allow(unused_imports)]
pub use crate::bosses::castle_lemmy_ball::*;
#[allow(unused_imports)]
pub use crate::bosses::floor_jr_a::*;
#[allow(unused_imports)]
pub use crate::bosses::floor_jr_c::*;
#[allow(unused_imports)]
pub use crate::bosses::floor_jr_c_mgr::*;
#[allow(unused_imports)]
pub use crate::bosses::jr_clown_for_jr_c_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::jr_clown_for_player::*;
#[allow(unused_imports)]
pub use crate::bosses::jr_fire::*;
#[allow(unused_imports)]
pub use crate::bosses::junior_clown_car_a::*;
#[allow(unused_imports)]
pub use crate::bosses::junior_clown_car_b::*;
#[allow(unused_imports)]
pub use crate::bosses::junior_clown_car_c::*;
#[allow(unused_imports)]
pub use crate::bosses::kameck_for_airship_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::kameck_for_castle_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::kameck_magic::*;
#[allow(unused_imports)]
pub use crate::bosses::kokoopa_ball::*;
#[allow(unused_imports)]
pub use crate::bosses::kokoopa_ring::*;
#[allow(unused_imports)]
pub use crate::bosses::kokoopa_search_fire::*;
#[allow(unused_imports)]
pub use crate::bosses::kokoopa_threeway_blitz::*;
#[allow(unused_imports)]
pub use crate::bosses::koopa_fire::*;
#[allow(unused_imports)]
pub use crate::bosses::koopa_jr_for_castle_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::koopa_ship_for_airship_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::koopa_ship_for_castle_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::larry_fire::*;
#[allow(unused_imports)]
pub use crate::bosses::lemmy_ball::*;
#[allow(unused_imports)]
pub use crate::bosses::ludwig_fire::*;
#[allow(unused_imports)]
pub use crate::bosses::needle_for_koopa_jr_b::*;
#[allow(unused_imports)]
pub use crate::bosses::obj_iggy_sled::*;
#[allow(unused_imports)]
pub use crate::bosses::obj_iggy_wanwan::*;
#[allow(unused_imports)]
pub use crate::bosses::obj_kameck::*;
#[allow(unused_imports)]
pub use crate::bosses::obj_larry::*;
#[allow(unused_imports)]
pub use crate::bosses::obj_ludwig::*;
#[allow(unused_imports)]
pub use crate::bosses::obj_morton::*;
#[allow(unused_imports)]
pub use crate::bosses::obj_roy::*;
#[allow(unused_imports)]
pub use crate::bosses::obj_wendy::*;
#[allow(unused_imports)]
pub use crate::bosses::peach_for_airship_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::peach_for_castle_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::top_bg_for_castle_ludwig::*;
#[allow(unused_imports)]
pub use crate::enemies::boomerang::*;
#[allow(unused_imports)]
pub use crate::enemies::bros_iceball::*;
#[allow(unused_imports)]
pub use crate::enemies::bullet_bill_spawner::*;
#[allow(unused_imports)]
pub use crate::enemies::cheep_cheep_flying_spawner::*;
#[allow(unused_imports)]
pub use crate::enemies::cheep_cheep_spawner::*;
#[allow(unused_imports)]
pub use crate::enemies::ending_main::*;
#[allow(unused_imports)]
pub use crate::enemies::fall_fire::*;
#[allow(unused_imports)]
pub use crate::enemies::fire_blitz::*;
#[allow(unused_imports)]
pub use crate::enemies::hammer::*;
#[allow(unused_imports)]
pub use crate::enemies::kazan_mgr::*;
#[allow(unused_imports)]
pub use crate::enemies::kazan_rock::*;
#[allow(unused_imports)]
pub use crate::enemies::keronpa_fire::*;
#[allow(unused_imports)]
pub use crate::enemies::manta::*;
#[allow(unused_imports)]
pub use crate::enemies::manta_mgr2::*;
#[allow(unused_imports)]
pub use crate::enemies::mega_hammer::*;
#[allow(unused_imports)]
pub use crate::enemies::para_bomb_spawner::*;
#[allow(unused_imports)]
pub use crate::enemies::spana::*;
#[allow(unused_imports)]
pub use crate::enemies::spike_ball::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_ankoh::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_fire::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_kokoopa_fire::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_wood_box::*;
#[allow(unused_imports)]
pub use crate::framework::draw_game::*;
#[allow(unused_imports)]
pub use crate::game_data::info::*;
#[allow(unused_imports)]
pub use crate::hud::character_change_indicator::*;
#[allow(unused_imports)]
pub use crate::hud::course_clear::*;
#[allow(unused_imports)]
pub use crate::hud::course_time_up::*;
#[allow(unused_imports)]
pub use crate::hud::demo_message::*;
#[allow(unused_imports)]
pub use crate::hud::game_over::*;
#[allow(unused_imports)]
pub use crate::hud::otasuke_info::*;
#[allow(unused_imports)]
pub use crate::hud::otehon_clear::*;
#[allow(unused_imports)]
pub use crate::hud::staff_credit_score::*;
#[allow(unused_imports)]
pub use crate::hud::time_up::*;
#[allow(unused_imports)]
pub use crate::menus::character_change_select_arrow::*;
#[allow(unused_imports)]
pub use crate::menus::character_change_select_base::*;
#[allow(unused_imports)]
pub use crate::menus::character_change_select_contents::*;
#[allow(unused_imports)]
pub use crate::menus::continue_::*;
#[allow(unused_imports)]
pub use crate::menus::copy_right::*;
#[allow(unused_imports)]
pub use crate::menus::date_file::*;
#[allow(unused_imports)]
pub use crate::menus::easy_pairing::*;
#[allow(unused_imports)]
pub use crate::menus::event_opening_title::*;
#[allow(unused_imports)]
pub use crate::menus::file_select::*;
#[allow(unused_imports)]
pub use crate::menus::info_window::*;
#[allow(unused_imports)]
pub use crate::menus::letter_window::*;
#[allow(unused_imports)]
pub use crate::menus::message_window::*;
#[allow(unused_imports)]
pub use crate::menus::mini_game_cannon::*;
#[allow(unused_imports)]
pub use crate::menus::mini_game_wire::*;
#[allow(unused_imports)]
pub use crate::menus::mode_select::*;
#[allow(unused_imports)]
pub use crate::menus::model_play_arrow::*;
#[allow(unused_imports)]
pub use crate::menus::model_play_base::*;
#[allow(unused_imports)]
pub use crate::menus::model_play_date::*;
#[allow(unused_imports)]
pub use crate::menus::model_play_guide::*;
#[allow(unused_imports)]
pub use crate::menus::model_play_manager::*;
#[allow(unused_imports)]
pub use crate::menus::number_of_people_change::*;
#[allow(unused_imports)]
pub use crate::menus::point_result_date_file::*;
#[allow(unused_imports)]
pub use crate::menus::point_result_date_file_free::*;
#[allow(unused_imports)]
pub use crate::menus::point_result_multi::*;
#[allow(unused_imports)]
pub use crate::menus::select_player::*;
#[allow(unused_imports)]
pub use crate::menus::sequence_bg::*;
#[allow(unused_imports)]
pub use crate::menus::the_end::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::bgm_interlocking_dummy_block::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::bgm_interlocking_dummy_block_mgr::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::block_taru::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::light_block::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::line_kinoko_block::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::next_goto_block::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::obj_clear_block::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::pow_block::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::prop_block::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::reverse_block::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::slide_block::*;
#[allow(unused_imports)]
pub use crate::objects::cheep_cheep_team::*;
#[allow(unused_imports)]
pub use crate::objects::coins::collection_coin::*;
#[allow(unused_imports)]
pub use crate::objects::coins::collection_coin_base::*;
#[allow(unused_imports)]
pub use crate::objects::coins::collection_coin_date::*;
#[allow(unused_imports)]
pub use crate::objects::coins::nice_coin::*;
#[allow(unused_imports)]
pub use crate::objects::items::item_key::*;
#[allow(unused_imports)]
pub use crate::objects::items::stock_item::*;
#[allow(unused_imports)]
pub use crate::objects::items::stock_item_shadow::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::elastic_kinoko::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::ice_ashiba_water::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::ice_lump::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::kinoko_lift::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_balance::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_dokan::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_fall::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_line::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_objbg_h_move::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_objbg_v_move::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_remocon_seesaw::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_remocon_xline::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_ride_h_move::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_ride_move::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_ride_off::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_ride_v_move::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_scales::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_scales_step::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_seesaw::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_slide_kinoko::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_spin_rotation::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_spin_rotation_sync::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_water_wheel::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_zen_kaihei::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_zen_shiro::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_zen_shiro_yogan::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::line_spin_lift::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::line_train::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::nut::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::remo_line_lift::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::remocon_balance::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::water_lift::*;
#[allow(unused_imports)]
pub use crate::objects::mini_game_balloon::*;
#[allow(unused_imports)]
pub use crate::objects::mini_game_balloon_stick::*;
#[allow(unused_imports)]
pub use crate::objects::mini_game_gun_battery_mgr_obj::*;
#[allow(unused_imports)]
pub use crate::objects::mini_game_kinopio::*;
#[allow(unused_imports)]
pub use crate::objects::mini_game_wire_mesh::*;
#[allow(unused_imports)]
pub use crate::objects::mini_game_wire_mesh_mgr_obj::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::cannon_pipe::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::dokan_cannon::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::floor_dokan_eight::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::floor_hole_dokan::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::rot_dokan::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::rot_dokan_cannon::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::warp_cannon::*;
#[allow(unused_imports)]
pub use crate::objects::slip_penguin2_glasses::*;
#[allow(unused_imports)]
pub use crate::player::n2_d_player::*;
#[allow(unused_imports)]
pub use crate::player::yoshi::yoshi_egg::*;
#[allow(unused_imports)]
pub use crate::scenes::sc_crsin::*;
#[allow(unused_imports)]
pub use crate::scenes::sc_game_over::*;
#[allow(unused_imports)]
pub use crate::scenes::sc_game_setup::*;
#[allow(unused_imports)]
pub use crate::scenes::sc_movie::*;
#[allow(unused_imports)]
pub use crate::scenes::sc_multi::*;
#[allow(unused_imports)]
pub use crate::scenes::sc_restart_crsin::*;
#[allow(unused_imports)]
pub use crate::scenes::sc_result::*;
#[allow(unused_imports)]
pub use crate::scenes::sc_stage::*;
#[allow(unused_imports)]
pub use crate::scenes::sc_world9_de_mo::*;
#[allow(unused_imports)]
pub use crate::stage::auto_scrool_swich::*;
#[allow(unused_imports)]
pub use crate::stage::b_gpolygon::*;
#[allow(unused_imports)]
pub use crate::stage::battle_game::*;
#[allow(unused_imports)]
pub use crate::stage::battle_item::*;
#[allow(unused_imports)]
pub use crate::stage::belt_needle::*;
#[allow(unused_imports)]
pub use crate::stage::big_hana_mgr::*;
#[allow(unused_imports)]
pub use crate::stage::block_wind_tag::*;
#[allow(unused_imports)]
pub use crate::stage::chukan_point::*;
#[allow(unused_imports)]
pub use crate::stage::flag_obj::*;
#[allow(unused_imports)]
pub use crate::stage::foo_ball::*;
#[allow(unused_imports)]
pub use crate::stage::freezer::*;
#[allow(unused_imports)]
pub use crate::stage::gear_gyration::*;
#[allow(unused_imports)]
pub use crate::stage::ice_cube::*;
#[allow(unused_imports)]
pub use crate::stage::intermittent::*;
#[allow(unused_imports)]
pub use crate::stage::light_water::*;
#[allow(unused_imports)]
pub use crate::stage::manhole::*;
#[allow(unused_imports)]
pub use crate::stage::nice_boat::*;
#[allow(unused_imports)]
pub use crate::stage::obj_center2::*;
#[allow(unused_imports)]
pub use crate::stage::peach_castle_sequence_mgr_obj::*;
#[allow(unused_imports)]
pub use crate::stage::remo_door::*;
#[allow(unused_imports)]
pub use crate::stage::remo_slide_door::*;
#[allow(unused_imports)]
pub use crate::stage::rot_barnar::*;
#[allow(unused_imports)]
pub use crate::stage::rot_cannon::*;
#[allow(unused_imports)]
pub use crate::stage::rotarion_ghost_parent::*;
#[allow(unused_imports)]
pub use crate::stage::ship_cannon::*;
#[allow(unused_imports)]
pub use crate::stage::ship_gear::*;
#[allow(unused_imports)]
pub use crate::stage::strong_box::*;
#[allow(unused_imports)]
pub use crate::stage::tarzan_ivy::*;
#[allow(unused_imports)]
pub use crate::stage::torchi_light::*;
#[allow(unused_imports)]
pub use crate::stage::water_all_rail::*;
#[allow(unused_imports)]
pub use crate::stage::water_bubble_cannon::*;
#[allow(unused_imports)]
pub use crate::stage::water_move::*;
#[allow(unused_imports)]
pub use crate::stage::water_xinfinit_move::*;
#[allow(unused_imports)]
pub use crate::stage::wire_move::*;
#[allow(unused_imports)]
pub use crate::stage::wire_remocon::*;
#[allow(unused_imports)]
pub use crate::stage::yogan_intermittent::*;
#[allow(unused_imports)]
pub use crate::world_map::anchor::*;
#[allow(unused_imports)]
pub use crate::world_map::antlion::*;
#[allow(unused_imports)]
pub use crate::world_map::antlion_mng::*;
#[allow(unused_imports)]
pub use crate::world_map::board::*;
#[allow(unused_imports)]
pub use crate::world_map::boss_base::*;
#[allow(unused_imports)]
pub use crate::world_map::bros::*;
#[allow(unused_imports)]
pub use crate::world_map::bubble::*;
#[allow(unused_imports)]
pub use crate::world_map::cannon::*;
#[allow(unused_imports)]
pub use crate::world_map::castle::*;
#[allow(unused_imports)]
pub use crate::world_map::cloud::*;
#[allow(unused_imports)]
pub use crate::world_map::connect::*;
#[allow(unused_imports)]
pub use crate::world_map::course::*;
#[allow(unused_imports)]
pub use crate::world_map::course_select_manager::*;
#[allow(unused_imports)]
pub use crate::world_map::course_select_menu::*;
#[allow(unused_imports)]
pub use crate::world_map::cs_seq_mng::*;
#[allow(unused_imports)]
pub use crate::world_map::cs_w3_palm::*;
#[allow(unused_imports)]
pub use crate::world_map::dance_pakkun::*;
#[allow(unused_imports)]
pub use crate::world_map::director::*;
#[allow(unused_imports)]
pub use crate::world_map::dokan::*;
#[allow(unused_imports)]
pub use crate::world_map::dokan_route::*;
#[allow(unused_imports)]
pub use crate::world_map::ghost::*;
#[allow(unused_imports)]
pub use crate::world_map::grid::*;
#[allow(unused_imports)]
pub use crate::world_map::hanachan::*;
#[allow(unused_imports)]
pub use crate::world_map::ibara::*;
#[allow(unused_imports)]
pub use crate::world_map::island::*;
#[allow(unused_imports)]
pub use crate::world_map::item::*;
#[allow(unused_imports)]
pub use crate::world_map::jugem::*;
#[allow(unused_imports)]
pub use crate::world_map::killer::*;
#[allow(unused_imports)]
pub use crate::world_map::killer_bullet::*;
#[allow(unused_imports)]
pub use crate::world_map::kino_balloon::*;
#[allow(unused_imports)]
pub use crate::world_map::kinoko1up::*;
#[allow(unused_imports)]
pub use crate::world_map::kinoko_base::*;
#[allow(unused_imports)]
pub use crate::world_map::kinoko_red::*;
#[allow(unused_imports)]
pub use crate::world_map::kinoko_star::*;
#[allow(unused_imports)]
pub use crate::world_map::kinopio::*;
#[allow(unused_imports)]
pub use crate::world_map::koopa_castle::*;
#[allow(unused_imports)]
pub use crate::world_map::koopa_jr::*;
#[allow(unused_imports)]
pub use crate::world_map::koopa_ship::*;
#[allow(unused_imports)]
pub use crate::world_map::kuribo::*;
#[allow(unused_imports)]
pub use crate::world_map::manta::*;
#[allow(unused_imports)]
pub use crate::world_map::map::*;
#[allow(unused_imports)]
pub use crate::world_map::multi_course_select::*;
#[allow(unused_imports)]
pub use crate::world_map::multi_course_select_contents::*;
#[allow(unused_imports)]
pub use crate::world_map::note::*;
#[allow(unused_imports)]
pub use crate::world_map::pakkun::*;
#[allow(unused_imports)]
pub use crate::world_map::pakkun_head::*;
#[allow(unused_imports)]
pub use crate::world_map::peach::*;
#[allow(unused_imports)]
pub use crate::world_map::peach_castle::*;
#[allow(unused_imports)]
pub use crate::world_map::player::*;
#[allow(unused_imports)]
pub use crate::world_map::puku::*;
#[allow(unused_imports)]
pub use crate::world_map::sand_pillar::*;
#[allow(unused_imports)]
pub use crate::world_map::sc_w_map::*;
#[allow(unused_imports)]
pub use crate::world_map::sink_ship::*;
#[allow(unused_imports)]
pub use crate::world_map::small_cloud::*;
#[allow(unused_imports)]
pub use crate::world_map::start::*;
#[allow(unused_imports)]
pub use crate::world_map::stop::*;
#[allow(unused_imports)]
pub use crate::world_map::sub_player::*;
#[allow(unused_imports)]
pub use crate::world_map::surrender::*;
#[allow(unused_imports)]
pub use crate::world_map::switch::*;
#[allow(unused_imports)]
pub use crate::world_map::teresa::*;
#[allow(unused_imports)]
pub use crate::world_map::togezo::*;
#[allow(unused_imports)]
pub use crate::world_map::toride::*;
#[allow(unused_imports)]
pub use crate::world_map::tower::*;
#[allow(unused_imports)]
pub use crate::world_map::treasure_ship::*;
#[allow(unused_imports)]
pub use crate::world_map::world_select::*;
#[allow(unused_imports)]
pub use crate::world_map::world_select_guide::*;
#[allow(unused_imports)]
pub use crate::world_map::yogan_pillar::*;
#[allow(unused_imports)]
pub use crate::bosses::boss_kameck_demo::*;
#[allow(unused_imports)]
pub use crate::bosses::boss_koopa_bg_effect::*;
#[allow(unused_imports)]
pub use crate::bosses::boss_koopa_rubble::*;
#[allow(unused_imports)]
pub use crate::bosses::boss_koopa_scaffold::*;
#[allow(unused_imports)]
pub use crate::bosses::castle_lemmy_throw_ball::*;
#[allow(unused_imports)]
pub use crate::bosses::floor_jr_b::*;
#[allow(unused_imports)]
pub use crate::bosses::lemmy_foothold::*;
#[allow(unused_imports)]
pub use crate::bosses::lemmy_foothold_main::*;
#[allow(unused_imports)]
pub use crate::enemies::lw::*;
#[allow(unused_imports)]
pub use crate::enemies::manta_mgr::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_ice_ashiba::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_koopa_fire::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_lift::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_search_mag_killer::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_slip_penguin2::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_togetekkyu::*;
#[allow(unused_imports)]
pub use crate::objects::awa::*;
#[allow(unused_imports)]
pub use crate::objects::bg_center::*;
#[allow(unused_imports)]
pub use crate::objects::block_coin::*;
#[allow(unused_imports)]
pub use crate::objects::block_one_up::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::rot_block_full_chika::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::rot_block_full_color::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::rot_block_full_kinoko::*;
#[allow(unused_imports)]
pub use crate::objects::bottom_bg_for_castle_ludwig::*;
#[allow(unused_imports)]
pub use crate::objects::branch::*;
#[allow(unused_imports)]
pub use crate::objects::bubble::*;
#[allow(unused_imports)]
pub use crate::objects::castle_ludwig_blitz::*;
#[allow(unused_imports)]
pub use crate::objects::chenge_block::*;
#[allow(unused_imports)]
pub use crate::objects::circle_right::*;
#[allow(unused_imports)]
pub use crate::objects::da_md_actor::*;
#[allow(unused_imports)]
pub use crate::objects::dummy_actor::*;
#[allow(unused_imports)]
pub use crate::objects::fire_ball_bros::*;
#[allow(unused_imports)]
pub use crate::objects::fire_ball_pakkun::*;
#[allow(unused_imports)]
pub use crate::objects::flag_on::*;
#[allow(unused_imports)]
pub use crate::objects::floor_gyration::*;
#[allow(unused_imports)]
pub use crate::objects::freefall::*;
#[allow(unused_imports)]
pub use crate::objects::group_id::*;
#[allow(unused_imports)]
pub use crate::objects::hana_mountain::*;
#[allow(unused_imports)]
pub use crate::objects::iwao_rock::*;
#[allow(unused_imports)]
pub use crate::objects::jr_floor_fire::*;
pub use crate::objects::jr_floor_fire_mgr::*;
#[allow(unused_imports)]
pub use crate::objects::kanban_arrow::*;
#[allow(unused_imports)]
pub use crate::objects::katamukiyuka::*;
#[allow(unused_imports)]
pub use crate::objects::kawangare::*;
#[allow(unused_imports)]
pub use crate::objects::ladder::*;
#[allow(unused_imports)]
pub use crate::objects::last_actor_stage::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::elastic_kinoko_parent::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::ice_ashiba::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::kinoko_lift_parent::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_boss_remocon_seesaw::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_down_on::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_down_on_normal::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_huriko::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_huriko_center::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_objbg_h_move_big::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_toride_roll::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_zen_hammer::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_zen_suisya::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::remocon_balance_clinch::*;
#[allow(unused_imports)]
pub use crate::objects::middle_bg_for_castle_ludwig::*;
#[allow(unused_imports)]
pub use crate::objects::mini_game_gun_battery_mgr::*;
#[allow(unused_imports)]
pub use crate::objects::mini_game_wire_mesh_mgr::*;
#[allow(unused_imports)]
pub use crate::objects::mt_hanachan::*;
#[allow(unused_imports)]
pub use crate::objects::noboribou_obake::*;
#[allow(unused_imports)]
pub use crate::objects::obj_center::*;
#[allow(unused_imports)]
pub use crate::objects::obj_fruit_tree::*;
#[allow(unused_imports)]
pub use crate::objects::obj_kinoko::*;
#[allow(unused_imports)]
pub use crate::objects::obj_move_on_ghost::*;
#[allow(unused_imports)]
pub use crate::objects::obj_seaweed::*;
#[allow(unused_imports)]
pub use crate::objects::obj_spin_child::*;
#[allow(unused_imports)]
pub use crate::objects::palm_tree::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::fly_dokan_down::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::zoom_pipe::*;
#[allow(unused_imports)]
pub use crate::objects::river_barrel::*;
#[allow(unused_imports)]
pub use crate::objects::slow_quick_tag::*;
#[allow(unused_imports)]
pub use crate::objects::spin_wire::*;
#[allow(unused_imports)]
pub use crate::objects::tag_env_sound::*;
#[allow(unused_imports)]
pub use crate::objects::toride_kokoopa_demo::*;
#[allow(unused_imports)]
pub use crate::objects::unit_chikuwa::*;
#[allow(unused_imports)]
pub use crate::objects::untei_rope::*;
#[allow(unused_imports)]
pub use crate::objects::wall_insect_mgr::*;
#[allow(unused_imports)]
pub use crate::stage::battle_kinopio::*;
#[allow(unused_imports)]
pub use crate::stage::peach_castle_sequence_mgr::*;
#[allow(unused_imports)]
pub use crate::stage::ship_window::*;
#[allow(unused_imports)]
pub use crate::stage::water_bubble_parent::*;
#[allow(unused_imports)]
pub use crate::stage::wire_circle::*;
#[allow(unused_imports)]
pub use crate::stage::wire_foothold::*;
#[allow(unused_imports)]
pub use crate::world_map::test2::*;
#[allow(unused_imports)]
pub use crate::objects::big_shell::*;
#[allow(unused_imports)]
pub use crate::objects::block_light::*;
#[allow(unused_imports)]
pub use crate::objects::choropoo_shadow::*;
#[allow(unused_imports)]
pub use crate::objects::hand_light::*;
#[allow(unused_imports)]
pub use crate::objects::house_light::*;
#[allow(unused_imports)]
pub use crate::objects::stand::*;
#[allow(unused_imports)]
pub use crate::stage::peach_castle_block::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_ice_ashiba_water::*;
#[allow(unused_imports)]
pub use crate::enemies::waki_keronpa::*;
#[allow(unused_imports)]
pub use crate::objects::cage_block::*;
#[allow(unused_imports)]
pub use crate::objects::dummy_door::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_zen_kaihei_kanaami::*;
#[allow(unused_imports)]
pub use crate::objects::mist_intermittent::*;
#[allow(unused_imports)]
pub use crate::objects::mouse_hole::*;
#[allow(unused_imports)]
pub use crate::objects::obj_snow::*;
#[allow(unused_imports)]
pub use crate::objects::obj_sparks::*;
#[allow(unused_imports)]
pub use crate::objects::obj_spin_ashiba::*;
#[allow(unused_imports)]
pub use crate::objects::obj_spin_parent::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::obj_pipe_down::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::obj_pipe_left::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::obj_pipe_right::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::obj_pipe_up::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::sink_dokan_right::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::sink_dokan_up::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::zoom_pipe_down::*;
#[allow(unused_imports)]
pub use crate::objects::tag_scroll::*;
#[allow(unused_imports)]
pub use crate::objects::tag_wind::*;
#[allow(unused_imports)]
pub use crate::objects::tarzan_tsuta::*;
#[allow(unused_imports)]
pub use crate::objects::unit_rail::*;
#[allow(unused_imports)]
pub use crate::world_map::boss_iggy::*;
#[allow(unused_imports)]
pub use crate::world_map::boss_kameck::*;
#[allow(unused_imports)]
pub use crate::world_map::boss_larry::*;
#[allow(unused_imports)]
pub use crate::world_map::boss_lemmy::*;
#[allow(unused_imports)]
pub use crate::world_map::boss_ludwig::*;
#[allow(unused_imports)]
pub use crate::world_map::boss_morton::*;
#[allow(unused_imports)]
pub use crate::world_map::boss_roy::*;
#[allow(unused_imports)]
pub use crate::world_map::boss_wendy::*;
#[allow(unused_imports)]
pub use crate::world_map::w_camera::*;
#[allow(unused_imports)]
pub use crate::objects::barnar_mgr::*;
#[allow(unused_imports)]
pub use crate::objects::d_test::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::ice_ashiba_rail::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::obj_pipe_up_ng::*;
