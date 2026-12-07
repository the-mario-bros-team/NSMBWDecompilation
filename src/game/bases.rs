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

/// Registers the eleven `da2DPlayer_c` state descriptors.
///
/// Before the descriptors the function initialises a shared data block at
/// `0x80813BC0` from REL constants `0x807CEA10..0x807CEA4C`, guarded by the
/// byte at `0x808325B9`. Each descriptor uses vtable `0x80814260`, nine
/// parameter words from a 0x24-byte block, callback [`fn_8075a5a0`], and a node
/// at `descriptor-0x10`.
///
/// # Original
/// `FUN_80759C60`, `0x80759C60`, 2,364 bytes,
/// `work/ghidra/rel-d_basesNP/export/80759c60_FUN_80759c60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the shared block at `0x80813BC0..0x80813C0A`, eleven descriptors and
/// eleven registry nodes, and the guard byte `0x808325B9`.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - all eleven state strings and descriptor fields are explicit. Ghidra
/// prints `unaff_GQR0`/`ldexpf` lines at the entry and exit because it misreads
/// the paired-single `psq_st` save/restore of `f30`/`f31`; those are compiler
/// save/restore only (`// observed:` 0x8075A578/0x8075A580 are inside the save
/// area) and have no Rust-visible effect.
pub unsafe fn fn_80759c60() {
    if platform::read_u8(crate::platform::rel(0x8083_25B9)) == 0 {
        // observed: fifteen words, with 0x80813BDC deliberately skipped.
        platform::write_u32(crate::platform::rel(0x8081_3BC0), platform::read_u32(crate::platform::rel(0x807C_EA10)));
        platform::write_u32(crate::platform::rel(0x8081_3BC4), platform::read_u32(crate::platform::rel(0x807C_EA14)));
        platform::write_u32(crate::platform::rel(0x8081_3BC8), platform::read_u32(crate::platform::rel(0x807C_EA18)));
        platform::write_u32(crate::platform::rel(0x8081_3BCC), platform::read_u32(crate::platform::rel(0x807C_EA1C)));
        platform::write_u32(crate::platform::rel(0x8081_3BD0), platform::read_u32(crate::platform::rel(0x807C_EA20)));
        platform::write_u32(crate::platform::rel(0x8081_3BD4), platform::read_u32(crate::platform::rel(0x807C_EA24)));
        platform::write_u32(crate::platform::rel(0x8081_3BD8), platform::read_u32(crate::platform::rel(0x807C_EA28)));
        platform::write_u32(crate::platform::rel(0x8081_3BE0), platform::read_u32(crate::platform::rel(0x807C_EA2C)));
        platform::write_u32(crate::platform::rel(0x8081_3BE4), platform::read_u32(crate::platform::rel(0x807C_EA30)));
        platform::write_u32(crate::platform::rel(0x8081_3BE8), platform::read_u32(crate::platform::rel(0x807C_EA34)));
        platform::write_u32(crate::platform::rel(0x8081_3BEC), platform::read_u32(crate::platform::rel(0x807C_EA38)));
        platform::write_u32(crate::platform::rel(0x8081_3BF0), platform::read_u32(crate::platform::rel(0x807C_EA3C)));
        platform::write_u32(crate::platform::rel(0x8081_3BF4), platform::read_u32(crate::platform::rel(0x807C_EA40)));
        platform::write_u32(crate::platform::rel(0x8081_3BF8), platform::read_u32(crate::platform::rel(0x807C_EA44)));
        platform::write_u32(crate::platform::rel(0x8081_3BFC), platform::read_u32(crate::platform::rel(0x807C_EA48)));
        // observed: four bytes copied from the literal at 0x807CEA4C.
        platform::write_u32(crate::platform::rel(0x8081_3C00), platform::read_u32(crate::platform::rel(0x807C_EA4C)));
        platform::write_u16(crate::platform::rel(0x8081_3C04), 0x3000);
        platform::write_u16(crate::platform::rel(0x8081_3C06), 0x7FFF);
        platform::write_u16(crate::platform::rel(0x8081_3C08), 1000);
        platform::write_u16(crate::platform::rel(0x8081_3C0A), 0x2000);
        platform::write_u8(crate::platform::rel(0x8083_25B9), 1);
    }

    register_state_desc(
        crate::platform::rel(0x8083_22C0),
        crate::platform::rel(0x8081_40D4),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3F48),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_22B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2300),
        crate::platform::rel(0x8081_40F8),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3F6C),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_22F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2340),
        crate::platform::rel(0x8081_411C),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3F90),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_2330),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2380),
        crate::platform::rel(0x8081_4140),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3FB4),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_2370),
    );
    register_state_desc(
        crate::platform::rel(0x8083_23C0),
        crate::platform::rel(0x8081_4168),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3FD8),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_23B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2400),
        crate::platform::rel(0x8081_418C),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3FFC),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_23F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2440),
        crate::platform::rel(0x8081_41AC),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_4020),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_2430),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2480),
        crate::platform::rel(0x8081_41D8),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_4044),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_2470),
    );
    register_state_desc(
        crate::platform::rel(0x8083_24C0),
        crate::platform::rel(0x8081_4200),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_4068),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_24B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2500),
        crate::platform::rel(0x8081_4220),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_408C),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_24F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2540),
        crate::platform::rel(0x8081_4240),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_40B0),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_2530),
    );
}

/// Destroys a registered `da2DPlayer_c` state object.
///
/// # Original
/// `FUN_8075A5A0`, `0x8075A5A0`, 88 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075a5a0_FUN_8075a5a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state object, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - standard registered destructor shape.
pub unsafe fn fn_8075a5a0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

// ---------------------------------------------------------------------------
// `daYoshiEgg_c` actor (0x807A4930..0x807A5BC0)
// ---------------------------------------------------------------------------

/// Registers the six `daYoshiEgg_c` state descriptors.
///
/// Each descriptor uses vtable `0x8081CB7C`, nine parameter words from a
/// 0x24-byte block, callback [`fn_807a4de0`], and a node at
/// `descriptor - 0x10`.
///
/// # Original
/// `FUN_807A4930`, `0x807A4930`, 1,200 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a4930_FUN_807a4930.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds six 0x30-byte descriptors and six registry nodes. The
/// `0x802DCD74` / `0x802DCDC0` calls in the C are compiler save/restore
/// fragments and are omitted.
///
/// # Safety
/// The REL state data and the BSS descriptors must be readable/writable; run
/// once during boot.
///
/// # Confidence
/// high - all six state strings and every descriptor field are explicit.
pub unsafe fn fn_807a4930() {
    // observed: StateID_UpMove.
    register_state_desc(
        crate::platform::rel(0x8083_30E0),
        crate::platform::rel(0x8081_CAB0),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_C9D8),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_30D0),
    );
    // observed: StateID_DownMove.
    register_state_desc(
        crate::platform::rel(0x8083_3120),
        crate::platform::rel(0x8081_CAD0),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_C9FC),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_3110),
    );
    // observed: StateID_MultiJumpUp.
    register_state_desc(
        crate::platform::rel(0x8083_3160),
        crate::platform::rel(0x8081_CAF0),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_CA20),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_3150),
    );
    // observed: StateID_MultiJumpDown.
    register_state_desc(
        crate::platform::rel(0x8083_31A0),
        crate::platform::rel(0x8081_CB14),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_CA44),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_3190),
    );
    // observed: StateID_ItemMove.
    register_state_desc(
        crate::platform::rel(0x8083_31E0),
        crate::platform::rel(0x8081_CB38),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_CA68),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_31D0),
    );
    // observed: StateID_ItemCreate.
    register_state_desc(
        crate::platform::rel(0x8083_3220),
        crate::platform::rel(0x8081_CB58),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_CA8C),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_3210),
    );
}

/// Destroys one registered `daYoshiEgg_c` state descriptor.
///
/// # Original
/// `FUN_807A4DE0`, `0x807A4DE0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a4de0_FUN_807a4de0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or null.
/// * `free` - positive when the caller owns the descriptor storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-destructor shape.
pub unsafe fn fn_807a4de0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Constructs the main `daYoshiEgg_c` actor.
///
/// Allocates `0x500` bytes with `0x801628C0`, runs the base actor constructor
/// `0x80064110`, installs vtable `0x8081CC0C` at `+0x60`, constructs the
/// interface object at `+0x394` with `0x80069020`, stores the type descriptor
/// `0x80317860` at `+0x3B0`, copies the shared word at `0x807D04D0` to
/// `+0x3C0`, clears `+0x3C4`/`+0x3C8`, constructs the state/helper object at
/// `+0x3D4` and installs vtable `0x80329958`, then clears `+0x4E8..+0x4F8`
/// (including the two bytes at `+0x4F0`/`+0x4F1`).
///
/// # Original
/// `FUN_807A4F60`, `0x807A4F60`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a4f60_FUN_807a4f60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls `0x80064110`, `0x80069020`, `0x802D7AA0`.
///
/// # Safety
/// The allocator `0x801628C0` and the base constructors must be initialised.
///
/// # Confidence
/// high - the size, vtables and every field offset are explicit.
pub unsafe fn fn_807a4f60() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x500) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80064110; the actor
        // is the incoming r3 and the sibling constructors pass it explicitly.
        abi_call1!(0x8006_4110, actor);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_CC0C));
        abi_call1!(0x8006_9020, actor + 0x394);
        platform::write_u32(actor + 0x3B0, 0x8031_7860);
        platform::write_u32(actor + 0x3C0, platform::read_u32(crate::platform::rel(0x807D_04D0)));
        platform::write_u32(actor + 0x3C4, 0);
        platform::write_u32(actor + 0x3C8, 0);
        abi_call1!(0x802D_7AA0, actor + 0x3D4);
        platform::write_u32(actor + 0x3D4, 0x8032_9958);
        platform::write_u32(actor + 0x4E8, 0);
        platform::write_u32(actor + 0x4EC, 0);
        platform::write_u8(actor + 0x4F0, 0);
        platform::write_u8(actor + 0x4F1, 0);
        platform::write_u32(actor + 0x4F4, 0);
        platform::write_u32(actor + 0x4F8, 0);
    }
    actor
}

/// Handles a `daYoshiEgg_c` collision/contact event.
///
/// Sets bit 1 of the collision record's `+0xA1` byte. When the other actor's
/// `+0x38C` state byte is 1 or 2, it compares the first character of both
/// actors' virtual `+0x6C` name strings: equal names clear bit 0 of the
/// record's `+0x98` word. Different names clear the same bit when the other
/// actor's virtual `+0x3F0` returns non-zero; when it returns zero and the
/// other actor's `+0x1090` word is not 3, it runs [`fn_807a5410`] on the
/// record owner.
///
/// # Original
/// `FUN_807A5230`, `0x807A5230`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a5230_FUN_807a5230.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `record` - collision record; `+0x4` is the owning actor.
/// * `other_record` - other collision node; `+0x4` is the other actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `record + 0xA1` and may write `record + 0x98`; may call
/// [`fn_807a5410`].
///
/// # Safety
/// Both records, both actors and their vtables must be live.
///
/// # Confidence
/// medium - the flow and every virtual slot are explicit; the collision-record
/// field roles are inferred from this cluster.
pub unsafe fn fn_807a5230(record: usize, other_record: usize) {
    let other_actor = platform::read_u32(other_record + 4) as usize;
    let self_actor = platform::read_u32(record + 4) as usize;

    platform::write_u8(
        record + 0xA1,
        platform::read_u8(record + 0xA1) | 2,
    );

    if platform::read_u8(other_actor + 0x38C).wrapping_sub(1) < 2 {
        let other_name = actor_method0(other_actor, 0x6C) as usize;
        let other_first = platform::read_u8(other_name);
        let self_name = actor_method0(self_actor, 0x6C) as usize;

        if platform::read_u8(self_name) == other_first {
            platform::write_u16(
                record + 0x98,
                platform::read_u16(record + 0x98) & 0xFFFE,
            );
        } else if actor_method0(other_actor, 0x3F0) == 0 {
            if platform::read_i32(other_actor + 0x1090) != 3 {
                crate::platform::in_frame(crate::platform::rel(0x807A_5410u32), || fn_807a5410(self_actor));
            }
        } else {
            platform::write_u16(
                record + 0x98,
                platform::read_u16(record + 0x98) & 0xFFFE,
            );
        }
    }
}

/// Plays the `daYoshiEgg_c` hit effect and sound.
///
/// When the hit-kind word at `+0x3CC` is 0 it spawns
/// `Wm_mr_yoshifirehit` and queues sound `0x266` at the actor position. When
/// the word is 1 it spawns `Wm_mr_yoshiicehit` and queues sound `0x269`.
/// Both paths then call `0x8008C380(actor + 0x148)` and `0x80162510(actor)`.
///
/// # Original
/// `FUN_807A5410`, `0x807A5410`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a5410_FUN_807a5410.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daYoshiEgg_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns an effect, queues a sound through `0x80198C30`, and calls
/// `0x8008C380`/`0x80162510`. The two 8-byte stack buffers are filled by
/// `0x8006A4B0`; their initial contents are not read.
///
/// # Safety
/// `actor`, the effect/sound managers and the two callees must be live.
///
/// # Confidence
/// high - both strings, both sound ids and the branch structure are explicit.
pub unsafe fn fn_807a5410(actor: usize) {
    let mut position_fire = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut position_ice = crate::platform::GuestLocal::new( [0u32; 2]);

    let hit_kind = platform::read_i32(actor + 0x3CC);
    if hit_kind == 0 {
        abi_call5!(0x8016_C890, crate::platform::rel(0x8081_CBE4u32), 0, actor + 0xAC, 0, 0);
        let sound = platform::read_u32(0x8042_9D60);
        abi_call2!(
            0x8006_A4B0,
            position_fire.as_mut_ptr() as u32,
            actor + 0xAC
        );
        abi_call4!(
            0x8019_8C30,
            sound,
            0x266,
            position_fire.as_ptr() as u32,
            0
        );
    } else if hit_kind == 1 {
        abi_call5!(0x8016_C890, crate::platform::rel(0x8081_CBF8u32), 0, actor + 0xAC, 0, 0);
        let sound = platform::read_u32(0x8042_9D60);
        abi_call2!(
            0x8006_A4B0,
            position_ice.as_mut_ptr() as u32,
            actor + 0xAC
        );
        abi_call4!(
            0x8019_8C30,
            sound,
            0x269,
            position_ice.as_ptr() as u32,
            0
        );
    }

    abi_call1!(0x8008_C380, actor + 0x148);
    abi_call1!(0x8016_2510, actor);
}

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

/// Loads the `lift_zen_kaiten` BRRES and binds the pane named by the caller.
///
/// # Original
/// `FUN_80668670`, `0x80668670`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80668670_FUN_80668670.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x3EC`.
/// * `pane` - address of the pane-name string passed to `0x80239E30`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_lift_zen_kaiten_807e8750` from
/// `s_g3d_lift_zen_kaiten_brres_807e8730` and writes `+0x408`/`+0x40C`.
///
/// # Safety
/// `actor` must be a live actor, `pane` a valid string, and the main.dol
/// resource manager at `0x8042A038` initialised.
///
/// # Confidence
/// high - the BRRES strings and the caller-supplied pane are explicit.
pub unsafe fn fn_80668670(actor: usize, pane: u32) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3EC,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_8750u32),
        crate::platform::rel(0x807E_8730u32)
    );
    platform::write_u32(actor + 0x408, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x408, pane);
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_A3A0,
        actor + 0x40C,
        binding.as_mut_ptr() as u32,
        actor + 0x3EC,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x40C);
    abi_call1!(0x8006_90E0, actor + 0x3EC);
}

/// Loads the `obj_door_obake` BRRES and binds its door pane.
///
/// # Original
/// `FUN_80677870`, `0x80677870`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80677870_FUN_80677870.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_obj_door_obake_807eb500` from
/// `s_g3d_obj_door_obake_brres_807eb4e4`, binds
/// `s_obj_obake_door_807eb510` at `+0x3B4`, and writes the model at `+0x3B0`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - all three strings and every call are explicit.
pub unsafe fn fn_80677870(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_B500u32),
        crate::platform::rel(0x807E_B4E4u32)
    );
    platform::write_u32(actor + 0x3B0, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3B0, crate::platform::rel(0x807E_B510u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_9D90,
        actor + 0x3B4,
        binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);
    abi_call1!(0x8006_90E0, actor + 0x394);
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

/// Tests the actor against a height probe and reports whether it is inside it.
///
/// # Original
/// `FUN_806CD760`, `0x806CD760`, 136 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cd760_FUN_806cd760.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; probe origin `+0x9AF0`, extra height
///   `+0x9B10`, collision byte `+0x349`.
///
/// # Returns
/// `1` when `0x800B56E0` reports an intersection, `0` otherwise. The C computes
/// `(-u | u) >> 31`, which is the usual "nonzero to one" idiom.
///
/// # Side effects
/// Passes a three-float position (x plus `+0x9B10`, y, z) and a four-float
/// extent pair built from `0x807CB374`/`0x807CB370` to `0x800B56E0`.
/// `// unknown:` the exact probe semantics.
///
/// # Safety
/// `actor` must be live and the collision system initialised.
///
/// # Confidence
/// high - the probe inputs and the nonzero normalisation are explicit.
pub unsafe fn fn_806cd760(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC) + platform::read_f32(actor + 0x9B10),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);
    let mut extents = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_B374)),
        platform::read_f32(crate::platform::rel(0x807C_B374)),
        platform::read_f32(crate::platform::rel(0x807C_B370)),
        platform::read_f32(crate::platform::rel(0x807C_B370)),
    ]);
    // unknown: 0x800B56E0 performs the actual shape test; the four-word extent
    // block is inferred from the two repeated constants.
    let hit = abi_call4!(
        0x800B_56E0,
        position.as_mut_ptr() as u32,
        actor + 0x9AF0,
        extents.as_mut_ptr() as u32,
        platform::read_u8(actor + 0x349)
    );
    if hit != 0 {
        1
    } else {
        0
    }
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

/// Loads `g3d/bolt.brres` and its single pane.
///
/// # Original
/// `FUN_8071C0D0`, `0x8071C0D0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071c0d0_FUN_8071c0d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - bolt object; accessor `+0x394`, resource `+0x3B0`, model
///   `+0x3B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/bolt.brres`, resolves the pane string at `0x8080945C`, binds it
/// with priority `0x20` and finalises it.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES name and the pane address are explicit.
pub unsafe fn fn_8071c0d0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_945Cu32),
        crate::platform::rel(0x8080_944Cu32)
    );
    platform::write_u32(actor + 0x3B0, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3B0, crate::platform::rel(0x8080_945Cu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3B4,
        model_binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);
    abi_call1!(0x8006_90E0, actor + 0x394);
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

/// Constructs the egg actor and its model/effect holders.
///
/// # Original
/// - Ghidra: `FUN_807a3880` at `0x807A3880` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3880_FUN_807a3880.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates `0x610` bytes, runs the base constructor `0x80094E80`, installs
/// vtable `0x8081C740`, initialises the `+0x524` model accessor, the
/// `+0x544` model, the `+0x584` clip and the `+0x5CC` effect controller, and
/// writes the two interface vtables `0x803295D8`/`0x80329548`.
///
/// # Safety
/// The allocator, the base constructor and the NW4R sub-object constructors
/// must be initialised.
///
/// # Confidence
/// high - the size, the vtables and every offset are literal.
pub unsafe fn fn_807a3880() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x610) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80094E80.
        abi_call1!(0x8009_4E80, actor);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_C740));
        abi_call1!(0x8006_9020, actor + 0x524);
        platform::write_u32(actor + 0x540, 0);
        abi_call1!(0x8016_9CD0, actor + 0x544);
        abi_call1!(0x8016_8D10, actor + 0x584);
        platform::write_u32(actor + 0x584, crate::platform::rel(0x807E_3E98));
        platform::write_u32(actor + 0x5BC, 0);
        platform::write_u32(actor + 0x5C0, 0x8032_95D8);
        platform::write_u32(actor + 0x5C4, 0);
        platform::write_u32(actor + 0x5C8, 0);
        abi_call1!(0x8016_A5E0, actor + 0x5CC);
        platform::write_u32(actor + 0x5C0, 0x8032_9548);
        platform::write_u32(actor + 0x5E8, 0);
    }
    actor
}

/// Copies the egg actor transform into its model.
///
/// # Original
/// - Ghidra: `FUN_807a3c00` at `0x807A3C00` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3c00_FUN_807a3c00.c`
///
/// # Arguments
/// * `actor` - egg actor; position `+0xAC`, rotation `+0x100..+0x104`,
///   matrix `+0x7C`, scale `+0xDC`, model `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `0x80064AF0`, rebuilds `+0x7C`, composes the scale block through
/// `0x801C0C60`/`0x801C0540`, writes the three rotation angles and binds the
/// matrix to the model.
///
/// # Safety
/// `actor` must be live and the `+0x544` model initialised.
///
/// # Confidence
/// high - the rotation/position copies and all four matrix calls are explicit.
pub unsafe fn fn_807a3c00(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + 0x7C) as u32,
    );

    let mut scale = crate::platform::GuestLocal::new( [0u32; 13]);
    call_f32x3_u32(
        0x801C_0C60,
        platform::read_f32(actor + 0xDC),
        platform::read_f32(actor + 0xE0),
        platform::read_f32(actor + 0xE4),
        scale.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        actor + 0x7C,
        scale.as_mut_ptr() as u32,
        actor + 0x7C
    );

    let mut rot_y = crate::platform::GuestLocal::new( rotation[1]);
    abi_call2!(0x8016_EDD0, actor + 0x7C, (rot_y.as_mut_ptr() as *mut u16) as u32);
    let mut rot_x = crate::platform::GuestLocal::new( rotation[0]);
    abi_call2!(0x8016_ECB0, actor + 0x7C, (rot_x.as_mut_ptr() as *mut u16) as u32);
    let mut rot_z = crate::platform::GuestLocal::new( rotation[2]);
    abi_call2!(0x8016_EEF0, actor + 0x7C, (rot_z.as_mut_ptr() as *mut u16) as u32);

    abi_call2!(0x8016_A170, actor + 0x544, actor + 0x7C);
    abi_call2!(0x8016_A1A0, actor + 0x544, 0);
}

/// Decides whether the current player may enter the forest-object trigger.
///
/// # Original
/// - Ghidra: `FUN_80772180` at `0x80772180` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772180_FUN_80772180.c`
///
/// # Arguments
/// * `this` - manager; `+0x3388` is a mode/course word.
///
/// # Returns
/// `1` when the player passes every gate, `0` otherwise (unknown slot, a
/// rejected character kind, a course mismatch or both accessor probes failing).
///
/// # Side effects
/// Reads the player manager `0x80429F7C` (`+0x54` player id, `+0x44` a
/// per-player object) and calls the character/type predicates `0x800F9840`,
/// `0x800FD310`, `0x800FAE80` and `0x800FAF70`. No writes.
///
/// # Safety
/// Both the global manager and `this` must be live.
///
/// # Confidence
/// medium - every branch and call is literal; the callee roles are inferred
/// from their argument shapes.
pub unsafe fn fn_80772180(this: usize) -> u32 {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let player = platform::read_u32(manager + 0x54) & 0xFF;
    if player == 0xFF {
        return 0;
    }
    // unknown: 0x800F9840 maps a player id to a character/type kind.
    let kind = abi_call1!(0x800F_9840, player);
    if kind == 5 || kind == 7 || kind == 9 {
        return 0;
    }
    let mode = platform::read_u32(this + 0x3388);
    if abi_call2!(0x800F_D310, mode, player) != 0 {
        return 0;
    }
    if mode == 7 && player == 0x25 {
        return 0;
    }
    let player_object = platform::read_u32(manager + 0x44);
    let first = abi_call3!(0x800F_AE80, mode, player, player_object);
    if first == 0 && abi_call3!(0x800F_AF70, mode, player, player_object) == 0 {
        return 0;
    }
    1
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

/// Splits one wrap-around position into its three visible bands.
///
/// # Original
/// - Ghidra: `FUN_8064b910` at `0x8064b910` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b910_FUN_8064b910.c`
///
/// # Arguments
/// * `this` - water-bubble actor; `+0x3A0` is the visible span and `+0x3A4`
///   the gap before the wrap.
/// * `out_offset` - receives the distance inside the current band.
/// * `out_length` - receives the remaining length of the current band.
///
/// # Returns
/// `0` before the span, `2` after the span/gap and `1` inside the gap;
/// [`fn_8064baa0`] supplies the wrapped position.
///
/// # Side effects
/// Writes the two out-parameters.
///
/// # Safety
/// Both out-pointers must be writable `u32` cells and `+0x3A0/+0x3A4` readable.
///
/// # Confidence
/// medium - every comparison and store is literal, but the third arm repeats
/// the `value < span` test that the second arm already excluded, so the export
/// keeps a dead half-condition that is preserved verbatim here.
pub unsafe fn fn_8064b910(this: usize, out_offset: usize, out_length: usize) -> u32 {
    let value = fn_8064baa0(this);
    let span = platform::read_u32(this + 0x3A0);
    if value < span {
        platform::write_u32(out_offset, value);
        platform::write_i32(out_length, (span as i32) - (value as i32));
        0
    } else if value < span || span + 10 <= value {
        platform::write_u32(out_offset, value - (span + 10));
        platform::write_i32(
            out_length,
            (span + platform::read_u32(this + 0x3A4) + 10) as i32 - (value as i32),
        );
        2
    } else {
        platform::write_u32(out_offset, value - span);
        platform::write_i32(out_length, (span + 10) as i32 - (value as i32));
        1
    }
}

/// Wraps the `+0x394` timer around the visible span plus a ten-unit gap.
///
/// # Original
/// - Ghidra: `FUN_8064baa0` at `0x8064baa0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064baa0_FUN_8064baa0.c`
///
/// # Arguments
/// * `this` - water-bubble actor.
///
/// # Returns
/// `+0x394` modulo `+0x3A0 + +0x3A4 + 10`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x394..0x3A8` must be readable.
///
/// # Confidence
/// high - the modulus and the two added spans are literal; the divisor is at
/// least `10`, so the division cannot trap.
pub unsafe fn fn_8064baa0(this: usize) -> u32 {
    let divisor = platform::read_u32(this + 0x3A0)
        .wrapping_add(platform::read_u32(this + 0x3A4))
        .wrapping_add(10);
    let value = platform::read_u32(this + 0x394);
    // `divwu` by a zero divisor gives 0 (no trap).
    value.wrapping_sub(value.checked_div(divisor).unwrap_or(0).wrapping_mul(divisor))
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
// Wave 64: the multi-player marker actor and the `W7_shiroboss_bg` object
// ---------------------------------------------------------------------------
//
// Two adjacent actor classes live in this window:
//
// * `0x80740160..0x80742800` is a marker/effect actor that keeps its four
//   per-player slot records at `+0x394` (16-byte stride: index, active byte,
//   two floats), a list of 0x20-byte effect records at `+0x480` and `+0x514`,
//   the sorted pointer array at `+0x680` and the second pointer array at
//   `+0x714`. The 0x20-byte record format is used by both record arrays and is
//   written by `0x80740E20`: eight halfwords, one word, two floats, an active
//   byte, a slot index and two pad bytes.
// * `0x80742980..0x80743260` is the `0xAA0`-byte course object that loads
//   `g3d/W7_shiroboss_bg_U.brres`. It reuses the base-class fingerprint already
//   documented for [`fn_806f52b0`] (`+0x524` accessor, `+0x544` model) but adds
//   a four-element `0x5C`-stride controller array at `+0x584` and a
//   four-element `0xE4`-stride array at `+0x6F4`.
//
// All addresses are analysis addresses under synthetic base 0x80600000.

/// Fills the four `+0x430` halfword slots from the active effect records.
///
/// Each 0x20-byte record at `+0x480..+0x680` whose `+0x1C` active byte is set
/// and whose `+0x1D` slot index is 0..3 contributes its leading halfword to
/// `+0x430 + slot * 2`.
///
/// # Original
/// - Ghidra: `FUN_80740160` at `0x80740160` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740160_FUN_80740160.c`
///
/// # Arguments
/// - `actor`: marker actor; slot words `+0x430`, records `+0x480..+0x680`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears four halfwords and then writes up to four of them.
///
/// # Safety
/// `actor` must be live; the record array must hold `0x680 - 0x480` bytes.
///
/// # Confidence
/// high - the four clears, the 0x20 stride, the two guards and the indexed
/// store are literal.
pub unsafe fn fn_80740160(actor: usize) {
    for slot in 0..4 {
        platform::write_u16(actor + 0x430 + slot * 2, 0);
    }
    let mut record = actor + 0x480;
    while record < actor + 0x680 {
        // observed: Ghidra reads both bytes as signed `char`.
        let slot = platform::read_u8(record + 0x1D) as i8;
        if platform::read_u8(record + 0x1C) != 0 && slot >= 0 && (slot as usize) < 4 {
            platform::write_u16(
                actor + slot as usize * 2 + 0x430,
                platform::read_u16(record),
            );
        }
        record += 0x20;
    }
}

/// Rebuilds the sorted record pointer array and the interpolated halfwords.
///
/// Calls the five reset helpers (the first takes no argument), collects the
/// active records into `+0x680`, recurses the collect count into `+0x7ED`,
/// sorts and smooths the collected records and finally re-fills the `+0x430`
/// slots.
///
/// # Original
/// - Ghidra: `FUN_807401C0` at `0x807401C0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807401c0_FUN_807401c0.c`
///
/// # Arguments
/// - `actor`: marker actor rebuilt in place.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls five helpers, then [`fn_80740250`], [`fn_80740290`],
/// [`fn_807402f0`] and [`fn_80740160`]; writes `+0x7ED`.
///
/// # Safety
/// `actor` and its record arrays must be live.
///
/// # Confidence
/// high - the call order and the count hand-off are literal; only the
/// argument-less `0x8073FB40` helper keeps an `// unknown:` note.
pub unsafe fn fn_807401c0(actor: usize) {
    // r3 = actor (0x807401D8).
    platform::call1(crate::platform::rel(0x8073_FB40), actor as u32);
    abi_call1!(crate::platform::rel(0x8073_FB90), actor);
    abi_call1!(crate::platform::rel(0x8073_FCC0), actor);
    abi_call1!(crate::platform::rel(0x8073_FCE0), actor);
    abi_call1!(crate::platform::rel(0x8073_FDD0), actor);
    let count = fn_80740250(actor, actor + 0x680);
    platform::write_u8(actor + 0x7ED, count as u8);
    fn_80740290(actor + 0x680, count);
    fn_807402f0(actor + 0x680, count);
    crate::platform::in_frame(crate::platform::rel(0x8073_FF60u32), || fn_8073ff60(actor));
    fn_80740160(actor);
}

/// Collects the active `+0x480` records into a pointer array.
///
/// # Original
/// - Ghidra: `FUN_80740250` at `0x80740250` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740250_FUN_80740250.c`
///
/// # Arguments
/// - `actor`: marker actor; records `+0x480..+0x680`.
/// - `out`: 16-word array that receives the record addresses.
///
/// # Returns
/// The number of collected records.
///
/// # Side effects
/// Writes up to 16 words at `out`.
///
/// # Safety
/// `out` must have room for one word per record (16).
///
/// # Confidence
/// high - the guard, the store and the 0x20 stride are literal.
pub unsafe fn fn_80740250(actor: usize, out: usize) -> usize {
    let mut count = 0usize;
    let mut record = actor + 0x480;
    while record < actor + 0x680 {
        if platform::read_u8(record + 0x1C) != 0 {
            platform::write_u32(out + count * 4, record as u32);
            count += 1;
        }
        record += 0x20;
    }
    count
}

/// Sorts the collected records by the float at `+0x14` (bubble sort).
///
/// # Original
/// - Ghidra: `FUN_80740290` at `0x80740290` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740290_FUN_80740290.c`
///
/// # Arguments
/// - `array`: pointer array filled by [`fn_80740250`].
/// - `count`: number of valid entries (0 or 1 returns immediately).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Swaps neighbouring entries; `count - 1` passes over the array.
///
/// # Safety
/// Every pointer in `array[0..count]` must reference a live record.
///
/// # Confidence
/// high - the two nested do-while loops, the float compare at `+0x14` and the
/// swap are literal.
pub unsafe fn fn_80740290(array: usize, count: usize) {
    if count < 2 {
        return;
    }
    let mut remaining = count - 1;
    let mut pass = 1usize;
    // observed: the C walks a descending pointer from `array + count * 4`.
    let mut cursor = array + count * 4;
    loop {
        let mut walk = count;
        loop {
            walk -= 1;
            let right = platform::read_u32(cursor - 4) as usize;
            let left = platform::read_u32(cursor - 8) as usize;
            if platform::read_f32(right + 0x14) < platform::read_f32(left + 0x14) {
                platform::write_u32(cursor - 8, right as u32);
                platform::write_u32(cursor - 4, left as u32);
            }
            cursor -= 4;
            if pass >= walk {
                break;
            }
        }
        pass += 1;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
}

/// Smooths the `+0x02` halfword of consecutive records by their neighbour gap.
///
/// For each collected record the difference of its `+0x02` halfword with the
/// previous and the next record's halfword is scaled down by `1/0x1000` and
/// added to the record's leading halfword.
///
/// # Original
/// - Ghidra: `FUN_807402F0` at `0x807402F0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807402f0_FUN_807402f0.c`
///
/// # Arguments
/// - `array`: pointer array filled by [`fn_80740250`].
/// - `count`: number of valid entries.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-writes the leading halfword of every record.
///
/// # Safety
/// Every pointer in `array[0..count]` must reference a live 0x20-byte record.
///
/// # Confidence
/// high - both neighbour deltas, the `>> 12` and the wrapping halfword store
/// are literal.
pub unsafe fn fn_807402f0(array: usize, count: usize) {
    for index in 0..count {
        let record = platform::read_u32(array + index * 4) as usize;
        let value = platform::read_u16(record + 2) as i16 as i32;
        let mut before = 0i32;
        let mut after = 0i32;
        if index != 0 {
            let previous = platform::read_u32(array + (index - 1) * 4) as usize;
            before =
                ((platform::read_u16(previous + 2) as i16 as i32 - value) as i16 as i32) >> 12;
        }
        if index + 1 < count {
            let next = platform::read_u32(array + (index + 1) * 4) as usize;
            after = ((platform::read_u16(next + 2) as i16 as i32 - value) as i16 as i32) >> 12;
        }
        let current = platform::read_u16(record) as i32;
        platform::write_u16(record, (current + before + after) as u16);
    }
}

/// Advances the `+0x43C` stepper, clamps it and calls the speed integrator.
///
/// # Original
/// - Ghidra: `FUN_807405A0` at `0x807405A0` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807405a0_FUN_807405a0.c`
///
/// # Arguments
/// - `actor`: marker actor; stepper `+0x43C`, previous sign `+0x43E`,
///   direction word `+0x442`, rate limits `+0x440`/`+0x444`, clamp `+0x44A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x200` to `+0x440` and `+0x444`, writes the direction word, lets
/// `0x800DF890` rewrite `+0x43C`/`+0x43E`, clamps `+0x43C` and calls
/// `0x80740370`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the stores, the guards and the clamp are literal; `0x800DF890` is
/// the seven-halfword stepper recorded in
/// `work/ghidra/main-gb/export/800df890_FUN_800df890.c`, and the callee
/// `0x80740370` is *not* reconstructed this pass (see the coverage doc), so it
/// stays an address-only call.
pub unsafe fn fn_807405a0(actor: usize) {
    let previous = platform::read_u16(actor + 0x43E) as i16;
    platform::write_u16(actor + 0x440, 0x200);
    platform::write_u16(actor + 0x444, 0x200);
    let direction = platform::read_u16(actor + 0x43C) as i16;
    let flag = if previous < 0 {
        (direction < 0) as u16
    } else {
        (direction > 0) as u16
    };
    platform::write_u16(actor + 0x442, flag);

    // observed: the stepper returns int, the C truncates it to `short`.
    let returned = abi_call1!(0x800D_F890, actor + 0x43C) as u16 as i16;
    let current = platform::read_u16(actor + 0x43C) as i16;
    let bound = platform::read_u16(actor + 0x44A) as i16;
    if previous < 1 {
        if returned > -1 && (current as i32) < bound as i32 {
            platform::write_u16(actor + 0x43C, bound as u16);
        }
    } else if returned < 1 && -(bound as i32) < current as i32 {
        platform::write_u16(actor + 0x43C, (-(bound as i32) as i16) as u16);
    }

    // unknown: 0x80740370 integrates the stepper into the two speed vectors;
    // its export is dominated by paired-single scaffolding (see the coverage
    // doc), so only the call is reproduced here.
    abi_call1!(crate::platform::rel(0x8074_0370), actor);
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

/// Destroys a screen object that owns a large inline array at `+0x48`.
///
/// Runs the `0x802DCA98` array destructor over `0x1130` records of `0x0C`
/// bytes with the shared element destructor `0x80601CD0`, then runs the
/// `0x8016A030` object teardown and optionally frees the storage. The owning
/// class is not identified: no static caller or descriptor survives in the
/// exports.
///
/// # Original
/// - Ghidra: `FUN_80646CD0` at `0x80646CD0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80646cd0_FUN_80646cd0.c`
///
/// # Arguments
/// * `this` - screen storage; may be null.
/// * `free` - when positive the storage is released through `0x802B9280`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys `0x1130` records at `+0x48`, runs the object teardown and frees.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - the array shape, both calls and the free gate are literal; only the
/// class name is unknown.
pub unsafe fn fn_80646cd0(this: usize, free: i32) -> usize {
    if this != 0 {
        // unknown: 0x802DCA98 is the inline-array destructor; 0x80601CD0 is the
        // 0x0C-byte element destructor, also used at 0x806B6DE0 / 0x8070F270.
        abi_call4!(0x802D_CA98, this + 0x48, crate::platform::rel(0x8060_1CD0u32), 0x0C, 0x1130);
        abi_call2!(0x8016_A030, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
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

/// Builds the elevator matrix and snaps the model at `+0x40C` to it.
///
/// # Original
/// - Ghidra: `FUN_80668720` at `0x80668720` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668720_FUN_80668720.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_kaiten` actor.
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Builds the matrix at `+0x7C` from `+0xAC..+0xB4`, applies the `z` angle from
/// `+0x104`, copies the matrix into `+0x40C`, applies the animation pose
/// `+0xDC`, dispatches the model virtual at `+0x14` and refreshes the model.
///
/// # Safety
/// The model holder at `+0x40C` must be initialised.
///
/// # Confidence
/// medium - every call and offset is literal; the model virtual slot `+0x14`
/// is `// inferred:` from the sibling loaders.
pub unsafe fn fn_80668720(actor: usize) -> u32 {
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
        (actor + 0x7C) as u32,
    );

    let mut angle_z = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x104)]);
    abi_call2!(0x8016_EEF0, actor + 0x7C, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + 0x40C, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x40C, actor + 0xDC);
    vmethod0(actor + 0x40C, 0x14);
    1
}

/// Selects the elevator variant and binds its pane and animated objects.
///
/// # Original
/// - Ghidra: `FUN_806687a0` at `0x806687A0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806687a0_FUN_806687a0.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_kaiten` actor; variant bits `(flags +0x04 >> 8) & 7`.
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Writes the three shared constants to `+0x318`/`+0x31C`/`+0x320`/`+0x324`,
/// loads the variant pane through [`fn_80668670`] and builds the six
/// `0xE4`-stride objects at `+0x418` through `0x80062600`.
///
/// # Safety
/// The actor must be live and the three tables at `0x807C8D40`/`44`/`48`
/// readable.
///
/// # Confidence
/// medium - the table indexing, stores and both calls are literal; the meaning
/// of each 12-byte table row is `// inferred:` from the `lift_zen_kaitenA` name
/// consumed by [`fn_80668670`].
pub unsafe fn fn_806687a0(actor: usize) -> u32 {
    let shared_b = platform::read_u32(crate::platform::rel(0x807C_8D80));
    let shared_a = platform::read_u32(crate::platform::rel(0x807C_8D7C));

    platform::write_u32(actor + 0x320, shared_a);
    let mut variant = (platform::read_u32(actor + 4) >> 8) & 7;
    platform::write_u32(actor + 0x324, shared_a);
    platform::write_u32(actor + 0x318, shared_b);
    platform::write_u32(actor + 0x31C, shared_b);
    if variant > 4 {
        variant = 0;
    }

    // observed: three parallel tables with a 12-byte stride; +0x00 is the pane
    // name, +0x04 the object table and +0x08 the object count.
    let variant_offset = variant as usize * 12;
    let pane = platform::read_u32(crate::platform::rel(0x807C_8D40) + variant_offset);
    crate::platform::in_frame(crate::platform::rel(0x8066_8670u32), || fn_80668670(actor, pane));

    let count = platform::read_u8(crate::platform::rel(0x807C_8D48) + variant_offset) as usize;
    let table = platform::read_u32(crate::platform::rel(0x807C_8D44) + variant_offset);
    // unknown: 0x80062600 builds `count` animated objects of 0xE4 bytes each.
    abi_call4!(
        0x8006_2600,
        actor,
        actor + 0x418,
        actor + count * 0xE4 + 0x418,
        table
    );
    1
}

/// Destroys the `lift_zen_kaiten` elevator and its six model objects.
///
/// # Original
/// - Ghidra: `FUN_80668840` at `0x80668840` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668840_FUN_80668840.c`
///
/// # Arguments
/// * `actor` - actor to tear down, or zero.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `actor` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Runs the array destructor `0x802DCA98` over the six `0xE4`-byte objects at
/// `+0x418`, releases `+0x40C` and `+0x3EC`, calls the base destructor
/// `0x800671B0` and optionally frees with `0x80162920`.
///
/// # Safety
/// `actor` must be null or a live `0x3D8`-byte object.
///
/// # Confidence
/// high - the guards, the four releases and the free are explicit.
pub unsafe fn fn_80668840(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call4!(0x802D_CA98, actor + 0x418, 0x8007_F810, 0xE4, 6);
        abi_call2!(0x8016_A340, actor + 0x40C, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + 0x3EC, 0xFFFF_FFFF);
        // observed: the C re-tests `param_1 != 0` before the base destructor.
        if actor != 0 {
            abi_call2!(0x8006_71B0, actor, 0);
        }
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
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

/// Puts the actor back into its initial clip and volume state.
///
/// # Original
/// - Ghidra: `FUN_80677970` at `0x80677970` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677970_FUN_80677970.c`
///
/// # Arguments
/// * `actor` - owner; animated block at `+0x148`, model at `+0x3B0`.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Writes the `1.0` at `0x807C92F4` into `+0xDC..+0xE4`, the `0.0`/`24.0`/
/// `32.0`/`48.0` words at `0x807C9378..0x807C9384` into `+0x318..+0x324` and
/// `+0xD0..+0xD8`, binds the track block `0x807C9350` with `0x8008C3E0`,
/// starts it with `0x8008C330`, and reloads the model through
/// [`fn_80677870`].
///
/// # Safety
/// `actor` must be live and the model layout at `+0x394` must exist.
///
/// # Confidence
/// medium - every store and both calls are literal; the two `0x8008Cxxx`
/// helpers are `// inferred:` to be the track binder and its start because they
/// always appear as a pair around `+0x148`.
pub unsafe fn fn_80677970(actor: usize) -> u32 {
    // observed: the four constants decode to 0.0, 24.0, 32.0 and 48.0.
    platform::write_f32(actor + 0xDC, 1.0);
    platform::write_f32(actor + 0xE0, 1.0);
    platform::write_f32(actor + 0xE4, 1.0);
    platform::write_f32(actor + 0x320, 0.0);
    platform::write_f32(actor + 0x324, 24.0);
    platform::write_f32(actor + 0x318, 32.0);
    platform::write_f32(actor + 0x31C, 48.0);
    platform::write_f32(actor + 0xD0, 0.0);
    platform::write_f32(actor + 0xD4, 24.0);
    platform::write_f32(actor + 0xD8, 0.0);

    abi_call3!(0x8008_C3E0, actor + 0x148, actor, crate::platform::rel(0x807C_9350u32));
    abi_call1!(0x8008_C330, actor + 0x148);
    crate::platform::in_frame(crate::platform::rel(0x8067_7870u32), || fn_80677870(actor));
    1
}

/// Fires the open-door burst once the actor has settled.
///
/// Runs only when `0x80064F50(actor, 0)` reports idle and the byte at `+0x3F4`
/// is set: the position is converted, sound `0x295` plays, `Wm_en_obakedoor`
/// spawns on a second converted vector, and the same vector is handed to
/// `0x80066630` before `0x80064D10(actor, 1)` closes the state.
///
/// # Original
/// - Ghidra: `FUN_80677a00` at `0x80677A00` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677a00_FUN_80677a00.c`
///
/// # Arguments
/// * `actor` - owner; gate byte `+0x3F4`, position `+0xAC`.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// One sound, one `Wm_en_obakedoor` spawn, one `0x80066630` emitter and the
/// `0x80064D10(actor, 1)` flag write, all gated by the two preconditions.
///
/// # Safety
/// `actor` must be live; the effect and sound managers must be initialised.
///
/// # Confidence
/// medium - every call, string and gate is literal; the roles of the two
/// vector builders are `// inferred:` from their argument shapes.
pub unsafe fn fn_80677a00(actor: usize) -> u32 {
    let state = abi_call2!(0x8006_4F50, actor, 0);
    if state == 0 && platform::read_u8(actor + 0x3F4) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            (actor + 0xAC) as u32
        );
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x295,
            position.as_mut_ptr() as u32,
            0
        );

        let mut effect_position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(
            0x8006_CED0,
            effect_position.as_mut_ptr() as u32,
            actor as u32
        );
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807E_B520u32),
            0,
            effect_position.as_mut_ptr() as u32,
            0,
            0
        );

        let mut sound_position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(
            0x8006_CED0,
            sound_position.as_mut_ptr() as u32,
            actor as u32
        );
        abi_call5!(
            0x8006_6630,
            platform::read_u32(0x8042_9D40),
            sound_position.as_mut_ptr() as u32,
            0,
            1,
            0
        );
        abi_call2!(0x8006_4D10, actor, 1);
    }
    1
}

/// Loads `g3d/lift_zen_kaiten_kanaami.brres` and binds its `lift_zen_kaiten_kanaami`
/// resource.
///
/// # Original
/// - Ghidra: `FUN_806e48d0` at `0x806E48D0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e48d0_FUN_806e48d0.c`
///
/// # Arguments
/// * `this` - actor that owns the loader block at `+0x3EC` and the model at
///   `+0x408`/`+0x40C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the loader guard at `+0x3EC`, stores the archive at `+0x408`, binds the
/// resource, builds the `0x20`-flag model object at `+0x40C`, calls
/// `0x80064BF0` on it and closes the guard.
///
/// # Safety
/// The resource manager at `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both strings (`0x807FD0C0`, `0x807FD09C`) and every call are literal.
pub unsafe fn fn_806e48d0(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x3EC,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let archive = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_D0C0u32),
        crate::platform::rel(0x807F_D09Cu32)
    );
    platform::write_u32(this + 0x408, archive);
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = abi_call2!(0x8023_9E30, this + 0x408, crate::platform::rel(0x807F_D0C0u32));
    abi_call6!(
        0x8016_A3A0,
        this + 0x40C,
        binding.as_ptr() as u32,
        this + 0x3EC,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, this + 0x40C);
    abi_call1!(0x8006_90E0, this + 0x3EC);
}

/// Sets the `lift_zen_kaiten_kanaami` placement constants and builds its single
/// animated part.
///
/// # Original
/// - Ghidra: `FUN_806e4a00` at `0x806E4A00` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4a00_FUN_806e4a00.c`
///
/// # Arguments
/// * `this` - live actor of the same family as [`fn_806e4670`].
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Writes `+0x318`/`+0x31C`/`+0x320`/`+0x324`, loads the model through
/// [`fn_806e48d0`], and fills `+0x418..+0x4FC` with one `0xE4`-byte part.
///
/// # Safety
/// `this` must be live and its `+0x418` array writable.
///
/// # Confidence
/// medium - the stores and the array bounds are literal; Ghidra prints the model
/// loader without arguments, so passing `this` is `// inferred:` from the sibling
/// body [`fn_806e4670`].
pub unsafe fn fn_806e4a00(this: usize) -> u32 {
    let shared_318 = platform::read_u32(crate::platform::rel(0x807C_BC8C));
    let shared_320 = platform::read_u32(crate::platform::rel(0x807C_BC88));
    platform::write_u32(this + 0x320, shared_320);
    platform::write_u32(this + 0x324, shared_320);
    platform::write_u32(this + 0x318, shared_318);
    platform::write_u32(this + 0x31C, shared_318);
    // inferred: the loader body [`fn_806e48d0`] reads `this + 0x3EC`.
    abi_call1!(crate::platform::rel(0x806E_48D0), this);
    // observed: the range +0x418..+0x4FC is exactly one 0xE4-byte part.
    abi_call4!(0x8006_2600, this, this + 0x418, this + 0x4FC, crate::platform::rel(0x8082_E1B0u32));
    1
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

/// Runs one update tick of the child spawner and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807482c0` at `0x807482C0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807482c0_FUN_807482c0.c`
///
/// # Arguments
/// * `actor` - the owning object, forwarded to `0x807481B0`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Calls `0x807481B0(actor, 1)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the call, its literal second argument and the constant result are
/// explicit; the callee `0x807481B0` is left untranslated because its export
/// prints the receiver through a register-save fragment.
pub unsafe fn fn_807482c0(actor: usize) -> u32 {
    // unknown: 0x807481B0 walks the +0x3A0 pointer and spawns type 0x1C7;
    // see the coverage doc for why it has no body.
    abi_call2!(crate::platform::rel(0x8074_81B0), actor, 1);
    1
}

/// Routes the frame update to the per-player handler or to the release path.
///
/// When `0x807486E0` finds a player with the same character byte the two-slot
/// handler [`fn_80748510`] runs; otherwise the actor is released through
/// `0x80064D10(actor, 0)`.
///
/// # Original
/// - Ghidra: `FUN_807484c0` at `0x807484C0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807484c0_FUN_807484c0.c`
///
/// # Arguments
/// * `actor` - the owning object; character byte at `+0x349`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x807486E0`, then either `0x80064D10` or [`fn_80748510`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the branch and the literal `0` argument are explicit; the export
/// drops the argument of `0x807486E0`, which is restored as `actor` because
/// that callee compares `+0x349` of its argument with the same field.
pub unsafe fn fn_807484c0(actor: usize) {
    let player = abi_call1!(crate::platform::rel(0x8074_86E0), actor) as usize;
    if player == 0 {
        abi_call2!(0x8006_4D10, actor, 0);
    } else {
        crate::platform::in_frame(crate::platform::rel(0x8074_8510u32), || fn_80748510(actor, player));
    }
}

/// Starts or retires the child when the matched player enters or leaves.
///
/// `0x807485D0` tests the matched player against the rectangle at `+0x394`.
/// While the player is outside, a live child handle at `+0x398` is retired by
/// `0x80162D00` (its `+0x438` halfword set to `1`); while the player is inside
/// and no child exists, the `0xE0` spawn [`fn_80748750`] runs after the
/// countdown at `+0x39C` reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80748510` at `0x80748510` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80748510_FUN_80748510.c`
///
/// # Arguments
/// * `actor` - the owning object; rectangle `+0x394`, child `+0x398`,
///   countdown `+0x39C`, reload value `+0x39E`.
/// * `player` - the player returned by [`fn_807486e0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn type `0xE0`, clear `+0x398`, or set the child's `+0x438` flag.
///
/// # Safety
/// `actor` and `player` must be live; the child handle must be null or valid.
///
/// # Confidence
/// medium - every guard and store is literal; `0x807485D0`'s two arguments
/// are dropped by the export and are restored from that body, which reads the
/// rectangle owner and the player position (`// inferred:`).
pub unsafe fn fn_80748510(actor: usize, player: usize) {
    let inside = abi_call2!(crate::platform::rel(0x8074_85D0), actor, player);
    let child = platform::read_u32(actor + 0x398) as usize;

    if inside == 0 {
        if child != 0 {
            let live = abi_call1!(0x8016_2D00, child) as usize;
            if live == 0 {
                platform::write_u32(actor + 0x398, 0);
                platform::write_u16(actor + 0x39C, platform::read_u16(actor + 0x39E));
            } else {
                platform::write_u16(live + 0x438, 1);
            }
        }
    } else if child == 0 {
        // observed 0x80748544: `bc 4,1` branches to the spawn when NOT `r3 > 0`,
        // i.e. spawn while the count is <= 0.
        if (platform::read_u16(actor + 0x39C) as i16) < 1 {
            let spawned = crate::platform::in_frame(crate::platform::rel(0x8074_8750u32), || fn_80748750(actor));
            platform::write_u32(actor + 0x398, spawned);
        } else {
            platform::write_u16(actor + 0x39C, platform::read_u16(actor + 0x39C).wrapping_sub(1));
        }
    } else {
        let live = abi_call1!(0x8016_2D00, child) as usize;
        if live == 0 {
            platform::write_u32(actor + 0x398, 0);
            platform::write_u16(actor + 0x39C, platform::read_u16(actor + 0x39E));
        }
    }
}

/// Finds the live player whose character byte equals the actor's.
///
/// # Original
/// - Ghidra: `FUN_807486e0` at `0x807486E0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807486e0_FUN_807486e0.c`
///
/// # Arguments
/// * `actor` - the owning object; character byte at `+0x349`.
///
/// # Returns
/// The matching player pointer, or `0` when no index `0..3` matches.
///
/// # Side effects
/// None; `0x8005F900` is a pure player lookup.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the loop bound, the signed-byte compare and both exits are literal.
pub unsafe fn fn_807486e0(actor: usize) -> u32 {
    let character = platform::read_u8(actor + 0x349) as i8;
    let mut index = 0u32;
    loop {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 && platform::read_u8(player + 0x349) as i8 == character {
            return player as u32;
        }

        index += 1;
        if index > 3 {
            return 0;
        }
    }
}

/// Spawns the `0xE0` child to one side of the camera.
///
/// The side is picked from the sign table `0x8042C1A0` with the index
/// `camera_y <= scene_y - camera_y` inverted; the horizontal offset is the
/// table byte multiplied by the camera spread at `0x807CE4AC`. The spawn
/// record's first word is returned.
///
/// # Original
/// - Ghidra: `FUN_80748750` at `0x80748750` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80748750_FUN_80748750.c`
///
/// # Arguments
/// * `actor` - the owning object; its `+0xB0` height becomes the spawn `y`.
///
/// # Returns
/// The first word of the spawn record, or `0` when `0x80064680` fails.
///
/// # Side effects
/// Creates one `0xE0` actor through `0x80064680`.
///
/// # Safety
/// The scene tables `0x80429E00` and the sign table `0x8042C1A0` must be
/// initialised.
///
/// # Confidence
/// medium - every constant, the table index and the spawn call are literal;
/// the `CONCAT44(0x43300000, byte ^ 0x80000000)` block is the compiler's
/// signed-byte-to-double construction, so it is written as the equivalent
/// bit pattern, and the spawn record's role is inferred from its use.
pub unsafe fn fn_80748750(actor: usize) -> u32 {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let relative = platform::read_f32(scene + 0x38)
        - platform::read_f32(platform::read_u32(0x8042_9DD0) as usize + 0x8FEA8);
    // observed: `countLeadingZeros(a <= b) >> 5` is the negated comparison.
    let side = if platform::read_f32(crate::platform::rel(0x807C_E4A0)) <= relative {
        0
    } else {
        1
    };
    let spread = platform::read_f32(crate::platform::rel(0x807C_E4A8)) * platform::read_f32(scene + 0x40);
    let facing = platform::read_u8(0x8042_C1A0 + side) as i8 as i32;
    // observed: `(double)CONCAT44(0x43300000, facing ^ 0x80000000)` minus the
    // double at 0x807CE4B8 is the signed-byte-to-double construction.
    let converted = f64::from_bits(
        0x4330_0000_0000_0000 | (facing as u32 ^ 0x8000_0000) as u64,
    ) - read_f64(crate::platform::rel(0x807C_E4B8));

    // `addi r6,r1,8`: 0x80064680 keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        platform::read_f32(scene + 0x38)
            + spread
            + converted as f32 * (platform::read_f32(crate::platform::rel(0x807C_E4AC)) + spread),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(crate::platform::rel(0x807C_E4B0)),
    ]);
    let spawned = abi_call6!(
        0x8006_4680,
        0xE0,
        actor,
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    ) as usize;
    if spawned == 0 {
        0
    } else {
        platform::read_u32(spawned)
    }
}

/// Destroys the child spawner and optionally releases its storage.
///
/// The base destructor is `0x800642B0` (unlike the state twins, which use
/// `0x8015F800`); the storage is freed through `0x80162920` when `free` is
/// positive.
///
/// # Original
/// - Ghidra: `FUN_80748840` at `0x80748840` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80748840_FUN_80748840.c`
///
/// # Arguments
/// * `state` - object pointer; may be null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x800642B0(state, 0)` and, when `free > 0`, `0x80162920(state)`.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard, both calls and the sign test are literal.
pub unsafe fn fn_80748840(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8006_42B0, state, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, state);
        }
    }
    state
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

/// Releases one object and optionally returns it to the heap.
///
/// # Original
/// - Ghidra: `FUN_8073F7D0` at `0x8073F7D0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f7d0_FUN_8073f7d0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls `0x802B9280` when both guards pass.
///
/// # Safety
/// `object` must be null or live.
///
/// # Confidence
/// high - the guards and the release are literal.
pub unsafe fn fn_8073f7d0(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        // observed: the export drops the argument; the object is in r3.
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Loads `g3d/tarzantsuta.brres` into the actor's single model holder.
///
/// # Original
/// - Ghidra: `FUN_8073F8E0` at `0x8073F8E0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f8e0_FUN_8073f8e0.c`
///
/// # Arguments
/// * `actor` - object; accessor `+0x39C`, resource `+0x3B8`, model `+0x3BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the accessor, loads the BRRES through `0x800DF180`, binds the
/// `tarzantsuta` pane at priority `0x20`, finalises through `0x80064BF0` and
/// closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane strings, the priority and every call are explicit; the
/// shape is identical to the translated [`fn_80731550`].
pub unsafe fn fn_8073f8e0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x39C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_FACCu32), // observed: "tarzantsuta"
        crate::platform::rel(0x8080_FAB4u32)  // observed: "g3d/tarzantsuta.brres"
    );
    platform::write_u32(actor + 0x3B8, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3B8, crate::platform::rel(0x8080_FACCu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3BC,
        model_binding.as_mut_ptr() as u32,
        actor + 0x39C,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3BC);
    abi_call1!(0x8006_90E0, actor + 0x39C);
}

/// Clears both lane bytes of the four lane records.
///
/// # Original
/// - Ghidra: `FUN_8073F990` at `0x8073F990` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f990_FUN_8073f990.c`
///
/// # Arguments
/// * `lanes` - the `0x30`-byte lane array (`0xC` stride, four records).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0xFF` to `+0x0A` and `+0x0B` of each record.
///
/// # Safety
/// `lanes..lanes+0x30` must be writable.
///
/// # Confidence
/// high - the `0xC` stride and both `0xFF` stores are literal.
pub unsafe fn fn_8073f990(lanes: usize) {
    let mut record = lanes;
    while record < lanes + 0x30 {
        platform::write_u8(record + 0x0A, 0xFF);
        platform::write_u8(record + 0x0B, 0xFF);
        record += 0xC;
    }
}

/// Shifts the lane id of each lane record one byte forward.
///
/// # Original
/// - Ghidra: `FUN_8073F9B0` at `0x8073F9B0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f9b0_FUN_8073f9b0.c`
///
/// # Arguments
/// * `lanes` - the `0x30`-byte lane array (`0xC` stride, four records).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Moves `+0x0A` into `+0x0B` and writes `0xFF` into `+0x0A` for each record.
///
/// # Safety
/// `lanes..lanes+0x30` must be writable.
///
/// # Confidence
/// high - the load, the two stores and the stride are literal.
pub unsafe fn fn_8073f9b0(lanes: usize) {
    let end = lanes + 0x30;
    let mut record = lanes;
    while record < end {
        let previous = platform::read_u8(record + 0x0A);
        platform::write_u8(record + 0x0A, 0xFF);
        platform::write_u8(record + 0x0B, previous);
        record += 0xC;
    }
}

/// Fills the lane records from the board actor's player list.
///
/// # Original
/// - Ghidra: `FUN_8073F9E0` at `0x8073F9E0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f9e0_FUN_8073f9e0.c`
///
/// # Arguments
/// * `board` - the board actor; list head `+0x40C`.
/// * `lanes` - the `0x30`-byte lane array filled in place.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Shifts the old lane ids through [`fn_8073f9b0`], then walks the `+0x40C`
/// singly linked list: every live node whose actor reports state `1` at
/// `+0x38C` gets its character id from the actor's vtable slot `+0x6C` and
/// fills `x` (`node + 0x1C`), `y` (`node + 0x24`) and the id from `0x800D2270`.
///
/// # Safety
/// `board` and `lanes` must be live; every list node and actor must be valid.
///
/// # Confidence
/// medium - the list walk, the four stores and the id call are literal; the
/// `+0x38C` state byte meaning and the vtable slot role are inferred.
pub unsafe fn fn_8073f9e0(board: usize, lanes: usize) {
    fn_8073f9b0(lanes);
    let mut node = platform::read_u32(board + 0x40C) as usize;
    while node != 0 {
        let actor = platform::read_u32(node + 4) as usize;
        if actor != 0 && platform::read_u8(actor + 0x38C) == 1 {
            // observed: the export drops the receiver; r3 still holds the actor.
            let function = ptr_at(ptr_at(actor + 0x60) + 0x6C);
            let descriptor = abi_call1!(function, actor) as usize;
            let lane = platform::read_u8(descriptor) as i8;
            if (lane as u32) < 4 {
                let record = lanes + lane as usize * 0xC;
                platform::write_u8(record + 0x0A, lane as u8);
                platform::write_u32(record, platform::read_u32(node + 0x1C));
                platform::write_u32(record + 4, platform::read_u32(node + 0x24));
                let id = abi_call1!(0x800D_2270, node);
                platform::write_u16(record + 8, id as u16);
            }
        }
        node = platform::read_u32(node + 8) as usize;
    }
}

/// Resets the sixteen tile records of the board.
///
/// # Original
/// - Ghidra: `FUN_8073FAA0` at `0x8073FAA0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073faa0_FUN_8073faa0.c`
///
/// # Arguments
/// * `board` - the board actor; tiles `+0x480..+0x680`, stride `0x20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each tile: `0x800DF860(tile, 0x40, 0x200, 1, 0x200, 0, 0x40, 8, 0x20)`,
/// then `+0x14`/`+0x18` = `0.0`, `+0x1C` = `0` and `+0x1D` = `0xFF`.
///
/// # Safety
/// `board` must be live; the texture/rect setup at `0x800DF860` must accept the
/// nine printed arguments.
///
/// # Confidence
/// medium - the loop, the nine arguments and the four stores are literal; the
/// `GQR0`/`ldexpf` pair in the export is spill noise (qr0 is a plain `f32`
/// pair) and is omitted.
pub unsafe fn fn_8073faa0(board: usize) {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks.
    let zero = platform::read_f32(crate::platform::rel(0x807C_DFC0)); // observed: 0.0f
    let mut tile = board + 0x480;
    while tile < board + 0x680 {
        call_u32x9(
            0x800D_F860,
            tile as u32,
            0x40,
            0x200,
            1,
            0x200,
            0,
            0x40,
            8,
            0x20,
        );
        platform::write_f32(tile + 0x14, zero);
        platform::write_f32(tile + 0x18, zero);
        platform::write_u8(tile + 0x1C, 0);
        platform::write_u8(tile + 0x1D, 0xFF);
        tile += 0x20;
    }
}

/// Invalidates the tiles whose lane record no longer matches.
///
/// # Original
/// - Ghidra: `FUN_8073FB40` at `0x8073FB40` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/8073fb40_FUN_8073fb40.c`
///
/// # Arguments
/// * `board` - the board actor; lane records `+0x450`, tiles `+0x480..+0x680`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each tile with lane `+0x1D < 4`, clears that byte to `0xFF` when the lane
/// record's id (`+0x45A + lane * 0xC`) no longer matches the tile's lane.
///
/// # Safety
/// `board` must be live.
///
/// # Confidence
/// high - the stride, both bounds and the comparison are literal.
pub unsafe fn fn_8073fb40(board: usize) {
    let mut tile = board + 0x480;
    while tile < board + 0x680 {
        let lane = platform::read_u8(tile + 0x1D);
        if lane < 4 && lane != platform::read_u8(board + 0x45A + lane as usize * 0xC) {
            platform::write_u8(tile + 0x1D, 0xFF);
        }
        tile += 0x20;
    }
}

/// Allocates a free tile for every changed lane record.
///
/// # Original
/// - Ghidra: `FUN_8073FB90` at `0x8073FB90` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073fb90_FUN_8073fb90.c`
///
/// # Arguments
/// * `board` - the board actor; lane records `+0x450`, tiles `+0x480..+0x680`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each lane record whose id (`+0x0A`) changed from `+0x0B`, finds the first
/// free tile, marks it occupied with that lane, places it through
/// `0x800DF860` using the record's `+0x08` and a `+0x40`-biased
/// `record[+0x04] * 128.0` coordinate, and seeds `+0x14`/`+0x18` with
/// `record[0]`.
///
/// # Safety
/// `board` must be live and the texture/rect setup must accept the arguments.
///
/// # Confidence
/// medium - the loop, the nine arguments and the four stores are literal; the
/// `GQR0`/`ldexpf` pairs in the export are spill noise and are omitted.
pub unsafe fn fn_8073fb90(board: usize) {
    // observed: 0x802DCD70/0x802DCDBC are compiler save/restore thunks.
    let scale = platform::read_f32(crate::platform::rel(0x807C_DFB0)); // observed: 128.0f
    let offset = platform::read_f32(crate::platform::rel(0x807C_DFC0)); // observed: 0.0f
    let mut record = board + 0x450;
    loop {
        let lane = platform::read_u8(record + 0x0A);
        if lane < 4 && lane != platform::read_u8(record + 0x0B) {
            let mut tile = board + 0x480;
            while tile < board + 0x680 {
                if platform::read_u8(tile + 0x1C) == 0 {
                    platform::write_u8(tile + 0x1C, 1);
                    platform::write_u8(tile + 0x1D, lane);
                    // observed: the C truncates the scaled float twice
                    // (`(int)` then `(short)`), then biases by +/-0x40.
                    let base = ((platform::read_f32(record + 4) * scale) + offset) as i32 as i16;
                    let y = if base < 0 {
                        base.wrapping_sub(0x40)
                    } else {
                        base.wrapping_add(0x40)
                    };
                    call_u32x9(
                        0x800D_F860,
                        tile as u32,
                        0x40,
                        0x200,
                        1,
                        0x200,
                        platform::read_u16(record + 8) as i16 as i32 as u32,
                        y as i32 as u32,
                        8,
                        0x20,
                    );
                    let x = platform::read_u32(record);
                    platform::write_u32(tile + 0x14, x);
                    platform::write_u32(tile + 0x18, x);
                    break;
                }
                tile += 0x20;
            }
        }
        record += 0xC;
        if record >= board + 0x480 {
            break;
        }
    }
}

/// Copies the live x of every tile into its previous-x slot.
///
/// # Original
/// - Ghidra: `FUN_8073FCC0` at `0x8073FCC0` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073fcc0_FUN_8073fcc0.c`
///
/// # Arguments
/// * `board` - the board actor; tiles `+0x480..+0x680`, stride `0x20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `+0x14` into `+0x18` for all sixteen tiles.
///
/// # Safety
/// `board` must be live.
///
/// # Confidence
/// high - the stride, the bounds and the copy are literal.
pub unsafe fn fn_8073fcc0(board: usize) {
    let mut tile = board + 0x480;
    while tile < board + 0x680 {
        platform::write_u32(tile + 0x18, platform::read_u32(tile + 0x14));
        tile += 0x20;
    }
}

/// Decays each occupied tile toward its lane x and retires expired tiles.
///
/// # Original
/// - Ghidra: `FUN_8073FCE0` at `0x8073FCE0` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073fce0_FUN_8073fce0.c`
///
/// # Arguments
/// * `board` - the board actor; lane records `+0x450`, tiles `+0x480..+0x680`,
///   retired record `+0x43C..+0x44F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each occupied tile, steps `+0x14` by `2.0` toward the lane record's x
/// (clamped there) for lanes `0..3`; for any other lane, decays by `2.0` and,
/// once it falls below `0.0`, copies the whole `0x14`-byte record into
/// `+0x43C` and clears the occupancy byte `+0x1C`.
///
/// # Safety
/// `board` must be live.
///
/// # Confidence
/// medium - the two clamps and the `0x14`-byte copy are literal; the record
/// role ("last retired tile") is inferred from the copy direction.
pub unsafe fn fn_8073fce0(board: usize) {
    let step = platform::read_f32(crate::platform::rel(0x807C_DFC4)); // observed: 2.0f
    let floor = platform::read_f32(crate::platform::rel(0x807C_DFC0)); // observed: 0.0f
    let mut tile = board + 0x480;
    while tile < board + 0x680 {
        if platform::read_u8(tile + 0x1C) != 0 {
            let current = platform::read_f32(tile + 0x14);
            let mut next;
            let lane = platform::read_u8(tile + 0x1D);
            if lane < 4 {
                let target = platform::read_f32(board + 0x450 + lane as usize * 0xC);
                if target <= current {
                    next = current - step;
                    if current - step < target {
                        next = target;
                    }
                } else {
                    next = current + step;
                    if target < current + step {
                        next = target;
                    }
                }
            } else {
                next = current - step;
                if next < floor {
                    // observed: the 8 halfwords then the word are a 0x14-byte
                    // record copy into the retired slot.
                    let mut index = 0;
                    while index < 5 {
                        platform::write_u32(
                            board + 0x43C + index * 4,
                            platform::read_u32(tile + index * 4),
                        );
                        index += 1;
                    }
                    platform::write_u8(tile + 0x1C, 0);
                }
            }
            platform::write_f32(tile + 0x14, next);
        }
        tile += 0x20;
    }
}

/// Hides the tiles that are occluded by a nearer occupied tile.
///
/// # Original
/// - Ghidra: `FUN_8073FDD0` at `0x8073FDD0` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073fdd0_FUN_8073fdd0.c`
///
/// # Arguments
/// * `board` - the board actor; tiles `+0x480..+0x680`, stride `0x20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For every occupied tile with lane `>= 4`, scans for another occupied tile
/// whose `+0x18` is not greater and whose `+0x14` is not less; the first match
/// marks the tile as hidden, and all collected tiles have `+0x1C` cleared.
///
/// # Safety
/// `board` must be live.
///
/// # Confidence
/// medium - the two comparisons and the clear are literal; the export
/// vectorises the final clear loop into eight-way blocks, which are written
/// here as the equivalent per-tile clear.
pub unsafe fn fn_8073fdd0(board: usize) {
    let mut hidden = [0usize; 16];
    let mut count = 0usize;
    let mut tile = board + 0x480;
    while tile < board + 0x680 {
        if platform::read_u8(tile + 0x1C) != 0 && platform::read_u8(tile + 0x1D) > 3 {
            let mut other = board + 0x480;
            while other < board + 0x680 {
                if other != tile
                    && platform::read_u8(other + 0x1C) != 0
                    && platform::read_f32(other + 0x18) <= platform::read_f32(tile + 0x18)
                    && platform::read_f32(tile + 0x14) <= platform::read_f32(other + 0x14)
                {
                    hidden[count] = tile;
                    count += 1;
                    break;
                }
                other += 0x20;
            }
        }
        tile += 0x20;
    }
    let mut index = 0;
    while index < count {
        platform::write_u8(hidden[index] + 0x1C, 0);
        index += 1;
    }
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

/// Advances the two ring buffers of the per-frame trail builder.
///
/// For each pointer in `this+0x680..+0x680+4*(u8)(this+0x7ED)` the body consumes
/// the entry's `+0x14` budget in 8.0 steps, appending the entry's `+0x02` angle
/// through `0x8015F4F0`, then mirror-fills the unused halfwords.
///
/// # Original
/// - Ghidra: `FUN_80740370` at `0x80740370` (552 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740370_FUN_80740370.c`
///
/// # Arguments
/// * `this` - actor: entry array `+0x680`, entry count `+0x7ED`, scratch angle
///   `+0x43E`, two 64-halfword rings `+0x74C`/`+0x76C`, write cursor `+0x7EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both rings and the cursor, and calls `0x8015F4F0` per appended angle.
///
/// # Safety
/// Every pointer in the entry array must be readable.
///
/// # Confidence
/// medium - the ring publish and the `-2`-stride mirror fill are transcribed
/// literally from the bytes; the two buffers have no visible element type.
pub unsafe fn fn_80740370(this: usize) {
    // unknown: two 64-halfword ring buffers at +0x74C/+0x76C plus a u8 write
    // cursor at +0x7EC (masked with 0x3F); the element type is not visible.
    let mut angle = crate::platform::GuestLocal::new( platform::read_u16(this + 0x43E) as i16);
    let mut scratch = this;
    let mut budget_base = platform::read_f32(crate::platform::rel(0x807C_DFC0)); // 0.0
    let step = platform::read_f32(crate::platform::rel(0x807C_DFD0)); // 8.0
    let mut slot = 0usize;

    let mut entry = 0usize;
    while entry < platform::read_u8(this + 0x7ED) as usize {
        let pointer = platform::read_u32(this + 0x680 + entry * 4) as usize;
        let entry_angle = platform::read_u16(pointer + 2) as i16;
        let budget = platform::read_f32(pointer + 0x14);
        while budget_base <= budget && slot != 16 {
            *angle = platform::read_u16(scratch + 0x74C) as i16;
            abi_call3!(
                0x8015_F4F0,
                ((angle.as_mut_ptr() as *mut i16)) as u32,
                entry_angle as u32,
                0x200
            );
            budget_base += step;
            platform::write_u16(scratch + 0x74C, *angle as u16);
            scratch += 2;
            slot += 1;
        }
        entry += 1;
    }

    let mut cursor = platform::read_u8(this + 0x7EC).wrapping_add(1);
    platform::write_u8(this + 0x7EC, cursor);
    let index = (cursor & 0x3F) as usize;
    platform::write_u16(this + 0x76C + index * 2, *angle as u16);
    cursor &= 0x3F;

    if slot < 16 {
        let mut remaining = 16 - slot;
        let mut destination = this + 0x74C + slot * 2;
        let mut source = (cursor as u32).wrapping_sub(1);

        let mut blocks = remaining >> 3;
        while blocks != 0 {
            let mut copy = 0;
            while copy < 8 {
                source = source.wrapping_sub(2) & 0x3F;
                let value = platform::read_u16(this + 0x76C + source as usize * 2);
                platform::write_u16(destination, value);
                destination += 2;
                copy += 1;
            }
            blocks -= 1;
        }
        remaining &= 7;
        while remaining != 0 {
            source = source.wrapping_sub(2) & 0x3F;
            let value = platform::read_u16(this + 0x76C + source as usize * 2);
            platform::write_u16(destination, value);
            destination += 2;
            remaining -= 1;
        }
    }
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

/// Tests the other actor's `(x, y)` against a stage collision rectangle.
///
/// Fetches the rectangle through `0x8008E890(stageRecord, playerIndex,
/// &rect)`, where the record is
/// `[0x80429E98] + 944 * [0x8042A1C8][0x120E]` and is nulled when its `+0x2C`
/// word is zero. The predicate is `rect.x <= x && x <= rect.x + rect.z &&
/// rect.y >= y && y >= rect.y - rect.w`, with `x` first transformed by
/// `0x80101AA0`.
///
/// # Original
/// - Ghidra: `FUN_807485d0` at `0x807485D0` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807485d0_FUN_807485d0.c`
///
/// # Arguments
/// * `this` - actor: player index in the low byte of `+0x394`.
/// * `other` - actor whose `+0xAC`/`+0xB0` coordinates are tested.
///
/// # Returns
/// `1` when the point is inside the rectangle, else `0`.
///
/// # Side effects
/// One rectangle fetch and one transform call.
///
/// # Safety
/// Both actors must be live and both `main.dol` cells (`0x8042A1C8`,
/// `0x80429E98`) must be initialised.
///
/// # Confidence
/// medium - the rectangle fetch, the transform and the four ordered compares
/// are literal; the rectangle's component meaning is inferred, so it stays
/// `// unknown:`.
pub unsafe fn fn_807485d0(this: usize, other: usize) -> u32 {
    let stage = platform::read_u32(0x8042_A1C8) as usize;
    let table = platform::read_u32(0x8042_9E98) as usize;
    let mut record = table + 944 * platform::read_u8(stage + 0x120E) as usize;
    if platform::read_u32(record + 0x2C) == 0 {
        record = 0;
    }

    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    // unknown: 0x8008E890(stageRecord, playerIndex, &mut [f32; 4])
    abi_call3!(
        0x8008_E890,
        record,
        platform::read_u32(this + 0x394) & 0xFF,
        rect.as_mut_ptr() as u32
    );

    let x0 = rect[0];
    let y0 = rect[1];
    let x1 = x0 + rect[2];
    let y1 = y0 - rect[3];
    let x = f32_of_f32(0x8010_1AA0, platform::read_f32(other + 0xAC));
    let y = platform::read_f32(other + 0xB0);
    if x0 <= x && x <= x1 && y0 >= y && y >= y1 {
        1
    } else {
        0
    }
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

/// Advances a fixed-step spawn ring by `frames` ticks.
///
/// Each tick decrements the actor's `u16` countdown at `+0x3A4`; when it reaches
/// zero one actor (id `455`) is spawned from the current slot of the twelve-word
/// ring at `0x80831750..0x80831780`, the spawned actor receives the remaining
/// frame count, the ring cursor advances (wrapping at the end) and the countdown
/// reloads with `256`.
///
/// # Original
/// - Ghidra: `FUN_807481b0` at `0x807481B0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807481b0_FUN_807481b0.c`
///
/// # Arguments
/// * `this` - actor: ring cursor `+0x3A0`, countdown `+0x3A4`, spawn anchor
///   `+0x394`.
/// * `frames` - number of ticks; the body runs while the *pre-decrement* value
///   is non-zero, so the first tick sees `frames - 1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns actors through `0x80064610`, calls [`fn_80691f90`] on each spawn and
/// writes the two ring words.
///
/// # Safety
/// `this` must be a live actor; the ring array lives in this REL's BSS.
///
/// # Confidence
/// medium - every field, the counter semantics and the wrap are literal, and the
/// raw stream resolves the argument order that Ghidra inverts (`r3 = this`,
/// `r4 = frames`). Spawn id `455` is passed straight through.
pub unsafe fn fn_807481b0(this: usize, frames: i32) {
    let mut remaining = frames;
    loop {
        // observed: `cmpi frames,0` / `addi frames,-1` / `bne` - the body runs
        // only when the value before the decrement is non-zero.
        let done = remaining == 0;
        remaining -= 1;
        if done {
            break;
        }

        // observed: `lhz` / `addi -1` / `sth`, then a zero-extended halfword test.
        let countdown = platform::read_u16(this + 0x3A4).wrapping_sub(1);
        platform::write_u16(this + 0x3A4, countdown);
        if countdown != 0 {
            continue;
        }

        let slot = platform::read_u32(this + 0x3A0) as usize;
        // unknown: 0x80064610(id, *slot, this+0x394, 0, 0) spawns actor 455
        // (0x1C7); it wraps 0x80064600(r7) and 0x8006CA80(id, arg, &pos, 0).
        let actor = abi_call5!(
            0x8006_4610,
            0x1C7,
            platform::read_u32(slot),
            this + 0x394,
            0,
            0
        );
        if actor != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8069_1F90u32), || fn_80691f90(actor as usize, remaining));
        }

        // observed: twelve u32 slots; `addi 0x30` on the base yields the end.
        let mut next = slot + 4;
        if next == crate::platform::rel(0x8083_1780) {
            next = crate::platform::rel(0x8083_1750);
        }
        platform::write_u32(this + 0x3A0, next as u32);
        platform::write_u16(this + 0x3A4, 256);
    }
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

// ---------------------------------------------------------------------------
// Wave 139: `0x8071` planner-bucket bodies (0x80717C10..0x8071FAA0)
//
// Two neighbouring families: a four-slot sound-channel record array at `+0x420`
// (`0x8071BF20..0x8071C6A0`) and the `NW4R` sub-object plumbing of the tall
// actor whose per-frame record array lives at `+0x434` (`0x8071F290..`).
// ---------------------------------------------------------------------------

/// Starts the sound channel of one four-byte record slot.
///
/// When the record's `+0x02` byte is clear it calls `0x800B3600(channel, 10)`
/// and sets the byte to `1`.
///
/// # Original
/// - Ghidra: `FUN_8071bf20` at `0x8071BF20` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bf20_FUN_8071bf20.c`
///
/// # Arguments
/// * `this` - four-byte record: `+0x00` enable, `+0x01` gate, `+0x02` playing,
///   `+0x03` retry counter.
/// * `channel` - channel index forwarded as the first argument of `0x800B3600`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B3600` and writes `this+0x02 = 1`.
///
/// # Safety
/// `this` must be a writable four-byte record and `0x800B3600` must accept the
/// channel index.
///
/// # Confidence
/// high - the guard, both constants and the call are literal; the register
/// carrying `channel` is forwarded untouched (`r5` is not read by the callee).
pub unsafe fn fn_8071bf20(this: usize, channel: u32) {
    if platform::read_u8(this + 2) == 0 {
        // unknown: 0x800B3600 takes (channel, sound id); it reads engine state
        // through r13 and has no REL-visible contract.
        abi_call2!(0x800B_3600, channel, 10);
        platform::write_u8(this + 2, 1);
    }
}

/// Stops the sound channel of one four-byte record slot.
///
/// When the record's `+0x02` byte is set it calls `0x800B3750(channel, 10,
/// arg3)` and clears the byte.
///
/// # Original
/// - Ghidra: `FUN_8071bf70` at `0x8071BF70` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bf70_FUN_8071bf70.c`
///
/// # Arguments
/// * `this` - the same four-byte record as [`fn_8071bf20`].
/// * `channel` - channel index, forwarded to `0x800B3750`.
/// * `arg3` - third argument, forwarded untouched; this REL's callers pass
///   `0x3C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B3750` and writes `this+0x02 = 0`.
///
/// # Safety
/// `this` must be a writable four-byte record.
///
/// # Confidence
/// high - the guard, the two constants and the call are literal; `r5` is
/// forwarded untouched, which is why the third parameter is explicit.
pub unsafe fn fn_8071bf70(this: usize, channel: u32, arg3: u32) {
    if platform::read_u8(this + 2) != 0 {
        // unknown: 0x800B3750 forwards (channel, id, arg3) to 0x80157220.
        abi_call3!(0x800B_3750, channel, 10, arg3);
        platform::write_u8(this + 2, 0);
    }
}

/// Clears one four-byte channel record.
///
/// # Original
/// - Ghidra: `FUN_8071bfc0` at `0x8071BFC0` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bfc0_FUN_8071bfc0.c`
///
/// # Arguments
/// * `this` - four-byte record to clear.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four zero bytes.
///
/// # Safety
/// `this..this+4` must be writable.
///
/// # Confidence
/// high - four byte stores, nothing else.
pub unsafe fn fn_8071bfc0(this: usize) {
    platform::write_u32(this, 0);
}

/// Steps one four-byte channel record from the two request bits.
///
/// Counts two failed attempts in `+0x03`, then starts or stops the channel
/// depending on the previous `+0x00` byte and `enable`, and latches both request
/// bits into `+0x00`/`+0x01`. On the second failed attempt it cancels the sound
/// through `0x800B3720(channel, 10, 0)` instead.
///
/// # Original
/// - Ghidra: `FUN_8071bfe0` at `0x8071BFE0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bfe0_FUN_8071bfe0.c`
///
/// # Arguments
/// * `this` - four-byte record (see [`fn_8071bf20`]).
/// * `channel` - channel index passed through to the sound helpers.
/// * `enable` - non-zero requests playback, zero requests a stop.
/// * `gate` - non-zero forces the state-machine path without an attempt count.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_8071bf20`] or [`fn_8071bf70`], or `0x800B3720` on the retry
/// overflow; writes `+0x00..+0x03`.
///
/// # Safety
/// `this` must be a writable four-byte record.
///
/// # Confidence
/// high - every branch is transcribed from the `bc` pairs, and both `!= 0`
/// latches are the stream's `neg`/`or`/`rlwinm` byte trick.
pub unsafe fn fn_8071bfe0(this: usize, channel: u32, enable: u32, gate: u32) {
    if platform::read_u8(this + 3) < 2 {
        let mut attempt = true;
        if gate != 0 && platform::read_u8(this + 1) == 0 {
            let step = platform::read_u8(this + 3).wrapping_add(1);
            platform::write_u8(this + 3, step);
            attempt = step < 2;
        }

        if attempt {
            if enable == 0 {
                if platform::read_u8(this) != 0 {
                    crate::platform::in_frame(crate::platform::rel(0x8071_BF70u32), || fn_8071bf70(this, channel, 0x3C));
                }
            } else if platform::read_u8(this) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x8071_BF20u32), || fn_8071bf20(this, channel));
            }
            platform::write_u8(this, (enable != 0) as u8);
            platform::write_u8(this + 1, (gate != 0) as u8);
        } else {
            // unknown: 0x800B3720 is the cancel entry point of the same engine.
            abi_call3!(0x800B_3720, channel, 10, 0);
            platform::write_u8(this + 2, 0);
        }
    }
}

/// Clears the four channel records at `+0x420`.
///
/// # Original
/// - Ghidra: `FUN_8071c2b0` at `0x8071C2B0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071c2b0_FUN_8071c2b0.c`
///
/// # Arguments
/// * `this` - object owning the record array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_8071bfc0`] four times.
///
/// # Safety
/// `this+0x420..+0x430` must be writable.
///
/// # Confidence
/// high - the loop bound is the literal `this+0x430` comparison.
pub unsafe fn fn_8071c2b0(this: usize) {
    let mut record = this + 0x420;
    while record < this + 0x430 {
        fn_8071bfc0(record);
        record += 4;
    }
}

/// Steers the four channel records from the two request bit masks.
///
/// # Original
/// - Ghidra: `FUN_8071c300` at `0x8071C300` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071c300_FUN_8071c300.c`
///
/// # Arguments
/// * `this` - object owning the record array at `+0x420`.
/// * `enable_mask` - one enable bit per slot, least significant bit first.
/// * `gate_mask` - one gate bit per slot, least significant bit first.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_8071bfe0`] four times.
///
/// # Safety
/// `this+0x420..+0x430` must hold four writable records.
///
/// # Confidence
/// high - the shift loop and both `& 1` extractions are literal.
pub unsafe fn fn_8071c300(this: usize, enable_mask: u32, gate_mask: u32) {
    let mut enable = enable_mask;
    let mut gate = gate_mask;
    for slot in 0..4usize {
        crate::platform::in_frame(crate::platform::rel(0x8071_BFE0u32), || fn_8071bfe0(this + 0x420 + slot * 4, slot as u32, enable & 1, gate & 1));
        enable >>= 1;
        gate >>= 1;
    }
}

/// Stops all four channel records at `+0x420`.
///
/// # Original
/// - Ghidra: `FUN_8071c380` at `0x8071C380` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071c380_FUN_8071c380.c`
///
/// # Arguments
/// * `this` - object owning the record array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_8071bf70`] for each slot, with the slot index as the channel and
/// `0x3C` as the forwarded third argument.
///
/// # Safety
/// `this+0x420..+0x430` must hold four records.
///
/// # Confidence
/// high - the `mr r4,r30` / `li r5,0x3c` argument setup is literal.
pub unsafe fn fn_8071c380(this: usize) {
    for slot in 0..4usize {
        crate::platform::in_frame(crate::platform::rel(0x8071_BF70u32), || fn_8071bf70(this + 0x420 + slot * 4, slot as u32, 0x3C));
    }
}

/// Refreshes the mount transform of the `+0x3B4` sub-object.
///
/// Places the `+0xAC` position, installs the `+0x102` halfword on the transform,
/// binds the `+0xDC` scale vector and then runs the sub-object's `+0x14`
/// virtual.
///
/// # Original
/// - Ghidra: `FUN_8071c620` at `0x8071C620` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071c620_FUN_8071c620.c`
///
/// # Arguments
/// * `this` - actor with `+0x7C` transform, `+0xAC..+0xB4` position, `+0xDC`
///   scale vector, `+0x102` angle halfword and the `+0x3B4` sub-object.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Rebuilds the `+0x7C` matrix and calls `0x8016EDD0`, `0x8016A170`,
/// `0x8016A150` and the `+0x14` virtual of `this+0x3B4`.
///
/// # Safety
/// `this` must be a live actor with a live sub-object at `+0x3B4`.
///
/// # Confidence
/// high - every offset, store and call argument is literal.
pub unsafe fn fn_8071c620(this: usize) -> u32 {
    let mut half = crate::platform::GuestLocal::new( [platform::read_u16(this + 0x102)]);
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
        (this + 0x7C) as u32,
    );
    abi_call2!(0x8016_EDD0, this + 0x7C, half.as_mut_ptr() as usize);
    abi_call2!(0x8016_A170, this + 0x3B4, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x3B4, this + 0xDC);
    vmethod0(this + 0x3B4, 0x14);
    1
}

/// Stops the channel array and resets the `+0x3C0` sound handle.
///
/// # Original
/// - Ghidra: `FUN_8071c6a0` at `0x8071C6A0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071c6a0_FUN_8071c6a0.c`
///
/// # Arguments
/// * `this` - object owning the channel array and the sound handle.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls [`fn_8071c380`] and `0x800DAED0(this+0x3C0)`.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - Ghidra prints the first call argument-less because the helper takes no
/// declared parameters, but `r3` still holds `this` at the `bl` site.
pub unsafe fn fn_8071c6a0(this: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x8071_C380u32), || fn_8071c380(this));
    abi_call1!(0x800D_AED0, this + 0x3C0);
    1
}

/// Installs one of the four environment modes and its float block.
///
/// # Original
/// - Ghidra: `FUN_80718120` at `0x80718120` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718120_FUN_80718120.c`
///
/// # Arguments
/// * `this` - object receiving the mode and the four floats.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x80045590(this, 3, 0, 0)` and writes `0x807CCDA0..0x807CCDAC` to
/// `+0x320`, `+0x324`, `+0x318` and `+0x31C`.
///
/// # Safety
/// `this` must be writable over `+0x318..+0x324`.
///
/// # Confidence
/// high - the mode argument, the four `lfs`/`stfs` pairs and the constant return
/// are literal.
pub unsafe fn fn_80718120(this: usize) -> u32 {
    abi_call4!(0x8004_5590, this, 3, 0, 0);
    platform::write_f32(this + 0x320, platform::read_f32(crate::platform::rel(0x807C_CDA0)));
    platform::write_f32(this + 0x324, platform::read_f32(crate::platform::rel(0x807C_CDA4)));
    platform::write_f32(this + 0x318, platform::read_f32(crate::platform::rel(0x807C_CDA8)));
    platform::write_f32(this + 0x31C, platform::read_f32(crate::platform::rel(0x807C_CDAC)));
    1
}

/// Installs environment mode `1` and its float block.
///
/// # Original
/// - Ghidra: `FUN_80718330` at `0x80718330` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718330_FUN_80718330.c`
///
/// # Arguments
/// * `this` - object receiving the mode and the four floats.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x80045590(this, 1, 0, 0)` and writes `0x807CCDB0..0x807CCDBC` to
/// `+0x320`, `+0x324`, `+0x318` and `+0x31C`.
///
/// # Safety
/// `this` must be writable over `+0x318..+0x324`.
///
/// # Confidence
/// high - the same shape as [`fn_80718120`] with mode `1` and the next block.
pub unsafe fn fn_80718330(this: usize) -> u32 {
    abi_call4!(0x8004_5590, this, 1, 0, 0);
    platform::write_f32(this + 0x320, platform::read_f32(crate::platform::rel(0x807C_CDB0)));
    platform::write_f32(this + 0x324, platform::read_f32(crate::platform::rel(0x807C_CDB4)));
    platform::write_f32(this + 0x318, platform::read_f32(crate::platform::rel(0x807C_CDB8)));
    platform::write_f32(this + 0x31C, platform::read_f32(crate::platform::rel(0x807C_CDBC)));
    1
}

/// Installs environment mode `0` and its float block.
///
/// # Original
/// - Ghidra: `FUN_80718540` at `0x80718540` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718540_FUN_80718540.c`
///
/// # Arguments
/// * `this` - object receiving the mode and the four floats.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x80045590(this, 0, 0, 0)` and writes `0x807CCDC0..0x807CCDCC` to
/// `+0x320`, `+0x324`, `+0x318` and `+0x31C`.
///
/// # Safety
/// `this` must be writable over `+0x318..+0x324`.
///
/// # Confidence
/// high - the same shape as [`fn_80718120`] with mode `0`.
pub unsafe fn fn_80718540(this: usize) -> u32 {
    abi_call4!(0x8004_5590, this, 0, 0, 0);
    platform::write_f32(this + 0x320, platform::read_f32(crate::platform::rel(0x807C_CDC0)));
    platform::write_f32(this + 0x324, platform::read_f32(crate::platform::rel(0x807C_CDC4)));
    platform::write_f32(this + 0x318, platform::read_f32(crate::platform::rel(0x807C_CDC8)));
    platform::write_f32(this + 0x31C, platform::read_f32(crate::platform::rel(0x807C_CDCC)));
    1
}

/// Installs environment mode `2` and its float block.
///
/// # Original
/// - Ghidra: `FUN_80718750` at `0x80718750` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718750_FUN_80718750.c`
///
/// # Arguments
/// * `this` - object receiving the mode and the four floats.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x80045590(this, 2, 0, 0)` and writes `0x807CCDD0..0x807CCDDC` to
/// `+0x320`, `+0x324`, `+0x318` and `+0x31C`.
///
/// # Safety
/// `this` must be writable over `+0x318..+0x324`.
///
/// # Confidence
/// high - the same shape as [`fn_80718120`] with mode `2`.
pub unsafe fn fn_80718750(this: usize) -> u32 {
    abi_call4!(0x8004_5590, this, 2, 0, 0);
    platform::write_f32(this + 0x320, platform::read_f32(crate::platform::rel(0x807C_CDD0)));
    platform::write_f32(this + 0x324, platform::read_f32(crate::platform::rel(0x807C_CDD4)));
    platform::write_f32(this + 0x318, platform::read_f32(crate::platform::rel(0x807C_CDD8)));
    platform::write_f32(this + 0x31C, platform::read_f32(crate::platform::rel(0x807C_CDDC)));
    1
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

/// Paints a vertical run of 16x16 tiles for the `0x8080DF54` draw slot.
///
/// Picks the top-row tile family from `+0x63C`/`+0x644`/`+0x648`, blits one or
/// two tiles at `([+0xAC]-8, [+0xB0]-8)`, then walks down in 16-unit steps while
/// the y coordinate is above `16 + [+0x550] - [+0x644]`.
///
/// # Original
/// - Ghidra: `FUN_807373b0` at `0x807373B0` (844 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807373b0_FUN_807373b0.c`
///
/// # Arguments
/// * `this` - painter object; `+0xAC`/`+0xB0` position, `+0x550` run end,
///   `+0x63C` tile-set column, `+0x644`/`+0x648` mode heights.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Blits through `0x80077860` at 16.4 fixed-point coordinates and probes the map
/// once with `0x80070BF0`.
///
/// # Safety
/// `this` must be live through `+0x648`; `0x80429DD0` must hold the tile manager
/// and the six `0x807CDBxx` tables must be mapped.
///
/// # Confidence
/// high - every table, constant and blit argument is literal; the roles of
/// `+0x550`/`+0x644`/`+0x648` are `// inferred:`. The four `qr0` brackets are
/// `f28..f31` register saves only, retiring the wave-30/101 rejection.
pub unsafe fn fn_807373b0(this: usize) {
    let x = platform::read_f32(this + 0xAC) - 8.0;
    let mut y = platform::read_f32(this + 0xB0) - 8.0;
    let idx = (platform::read_i32(this + 0x63C) as usize) * 4;

    // observed: the blit takes `(manager, x, -y, 0, tile_id & 0xFFFF)`; `x` and
    // `y` reach the callee as 16.4 fixed point (`fctiwz`, then `& 0xFFFF`).
    let manager = platform::read_u32(0x8042_9DD0);
    let top = |table: usize, x: f32, y: f32| {
        let tile = platform::read_u32(table + idx) & 0xFFFF;
        abi_call5!(
            0x8007_7860,
            manager,
            (x as i32 as u32) & 0xFFFF,
            ((-y) as i32 as u32) & 0xFFFF,
            0u32,
            tile
        );
    };

    if platform::read_f32(this + 0x648) == 0.0 {
        top(crate::platform::rel(0x807C_DB18), x, y);
        top(crate::platform::rel(0x807C_DB24), 16.0 + x, y);
    } else if platform::read_f32(this + 0x644) == platform::read_f32(this + 0x648) {
        // observed: 0x807374B4 - `(u8)0x80070BF0(x, y, 0) != 4` returns without
        // painting the strip.
        if (call_f32x2_u32(0x8007_0BF0, x, y, 0) & 0xFF) != 4 {
            return;
        }
        top(crate::platform::rel(0x807C_DB18), x, y);
        top(crate::platform::rel(0x807C_DB24), 16.0 + x, y);
        return;
    } else {
        top(crate::platform::rel(0x807C_DB30), x, y);
        top(crate::platform::rel(0x807C_DB3C), 16.0 + x, y);
    }

    // observed: 0x80737608 pre-computes the two integer x coordinates once.
    let xi0 = x as i32;
    let xi1 = (16.0 + x) as i32;
    while y > 16.0 + (platform::read_f32(this + 0x550) - platform::read_f32(this + 0x644)) {
        y -= 16.0;
        let tile0 = platform::read_u32(crate::platform::rel(0x807C_DB48) + idx) & 0xFFFF;
        abi_call5!(
            0x8007_7860,
            manager,
            (xi0 as u32) & 0xFFFF,
            ((-y) as i32 as u32) & 0xFFFF,
            0u32,
            tile0
        );
        let tile1 = platform::read_u32(crate::platform::rel(0x807C_DB54) + idx) & 0xFFFF;
        abi_call5!(
            0x8007_7860,
            manager,
            (xi1 as u32) & 0xFFFF,
            ((-y) as i32 as u32) & 0xFFFF,
            0u32,
            tile1
        );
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

/// Clears `+0x380` and dispatches slot `+0x18` of the `+0x26C` interface.
///
/// # Original
/// - Ghidra: `FUN_80759a20` at `0x80759A20` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759a20_FUN_80759a20.c`
///
/// # Arguments
/// * `this` - object with the latch at `+0x380` and interface at `+0x26C`.
///
/// # Returns
/// The slot's return value, or `this` on the early return.
///
/// # Side effects
/// When `+0x380` is non-zero: writes `0` and dispatches slot `+0x18`.
///
/// # Safety
/// The `+0x26C` vtable must be live when the latch is set.
///
/// # Confidence
/// high - `lwz`/`cmpi`/`bclr 12,2`, the zero store and the `lwzu`/`bctr` are
/// literal.
pub unsafe fn fn_80759a20(this: usize) -> u32 {
    if platform::read_u32(this + 0x380) == 0 {
        return this as u32;
    }
    platform::write_u32(this + 0x380, 0);
    vmethod0(this + 0x26C, 0x18)
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80646c90` at `0x80646C90` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80646c90_FUN_80646c90.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn fn_80646c90(this: usize, count: u32) -> usize {
    // `cmpwi r4,0; ble`: a signed test, so -1 skips the release.
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80668ca0` at `0x80668CA0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668ca0_FUN_80668ca0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn fn_80668ca0(this: usize, count: u32) -> usize {
    // `cmpwi r4,0; ble`: a signed test, so -1 skips the release.
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Allocates `0x384` bytes and runs the constructor at `0x80757AB0`.
///
/// # Original
/// - Ghidra: `FUN_80757a80` at `0x80757A80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757a80_FUN_80757a80.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x384)` and, when the result is non-null, calls
/// `0x80757AB0` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x80757AB0` must accept the
/// `0x384`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn fn_80757a80() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x384) as usize;
    if object != 0 {
        abi_call1!(crate::platform::rel(0x8075_7AB0), object);
    }
    object // r3: the new actor (the constructor returns it), or 0
}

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

/// Steps the three-state fade driver of the `+0x394` light/envelope block.
///
/// While both `+0x3A8` and `+0x3AC` are positive the state `+0x3B0` advances
/// its counter `+0x3B4` and re-arms `0x8015F140` with the matching
/// `(target, rate, limit, band)` tuple: state `0` runs up to `180` frames with
/// `(0.1 / +0x398, 0.5, 0.1, 0.01)`, state `1` up to `+0x3A8` frames with
/// `(1.0, 0.025, 0.01, 0.001)` and state `2` up to `+0x3AC` frames with
/// `(0.0, 0.025, 0.01, 0.001)`; all three wrap back to `0`, `2` and `0`
/// respectively. Afterwards the driver `[0x80429D64]` slot `+0x2C` is cued with
/// `0x30B` and the sign-extended `1000.0 * +0x398 * +0x39C`, and `+0x394`
/// receives `+0x3A0 * +0x398 * +0x39C`.
///
/// # Original
/// - Ghidra: `FUN_8073f440` at `0x8073F440` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8073f440_FUN_8073f440.c`
///
/// # Arguments
/// * `param_1` - light actor; state `+0x3B0`, counter `+0x3B4`, frame limits
///   `+0x3A8`/`+0x3AC`, blend slot `+0x39C`, scales `+0x398`/`+0x3A0`,
///   output `+0x394`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `+0x3B0`, `+0x3B4` and `+0x394`, calls `0x8015F140` at most once and
/// one driver virtual.
///
/// # Safety
/// `param_1` must be live, the blend slot `+0x39C` initialised and the driver
/// at `0x80429D64` constructed.
///
/// # Confidence
/// high - the three state bodies, the `180` frame budget, the four float
/// arguments of each `0x8015F140` call (all at `0x807CDEF8..0x807CDF1C`), the
/// `extsh` (`0x7c050734`) clamp of the cued height and the final
/// `+0x3A0 * (+0x398 * +0x39C)` product are read out of the raw words.
pub unsafe fn fn_8073f440(param_1: usize) -> u32 {
    let limit_a = platform::read_i32(param_1 + 0x3A8);
    let limit_b = platform::read_i32(param_1 + 0x3AC);

    if limit_a > 0 && limit_b > 0 {
        let state = platform::read_i32(param_1 + 0x3B0);
        let counter = platform::read_i32(param_1 + 0x3B4);

        if state == 0 {
            if counter > 180 {
                platform::write_i32(param_1 + 0x3B4, 0);
                platform::write_i32(param_1 + 0x3B0, 1);
            } else {
                platform::write_i32(param_1 + 0x3B4, counter + 1);
            }
            call_f32x4_u32(
                0x8015_F140,
                0.1f32 * (1.0f32 / platform::read_f32(param_1 + 0x398)),
                0.5f32,
                0.1f32,
                0.01f32,
                (param_1 + 0x39C) as u32,
            );
        } else if state == 1 {
            if counter > limit_a {
                platform::write_i32(param_1 + 0x3B4, 0);
                platform::write_i32(param_1 + 0x3B0, 2);
            } else {
                platform::write_i32(param_1 + 0x3B4, counter + 1);
            }
            call_f32x4_u32(
                0x8015_F140,
                1.0f32,
                0.025f32,
                0.01f32,
                0.001f32,
                (param_1 + 0x39C) as u32,
            );
        } else if state == 2 {
            if counter > limit_b {
                platform::write_i32(param_1 + 0x3B4, 0);
                platform::write_i32(param_1 + 0x3B0, 0);
            } else {
                platform::write_i32(param_1 + 0x3B4, counter + 1);
            }
            call_f32x4_u32(
                0x8015_F140,
                0.0f32,
                0.025f32,
                0.01f32,
                0.001f32,
                (param_1 + 0x39C) as u32,
            );
        }
    }

    let driver = platform::read_u32(0x8042_9D64) as usize;
    let vtable = platform::read_u32(driver) as usize;
    let play = platform::read_u32(vtable + 0x2C) as usize;
    // observed: `fctiwz` truncates toward zero, then `extsh` narrows to `s16`.
    let height = ((platform::read_f32(param_1 + 0x398) * 1000.0f32)
        * platform::read_f32(param_1 + 0x39C)) as i32;
    abi_call4!(play, driver, 0x30B, height as i16 as i32, 0);

    platform::write_f32(
        param_1 + 0x394,
        platform::read_f32(param_1 + 0x3A0)
            * (platform::read_f32(param_1 + 0x398) * platform::read_f32(param_1 + 0x39C)),
    );
    1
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

/// Steps the four `0x20`-byte marker records' horizontal bounds.
///
/// Each record at `this + 0x480 + i * 0x20` (`i < 4`) whose `+0x1C` active byte
/// is set has its `+0x04`/`+0x08` limit halved-word fields set to `0x200`, its
/// `+0x06` field set to `1`, and - when the signed `+0x1D` slot index is `0..3`
/// and that pad's `+0x14` word has bit `0x8` or bit `0x4` set - its signed
/// `+0x00` position nudged by `8` toward the centre or its `+0x06` field set to
/// `4`. The `+0x00` position is then clamped against `+0x0E` using the sign of
/// `+0x02` and the result of `0x800DF890(record)`.
///
/// # Original
/// - Ghidra: `FUN_8073ff60` at `0x8073_FF60` (508 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ff60_FUN_8073ff60.c`
///
/// # Arguments
/// * `this` - marker actor; four `0x20`-byte records at `+0x480..+0x680`, each
///   `(s16 x, s16 y, u16 0x200, u16 mode, u16 0x200, ..., s16 limit at +0x0E,
///   u8 active at +0x1C, i8 slot at +0x1D)`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes several halfwords per active record and calls `0x800DF890` with each
/// active record.
///
/// # Safety
/// `this + 0x480..+0x680` must be the live record array and `[0x80429F50]` must
/// hold the pad table.
///
/// # Confidence
/// high - Ghidra types the entry as `void` because `0x802DCD68` is a
/// `_savegpr` thunk that preserves the incoming `r3`; the raw words read
/// `r3 + 0x480` immediately, matching the `fn_8073ff60(actor)` call in
/// [`fn_807401c0`]. The two `ldexpf` guards and the `psq_l`/`psq_st` pair are
/// the GQR0 compiler noise already established for this REL. Ghidra prints the
/// short-to-float idiom as `CONCAT44(0x43300000, x) - 2^52`; the raw `fsubs`
/// pair only feeds the `<= 0` / `>= 0` tests, so the body compares the signed
/// halfwords directly. `0x807CDFC0` is `0.0` and the magic at `0x807CDFC8` is
/// `0x43300000` (`2^52`).
pub unsafe fn fn_8073ff60(this: usize) {
    let mut record = this + 0x480;
    while record < this + 0x680 {
        if platform::read_u8(record + 0x1C) != 0 {
            platform::write_u16(record + 0x04, 0x200);
            platform::write_u16(record + 0x08, 0x200);
            platform::write_u16(record + 0x06, 1);

            // observed: `lbz` + `extsb` then an unsigned compare against 4.
            let kind = platform::read_u8(record + 0x1D) as i8;
            if kind >= 0 && kind < 4 {
                let pads = platform::read_u32(0x8042_9F50) as usize;
                let pad = platform::read_u32(pads + kind as usize * 4 + 4) as usize;
                let flags = platform::read_u32(pad + 0x14);
                if (flags & 0x8) != 0 {
                    let x = platform::read_u16(record) as i16;
                    if x <= 0 {
                        if (platform::read_u16(record + 0x02) as i16) > 0 {
                            platform::write_u16(record, (x - 8) as u16);
                        }
                    } else {
                        platform::write_u16(record + 0x06, 4);
                    }
                } else if (flags & 0x4) != 0 {
                    let x = platform::read_u16(record) as i16;
                    if x < 0 {
                        platform::write_u16(record + 0x06, 4);
                    } else if (platform::read_u16(record + 0x02) as i16) < 0 {
                        platform::write_u16(record, (x + 8) as u16);
                    }
                }
            }

            let y = platform::read_u16(record + 0x02) as i16;
            if y < 0 {
                if (platform::read_u16(record) as i16) >= 0 {
                    platform::write_u16(record + 0x06, 0);
                }
            } else if (platform::read_u16(record) as i16) <= 0 {
                platform::write_u16(record + 0x06, 0);
            }

            let clamp = abi_call1!(0x800D_F890, record) as u16 as i16;
            let limit = platform::read_u16(record + 0x0E) as i16;
            if y <= 0 {
                if clamp >= 0 && (platform::read_u16(record) as i16) < limit {
                    platform::write_u16(record, limit as u16);
                }
            } else if clamp <= 0 && -(limit as i32) < platform::read_u16(record) as i16 as i32 {
                platform::write_u16(record, (-(limit as i32)) as u16);
            }
        }
        record += 0x20;
    }
}

/// Copies the other actor's "kind" byte into this actor's cached slot.
///
/// # Original
/// - Ghidra: `FUN_80718960` at `0x8071_8960` (100 bytes; the export truncates
///   the `bclr` epilogue at 88)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718960_FUN_80718960.c`
///
/// # Arguments
/// * `this` - receiving actor; flag word `+0x5BC`, cached byte `+0x5CD`.
/// * `other` - source actor; kind byte `+0x38C`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `other + 0x38C` is 1 or 2 and `this + 0x5BC` has bit `0x10` set, calls
/// `other`'s virtual slot `0x6C` and stores the first byte of its result at
/// `this + 0x5CD`.
///
/// # Safety
/// Both objects must be live and `other`'s slot `0x6C` must return a readable
/// pointer.
///
/// # Confidence
/// high - the two `cmpli` constants (1, 2), the `rlwinm` mask `27..27`
/// (`0x10`), slot `0x6C`, and both byte offsets were read from the raw words;
/// `actor_method0` already models the `+0x60` vtable.
pub unsafe fn fn_80718960(this: usize, other: usize) {
    let kind = platform::read_u8(other + 0x38C);
    if (kind == 1 || kind == 2) && (platform::read_u32(this + 0x5BC) & 0x10) != 0 {
        let source = actor_method0(other, 0x6C) as usize;
        platform::write_u8(this + 0x5CD, platform::read_u8(source));
    }
}

/// Advances the `+0x398` angle and writes its sine-scaled value into the scene's
/// `+0x7C` float.
///
/// The halfword at `+0x398` is reinterpreted as an unsigned 16-bit sample
/// (`psq_l ...,qr3`), scaled by `0.00390625`, passed through the sine helper
/// `0x80237BD0`, scaled by `12.5` and stored at `scene[+0x7C]`; the angle is then
/// advanced by `100` and the function returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8073f000` at `0x8073_F000` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f000_FUN_8073f000.c`
///
/// # Arguments
/// * `this` - object with the angle word at `+0x398`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `scene[+0x7C]` (scene pointer at `0x8042_9E00`), advances `+0x398` by
/// `100` and calls the sine helper.
///
/// # Safety
/// `this` must be live and `0x8042_9E00` must point at the scene object.
///
/// # Confidence
/// high - `lha`/`sth`/`psq_l` fold to `u16 as f32` (GQR3), and the two
/// constants are `0.00390625` at `0x807C_DEE0` and `12.5` at `0x807C_DEE4`.
pub unsafe fn fn_8073f000(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let angle = platform::read_u16(this + 0x398);
    let radians = platform::read_f32(crate::platform::rel(0x807C_DEE0)) * angle as f32;
    let sine = f32_of_f32(0x8023_7BD0, radians);
    platform::write_f32(scene + 0x7C, platform::read_f32(crate::platform::rel(0x807C_DEE4)) * sine);
    platform::write_u16(this + 0x398, angle.wrapping_add(100));
    1
}

/// Attaches one rider slot's position to the object at `+0x4E4`.
///
/// When the model's character index (`+0x5CD`) is below `4`, the function
/// resolves that player through `0x8005F900` and, if a player exists, hands the
/// player, the receiver at `+0x4E4`, a position triple and the byte at `+0x5CC`
/// to `0x80050D40`. The position is the actor's `+0xAC/+0xB0/+0xB4` triple with
/// `+0xB0` raised by `16.0` (`0x807CCDE0`) plus the `+0x5C8` offset.
///
/// # Original
/// - Ghidra: `FUN_807189d0` at `0x807189D0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807189d0_FUN_807189d0.c`
///
/// # Arguments
/// * `this` - actor that owns the rider index `+0x5CD`, the attach byte
///   `+0x5CC`, the height offset `+0x5C8` and the receiver `+0x4E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves a player actor and may call `0x80050D40` with a temporary copy of
/// the raised position; no field of `this` is written.
///
/// # Safety
/// `this` must be live and at least `0x5CE` bytes; the player resolver and
/// `0x80050D40` must accept the arguments.
///
/// # Confidence
/// high - the `< 4` guard, both field bytes, the `16.0` constant and the two
/// calls are read from the raw words. `observed:` the `mr r3,r0` before the
/// call reloads the zero-extended `+0x5CD` byte from GPR `r0`, which the `lfs`
/// into `f0` does not clobber; the local triple is forwarded at `r1 + 8`.
pub unsafe fn fn_807189d0(this: usize) {
    let character = platform::read_u8(this + 0x5CD);
    if (character as i32) >= 4 {
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0) + platform::read_f32(crate::platform::rel(0x807C_CDE0)) + platform::read_f32(this + 0x5C8),
        platform::read_f32(this + 0xB4),
    ]);

    let player = abi_call1!(0x8005_F900, character as u32);
    if player != 0 {
        abi_call4!(
            0x8005_0D40,
            player,
            this + 0x4E4,
            position.as_mut_ptr() as u32,
            platform::read_u8(this + 0x5CC) as u32
        );
    }
}

/// Binds the `+0x154` model holder from the slot-0 character table and plays
/// model frame `0xA9` with the `1.2`/`10.0`/`0.0` pose triple.
///
/// # Original
/// - Ghidra: `FUN_807c5ea0` at `0x807C5EA0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c5ea0_FUN_807c5ea0.c`
///
/// # Arguments
/// * `this` - object with the `+0x154` model holder and the `+0x158` model
///   pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800D6DF0(this + 0x154, 0, byte, 0)`, where the byte is the low
/// 8 bits of `0x80354E70[*(0x80354E60)]` (the character of slot 0), then runs
/// the model's virtual slot `+0x5C` with `f1 = 0x807D0BDC` (`1.2`),
/// `f2 = 0x807D0BE0` (`10.0`), `f3 = 0x807D0BD8` (`0.0`), `r3 = model` and
/// `r4 = 0xA9`.
///
/// # Safety
/// `this` must be live, `*(this + 0x158)` must be a valid model, and the
/// `0x80354E60`/`0x80354E70` `main.dol` player tables must be initialised.
///
/// # Confidence
/// high - the table index chain, the `rlwinm ... 0,24,31` byte mask, the
/// `0x800D6DF0` argument order and the three `lfs` loads feeding
/// `f1/f2/f3` are literal; the pose-call shape matches the translated
/// `0x807C5E60` caller and `fn_8077e5e0`.
pub unsafe fn fn_807c5ea0(this: usize) {
    let slot0_character = platform::read_u32(0x8035_4E60) as usize;
    let model_id = platform::read_u32(0x8035_4E70 + slot0_character * 4) & 0xFF;
    abi_call4!(0x800D_6DF0, this + 0x154, 0, model_id, 0);

    let model = platform::read_u32(this + 0x158) as usize;
    let set_pose = platform::read_u32(platform::read_u32(model) as usize + 0x5C) as usize;
    call_f32x3_u32x2(
        set_pose,
        platform::read_f32(crate::platform::rel(0x807D_0BDC)),
        platform::read_f32(crate::platform::rel(0x807D_0BE0)),
        platform::read_f32(crate::platform::rel(0x807D_0BD8)),
        model as u32,
        0xA9,
    );
}

/// Measures one `nodeNN` clip step and folds it into the caller's transform.
///
/// Resolves the node-name blob through `0x8023B300(key)` and its `+0x8`
/// offset, then scans the sixteen `node01..node16` names at `0x807CDF28`
/// against the halfword table at `blob + 0x74C`. The first matching name yields
/// that entry minus its predecessor (the initial predecessor is `0`), which is
/// copied into the transform at `*out` through `0x80064AF0`'s angle slot
/// `0x8016EEF0`.
///
/// # Original
/// - Ghidra: `FUN_8073f810` at `0x8073F810` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f810_FUN_8073f810.c`
///
/// # Arguments
/// * `this` - holder whose `+0x4` word points at the halfword table block.
/// * `_unused` - `r4` in the export; never read.
/// * `out` - word holding the transform that receives the angle delta.
/// * `key` - resource handle forwarded to `0x8023B300`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `*out` into an `0x50`-byte stack transform, sets one angle and copies
/// it back.
///
/// # Safety
/// `this + 4` must point at a block with a sixteen-halfword table at `+0x74C`;
/// `out` must be a live transform word.
///
/// # Confidence
/// medium - the scan, the `lha` table read, the `sth` delta and both
/// `0x801C0500(src, dst)` copies are literal; the `0x802DCD68` call is
/// `_savegpr_25` (r3 survives), and `0x80064AF0`'s angle slot is the same call
/// site as [`fn_8073af20`].
pub unsafe fn fn_8073f810(this: usize, _unused: u32, out: *mut u32, key: u32) {
    let base = platform::read_u32(this + 4) as usize;
    let resolved = abi_call1!(0x8023_B300, key) as usize;
    let offset = platform::read_u32(resolved + 8);

    let mut previous = 0i16;
    let mut matched = None;
    for index in 0..16usize {
        let entry = platform::read_u16(base + 0x74C + index * 2) as i16;
        let name = if offset == 0 {
            0
        } else {
            resolved + offset as usize
        };
        let wanted = platform::read_u32(crate::platform::rel(0x807C_DF28) + index * 4) as usize;
        if abi_call2!(0x802E_1AB4, name as u32, wanted as u32) == 0 {
            matched = Some(entry.wrapping_sub(previous));
            break;
        }
        previous = entry;
    }

    if let Some(delta) = matched {
        let mut transform = crate::platform::GuestLocal::new( [0u32; 20]); // observed: 0x50-byte stack transform
        let target = platform::read_u32(out as usize);
        abi_call2!(0x801C_0500, target, transform.as_mut_ptr() as u32);
        let mut angle = crate::platform::GuestLocal::new( delta);
        abi_call2!(
            0x8016_EEF0,
            transform.as_mut_ptr() as u32,
            (angle.as_mut_ptr() as *mut i16) as u32
        );
        abi_call2!(0x801C_0500, transform.as_mut_ptr() as u32, target);
    }
}

/// Steps a downward probe until both side probes hit, then stores the swept
/// distance scaled by `16.0` at `+0x64C`.
///
/// # Original
/// - Ghidra: `FUN_80736890` at `0x80736890` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80736890_FUN_80736890.c`
///
/// # Arguments
/// * `this` - actor; probe budget `(u32 @ +0x4) >> 16 & 0xFF`, shift `+0xAC`,
///   lateral centre `+0xB0`, result `+0x64C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80070BA0(y, x, 0)` twice per step; writes `this + 0x64C`.
///
/// # Safety
/// `this` must be live and the collision query initialised.
///
/// # Confidence
/// high - the loop bound, the `±24.0` offsets, the `8.0` start offset and the
/// `16.0` step/scale are read directly from `0x807CDA48`/`0x807CDA54`/
/// `0x807CDA58`; the initial `0x802DCD70` call is a `_savegpr` helper whose
/// `r3` is the incoming `this`.
pub unsafe fn fn_80736890(this: usize) {
    // 0x807CDA48 = 16.0 (step and result scale), 0x807CDA54 = 24.0,
    // 0x807CDA58 = 8.0.
    let count = (platform::read_u32(this + 4) >> 16) & 0xFF;
    let lateral = platform::read_f32(this + 0xB0);

    let mut vertical = platform::read_f32(this + 0xAC) - 8.0;
    let mut steps = 0u32;
    while steps < count {
        let left = call_f32x2_u32(0x8007_0BA0, vertical, lateral + 24.0, 0);
        let right = call_f32x2_u32(0x8007_0BA0, vertical, lateral - 24.0, 0);
        if (left & 1) != 0 && (right & 1) != 0 {
            break;
        }
        vertical -= 16.0;
        steps += 1;
    }

    platform::write_f32(this + 0x64C, 16.0 * steps as f32);
}

/// Steps a sideways probe until both side probes hit, then stores the swept
/// distance scaled by `16.0` at `+0x64C`.
///
/// # Original
/// - Ghidra: `FUN_80737270` at `0x80737270` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80737270_FUN_80737270.c`
///
/// # Arguments
/// * `this` - actor; probe budget `(u32 @ +0x4) >> 16 & 0xFF`, lateral centre
///   `+0xAC`, shift `+0xB0`, result `+0x64C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80070BA0(x, y, 0)` twice per step; writes `this + 0x64C`.
///
/// # Safety
/// `this` must be live and the collision query initialised.
///
/// # Confidence
/// high - the mirrored counterpart of `fn_80736890`; the `±24.0` offsets, the
/// `8.0` start offset and the `16.0` step/scale come from `0x807CDB00`/
/// `0x807CDB04`/`0x807CDB08`.
pub unsafe fn fn_80737270(this: usize) {
    // 0x807CDB00 = 16.0 (step and result scale), 0x807CDB04 = 24.0,
    // 0x807CDB08 = 8.0.
    let count = (platform::read_u32(this + 4) >> 16) & 0xFF;
    let lateral = platform::read_f32(this + 0xAC);

    let mut vertical = platform::read_f32(this + 0xB0) - 8.0;
    let mut steps = 0u32;
    while steps < count {
        let left = call_f32x2_u32(0x8007_0BA0, lateral - 24.0, vertical, 0);
        let right = call_f32x2_u32(0x8007_0BA0, lateral + 24.0, vertical, 0);
        if (left & 1) != 0 && (right & 1) != 0 {
            break;
        }
        vertical -= 16.0;
        steps += 1;
    }

    platform::write_f32(this + 0x64C, 16.0 * steps as f32);
}

/// Advances the three quantised pose angles and refreshes three sine outputs.
///
/// When `+0x536` is set, `+0x530` and `+0x534` step by `0x200`; `+0x532` always
/// steps by `0x400`. Each new halfword is read as an unsigned 16-bit sample,
/// scaled by `1/256`, passed through the sine helper `0x80237BD0` and written
/// back as a truncated scaled halfword.
///
/// # Original
/// - Ghidra: `FUN_80691860` at `0x80691860` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691860_FUN_80691860.c`
///
/// # Arguments
/// * `this` - actor; enable byte `+0x536`, phases `+0x530`/`+0x532`/`+0x534`,
///   outputs `+0x100`/`+0x102`/`+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three `0x80237BD0` calls and six halfword writes.
///
/// # Safety
/// `this` must be live through `+0x536` and `0x80237BD0` callable.
///
/// # Confidence
/// high - every `psq_l ...,1,3` reads the just-stored halfword through GQR3
/// type 5, i.e. `u16 as f32` (the brief's established rule); `0x807C9D9C` =
/// 0.00390625, `0x807C9D88` = 700.0, `0x807C9D8C` = 1024.0 and `0x807C9D90` =
/// 256.0. Ghidra's `ldexpf`/signed-short reconstruction is its unknown-GQR
/// noise and is not followed.
pub unsafe fn fn_80691860(this: usize) {
    let enabled = platform::read_u8(this + 0x536) != 0;

    if enabled {
        let phase = platform::read_u16(this + 0x530).wrapping_add(0x200);
        platform::write_u16(this + 0x530, phase);
        let sine = f32_of_f32(
            0x8023_7BD0,
            phase as f32 * platform::read_f32(crate::platform::rel(0x807C_9D9C)),
        );
        platform::write_u16(
            this + 0x100,
            (sine * platform::read_f32(crate::platform::rel(0x807C_9D88))) as i32 as u16,
        );
    }

    let phase = platform::read_u16(this + 0x532).wrapping_add(0x400);
    platform::write_u16(this + 0x532, phase);
    let sine = f32_of_f32(
        0x8023_7BD0,
        phase as f32 * platform::read_f32(crate::platform::rel(0x807C_9D9C)),
    );
    platform::write_u16(
        this + 0x102,
        (sine * platform::read_f32(crate::platform::rel(0x807C_9D8C))) as i32 as u16,
    );

    if enabled {
        let phase = platform::read_u16(this + 0x534).wrapping_add(0x200);
        platform::write_u16(this + 0x534, phase);
        let sine = f32_of_f32(
            0x8023_7BD0,
            phase as f32 * platform::read_f32(crate::platform::rel(0x807C_9D9C)),
        );
        platform::write_u16(
            this + 0x104,
            (sine * platform::read_f32(crate::platform::rel(0x807C_9D90))) as i32 as u16,
        );
    }
}

/// Collects the four player slots that stand on a lift and returns the mode.
///
/// Walks the `+0x3D0` child list; for each child whose actor `+0x38C` byte is
/// `1`, reads the tag byte from the actor's `+0x6C` vtable slot, requires it to
/// be `0..3` and both flags `0x32`/`0x45` clear, ORs `1 << tag` into `mask_a`,
/// plays the `+0xAC` cue through `0x80128E60`, sets mode `1`, and - when flag
/// `0x2B` is set - keeps the largest-magnitude `+0x2520` halfword in
/// `best`, sets mode `2` and ORs the same bit into `mask_b`. The final `best` is
/// stored as the out halfword and the mode is returned.
///
/// # Original
/// - Ghidra: `FUN_8071c180` at `0x8071_C180` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8071c180_FUN_8071c180.c`
/// - Raw words: `bl 0x802DCD60` is `_savegpr_N`, so `r3..r6` (four live
///   arguments) survive; the list is `{+4 actor, +0xC next}` from `+0x3D0`;
///   `lwz r12,0x60(r27)` + `lwz r12,0x6C(r12)` is the actor slot; `slw r24,r26,r24`
///   is `1 << tag`; `exths`/`bl 0x802DE514` twice plus `cmp` implement the
///   magnitude comparison; `sth r23,0x0(r29)` is the out halfword.
///
/// # Arguments
/// * `this` - lift manager whose `+0x3D0` list is walked and whose `+0xAC` is
///   the cue argument.
/// * `out` - address of the `i16` receiving `best`.
/// * `mask_a` - presence bitmask, OR-ed for every accepted slot.
/// * `mask_b` - second bitmask, OR-ed for the flag-`0x2B` slots.
///
/// # Returns
/// `0` when no slot was accepted, `1` when one was, `2` when at least one
/// carried flag `0x2B`.
///
/// # Safety
/// `this`, its child list, and the four pointers must be valid.
///
/// # Confidence
/// high - the walk, the four gates, the signed tag index, the `1 << tag` mask,
/// the magnitude comparison and the three-way mode are literal. `0x802DE514`
/// is used through `abi_call1!` because its exact normalisation is not modelled
/// here (elsewhere in the crate it behaves as `abs`).
pub unsafe fn fn_8071c180(this: usize, out: usize, mask_a: usize, mask_b: usize) -> u32 {
    let mut mode = 0u32;
    let mut best = 0i32;
    let mut child = platform::read_u32(this + 0x3D0) as usize;

    while child != 0 {
        let actor = platform::read_u32(child + 4) as usize;
        if platform::read_u8(actor + 0x38C) == 1 {
            let tag_pointer = actor_method0(actor, 0x6C) as usize;
            let tag = platform::read_u8(tag_pointer) as i8 as i32;

            if (tag as u32) < 4
                && abi_call2!(0x8005_6CF0, actor, 0x32) == 0
                && abi_call2!(0x8005_6CF0, actor, 0x45) == 0
            {
                let bit = 1u32 << tag;
                platform::write_u32(mask_a, platform::read_u32(mask_a) | bit);
                call_f32_u32(0x8012_8E60, platform::read_f32(this + 0xAC), actor as u32);

                if abi_call2!(0x8005_6CF0, actor, 0x2B) != 0 {
                    let value = platform::read_u16(actor + 0x2520) as i16;
                    let current = abi_call1!(0x802D_E514, (best as i16 as i32) as u32) as i32;
                    let candidate = abi_call1!(0x802D_E514, value as i32 as u32) as i32;
                    if candidate >= current {
                        best = value as i32;
                    }
                    mode = 2;
                    platform::write_u32(mask_b, platform::read_u32(mask_b) | bit);
                }

                if mode == 0 {
                    mode = 1;
                }
            }
        }
        child = platform::read_u32(child + 0xC) as usize;
    }

    platform::write_u16(out, best as u16);
    mode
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80759c00` at `0x80759C00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759c00_FUN_80759c00.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80759c00` at `0x80759C00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759c00_FUN_80759c00.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_80759c00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80759c30` at `0x80759C30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759c30_FUN_80759c30.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80759c30` at `0x80759C30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759c30_FUN_80759c30.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_80759c30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807a4f00` at `0x807A4F00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4f00_FUN_807a4f00.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807a4f00` at `0x807A4F00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4f00_FUN_807a4f00.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_807a4f00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807a4f30` at `0x807A4F30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4f30_FUN_807a4f30.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807a4f30` at `0x807A4F30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4f30_FUN_807a4f30.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_807a4f30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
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


/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80614ee0` at `0x80614EE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614ee0_FUN_80614ee0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80614ee0` at `0x80614EE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614ee0_FUN_80614ee0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_80614ee0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80614f10` at `0x80614F10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614f10_FUN_80614f10.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80614f10` at `0x80614F10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614f10_FUN_80614f10.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_80614f10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}

/// Destroys one render-helper object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80650B00` at `0x80650B00` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650b00_FUN_80650b00.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x800DAE00` (helper teardown) and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// high - both calls, their arguments and the signed test are literal.
pub unsafe fn fn_80650b00(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x800D_AE00, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Sets one of the five `daBigShell` model-part transforms.
///
/// # Original
/// `FUN_80650D40`, `0x80650D40`, 288 bytes,
/// `work/ghidra/rel-d_basesNP/export/80650d40_FUN_80650d40.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - `daBigShell` actor.
/// * `position` - three `f32` values (stored as raw `u32` words) passed to
///   `0x801C0BD0` as the transform position.
/// * `angles` - three `u16` values installed with `0x8016ECB0`,
///   `0x8016EDD0`, and `0x8016EEF0`.
/// * `part` - model-part index 0..4; selects `actor + 0x3F4 + part * 0x40`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the transform at `+0x7C` from `position`, copies it to the part
/// object, installs the parent transform from `+0xDC`, sets the draw mode, and
/// calls the part's virtual update `+0x14`.
///
/// # Safety
/// `actor` must be live; `position`/`angles` must point to at least 3 elements;
/// `part` must be 0..4.
///
/// # Confidence
/// high - all math and calls are explicit. Ghidra prints only the matrix
/// argument of `0x801C0BD0`; the three position words it keeps in stack
/// temporaries are that call's lost `f32` arguments (the same prototype is
/// visible in `8064c620_FUN_8064c620.c`).
pub unsafe fn fn_80650d40(
    actor: usize,
    position: *const u32,
    angles: *const u16,
    part: i32,
) {
    // observed: the three position words are the x/y/z arguments of
    // 0x801C0BD0; Ghidra loses them and prints only the matrix pointer.
    // observed 0x80650D64: r4/r5 are guest addresses (`lfs`/`lha` through them).
    let position_x = f32::from_bits(platform::read_u32(position as usize));
    let position_y = f32::from_bits(platform::read_u32(position as usize + 4));
    let position_z = f32::from_bits(platform::read_u32(position as usize + 8));
    let angle_x = platform::read_u16(angles as usize);
    let angle_y = platform::read_u16(angles as usize + 2);
    let angle_z = platform::read_u16(angles as usize + 4);

    // unknown: 0x801C0BD0 builds an NW4R transform from the position and
    // matrix pointer. The list of position words above is the lost argument
    // list, not a dead copy.
    call_f32x3_u32(
        0x801C_0BD0,
        position_x,
        position_y,
        position_z,
        (actor + 0x7C) as u32,
    );

    let mut local = crate::platform::GuestLocal::new( angle_x);
    // unknown: 0x8016ECB0/0x8016EDD0/0x8016EEF0 set one Euler angle each.
    abi_call2!(0x8016_ECB0, actor + 0x7C, (local.as_mut_ptr() as *mut u16) as u32);
    *local = angle_y;
    abi_call2!(0x8016_EDD0, actor + 0x7C, (local.as_mut_ptr() as *mut u16) as u32);
    *local = angle_z;
    abi_call2!(0x8016_EEF0, actor + 0x7C, (local.as_mut_ptr() as *mut u16) as u32);

    let part_object = actor + part as usize * 0x40 + 0x3F4;
    // unknown: 0x8016A170/0x8016A150/0x8016A1A0 copy transforms and enable a
    // draw adapter.
    abi_call2!(0x8016_A170, part_object as u32, (actor + 0x7C) as u32);
    abi_call2!(0x8016_A150, part_object as u32, (actor + 0xDC) as u32);
    abi_call2!(0x8016_A1A0, part_object as u32, 0);

    if platform::read_u32(actor + 0x5DC) != 0 && (part == 0 || part == 3) {
        // unknown: 0x8000D660 sets a render callback/mode 2.
        abi_call3!(0x8000_D660, part_object as u32, 2, 0);
    }

    vmethod0(part_object, 0x14);
}

/// Loads the five `big_shell` BRRES model parts and their transform adapters.
///
/// # Original
/// `FUN_80650E60`, `0x80650E60`, 404 bytes,
/// `work/ghidra/rel-d_basesNP/export/80650e60_FUN_80650e60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - `daBigShell` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the resource accessor at `+0x3D4`, loads `g3d/big_shell.brres`
/// (strings `0x807E5154`/`0x807E5168`), builds the five parts from the
/// `big_shell_A_*` models, and installs draw modes 2 and 7 on the first two.
///
/// # Safety
/// `actor` must be live and the arc/resource system initialised.
///
/// # Confidence
/// high - model names, part offsets, and call sequence are explicit.
pub unsafe fn fn_80650e60(actor: usize) {
    // unknown: 0x800690C0 constructs a resource accessor; 0x80377C48 is a
    // main.dol allocator/arena handle, 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let model_holder = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_5168u32),
        crate::platform::rel(0x807E_5154u32),
    );
    platform::write_u32(actor + 0x3F0, model_holder);

    let mut model = crate::platform::GuestLocal::new( abi_call2!(0x8023_9E30, actor + 0x3F0, crate::platform::rel(0x807E_5174u32)));
    // unknown: 0x80169D90 constructs one model-part adapter (0x60 = animation
    // slot, 1 = initial visible).
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F4,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D4,
        0x60,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F4);
    abi_call3!(0x8016_A2A0, actor + 0x3F4, 2, 0xFFFF_FFFF);

    *model = abi_call2!(0x8023_9E30, actor + 0x3F0, crate::platform::rel(0x807E_5174u32));
    abi_call6!(
        0x8016_9D90,
        actor + 0x4B4,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D4,
        0x60,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, actor + 0x4B4);
    abi_call3!(0x8016_A2A0, actor + 0x4B4, 7, 0xFFFF_FFFF);

    *model = abi_call2!(0x8023_9E30, actor + 0x3F0, crate::platform::rel(0x807E_5188u32));
    abi_call6!(
        0x8016_9D90,
        actor + 0x434,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D4,
        0x20,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, actor + 0x434);

    *model = abi_call2!(0x8023_9E30, actor + 0x3F0, crate::platform::rel(0x807E_5198u32));
    abi_call6!(
        0x8016_9D90,
        actor + 0x4F4,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D4,
        0x20,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, actor + 0x4F4);

    *model = abi_call2!(0x8023_9E30, actor + 0x3F0, crate::platform::rel(0x807E_51ACu32));
    abi_call6!(
        0x8016_9D90,
        actor + 0x474,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D4,
        0x20,
        1,
        0,
    );
    abi_call1!(0x8006_90E0, actor + 0x3D4);
}


/// Loads the `light_block` model, its loop animation and one more clip.
///
/// # Original
/// `FUN_80652C70`, `0x80652C70`, 424 bytes,
/// `work/ghidra/rel-d_basesNP/export/80652c70_FUN_80652c70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x420`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_light_block_807e5894` from `s_g3d_light_block_brres_807e587c`,
/// starts animation `0x128`, binds a second clip, and writes `+0x43C..+0x484`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both resource strings, the two bindings and every call are explicit.
pub unsafe fn fn_80652c70(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x420,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_5894u32),
        crate::platform::rel(0x807E_587Cu32)
    );
    platform::write_u32(actor + 0x43C, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x43C, crate::platform::rel(0x807E_5894u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_A3A0,
        actor + 0x440,
        binding.as_mut_ptr() as u32,
        actor + 0x420,
        0x128,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x440);

    let clip = abi_call2!(0x8023_A0B0, actor + 0x43C, crate::platform::rel(0x807E_5894u32));
    let mut first = crate::platform::GuestLocal::new( [model; 1]);
    let mut second = crate::platform::GuestLocal::new( [clip; 1]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x44C,
        first.as_mut_ptr() as u32,
        second.as_mut_ptr() as u32,
        actor + 0x420,
        0
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [0u32; 4]);
    clip_slot[0] = clip;
    abi_call4!(
        0x8016_51F0,
        actor + 0x44C,
        actor + 0x440,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    vmethod1(actor + 0x440, 0x18, (actor + 0x44C) as u32);
    // unknown: 0x80168FE0 applies the speed at 0x807C87A8.
    call_f32_u32(0x8016_8FE0, platform::read_f32(crate::platform::rel(0x807C_87A8)), (actor + 0x44C) as u32);

    let other = abi_call2!(0x8023_A190, actor + 0x43C, crate::platform::rel(0x807E_5894u32));
    let mut third = crate::platform::GuestLocal::new( [other; 1]);
    let mut fourth = crate::platform::GuestLocal::new( [model; 1]);
    abi_call6!(
        0x8016_5C30,
        actor + 0x484,
        fourth.as_mut_ptr() as u32,
        third.as_mut_ptr() as u32,
        actor + 0x420,
        0,
        1
    );
    let mut other_slot = crate::platform::GuestLocal::new( [other; 1]);
    abi_call5!(
        0x8016_5FD0,
        actor + 0x484,
        actor + 0x440,
        other_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + 0x440, 0x18, (actor + 0x484) as u32);
    // unknown: 0x801662F0 applies the speed at 0x807C87A8.
    call_f32_u32x2(
        0x8016_62F0,
        platform::read_f32(crate::platform::rel(0x807C_87A8)),
        (actor + 0x484) as u32,
        0
    );
    abi_call1!(0x8006_90E0, actor + 0x420);
}

/// Loads the `Mask_flashlight_obake` BRRES and binds its flashlight pane.
///
/// # Original
/// `FUN_80690430`, `0x80690430`, 308 bytes,
/// `work/ghidra/rel-d_basesNP/export/80690430_FUN_80690430.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x54`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_Mask_flashlight_obake_807efaa8` from
/// `s_g3d_Mask_flashlight_obake_brres_807efa88`, binds
/// `s_flashlight_obake_807efac0` at `+0x74`, builds the clip at `+0xB4`,
/// calls the model vtable slot `+0x18`, and releases `+0x54`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - all strings and both builder chains are explicit.
pub unsafe fn fn_80690430(actor: usize) {
    abi_call6!(
        0x8016_A7F0,
        actor + 0x54,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
        0
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_FAA8u32),
        crate::platform::rel(0x807E_FA88u32)
    );
    platform::write_u32(actor + 0x70, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x70, crate::platform::rel(0x807E_FAC0u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x74,
        binding.as_mut_ptr() as u32,
        actor + 0x54,
        0x324,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x74);
    abi_call3!(0x8016_A2A0, actor + 0x74, 0x7F, 0x86);

    let pane = abi_call2!(0x8023_A270, actor + 0x70, crate::platform::rel(0x807E_FAC0u32));
    let mut pane_model = crate::platform::GuestLocal::new( model);
    let mut pane_value = crate::platform::GuestLocal::new( pane);
    abi_call6!(
        0x8016_7420,
        actor + 0xB4,
        (pane_model.as_mut_ptr() as *mut u32) as u32,
        (pane_value.as_mut_ptr() as *mut u32) as u32,
        actor + 0x54,
        0,
        1
    );
    let mut pane_clip = crate::platform::GuestLocal::new( [pane]);
    abi_call5!(
        0x8016_7800,
        actor + 0xB4,
        actor + 0x74,
        pane_clip.as_mut_ptr() as u32,
        0,
        0
    );
    // observed: the C calls the vtable slot at +0x18 with (model, clip).
    vmethod1(actor + 0x74, 0x18, (actor + 0xB4) as u32);
    abi_call1!(0x8016_A8E0, actor + 0x54);
}

/// Resets the actor's model state and reloads its flashlight model.
///
/// # Original
/// - Ghidra: `FUN_80690570` at `0x80690570` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690570_FUN_80690570.c`
///
/// # Arguments
/// - `actor`: `Mask_flashlight_obake` actor built by [`fn_806901b0`]; model
///   interface `+0x1C`, model block `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the interface slot `+0x8` with `(this, actor, 7)`, then re-runs the
/// loader [`fn_80690430`].
///
/// # Safety
/// `actor` must be live and its model interface constructed.
///
/// # Confidence
/// high - the vtable offset, both extra arguments and the tail call are
/// literal.
pub unsafe fn fn_80690570(actor: usize) {
    let vtable = ptr_at(actor + 0x1C);
    let reset = platform::read_u32(vtable + 8) as usize;
    abi_call3!(reset, actor + 0x1C, actor, 7);
    crate::platform::in_frame(crate::platform::rel(0x8069_0430u32), || fn_80690430(actor));
}

/// Stores a spawn record and rebuilds the effect transform from it.
///
/// # Original
/// - Ghidra: `FUN_806905C0` at `0x806905C0` (444 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806905c0_FUN_806905c0.c`
///
/// # Arguments
/// - `actor`: effect actor; record `+0x20..+0x40`, scale source `+0xE0`,
///   model block `+0x74`.
/// - `position`: three `f32` world coordinates.
/// - `angle`: Z angle in the game's 16-bit angle unit.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the whole record, resets the interface at `+0x1C` and the model at
/// `+0x74`, lazily initialises the shared scale block `0x8082AF20`, composes
/// two matrices, applies the shared scale and publishes two node values
/// through `0x801685E0`.
///
/// # Safety
/// `actor` and `position` must be valid; `position` must hold three floats.
///
/// # Confidence
/// medium - the record stores and both matrix calls are literal, but the
/// purpose of the second matrix (an X offset of `+0xE0 + +0xE4`) and of the
/// shared three-float block are inferred.
pub unsafe fn fn_806905c0(actor: usize, position: usize, angle: i16) {
    let scale = platform::read_f32(actor + 0xE0);
    platform::write_f32(actor + 0x20, platform::read_f32(position));
    platform::write_f32(actor + 0x24, platform::read_f32(position + 4));
    platform::write_f32(actor + 0x28, platform::read_f32(position + 8));
    platform::write_f32(actor + 0x2C, scale);
    platform::write_f32(actor + 0x30, 0.0);
    platform::write_f32(actor + 0x34, 0.0);
    platform::write_u16(actor + 0x38, 0);
    platform::write_u16(actor + 0x3A, angle as u16);
    platform::write_f32(actor + 0x3C, 1.0);
    platform::write_f32(actor + 0x40, 1.0);

    // observed: Ghidra prints the interface call without an argument list;
    // `+0x1C` is the same object the vtable is read from, so `this` is enough.
    let update = platform::read_u32(ptr_at(actor + 0x1C) + 0xC) as usize;
    abi_call1!(update, actor + 0x1C);
    vmethod0(actor + 0xB4, 0x14);

    // Lazily initialised scale triple shared by every effect of this class.
    if platform::read_u8(crate::platform::rel(0x8082_AF20)) == 0 {
        platform::write_f32(crate::platform::rel(0x8082_AF24), 1.5);
        platform::write_f32(crate::platform::rel(0x8082_AF28), 1.5);
        platform::write_f32(crate::platform::rel(0x8082_AF2C), 1.0);
        platform::write_u8(crate::platform::rel(0x8082_AF20), 1);
    }

    // First matrix: unit angles with Z set to the negative spawn angle.
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    let mut offset = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(position),
        platform::read_f32(position + 4),
        7750.0, // observed: `0x807C9D20` in the REL float pool.
        matrix.as_mut_ptr() as u32,
    );
    let mut turn = crate::platform::GuestLocal::new( [angle.wrapping_neg() as u16]);
    abi_call2!(
        0x8016_EEF0,
        matrix.as_mut_ptr() as u32,
        turn.as_mut_ptr() as u32
    );

    // Second matrix: pure translation along local X.
    call_f32x3_u32(
        0x801C_0BD0,
        scale + platform::read_f32(actor + 0xE4),
        0.0,
        0.0,
        offset.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        matrix.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_A170, actor + 0x74, matrix.as_mut_ptr() as u32);
    abi_call2!(0x8016_A150, actor + 0x74, crate::platform::rel(0x8082_AF24u32));

    // observed: `0x8000D500` fills two node words; only the low byte of the
    // first word is replaced before it is published.
    let mut node = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call4!(
        0x8000_D500,
        node.as_mut_ptr() as u32,
        actor + 0x74,
        0,
        2
    );
    let mut payload = crate::platform::GuestLocal::new( [(node[0] & 0xFFFF_FF00) | platform::read_u8(actor + 0xE8) as u32]);
    abi_call5!(
        0x8016_85E0,
        actor + 0x74,
        0,
        2,
        payload.as_mut_ptr() as u32,
        0
    );
}

/// Releases both model interfaces of the effect actor.
///
/// # Original
/// - Ghidra: `FUN_80690780` at `0x80690780` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690780_FUN_80690780.c`
///
/// # Arguments
/// - `actor`: effect actor; interface `+0x1C`, model block `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0x10` of `+0x1C` and slot `+0x14` of `+0x74`.
///
/// # Safety
/// Both sub-objects must be constructed.
///
/// # Confidence
/// high - the two vtable offsets are literal.
pub unsafe fn fn_80690780(actor: usize) {
    vmethod0(actor + 0x1C, 0x10);
    vmethod0(actor + 0x74, 0x14);
}

/// Advances the two-phase alternating timer used by the `+0x394` object.
///
/// Phase `0` counts `+0x394` down; when it reaches zero the timer reloads
/// `+0x398` with `0x78` and switches to phase `1`. Phase `1` counts `+0x398`
/// down and, at zero, reloads `+0x394` with `0x78` and switches back to phase
/// `0`.
///
/// # Original
/// - Ghidra: `FUN_806ff390` at `0x806F_F390` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ff390_FUN_806ff390.c`
///
/// # Arguments
/// * `this` - owner; phase `+0x39C`, counters `+0x394`/`+0x398`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements one counter and may rewrite both counters and the phase.
///
/// # Safety
/// `this + 0x394..+0x3A0` must be writable.
///
/// # Confidence
/// high - every load, `addic.`/`bgtlr` early exit, the `0x78` reload and both
/// phase ids are literal; any other phase value returns immediately.
pub unsafe fn fn_806ff390(this: usize) {
    let phase = platform::read_i32(this + 0x39C);
    if phase == 0 {
        let remaining = platform::read_i32(this + 0x394) - 1;
        platform::write_u32(this + 0x394, remaining as u32);
        if remaining > 0 {
            return;
        }
        platform::write_u32(this + 0x398, 0x78);
        platform::write_u32(this + 0x39C, 1);
        return;
    }
    if phase != 1 {
        return;
    }
    let remaining = platform::read_i32(this + 0x398) - 1;
    platform::write_u32(this + 0x398, remaining as u32);
    if remaining > 0 {
        return;
    }
    platform::write_u32(this + 0x394, 0x78);
    platform::write_u32(this + 0x39C, 0);
}

/// Releases a wire-mesh object through its own pair of helpers.
///
/// Same shape as [`fn_80681480`] but with a different callee pair: it calls
/// `0x800642B0(this, 0)` when `this` is non-null and `0x80162920(this, 0)` when
/// `count` is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806ff3f0` at `0x806FF3F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ff3f0_FUN_806ff3f0.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `count` - release size; the second helper runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Up to two release calls on the wire-mesh allocator.
///
/// # Safety
/// `this` must be null or a live wire-mesh object.
///
/// # Confidence
/// high - the guard, both calls and the `li r4,0` are literal; the wire-mesh
/// role is inferred from the callee pair used by the wave-11 analysis.
pub unsafe fn fn_806ff3f0(this: usize, count: i32) -> usize {
    if this != 0 {
        // unknown: 0x800642B0(this, 0) is the first release step.
        abi_call2!(0x8006_42B0, this, 0);
        if count > 0 {
            // unknown: 0x80162920(this, 0) is the mesh allocator's free entry.
            abi_call2!(0x8016_2920, this, 0);
        }
    }
    this
}

/// Loads `g3d/mouse_hole.brres` and its single pane.
///
/// # Original
/// `FUN_806FF4C0`, `0x806FF4C0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ff4c0_FUN_806ff4c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - mouse-hole actor; accessor `+0x394`, resource `+0x3B0`, model
///   `+0x3B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `mouse_hole` from `g3d/mouse_hole.brres`, binds it with priority
/// `0x20` and finalises it.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and the bind sequence are explicit.
pub unsafe fn fn_806ff4c0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_383Cu32),
        crate::platform::rel(0x8080_3824u32)
    );
    platform::write_u32(actor + 0x3B0, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3B0, crate::platform::rel(0x8080_383Cu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3B4,
        model_binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);
    abi_call1!(0x8006_90E0, actor + 0x394);
}

/// Tears down the `+0x3C0` sub-object and reports success.
///
/// # Original
/// - Ghidra: `FUN_806ff700` at `0x806FF700` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ff700_FUN_806ff700.c`
///
/// # Arguments
/// * `this` - actor owning the sub-object at `+0x3C0`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x8007F950(this+0x3C0)` (the same reset helper used at `+0x5AC` by
/// [`fn_806e7f20`] and [`fn_806e9250`]).
///
/// # Safety
/// `this` must be a live object with a constructed `+0x3C0` sub-object.
///
/// # Confidence
/// high - the receiver arithmetic, the single call and the literal `li r3,1`
/// are the whole body.
pub unsafe fn fn_806ff700(this: usize) -> u32 {
    // unknown: 0x8007F950 resets one sub-object; the same helper is called on
    // other offsets elsewhere in this module.
    abi_call1!(0x8007_F950, this + 0x3C0);
    1
}


/// Loads `g3d/env_snow.brres` in one of its two six-pane layouts.
///
/// # Original
/// `FUN_8071A400`, `0x8071A400`, 340 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071a400_FUN_8071a400.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - snow environment object; accessor `+0x524`, resource `+0x540`,
///   geometry `+0x544`, variant byte `+0x17B6`, timer `+0x17C0`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// For variant `1` binds `wmy_bgsnow_5/4/3`; otherwise binds
/// `wmy_bgsnow_2/0/1`. It then sets the variant byte, timer and timer word.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both branches and all six pane names are explicit.
pub unsafe fn fn_8071a400(actor: usize) -> u32 {
    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_8B68u32),
        crate::platform::rel(0x8080_8B54u32)
    );
    platform::write_u32(actor + 0x540, resource);

    if (platform::read_u32(actor + 4) & 0xFF) == 1 {
        let pane5 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8B74u32));
        let pane4 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8B84u32));
        let pane3 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8B94u32));
        let mut p3 = crate::platform::GuestLocal::new( [pane3]);
        let mut p4 = crate::platform::GuestLocal::new( [pane4]);
        let mut p5 = crate::platform::GuestLocal::new( [pane5]);
        // observed: seven-argument geometry constructor at +0x544.
        platform::call7(
            0x8000_7BC0,
            (actor + 0x544) as u32,
            p3.as_mut_ptr() as u32,
            p4.as_mut_ptr() as u32,
            p5.as_mut_ptr() as u32,
            0xFFFF_FFFF,
            0x85,
            (actor + 0x524) as u32,
        );
        platform::write_u8(actor + 0x17B6, 1);
    } else {
        let pane2 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8BA4u32));
        let pane0 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8BB4u32));
        let pane1 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8BC4u32));
        let mut p1 = crate::platform::GuestLocal::new( [pane1]);
        let mut p0 = crate::platform::GuestLocal::new( [pane0]);
        let mut p2 = crate::platform::GuestLocal::new( [pane2]);
        platform::call7(
            0x8000_7BC0,
            (actor + 0x544) as u32,
            p1.as_mut_ptr() as u32,
            p0.as_mut_ptr() as u32,
            p2.as_mut_ptr() as u32,
            0xFFFF_FFFF,
            0x85,
            (actor + 0x524) as u32,
        );
        platform::write_u8(actor + 0x17B6, 0);
    }
    platform::write_u32(actor + 0x17C0, platform::read_u32(crate::platform::rel(0x807C_CE98)));
    platform::write_u16(actor + 0x17C4, 0);
    abi_call1!(0x8006_90E0, actor + 0x524);
    1
}

/// Re-synchronises an actor's `+0x544` interface when the frame token changes.
///
/// # Original
/// - Ghidra: `FUN_8071ad90` at `0x8071_AD90` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ad90_FUN_8071ad90.c`
///
/// # Arguments
/// * `this` - live actor; cached token `+0x538`, interface object `+0x544`.
///
/// # Returns
/// Always `1`, matching the `li r3,1` in the epilogue.
///
/// # Side effects
/// Reads the global frame token via `0x8016_A5D0()`; when it differs from
/// `+0x538`, dispatches interface slot `0x10` with `r3 = this + 0x544`.
///
/// # Safety
/// `this` must be live and `+0x544` must hold a valid interface object.
///
/// # Confidence
/// high - the `cmpl` of `+0x538` against the `call0` result, the slot `0x10`
/// load at the `+0x544` vtable and the constant `1` return are explicit.
pub unsafe fn fn_8071ad90(this: usize) -> u32 {
    let current = call0_ret(0x8016_A5D0);
    if platform::read_u32(this + 0x538) != current {
        let interface = platform::read_u32(this + 0x544) as usize;
        abi_call1!(platform::read_u32(interface + 0x10) as usize, this + 0x544);
    }
    1
}

/// Loads `g3d/obj_magmadeco.brres` and its spark-fire effect.
///
/// # Original
/// `FUN_8071AFF0`, `0x8071AFF0`, 308 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071aff0_FUN_8071aff0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - magma decoration object; accessor `+0x524`, resource `+0x540`,
///   effect `+0x544`, variant `+0x12F8`, timer `+0x12FC`, two words
///   `+0x1300`/`+0x1304`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// Opens the BRRES, binds `wmy_sparkfire`, selects one of three timer/word
/// triples from the variant, then calls virtual slot `+0x20` on the class
/// vtable at `+0x60`.
///
/// # Safety
/// `actor` must be live, the resource manager initialised and the variant in
/// `0..=2` for the intended branch.
///
/// # Confidence
/// high - the three-way branch and all data reads are explicit.
pub unsafe fn fn_8071aff0(actor: usize) -> u32 {
    platform::write_u32(actor + 0x12F8, platform::read_u32(actor + 4) & 0xF);

    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0x244,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_8EE0u32),
        crate::platform::rel(0x8080_8EC8u32)
    );
    platform::write_u32(actor + 0x540, resource);

    let model = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8EF0u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call5!(
        0x8000_8440,
        actor + 0x544,
        model_binding.as_mut_ptr() as u32,
        0xFFFF_FFFF,
        0x7F,
        actor + 0x524
    );
    abi_call1!(0x8006_90E0, actor + 0x524);

    let third = platform::read_u32(crate::platform::rel(0x807C_CF00));
    let second = platform::read_u32(crate::platform::rel(0x807C_CF04));
    let first = platform::read_u32(crate::platform::rel(0x807C_CF08));
    let variant = platform::read_i32(actor + 0x12F8);
    if variant == 1 {
        platform::write_u16(actor + 0x12FC, 0x50);
        platform::write_u32(actor + 0x1300, second);
        platform::write_u32(actor + 0x1304, second);
    } else if variant == 2 {
        platform::write_u16(actor + 0x12FC, 0x14);
        platform::write_u32(actor + 0x1300, second);
        platform::write_u32(actor + 0x1304, first);
    } else {
        platform::write_u16(actor + 0x12FC, 0x96);
        platform::write_u32(actor + 0x1300, third);
        platform::write_u32(actor + 0x1304, second);
    }
    actor_method0(actor, 0x20);
    1
}

/// Dispatches virtual slot `0x14` on the `0x544` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_8071b700` at `0x8071B700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b700_FUN_8071b700.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x544`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x544) + 0x14)(this + 0x544)`.
///
/// # Safety
/// `this + 0x544` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_8071b700(this: usize) -> u32 {
    vmethod0(this + 0x544, 0x14);
    1
}

/// Refreshes the `+0x544` sub-object when the cached frame id is stale.
///
/// # Original
/// - Ghidra: `FUN_8071b730` at `0x8071B730` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b730_FUN_8071b730.c`
///
/// # Arguments
/// * `this` - actor with the cached id at `+0x538` and the sub-object at
///   `+0x544`.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x8016A5D0` and, when the id differs, the `+0x10` virtual of
/// `this+0x544`.
///
/// # Safety
/// `this+0x544` must hold a live object with a live vtable.
///
/// # Confidence
/// high - the compare, the `bcctr` dispatch and the constant return are literal.
pub unsafe fn fn_8071b730(this: usize) -> u32 {
    // observed: 0x8016A5D0 takes no arguments; it reads a main.dol cell through
    // r13 and returns the current frame id.
    let current = call0_ret(0x8016_A5D0);
    if platform::read_u32(this + 0x538) != current {
        vmethod0(this + 0x544, 0x10);
    }
    1
}

/// Loads `g3d/lift_turi_ashiba.brres` and binds its three cable panes.
///
/// # Original
/// - Ghidra: `FUN_8071b8e0` at `0x8071B8E0` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b8e0_FUN_8071b8e0.c`
///
/// # Arguments
/// * `this` - cable actor; accessor `+0x4C4`, model holder `+0x4E0`, binding
///   `+0x4E4`.
/// * `rate` - forwarded as the first float of the binder call.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES through `0x800DF180` (storing the resource at `+0x4E0`),
/// binds `lift_turi_ashiba_L/M/R` at `0x807CCF50` through `0x800BC5D0` with
/// `1.0` (`0x807CCF60`) as its second float, then releases the accessor.
///
/// # Safety
/// `this` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings, the pane table, the `1.0` constant and all four calls
/// are explicit; `observed:` Ghidra's two parameters are really the `f1` value
/// and the object, the raw `r4` is never read. The `GQR0` guards in the export
/// are compiler noise.
pub unsafe fn fn_8071b8e0(this: usize, rate: f32) {
    abi_call5!(
        0x8006_90C0,
        this + 0x4C4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader; r4 is the model name
    // and r5 the archive path.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_9244u32),
        crate::platform::rel(0x8080_9228u32)
    );
    platform::write_u32(this + 0x4E0, resource);

    call_f32x2_u32x4(
        0x800B_C5D0,
        rate,
        platform::read_f32(crate::platform::rel(0x807C_CF60)),
        (this + 0x4E4) as u32,
        (this + 0x4C4) as u32,
        (this + 0x4E0) as u32,
        crate::platform::rel(0x807C_CF50),
    );
    abi_call1!(0x8006_90E0, this + 0x4C4);
}

/// Copies the four floats at `0x807CCF68..0x807CCF78` into `this`.
///
/// # Original
/// - Ghidra: `FUN_8071b990` at `0x8071B990` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b990_FUN_8071b990.c`
///
/// # Arguments
/// * `this` - object receiving the record at `+0x318..+0x324`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x320`, `+0x324`, `+0x318` and `+0x31C` from the table words at
/// `+0x14`, `+0x18`, `+0x1C` and `+0x20`.
///
/// # Safety
/// `this + 0x318..+0x327` must be writable.
///
/// # Confidence
/// high - every `lfs`/`stfs` offset and the recomputed `0x807CCF50` base are
/// literal.
pub unsafe fn fn_8071b990(this: usize) {
    let base = crate::platform::rel(0x807C_CF50);
    platform::write_f32(this + 0x320, platform::read_f32(base + 0x14));
    platform::write_f32(this + 0x324, platform::read_f32(base + 0x18));
    platform::write_f32(this + 0x318, platform::read_f32(base + 0x1C));
    platform::write_f32(this + 0x31C, platform::read_f32(base + 0x20));
}

/// Initialises the four `+0xB4`/`+0xD0..+0xD8` shaping fields from the `+4`
/// player nibbles.
///
/// # Original
/// - Ghidra: `FUN_8071ba20` at `0x8071_BA20` (236 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ba20_FUN_8071ba20.c`
///
/// # Arguments
/// * `this` - actor: id word `+4`, output words `+0xB4`/`+0xD0..+0xD8`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes `+0xB4`, `+0xD0`, `+0xD4`, `+0xD8`, calls [`fn_8071b8e0`] and
/// [`fn_8071b990`], then applies two stack vectors through `0x8004_5F40`.
///
/// # Safety
/// `this` must be live and `0x8004_5F40` must take `(this, f32*, f32*)`.
///
/// # Confidence
/// high - the `&0xF` mask with the `<<3`/`<<4` shifts, `420.0`/`-8.0`/`0.0`
/// fields and the two `0x43300000` magic-double conversions are literal; the
/// `*16` vector element is written through `stw` of a GPR, not the `lfd`
/// destination.
pub unsafe fn fn_8071ba20(this: usize) -> u32 {
    let id = platform::read_u32(this + 4);
    let low = id & 0xF;

    platform::write_f32(this + 0xB4, platform::read_f32(crate::platform::rel(0x807C_CF78))); // 420.0
    crate::platform::in_frame(crate::platform::rel(0x8071_B8E0u32), || fn_8071b8e0(this, (low * 8) as f32));
    fn_8071b990(this);

    platform::write_f32(this + 0xD0, ((low + 2) * 8) as f32);
    platform::write_f32(this + 0xD4, platform::read_f32(crate::platform::rel(0x807C_CF68))); // -8.0
    platform::write_f32(this + 0xD8, platform::read_f32(crate::platform::rel(0x807C_CF74))); // 0.0

    let mut zeros = crate::platform::GuestLocal::new( [0.0f32; 2]);
    let mut vector = crate::platform::GuestLocal::new( [((low + 2) * 16) as f32, platform::read_f32(crate::platform::rel(0x807C_CF7C))]);
    abi_call3!(
        0x8004_5F40,
        this,
        zeros.as_mut_ptr() as u32,
        vector.as_mut_ptr() as u32
    );
    1
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_8071f940` at `0x8071F940` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f940_FUN_8071f940.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn fn_8071f940() -> u32 {
    0x8037_7A04
}

/// Writes the actor's position/angles into `+0x7C` and copies them to the model.
///
/// # Original
/// - Ghidra: `FUN_8072D6C0` at `0x8072D6C0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072d6c0_FUN_8072d6c0.c`
///
/// # Arguments
/// * `actor` - live object; position `+0xAC`, angles `+0x100`, model `+0x3F0`,
///   scale `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the transform through `0x80064AF0`/`0x801C0BD0`, applies the three
/// Euler angles and copies position/scale into the model holder.
///
/// # Safety
/// `actor` must be live and its model initialised.
///
/// # Confidence
/// high - this is the standard transform writer shape used throughout the file;
/// the class identity is `// unknown:`, but every call is literal.
pub unsafe fn fn_8072d6c0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + 0x7C) as u32,
    );

    let mut angle = crate::platform::GuestLocal::new( angles[0]);
    abi_call2!(0x8016_ECB0, actor + 0x7C, (angle.as_mut_ptr() as *mut u16) as u32);
    *angle = angles[1];
    abi_call2!(0x8016_EDD0, actor + 0x7C, (angle.as_mut_ptr() as *mut u16) as u32);
    *angle = angles[2];
    abi_call2!(0x8016_EEF0, actor + 0x7C, (angle.as_mut_ptr() as *mut u16) as u32);

    abi_call2!(0x8016_A170, actor + 0x3F0, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
}

/// Loads `g3d/hikari.brres`, binds `hikari` and attaches its light clip.
///
/// # Original
/// `FUN_8072D7A0`, `0x8072D7A0`, 284 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072d7a0_FUN_8072d7a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - light object; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`, clip `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `hikari` at priority `0x224`, creates the `hikari` clip, starts it
/// from the clip word at `+0x430`, applies the time at `0x807CD56C`, then
/// closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane names and both animation calls are explicit.
pub unsafe fn fn_8072d7a0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_CA10u32),
        crate::platform::rel(0x8080_C9FCu32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x8080_CA10u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let clip = abi_call2!(0x8023_A270, actor + 0x3EC, crate::platform::rel(0x8080_CA10u32));
    platform::write_u32(actor + 0x430, clip);
    let mut clip_model = crate::platform::GuestLocal::new( [model]);
    let mut clip_value = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + 0x430,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + 0x3D0,
        0,
        1
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_7800,
        actor + 0x430,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D56C)),
        (actor + 0x3F0) as u32,
        (actor + 0x430) as u32,
    );
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Re-runs the rail pass and reports success.
///
/// # Original
/// - Ghidra: `FUN_80745270` at `0x80745270` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745270_FUN_80745270.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls [`fn_80745550`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the call is literal; the receiver is restored from
/// [`fn_80745550`]'s own export.
pub unsafe fn fn_80745270(actor: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x8074_5550u32), || fn_80745550(actor));
    1
}

/// Writes the actor transform using the per-variant offset pair.
///
/// The variant index (`(flags & 0xFF)`) selects an `(x, y)` offset pair from
/// the interleaved table at `0x80810818`; the rest of the matrix update is the
/// same as [`fn_80744cf0`].
///
/// # Original
/// - Ghidra: `FUN_807452a0` at `0x807452A0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807452a0_FUN_807452a0.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the matrix at `+0x7C` and pushes it to the model at `+0x144`.
///
/// # Safety
/// The model object must be live.
///
/// # Confidence
/// medium - the table stride and the four calls are literal; the offset
/// semantics are `// inferred:` from the two float loads.
pub unsafe fn fn_807452a0(actor: usize) {
    let variant = (platform::read_u32(actor + 4) & 0xFF) as usize;
    let x = platform::read_f32(actor + 0xAC) + platform::read_f32(crate::platform::rel(0x8081_0818) + variant * 8);
    let y = platform::read_f32(actor + 0xB0) + platform::read_f32(crate::platform::rel(0x8081_081C) + variant * 8);
    let z = f32::from_bits(platform::read_u32(actor + 0xB4));
    call_f32x3_u32(0x801C_0BD0, x, y, z, (actor + 0x7C) as u32);

    let angle_x = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x100)]);
    let angle_y = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x102)]);
    let angle_z = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x104)]);
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        angle_x.as_ptr() as u32,
        angle_y.as_ptr() as u32,
        angle_z.as_ptr() as u32
    );
    abi_call2!(0x8016_A170, actor + 0x144, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x144, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x144, 0);
}

/// Applies two per-variant animation parameters to every model node.
///
/// Reads the current variant from `0x80429DD8 + 0x40`, loads one word from
/// `0x808107C8` and one from `0x808107DC`, and hands each to
/// [`fn_80745490`] under slot 1 and 2.
///
/// # Original
/// - Ghidra: `FUN_80745380` at `0x80745380` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745380_FUN_80745380.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two [`fn_80745490`] passes over the model nodes.
///
/// # Safety
/// The model at `+0x144` must be live.
///
/// # Confidence
/// medium - the tables and both calls are literal; the parameter meaning is
/// `// unknown:`.
pub unsafe fn fn_80745380(actor: usize) {
    // `lwz r4,-0x6228(r4)`: `0x80429DD8` holds a pointer; the variant is its
    // word `+0x40`.
    let variant = platform::read_u32(platform::read_u32(0x8042_9DD8) as usize + 0x40) as usize;
    let mut first = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x8081_07C8) + variant * 4)]);
    crate::platform::in_frame(crate::platform::rel(0x8074_5490u32), || fn_80745490(actor, 1, first.as_mut_ptr() as usize));
    let mut second = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x8081_07DC) + variant * 4)]);
    crate::platform::in_frame(crate::platform::rel(0x8074_5490u32), || fn_80745490(actor, 2, second.as_mut_ptr() as usize));
}

/// Binds the `rail_mat` material and applies two per-variant words.
///
/// Fetches the model through `0x80168400`, looks up the `rail_mat` material
/// with `0x8023B760`, clears bit `0x8000` in its flags at `+0x1A8`, and writes
/// the `0x808107F0`/`0x808107F4` pair into `+0x1F8`/`+0x1FC`.
///
/// # Original
/// - Ghidra: `FUN_80745410` at `0x80745410` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745410_FUN_80745410.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor; model at `+0x144`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears one material flag bit and writes two material words.
///
/// # Safety
/// The model must be live and contain a `rail_mat` material.
///
/// # Confidence
/// medium - the material name, the mask and both stores are literal; the
/// variant table's role is inferred.
pub unsafe fn fn_80745410(actor: usize) {
    // `stw r3,0x8(r1)` / `addi r3,r1,8`: the model handle goes by address.
    let model = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + 0x144)]);
    let material = abi_call2!(0x8023_B760, model.as_ptr() as u32, crate::platform::rel(0x8081_0934u32)) as usize;
    platform::write_u32(
        material + 0x1A8,
        platform::read_u32(material + 0x1A8) & 0xFFFF_7FFF,
    );
    let variant = platform::read_u32(platform::read_u32(0x8042_9DD8) as usize + 0x40) as usize;
    platform::write_u32(material + 0x1F8, platform::read_u32(crate::platform::rel(0x8081_07F0) + variant * 8));
    platform::write_u32(material + 0x1FC, platform::read_u32(crate::platform::rel(0x8081_07F4) + variant * 8));
}

/// Writes one value into every node of the actor's model list.
///
/// The list comes from `0x80168400`, its length from `0x8023B8C0` and each
/// entry from `0x8023B860`. An entry with a non-zero link at `+0x3C` is
/// advanced by that link; the resulting node at `+0x20` receives the value
/// through `0x8023D3C0` and is committed with `0x8023CA80`.
///
/// # Original
/// - Ghidra: `FUN_80745490` at `0x80745490` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745490_FUN_80745490.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor; model at `+0x144`.
/// * `slot` - value identifier passed to `0x8023D3C0` (1 or 2).
/// * `value` - pointer to the four-byte value to write.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mutates every node returned by the model list.
///
/// # Safety
/// The model and its node list must be live; `value` must be readable.
///
/// # Confidence
/// medium - the loop, the link arithmetic and the two calls are literal; the
/// NW4R helper identities are inferred.
pub unsafe fn fn_80745490(actor: usize, slot: u32, value: usize) {
    let mut list = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + 0x144)]);
    let mut index = 0u32;
    // The length is asked again before every entry (`bl 0x8023B8C0` in the
    // loop test).
    while index < abi_call1!(0x8023_B8C0, list.as_ptr() as u32) {
        let entry = abi_call2!(0x8023_B860, list.as_ptr() as u32, index) as usize;
        let link = platform::read_u32(entry + 0x3C);
        let base = if link == 0 {
            0
        } else {
            entry + link as usize
        };
        let mut node = crate::platform::GuestLocal::new( base + 0x20);
        let mut argument = crate::platform::GuestLocal::new( [platform::read_u32(value)]);
        abi_call3!(
            0x8023_D3C0,
            (node.as_mut_ptr() as *mut usize) as u32,
            slot,
            argument.as_ptr() as u32
        );
        abi_call2!(0x8023_CA80, (node.as_mut_ptr() as *mut usize) as u32, 0);
        index += 1;
    }
}

/// Loads `g3d/rail.brres` and rebuilds the rail pass.
///
/// The variant index selects a `rail_00`-family name from the table at
/// `0x808109D8`; the model is bound with priority 0, then
/// [`fn_80745380`], [`fn_80745410`] and [`fn_807452a0`] run.
///
/// # Original
/// - Ghidra: `FUN_80745550` at `0x80745550` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745550_FUN_80745550.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor; model at `+0x144`, arena `+0x128`.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Loads a BRRES archive, builds a model and applies the three rail helpers.
///
/// # Safety
/// `actor` must be live and the stage archive at `0x8042A038` loaded.
///
/// # Confidence
/// high - both resource strings, the name table and the three helper calls
/// are literal.
pub unsafe fn fn_80745550(actor: usize) -> u32 {
    let variant = (platform::read_u32(actor + 4) & 0xFF) as usize;
    let mut holder = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_0A50u32),
        crate::platform::rel(0x8081_0A40u32)
    )]);
    let mut model = crate::platform::GuestLocal::new( [abi_call2!(
        0x8023_9E30,
        holder.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_09D8) + variant * 4)
    )]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x144,
        model.as_mut_ptr() as u32,
        actor + 0x128,
        0,
        1,
        0
    );
    abi_call2!(0x8000_F030, actor + 0x144, 0);

    crate::platform::in_frame(crate::platform::rel(0x8074_5380u32), || fn_80745380(actor));
    crate::platform::in_frame(crate::platform::rel(0x8074_5410u32), || fn_80745410(actor));
    crate::platform::in_frame(crate::platform::rel(0x8074_52A0u32), || fn_807452a0(actor));
    1
}

/// Destroys the chikuwa-block actor.
///
/// Closes the model at `+0x144` and the arena at `+0x128` with `-1`, runs the
/// base destructor `0x8006C7F0`, and releases the allocation when `free > 0`.
///
/// # Original
/// - Ghidra: `FUN_80745610` at `0x80745610` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745610_FUN_80745610.c`
///
/// # Arguments
/// * `actor` - the actor being destroyed, or 0.
/// * `free` - free flag; only a positive value calls `0x80162920`.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Two handle closes, the base destructor and an optional free.
///
/// # Safety
/// `actor` must be a live actor or 0.
///
/// # Confidence
/// high - the two closes, the base call and the guarded free are literal.
pub unsafe fn fn_80745610(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8016_A340, actor + 0x144, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + 0x128, 0xFFFF_FFFF);
        abi_call2!(0x8006_C7F0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Releases class `649` (`0x289`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078a3a0` at `0x8078A3A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a3a0_FUN_8078a3a0.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078a3a0(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 649, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 649, this, arg, 0, 0)
    }
}

/// Destroys the broom class, then frees it when `free > 0`.
///
/// # Original
/// - Ghidra: `FUN_8078A410` at `0x8078A410` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a410_FUN_8078a410.c`
///
/// # Arguments
/// - `object`: broom object; null is allowed.
/// - `free`: when `> 0`, the storage is released with `0x80162920`.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and conditionally `0x80162920(object)`.
///
/// # Safety
/// `object` must be null or a live broom instance; `fn_80787ae0` requires the
/// same class layout.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn fn_8078a410(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases class `653` (`0x28d`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078a740` at `0x8078A740` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a740_FUN_8078a740.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078a740(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 653, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 653, this, arg, 0, 0)
    }
}

/// Model/clip binder of the world-map Kameck actor.
///
/// Loads `g3d/kameck.brres` into `+0x60C`, builds the `kameck_broom` pane and its
/// `+0x610` animation object, binds the two ride clips (`ride_wait_broom`,
/// `fly_broom`) at `+0x44C`, hides the `wand_model_root` / `wand_model` nodes,
/// binds the three `fly_wmap_A1/B1/B2` clips at `+0x4BC` and the three
/// `fly_wmap_broom_A1/B1/B2` clips at `+0x564`, and releases the animation
/// accessor.
///
/// # Original
/// - Ghidra: `FUN_8078a8f0` at `0x8078A8F0` (632 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a8f0_FUN_8078a8f0.c`
///
/// # Arguments
/// * `this` - the Kameck world-map actor; `+0x1A0` is its pre-existing `kameck`
///   model handle (read only, set by the constructor chain).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x60C`, `+0x610`, the six clip entries and their per-entry bytes at
/// `+0x480`/`+0x4F0`/`+0x598`, and clears bit `0x100` of the two wand nodes'
/// `+0x14` flag words.
///
/// # Safety
/// `this` must be live and every handle at `+0x1A0`/`+0x1A4`/`+0x60C` readable.
///
/// # Confidence
/// high - every string, clip id, frame value and call argument is literal; there
/// is no `psq` word in the body.
pub unsafe fn fn_8078a8f0(this: usize) {
    // 1./2. Archive handle and the broom model.
    let handle = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_9704u32),
        crate::platform::rel(0x8081_96F0u32),
    );
    platform::write_u32(this + 0x60C, handle);

    let mut broom = crate::platform::GuestLocal::new( abi_call2!(0x8023_9E30, this + 0x60C, crate::platform::rel(0x8081_970Cu32)));
    abi_call6!(
        0x8016_9D90,
        this + 0x610,
        (broom.as_mut_ptr() as *mut u32) as u32,
        this + 0x184,
        0x20,
        1,
        0,
    );

    // 4. Two ride clips at +0x44C, end frame 0.0, current frame 1.0.
    let mut entry = this + 0x44C;
    for i in 0..2usize {
        let mut anim = crate::platform::GuestLocal::new( abi_call2!(
            0x8023_A0B0,
            this + 0x60C,
            platform::read_u32(crate::platform::rel(0x8081_9658) + i * 4),
        ));
        if *anim != 0 {
            let mut model = crate::platform::GuestLocal::new( *broom);
            abi_call5!(
                0x8016_50D0,
                entry,
                (model.as_mut_ptr() as *mut u32) as u32,
                (anim.as_mut_ptr() as *mut u32) as u32,
                this + 0x184,
                0,
            );
            platform::write_u8(
                this + 0x480 + i * 0x38,
                platform::read_u32(crate::platform::rel(0x807C_FB68) + i * 4) as u8,
            );
            call_f32_u32(0x8016_8FE0, 0.0, entry as u32);
            call_f32_u32(0x8016_80E0, 1.0, entry as u32);
        }
        entry += 0x38;
    }
    call_f32_u32x2(0x8016_9F80, 0.0, (this + 0x610) as u32, (this + 0x44C) as u32);

    // 6./7. Hide the two wand nodes.
    let node = crate::platform::GuestLocal::new( abi_call1!(0x8016_8400, this + 0x1A4));
    let hit_root = abi_call2!(0x8023_B200, (node.as_ptr() as *const u32) as u32, crate::platform::rel(0x8081_9720u32));
    if hit_root != 0 {
        let p = hit_root as usize;
        platform::write_u32(p + 0x14, platform::read_u32(p + 0x14) & !0x100);
    }
    let hit_model = abi_call2!(0x8023_B200, (node.as_ptr() as *const u32) as u32, crate::platform::rel(0x8081_9730u32));
    if hit_model != 0 {
        let p = hit_model as usize;
        platform::write_u32(p + 0x14, platform::read_u32(p + 0x14) & !0x100);
    }

    // 8. The two map models.
    let kameck = abi_call2!(0x8023_9E30, this + 0x1A0, crate::platform::rel(0x8081_9704u32));
    let broom2 = abi_call2!(0x8023_9E30, this + 0x60C, crate::platform::rel(0x8081_970Cu32));

    // 9. Three map clips and three broom clips, both from frame 0.0 to 0.0.
    for i in 0..3usize {
        let mut map_anim = crate::platform::GuestLocal::new( abi_call2!(
            0x8023_A0B0,
            this + 0x1A0,
            platform::read_u32(crate::platform::rel(0x8081_9690) + i * 4),
        ));
        if *map_anim != 0 {
            let target = this + 0x4BC + i * 0x38;
            let mut model = crate::platform::GuestLocal::new( kameck);
            abi_call5!(
                0x8016_50D0,
                target,
                (model.as_mut_ptr() as *mut u32) as u32,
                (map_anim.as_mut_ptr() as *mut u32) as u32,
                this + 0x184,
                0,
            );
            platform::write_u8(this + 0x4F0 + i * 0x38, 1);
            call_f32_u32(0x8016_8FE0, 0.0, target as u32);
            call_f32_u32(0x8016_80E0, 0.0, target as u32);
        }

        let mut broom_anim = crate::platform::GuestLocal::new( abi_call2!(
            0x8023_A0B0,
            this + 0x60C,
            platform::read_u32(crate::platform::rel(0x8081_96D8) + i * 4),
        ));
        if *broom_anim != 0 {
            let target = this + 0x564 + i * 0x38;
            let mut model = crate::platform::GuestLocal::new( broom2);
            abi_call5!(
                0x8016_50D0,
                target,
                (model.as_mut_ptr() as *mut u32) as u32,
                (broom_anim.as_mut_ptr() as *mut u32) as u32,
                this + 0x184,
                0,
            );
            platform::write_u8(this + 0x598 + i * 0x38, 1);
            call_f32_u32(0x8016_8FE0, 0.0, target as u32);
            call_f32_u32(0x8016_80E0, 0.0, target as u32);
        }
    }

    // 10. Release the animation accessor.
    abi_call1!(0x800F_2A40, this + 0x610);
}

/// Runs the shared pre-handler and then the two command phases of a scripted
/// screen object.
///
/// The body is the sibling of [`fn_807886e0`]: it first forwards
/// `(this, command, run_first)` to that routine, then gates on the `+0x64`
/// virtual, on `command != -1` and on the `+0x65C` once-only latch, runs the
/// `+0x6C` "start" virtual, performs the `run_first` phase over the interface
/// object at `+0x444`, and finally runs the always-on phase that either
/// finishes the screen (`+0x139 = 1`) or retires the command.
///
/// # Original
/// - Ghidra: `FUN_8078af50` at `0x8078AF50` (464 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078af50_FUN_8078af50.c`
///
/// # Arguments
/// * `this` - screen object; vtable `+0x60`, finished byte `+0x139`,
///   interface object `+0x444`, one-shot latch `+0x65C`, record `+0x660`.
/// * `command` - `-1` returns, `0x63` (99), `0x64` (100), `0x65` (101),
///   `0x68` (104) or `0x69` (105); anything else only sets the finished byte.
/// * `run_first` - non-zero runs the interface phase before the state phase.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to eleven virtual calls on `+0x60`, five `0x80C5xxxx` interface helpers
/// in the first phase, four in the second, one `0x801034E0` report keyed by the
/// global `0x8042A26C` and `[this+0x660]`, and the two `+0x139`/`+0x65C` byte
/// stores.
///
/// # Safety
/// `this` must be a live screen object, `+0x60` and (for `0x64`/`0x68`/`0x69`)
/// `+0x444` must be live, and the `0x80C5xxxx` helpers must be loaded.
///
/// # Confidence
/// high - the gate, all five command arms of both phases and every call target
/// are literal in the raw words; the helpers are address-only and the doc names
/// them by band rather than by behaviour.
pub unsafe fn fn_8078af50(this: usize, command: i32, run_first: i32) {
    crate::platform::in_frame(crate::platform::rel(0x8078_86E0u32), || fn_807886e0(this, command, run_first));

    if actor_method0(this, 0x64) == 0 || command == -1 {
        return;
    }
    if command == 0x68 && platform::read_u8(this + 0x65C) != 0 {
        return;
    }

    actor_method0(this, 0x6C);

    if run_first != 0 {
        match command {
            0x63 => {
                actor_method0(this, 0x68);
            }
            0x64 => {
                abi_call1!(crate::platform::rel(0x80C5_1140), platform::read_u32(this + 0x444));
            }
            0x68 => {
                abi_call1!(crate::platform::rel(0x80C5_11D0), platform::read_u32(this + 0x444));
            }
            0x69 => {
                abi_call1!(crate::platform::rel(0x80C5_1290), platform::read_u32(this + 0x444));
            }
            0x65 => {
                abi_call1!(crate::platform::rel(0x80C5_17F0), platform::read_u32(this + 0x444));
            }
            _ => {}
        }
    }

    // observed: the exported C renders this as `if (param_2 != 99)`; the arm is
    // a plain early exit because command 99 does nothing in the second phase.
    if command == 0x63 {
        return;
    }
    match command {
        0x64 => {
            if abi_call1!(crate::platform::rel(0x80C5_11C0), platform::read_u32(this + 0x444)) != 0 {
                actor_method0(this, 0x68);
            }
        }
        0x68 => {
            if platform::read_u8(this + 0x65C) == 0
                && abi_call1!(crate::platform::rel(0x80C5_11E0), platform::read_u32(this + 0x444)) != 0
            {
                actor_method0(this, 0x68);
                platform::write_u8(this + 0x65C, 1);
            }
        }
        0x69 => {
            if abi_call1!(crate::platform::rel(0x80C5_12A0), platform::read_u32(this + 0x444)) != 0 {
                abi_call2!(
                    0x8010_34E0,
                    platform::read_u32(0x8042_A26C),
                    platform::read_u32(this + 0x660)
                );
                actor_method0(this, 0x68);
            }
        }
        _ => {
            platform::write_u8(this + 0x139, 1);
        }
    }
}

/// Plays one of two broom animation clips and binds the actor to a variant.
///
/// Converts `flag` into a `0`/`1` index, plays the five-second clip through
/// [`fn_80789b80`], resolves the animation name from the two-entry table at
/// `0x80819658` (`"ride_wait_broom"`, `"fly_broom"`), and only when the slot
/// handle is non-null binds `this+0x610` to the variant sub-object at
/// `this + 0x44C + 56 * index`.
///
/// # Original
/// - Ghidra: `FUN_8078b120` at `0x8078B120` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b120_FUN_8078b120.c`
///
/// # Arguments
/// * `this` - actor: layout at `+0x60C`, rider anchor `+0x610`, variant array
///   at `+0x44C`.
/// * `flag` - zero selects index `0`, any non-zero value index `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts an animation, looks up a named layout part, and on success calls
/// `0x801651F0` and `0x80169F80` on the variant.
///
/// # Safety
/// `this` must be a live actor and the name table must hold two valid pointers.
///
/// # Confidence
/// medium - every operand is decoded and the export agrees; the animation-name
/// semantics and the `+0x610`/`+0x44C` sub-object pair are inferred.
pub unsafe fn fn_8078b120(this: usize, flag: u32) {
    // observed: `neg` / `or` / `rlwinm 1,31,31` - 0 when flag == 0, else 1.
    let index = ((flag.wrapping_neg() | flag) >> 31) as usize;

    // observed: f1 = 5.0 (0x807CFB64), r3 = this, r4 = index.
    crate::platform::in_frame(crate::platform::rel(0x8078_9B80u32), || fn_80789b80(5.0, this, index as i32));

    // observed: `lwzx` over the pointer table at 0x80819658.
    let name = platform::read_u32(crate::platform::rel(0x8081_9658) + 4 * index);
    let mut handle = crate::platform::GuestLocal::new( abi_call2!(0x8023_A0B0, this + 0x60C, name));
    if *handle == 0 {
        return;
    }

    // observed: `mulli r0,index,0x38` then `addi 0x44C`.
    let target = this + 0x44C + 56 * index;
    // observed: `stw r3,8(r1)` then `addi r5,r1,8` - the handle slot is an out
    // parameter.
    abi_call4!(
        0x8016_51F0,
        target,
        this + 0x610,
        (handle.as_mut_ptr() as *mut u32) as u32,
        0
    );
    call_f32_u32x2(0x8016_9F80, 5.0, (this + 0x610) as u32, target as u32);
}

/// Configures both emitter panes of one 56-byte slot and forwards the request.
///
/// Two identical groups (host `+0x1A4` with emitter `+0x4BC`, and host `+0x610`
/// with emitter `+0x564`) each push `b` and `c` into the emitter, reset the host
/// and register the emitter with `a`. A positive `b` spawns the `broom` effect
/// through `0x80103410` and stores its handle at `+0x660`; a live `+0x448`
/// forwards the same triple to the sibling `0x80776C80` with `index - 1`.
///
/// # Original
/// - Ghidra: `FUN_8078b1d0` at `0x8078B1D0` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b1d0_FUN_8078b1d0.c`
///
/// # Arguments
/// * `this` - actor owning the two hosts and the `broom` handle.
/// * `index` - slot number; the call sites pass `0` and `1`.
/// * `a`, `b`, `c` - the float triple; the call sites pass all zero, or
///   `a = 5.0` with `b = c = 0.0`. `// unknown:` position, scale or colour.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eight emitter calls, one optional spawn, one handle store and one optional
/// tail call into `0x80776C80`.
///
/// # Safety
/// `this` must be a live actor, the emitters writable and the spawner behind
/// `0x8042A26C` loaded.
///
/// # Confidence
/// medium - every operand and both guards are literal; the meaning of the
/// `a`/`b`/`c` triple and the four emitter contracts are not visible here.
pub unsafe fn fn_8078b1d0(this: usize, index: u32, a: f32, b: f32, c: f32) {
    let emitter = this + index as usize * 56;

    // unknown: 0x801680E0 / 0x80168FE0 set the two emitter values.
    call_f32_u32(0x8016_80E0, b, (emitter + 0x4BC) as u32);
    call_f32_u32(0x8016_8FE0, c, (emitter + 0x4BC) as u32);
    abi_call2!(0x8016_8520, this + 0x1A4, 0);
    call_f32_u32x2(0x8016_9F80, a, (this + 0x1A4) as u32, (emitter + 0x4BC) as u32);

    call_f32_u32(0x8016_80E0, b, (emitter + 0x564) as u32);
    call_f32_u32(0x8016_8FE0, c, (emitter + 0x564) as u32);
    abi_call2!(0x8016_8520, this + 0x610, 0);
    call_f32_u32x2(0x8016_9F80, a, (this + 0x610) as u32, (emitter + 0x564) as u32);

    if platform::read_f32(crate::platform::rel(0x807C_FB60)) < b {
        // unknown: 0x80103410 is the effect spawner; 25 is the effect id and
        // 0x8081973C is the "broom" resource name.
        let handle = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            25,
            this + 0x610,
            crate::platform::rel(0x8081_973Cu32),
            0,
            0
        );
        platform::write_u32(this + 0x660, handle);
    }

    if platform::read_u32(this + 0x448) != 0 {
        // observed: `index - 1` wraps, so slot 0 passes 0xFFFFFFFF.
        call_f32x3_u32x2(
            crate::platform::rel(0x8077_6C80),
            a,
            b,
            c,
            platform::read_u32(this + 0x448),
            index.wrapping_sub(1),
        );
    }
}

/// Registers an unnamed class object with a conditional default block.
///
/// # Original
/// `FUN_8078B460`, `0x8078B460`, 224 bytes,
/// `work/ghidra/rel-d_basesNP/export/8078b460_FUN_8078b460.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x808195A4..0x808195D0` and `0x80832D44/0x80832D48`; calls
/// [`fn_80600160`] with node `0x80832D38`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn fn_8078b460() {
    platform::write_u32(crate::platform::rel(0x8081_95A4), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_95B0), platform::read_u32(crate::platform::rel(0x807C_FB84)));
    platform::write_u32(crate::platform::rel(0x8081_95B4), platform::read_u32(crate::platform::rel(0x807C_FB88)));
    platform::write_u32(crate::platform::rel(0x8081_95B8), platform::read_u32(crate::platform::rel(0x807C_FB8C)));
    fn_80600160(0, crate::platform::rel(0x8078_B540), crate::platform::rel(0x8083_2D38));
    platform::write_u32(crate::platform::rel(0x8083_2D44), platform::read_u32(0x8042_CF84));
    if platform::read_u8(crate::platform::rel(0x8083_2D48)) == 0 {
        platform::write_u32(crate::platform::rel(0x8081_95BC), platform::read_u32(crate::platform::rel(0x807C_FB48)));
        platform::write_u32(crate::platform::rel(0x8081_95C0), platform::read_u32(crate::platform::rel(0x807C_FB4C)));
        platform::write_u32(crate::platform::rel(0x8081_95C4), platform::read_u32(crate::platform::rel(0x807C_FB50)));
        platform::write_u32(crate::platform::rel(0x8081_95C8), platform::read_u32(crate::platform::rel(0x807C_FB54)));
        platform::write_u32(crate::platform::rel(0x8081_95CC), platform::read_u32(crate::platform::rel(0x807C_FB58)));
        platform::write_u32(crate::platform::rel(0x8081_95D0), platform::read_u32(crate::platform::rel(0x807C_FB5C)));
        platform::write_u8(crate::platform::rel(0x8083_2D48), 1);
    }
}

/// Releases class `646` (`0x286`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078b5b0` at `0x8078B5B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b5b0_FUN_8078b5b0.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078b5b0(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 646, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 646, this, arg, 0, 0)
    }
}

/// Releases a destroyed object of the class torn down by [`fn_80787ae0`].
///
/// # Original
/// - Ghidra: `FUN_8078b620` at `0x8078B620` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b620_FUN_8078b620.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the null guard and both calls are literal.
pub unsafe fn fn_8078b620(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases class `650` (`0x28a`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078b7d0` at `0x8078B7D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b7d0_FUN_8078b7d0.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078b7d0(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 650, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 650, this, arg, 0, 0)
    }
}

/// Releases a destroyed object of the same class as [`fn_8078b620`].
///
/// Byte-identical to [`fn_8078b620`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078b840` at `0x8078B840` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b840_FUN_8078b840.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_8078b620`].
pub unsafe fn fn_8078b840(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases class `652` (`0x28c`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078b9f0` at `0x8078B9F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b9f0_FUN_8078b9f0.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078b9f0(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 652, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 652, this, arg, 0, 0)
    }
}

/// Releases a destroyed object of the same class as [`fn_8078b620`].
///
/// Byte-identical to [`fn_8078b620`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078ba60` at `0x8078BA60` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078ba60_FUN_8078ba60.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_8078b620`].
pub unsafe fn fn_8078ba60(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases class `651` (`0x28b`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078bc10` at `0x8078BC10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078bc10_FUN_8078bc10.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078bc10(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 651, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 651, this, arg, 0, 0)
    }
}

/// Releases a destroyed object of the same class as [`fn_8078b620`].
///
/// Byte-identical to [`fn_8078b620`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078bc80` at `0x8078BC80` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078bc80_FUN_8078bc80.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_8078b620`].
pub unsafe fn fn_8078bc80(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases class `647` (`0x287`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078be30` at `0x8078BE30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078be30_FUN_8078be30.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078be30(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 647, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 647, this, arg, 0, 0)
    }
}

/// Releases a destroyed object of the same class as [`fn_8078b620`].
///
/// Byte-identical to [`fn_8078b620`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078beb0` at `0x8078BEB0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078beb0_FUN_8078beb0.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_8078b620`].
pub unsafe fn fn_8078beb0(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases class `648` (`0x288`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078c060` at `0x8078C060` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c060_FUN_8078c060.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078c060(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 648, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 648, this, arg, 0, 0)
    }
}

/// Releases a destroyed object of the same class as [`fn_8078b620`].
///
/// Byte-identical to [`fn_8078b620`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078c0d0` at `0x8078C0D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c0d0_FUN_8078c0d0.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_8078b620`].
pub unsafe fn fn_8078c0d0(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Switches the actor to motion set `3` and loads the mirrored motion record.
///
/// # Original
/// - Ghidra: `FUN_807a6640` at `0x807a6640` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6640_FUN_807a6640.c`
///
/// # Arguments
/// * `actor` - live actor; motion record `+0x318..+0x324`.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls `0x80063F80(actor, 3)` and stores `0.0f` at `+0x320`, `-136.0f` at
/// `+0x324`, `32.0f` at `+0x318` and `272.0f` at `+0x31C`.
///
/// # Safety
/// `actor` must be a live actor with this motion block.
///
/// # Confidence
/// high - the four constants at `0x807D0570..0x807D057C` are `0.0f`,
/// `-136.0f`, `32.0f` and `272.0f` in the REL bytes; only the horizontal
/// component differs from [`fn_807a6430`].
pub unsafe fn fn_807a6640(actor: usize) -> u32 {
    abi_call2!(0x8006_3F80, actor, 3);
    // observed: 0x807D0570 = 0.0f, 0x807D0574 = -136.0f, 0x807D0578 = 32.0f,
    // 0x807D057C = 272.0f.
    platform::write_u32(actor + 0x320, 0x0000_0000);
    platform::write_u32(actor + 0x324, 0xC308_0000);
    platform::write_u32(actor + 0x318, 0x4200_0000);
    platform::write_u32(actor + 0x31C, 0x4388_0000);
    1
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

/// Constructs the object registered at `0x8042A284` (the player class).
///
/// Runs the shared base constructor, installs vtable `0x808218C8` and the
/// three `0x80350078`-tagged sub-blocks at `+0x184`, `+0x294` and `+0x404`
/// (each a ten-word `0.0`/`10.0`/`1.0` record behind a `0x802D0CC0` /
/// `0x802BFF30` initialiser), builds the 12x4 array at `+0x6C8`, installs the
/// `+0x4F8` collision table, clears the two flags at `+0x6C0`/`+0x6C4`, and
/// publishes the huge `-100000.0`/`100000.0` bound pair.
///
/// # Original
/// - Ghidra: `FUN_807be4c0` at `0x807BE4C0` (428 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be4c0_FUN_807be4c0.c`
///
/// # Arguments
/// * `this` - storage for the new object; the caller owns the allocation.
///
/// # Returns
/// `this`, as the C does.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x802D0CC0` twice, `0x802BF3D0`, `0x802BFF30`,
/// `0x802DC9A0` and writes `0x8042A284`, the global player pointer that
/// [`fn_80768680`] and [`fn_80768590`] later read as
/// `0x8042A284 + 0x4F8`.
///
/// # Safety
/// `this` must be a live, aligned object of at least `0x744` bytes.
///
/// # Confidence
/// high - all four shared blocks, every field offset and all six float
/// constants were re-read from the raw words; `0x80834440..0x80834448` are
/// three words of this REL's own bss (copied, not invented).
pub unsafe fn fn_807be4c0(this: usize) -> usize {
    // observed: 0x800F5FD0 is the shared actor base constructor and loses its
    // `this` in the export, exactly as in fn_8075a6c0.
    abi_call1!(0x800F_5FD0, this);

    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
    let ten = platform::read_f32(crate::platform::rel(0x807D_0ACC)); // 10.0
    let one = platform::read_f32(crate::platform::rel(0x807D_0AC8)); // 1.0

    platform::write_u32(this + 0x60, crate::platform::rel(0x8082_18C8));
    platform::write_u32(this + 0x184, 0x8035_0078);
    platform::write_f32(this + 0x1E8, zero);
    platform::write_f32(this + 0x1EC, ten);
    platform::write_f32(this + 0x1F0, zero);
    platform::write_f32(this + 0x1F4, zero);
    platform::write_f32(this + 0x1F8, zero);
    platform::write_f32(this + 0x1FC, zero);
    platform::write_f32(this + 0x200, zero);
    platform::write_f32(this + 0x204, one);
    platform::write_f32(this + 0x208, zero);
    abi_call1!(0x802D_0CC0, this + 0x20C);

    platform::write_u32(this + 0x294, 0x8035_0078);
    platform::write_f32(this + 0x2F8, zero);
    platform::write_f32(this + 0x2FC, ten);
    platform::write_f32(this + 0x300, zero);
    platform::write_f32(this + 0x304, zero);
    platform::write_f32(this + 0x308, zero);
    platform::write_f32(this + 0x30C, zero);
    platform::write_f32(this + 0x310, zero);
    platform::write_f32(this + 0x314, one);
    platform::write_f32(this + 0x318, zero);
    abi_call1!(0x802D_0CC0, this + 0x31C);

    abi_call1!(0x802B_F3D0, this + 0x3A4);

    platform::write_u32(this + 0x404, 0x8035_0078);
    platform::write_f32(this + 0x468, zero);
    platform::write_f32(this + 0x46C, ten);
    platform::write_f32(this + 0x470, zero);
    platform::write_f32(this + 0x474, zero);
    platform::write_f32(this + 0x478, zero);
    platform::write_f32(this + 0x47C, zero);
    platform::write_f32(this + 0x480, zero);
    platform::write_f32(this + 0x484, one);
    platform::write_f32(this + 0x488, zero);
    abi_call1!(0x802B_FF30, this + 0x48C);

    platform::write_f32(this + 0x4B0, zero);
    platform::write_f32(this + 0x4B4, zero);
    platform::write_f32(this + 0x4B8, one);
    // observed: the three words copied into the +0x4C8 vector are the REL's own
    // bss words at 0x80834440..0x80834448 (zero until something writes them).
    platform::write_f32(this + 0x4C8, platform::read_f32(crate::platform::rel(0x8083_4440)));
    platform::write_f32(this + 0x4CC, platform::read_f32(crate::platform::rel(0x8083_4444)));
    platform::write_f32(this + 0x4D0, platform::read_f32(crate::platform::rel(0x8083_4448)));
    platform::write_u32(this + 0x4F8, crate::platform::rel(0x8082_1938));
    platform::write_f32(this + 0x5EC, platform::read_f32(crate::platform::rel(0x807D_0AD0))); // 2400.0

    // unknown: 0x802DC9A0 constructs a 12-element array of 4-byte elements;
    // the callbacks are 0x80601E60 and 0x80601CD0, as in fn_80641d20.
    abi_call5!(
        0x802D_C9A0,
        this + 0x6C8,
        crate::platform::rel(0x8060_1E60u32),
        crate::platform::rel(0x8060_1CD0u32),
        0xC,
        4
    );
    platform::write_u8(this + 0x6C0, 0);
    platform::write_u32(this + 0x6C4, 0);
    platform::write_u32(this + 0x740, 0xFFFF_FFFF);
    platform::write_f32(this + 0x3EC, platform::read_f32(crate::platform::rel(0x807D_0AD4))); // -100000.0
    platform::write_f32(this + 0x3F0, platform::read_f32(crate::platform::rel(0x807D_0AD8))); // 100000.0

    platform::write_u32(0x8042_A284, this as u32);
    this
}

/// Releases the `+0x6C8` array, the `+0x158`/`+0x13C` handles and the object
/// itself, optionally freeing the allocation.
///
/// # Original
/// - Ghidra: `FUN_807be6b0` at `0x807BE6B0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be6b0_FUN_807be6b0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted and returned unchanged.
/// * `flag` - when greater than `0`, the storage is released through
///   `0x80162920`. `ble` at `0x807BE728` skips the call for `flag <= 0`.
///
/// # Returns
/// `this`, so the caller can chain `delete`-style helpers.
///
/// # Side effects
/// Clears the global word `0x8042A284`, runs the array destructor
/// `0x802DCA98(this + 0x6C8, 0x80601CD0, 12, 4)` (twelve elements of four
/// bytes), invalidates both handles with `-1`
/// (`0x8016A340(this + 0x158, -1)`, `0x8016A780(this + 0x13C, -1)`), and calls
/// `0x800F2770(this, 0)`.
///
/// # Safety
/// `this` must be a live object of this class when non-zero; the `+0x6C8`
/// array must hold twelve constructed four-byte elements.
///
/// # Confidence
/// high - the only merge is the second `cmpwi r30,0`, which re-tests the same
/// register already proven non-zero at `0x807BE6B8`, so it is folded; the
/// destructor arguments `12`/`4` are the literal `li r5,12` / `li r6,4`.
pub unsafe fn fn_807be6b0(this: usize, flag: i32) -> usize {
    if this == 0 {
        return this;
    }
    platform::write_u32(0x8042_A284, 0);
    abi_call4!(0x802D_CA98, this + 0x6C8, crate::platform::rel(0x8060_1CD0u32), 12, 4);
    // observed: the second `cmpwi r30,0` at 0x807BE6F8 re-tests `this`, which the
    // entry guard already proved non-zero, so its body is unconditional here.
    abi_call2!(0x8016_A340, this + 0x158, 0xFFFF_FFFFu32);
    abi_call2!(0x8016_A780, this + 0x13C, 0xFFFF_FFFFu32);
    abi_call2!(0x800F_2770, this, 0);
    if flag > 0 {
        abi_call1!(0x8016_2920, this);
    }
    this
}

/// Creates the world-map ribbon screen: state, layout, transforms and two ortho
/// cameras.
///
/// Decodes the parameter word `+0x04` into `+0x4A8`/`+0x4AC`, runs the state
/// body `0x807BEAF0` and the layout builder, registers the screen in the global
/// slot table, seeds the two transform pairs from the `main.dol` `u16` table at
/// `0x803504E0`, initialises the ribbon record, builds orthographic cameras `5`
/// and `6` from the per-course table at `0x80821540`, and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807be750` at `0x807BE750` (580 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be750_FUN_807be750.c`
///
/// # Arguments
/// * `screen` - the screen object; parameters `+0x04`, state `+0x604`,
///   animations `+0x20C`/`+0x31C`, colour block `+0x468..+0x488`,
///   registry id `+0x4A8`, rects `+0x6F8`/`+0x71C`/`+0x720`/`+0x730`,
///   effect handle `+0x740`.
///
/// # Returns
/// `1` - create success.
///
/// # Safety
/// `*(u32*)0x8042AF08` must be a world index in `0..=3`,
/// `*(u8*)0x8042A24D` a course id in `0..=3`, and the two slot tables
/// (`0x80821540`, `0x808215F0`) must be readable.
///
/// # Confidence
/// medium - all 145 words decode and both `main.dol` tables plus all six floats
/// are read; medium because `0x807BEAF0`, `0x807C1220`/`0x807C1380` and
/// `0x80258BD0` stay address-only.
pub unsafe fn fn_807be750(screen: usize) -> u32 {
    let params = platform::read_u32(screen + 4);
    platform::write_u32(screen + 0x4A8, params & 0xF);
    platform::write_u32(screen + 0x4AC, (params >> 4) & 0xF);

    // observed: `0x807BEAF0` is the ten-way state dispatch; it takes `screen`
    // in `r3` even though Ghidra types the call as `void f(void)`.
    abi_call1!(crate::platform::rel(0x807B_EAF0), screen);
    crate::platform::in_frame(crate::platform::rel(0x807B_EF60u32), || fn_807bef60(screen));
    abi_call3!(
        0x8010_2660,
        platform::read_u32(0x8042_A234),
        platform::read_u32(screen + 0x4A8),
        screen
    );

    // 3. transforms. The same `u16` pair feeds both pairs.
    platform::write_u32(screen + 0x20C, 1);
    let world = platform::read_u32(0x8042_AF08) as usize;
    let row = 0x8035_04E0 + world * 12;
    let x = platform::read_u16(row) as f32;
    let z = platform::read_u16(row + 2) as f32;

    platform::write_u16(screen + 0x240, platform::read_u16(screen + 0x240) | 1);
    platform::write_f32(screen + 0x214, x);
    platform::write_f32(screen + 0x218, z);
    // observed: `0x807D0AC8` is 1.0f; `0x807D0ADC` is 20000.0f.
    platform::write_f32(screen + 0x224, platform::read_f32(crate::platform::rel(0x807D_0AC8)));
    platform::write_f32(screen + 0x228, platform::read_f32(crate::platform::rel(0x807D_0ADC)));

    platform::write_u32(screen + 0x31C, 1);
    platform::write_u16(screen + 0x350, platform::read_u16(screen + 0x350) | 1);
    platform::write_f32(screen + 0x324, x);
    platform::write_f32(screen + 0x328, z);
    platform::write_f32(screen + 0x334, platform::read_f32(crate::platform::rel(0x807D_0AC8)));
    platform::write_f32(screen + 0x338, platform::read_f32(crate::platform::rel(0x807D_0ADC)));

    // 4. ribbon/trail seed. `0x80377DC8..D0` is `main.dol` BSS (zero at file
    // level) and is read as the origin triple.
    platform::write_u32(screen + 0x71C, 0);
    platform::write_f32(screen + 0x730, platform::read_f32(0x8037_7DC8));
    platform::write_f32(screen + 0x734, platform::read_f32(0x8037_7DCC));
    platform::write_f32(screen + 0x738, platform::read_f32(0x8037_7DD0));
    platform::write_u32(screen + 0x720, 0);
    platform::write_f32(screen + 0x724, 0.0);
    platform::write_f32(screen + 0x728, 0.0);
    platform::write_u32(screen + 0x72C, 2);
    platform::write_f32(screen + 0x6F8, 0.0);
    platform::write_f32(screen + 0x6FC, 0.0);

    // 5. two orthographic cameras, ids 5 and 6, from the per-course rows.
    let course = platform::read_u8(0x8042_A24D) as usize;
    let camera_a = crate::platform::rel(0x8082_1540) + course * 0x40;
    let camera_b = crate::platform::rel(0x8082_15F0) + course * 0x40;
    for i in 0..2usize {
        let mut holder = crate::platform::GuestLocal::new( [abi_call1!(0x8016_4B20, (i + 5) as u32)]);
        // observed: `0x807D0AC0` is 0.5f, so the half-extent is half the table
        // value; element 0 is 300.0 and element 1 is 170.0.
        let half = platform::read_f32(crate::platform::rel(0x807D_0AC0)) * platform::read_f32(camera_a + 0xA8 + i * 0x20);
        let ratio = platform::read_f32(camera_a + 0xAC + i * 0x20);
        call_f32x6_u32(
            0x8025_3C70,
            half,
            -half,
            -(half * ratio),
            half * ratio,
            platform::read_f32(crate::platform::rel(0x807D_0AC8)),
            platform::read_f32(crate::platform::rel(0x807D_0AE0)),
            holder.as_ptr() as u32,
        );
        abi_call2!(0x8025_3950, holder.as_ptr() as u32, camera_b + i * 0x20);

        // observed: words +0x1C/+0x20/+0x24 of this 44-byte record are never
        // written by this body; mode 2 reads only +0x10..+0x18 and +0x28.
        let mut record = crate::platform::GuestLocal::new( [0u32; 11]);
        record[4] = platform::read_u32(camera_a + 0xBC + i * 0x20);
        record[5] = platform::read_u32(camera_a + 0xC0 + i * 0x20);
        record[6] = platform::read_u32(camera_a + 0xC4 + i * 0x20);
        record[0] = 2;
        record[10] = platform::read_u32(crate::platform::rel(0x807D_0A6C));
        abi_call2!(
            0x8025_39C0,
            holder.as_ptr() as u32,
            record.as_ptr() as u32
        );
    }

    platform::write_u32(screen + 0x740, 0xFFFF_FFFF);
    1
}

/// Formats the `+0x4A8` record plus the constant record `1` into `+0x4F8`.
///
/// # Original
/// - Ghidra: `FUN_807bea40` at `0x807BEA40` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bea40_FUN_807bea40.c`
///
/// # Arguments
/// * `this` - object owning the record word `+0x4A8` and the destination block
///   `+0x4F8`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Builds a two-word record from `0x80164B20([this+0x4A8])` and
/// `0x80164B20(1)`, optionally re-binds both words through `0x80253E20` when
/// `0x8024D5D0()`'s `+0x18` byte is non-zero, renders them into the local
/// 60-byte block with `0x802540B0`, and passes that block to
/// `0x800FE030(16.0, [0x8043A0F4], 1.0, 20000.0, this + 0x4F8, block)`.
///
/// # Safety
/// `this` must be live; `0x80164B20`, `0x80253E20`, `0x802540B0` and
/// `0x800FE030` must be the matching library routines.
///
/// # Confidence
/// high - the record is written at `r1+0xC` then `r1+0x8`, both `0x80253E20`
/// sites take `r4 = 0x801BDEE0()` and the matching half of the pair, and the
/// four `lfs` operands are `0x80821548 = 16.0`, `[0x8043A0F4]` (main.dol
/// global), `0x807D0AC8 = 1.0` and `0x807D0ADC = 20000.0`. The frame is
/// `0x50` bytes: pair at `r1+0x8`, 60-byte scratch at `r1+0x10`.
pub unsafe fn fn_807bea40(this: usize) -> u32 {
    // observed: `r1+0x8` / `r1+0xC` are the two record words and `r1+0x10` is the
    // 60-byte render buffer that `0x802540B0` fills; all three are contiguous.
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 17]);
    let base = scratch.as_mut_ptr();

    scratch[1] = abi_call1!(0x8016_4B20, platform::read_u32(this + 0x4A8));
    scratch[0] = abi_call1!(0x8016_4B20, 1);

    let state = call0_ret(0x8024_D5D0) as usize;
    if platform::read_u8(state + 0x18) != 0 {
        abi_call2!(0x8025_3E20, base.add(1) as u32, call0_ret(0x801B_DEE0));
        abi_call2!(0x8025_3E20, base as u32, call0_ret(0x801B_DEE0));
    }
    abi_call2!(0x8025_40B0, base.add(1) as u32, base.add(2) as u32);

    call_f32x4_u32x2(
        0x800F_E030,
        platform::read_f32(crate::platform::rel(0x8082_1548)), // 16.0
        platform::read_f32(0x8042_A0F4), // main.dol global
        platform::read_f32(crate::platform::rel(0x807D_0AC8)), // 1.0
        platform::read_f32(crate::platform::rel(0x807D_0ADC)), // 20000.0
        (this + 0x4F8) as u32,
        base.add(2) as u32,
    );
    1
}

/// Dispatches the world-map ride's per-state body, then updates the trail.
///
/// The state word `+0x604` selects one of ten bodies (states `3` and `4` are
/// swapped relative to their source order - the jump table at `0x8082187C`
/// maps `3` to `0x807BFB20` and `4` to `0x807BF930`; state `9` runs the state-0
/// body and then feeds weight `1.0` to the trail). Every path falls through to
/// [`fn_807c1220`], then the `+0x6C0` latch is armed once and the
/// [`fn_807c1380`] speed test chooses the `1.0` or `0.3` trail weight.
///
/// # Original
/// - Ghidra: `FUN_807beaf0` at `0x807B_EAF0` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807beaf0_FUN_807beaf0.c`
/// - Raw words: the `cmpli 9` bound and the table load `lwzx` from
///   `0x8082187C` confirm the ten entries; `lwz r0,0x6C0` / `stb 1` and the
///   `0x807C1380` result gate the two trail weights (`0x80821878` = `1.0`,
///   `0x80821558` = `0.3`).
///
/// # Arguments
/// * `this` - the world-map ride object; state `+0x604`, latch `+0x6C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs one state body, [`fn_807c1220`], and up to three
/// [`fn_807bec10`] trail updates; writes the `+0x6C0` latch.
///
/// # Safety
/// `this` must be a live object of the `0x807BF...` family and the selected
/// state body must accept it.
///
/// # Confidence
/// high - the switch bound, the jump-table targets, the latch write and the
/// three trail weights are literal; `0x80821870`/`0x80821874` read `1.0`.
pub unsafe fn fn_807beaf0(this: usize) {
    match platform::read_i32(this + 0x604) {
        0 => crate::platform::in_frame(crate::platform::rel(0x807B_F6B0u32), || fn_807bf6b0(this)),
        1 => {
            abi_call1!(crate::platform::rel(0x807B_F760), this);
        }
        2 => {
            abi_call1!(crate::platform::rel(0x807B_F860), this);
        }
        // observed: jump table 0x80821888 -> 0x807BEB54 -> 0x807BFB20.
        3 => crate::platform::in_frame(crate::platform::rel(0x807B_FB20u32), || fn_807bfb20(this)),
        // observed: jump table 0x8082188C -> 0x807BEB4C -> 0x807BF930.
        4 => crate::platform::in_frame(crate::platform::rel(0x807B_F930u32), || fn_807bf930(this)),
        5 => crate::platform::in_frame(crate::platform::rel(0x807B_FBE0u32), || fn_807bfbe0(this)),
        6 => {
            crate::platform::in_frame(crate::platform::rel(0x807B_FC20u32), || fn_807bfc20(this));
        }
        7 => crate::platform::in_frame(crate::platform::rel(0x807B_FD00u32), || fn_807bfd00(this)),
        8 => crate::platform::in_frame(crate::platform::rel(0x807B_FE20u32), || fn_807bfe20(this)),
        9 => {
            crate::platform::in_frame(crate::platform::rel(0x807B_F6B0u32), || fn_807bf6b0(this));
            // observed: 0x80821870 holds 1.0.
            crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || fn_807bec10(this, crate::platform::rel(0x8082_1870u32) as *const f32));
        }
        _ => {}
    }

    crate::platform::in_frame(crate::platform::rel(0x807C_1220u32), || fn_807c1220(this));

    if platform::read_u8(this + 0x6C0) == 0 {
        // observed: 0x80821874 holds 1.0.
        crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || fn_807bec10(this, crate::platform::rel(0x8082_1874u32) as *const f32));
        platform::write_u8(this + 0x6C0, 1);
    }
    if platform::read_u8(this + 0x6C0) != 0 {
        if fn_807c1380(this) == 0 {
            // observed: 0x80821878 holds 1.0.
            crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || fn_807bec10(this, crate::platform::rel(0x8082_1878u32) as *const f32));
        } else {
            // observed: 0x80821558 holds 0.3.
            crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || fn_807bec10(this, crate::platform::rel(0x8082_1558u32) as *const f32));
        }
    }
}

/// Updates the two-point trail/ribbon of a world-map object.
///
/// Lerps both trail endpoints toward a three-term position sum with the caller's
/// weight, snaps the endpoint back and releases the effect when it moved less
/// than `0.1` units, and allocates the preset-B trail effect (id `0x6D`)
/// otherwise.
///
/// # Original
/// - Ghidra: `FUN_807bec10` at `0x807BEC10` (848 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bec10_FUN_807bec10.c`
///
/// # Arguments
/// * `this` - trail owner; sources `+0x4B0..+0x4C4`, endpoints `+0x4D4..+0x4E8`,
///   previous endpoint `+0x4EC..+0x4F4`, state `+0x6A0`, offsets `+0x6A4`/`+0x730`,
///   effect handle `+0x740`.
/// * `weight` - pointer to the caller-supplied `f32` lag/snap weight.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the six endpoint floats, the three previous-endpoint copies, the effect
/// handle at `+0x740`, and allocates/releases through `0x80105440`/`0x801055D0`.
///
/// # Safety
/// `this` must be live through `+0x740`, `weight` must be readable, and
/// `0x8042A27C` must hold the world-map effect pool when the effect arms run.
///
/// # Confidence
/// medium - the arithmetic, the six stores and both branch conditions are
/// literal; `0x802BE470` is inferred to be the square-root wrapper (its export
/// is `(double)(float)thunk_FUN_802e8620()`, and the only value in `f1` is
/// `0x801C1650`'s squared distance), which makes the `0.1` test a distance test.
pub unsafe fn fn_807bec10(this: usize, weight: *const f32) {
    let t = platform::read_f32(weight as usize);
    let u = platform::read_f32(crate::platform::rel(0x807D_0AC8)) - t; // 1.0 - t

    // observed: remember the previous endpoint B before the lerp.
    platform::write_f32(this + 0x4EC, platform::read_f32(this + 0x4E0));
    platform::write_f32(this + 0x4F0, platform::read_f32(this + 0x4E4));
    platform::write_f32(this + 0x4F4, platform::read_f32(this + 0x4E8));

    // observed: 0x8082154C..0x80821554 are three zero floats in the REL `.data`.
    let zero = [
        platform::read_f32(crate::platform::rel(0x8082_154C)),
        platform::read_f32(crate::platform::rel(0x8082_1550)),
        platform::read_f32(crate::platform::rel(0x8082_1554)),
    ];
    let target_a = [
        platform::read_f32(this + 0x4B0)
            + zero[0]
            + platform::read_f32(this + 0x6A4)
            + platform::read_f32(this + 0x730),
        platform::read_f32(this + 0x4B4)
            + zero[1]
            + platform::read_f32(this + 0x6A8)
            + platform::read_f32(this + 0x734),
        platform::read_f32(this + 0x4B8)
            + zero[2]
            + platform::read_f32(this + 0x6AC)
            + platform::read_f32(this + 0x738),
    ];
    let target_b = [
        platform::read_f32(this + 0x4BC)
            + zero[0]
            + platform::read_f32(this + 0x6A4)
            + platform::read_f32(this + 0x730),
        platform::read_f32(this + 0x4C0)
            + zero[1]
            + platform::read_f32(this + 0x6A8)
            + platform::read_f32(this + 0x734),
        platform::read_f32(this + 0x4C4)
            + zero[2]
            + platform::read_f32(this + 0x6AC)
            + platform::read_f32(this + 0x738),
    ];

    // observed: single-precision lerp, `(old * u) + (target * t)`.
    platform::write_f32(
        this + 0x4D4,
        platform::read_f32(this + 0x4D4) * u + target_a[0] * t,
    );
    platform::write_f32(
        this + 0x4D8,
        platform::read_f32(this + 0x4D8) * u + target_a[1] * t,
    );
    platform::write_f32(
        this + 0x4DC,
        platform::read_f32(this + 0x4DC) * u + target_a[2] * t,
    );
    platform::write_f32(
        this + 0x4E0,
        platform::read_f32(this + 0x4E0) * u + target_b[0] * t,
    );
    platform::write_f32(
        this + 0x4E4,
        platform::read_f32(this + 0x4E4) * u + target_b[1] * t,
    );
    platform::write_f32(
        this + 0x4E8,
        platform::read_f32(this + 0x4E8) * u + target_b[2] * t,
    );

    // observed: squared distance (f64) in f1, then the float-rounded square
    // root wrapper; `fcmpu f1,f0` at 0x807BEE58 compares the double result.
    let distance_squared =
        call_u32x2_f64(0x801C_1650, (this + 0x4EC) as u32, (this + 0x4E0) as u32);
    let distance = call_f64_f64(0x802B_E470, distance_squared);

    // observed 0x807C1470: `cntlzw(x - 3)` + `rlwinm 27,5,31` is `x == 3`.
    let may_trail = platform::read_u32(this + 0x6A0) == 3; // 0x807C1470
    if distance < platform::read_f32(crate::platform::rel(0x807D_0AF0)) as f64 {
        // 0.1: snap back to the previous endpoint and release the effect.
        platform::write_f32(this + 0x4E0, platform::read_f32(this + 0x4EC));
        platform::write_f32(this + 0x4E4, platform::read_f32(this + 0x4F0));
        platform::write_f32(this + 0x4E8, platform::read_f32(this + 0x4F4));
        if may_trail && platform::read_i32(this + 0x740) >= 0 {
            abi_call2!(0x8010_55D0, platform::read_u32(0x8042_A27C), platform::read_u32(this + 0x740));
            platform::write_i32(this + 0x740, -1);
        }
    } else if may_trail && platform::read_i32(this + 0x740) < 0 {
        // observed: preset-B world-map effect pool, id 0x6D, anchored at +0x4B0.
        let handle = abi_call6!(
            0x8010_5440,
            platform::read_u32(0x8042_A27C),
            0x6Du32,
            0u32,
            this + 0x4B0,
            1u32,
            1u32
        );
        platform::write_i32(this + 0x740, handle as i32);
    }
}

/// Rebuilds the 0x807BE screen: rotates the source transform block, binds two
/// layout owners plus a third clip owner, republishes both transform blocks,
/// emits the two rectangles and the colour block, and drives both animation
/// owners.
///
/// The `+0x4C8..+0x4E8` block is copied to `+0x1E8..+0x208` rotated by three
/// floats (`+0x1E8..+0x1FC` receive `+0x4D4..+0x4E8`, `+0x200..+0x208` receive
/// `+0x4C8..+0x4D0`); `+0x628..+0x63C` is copied straight to `+0x2F8..+0x30C`.
/// In the "wide" arm (`0x800B54B0` returns 0) both animation owners receive
/// `0x802D1210(obj, 1, 0.0, 0.5*(E - n4), A, n4)` with `n4 = 4*(n>>2)` and
/// `n = (int)(A * D/C)`; in the "narrow" arm the raw counts are published.
///
/// # Original
/// - Ghidra: `FUN_807bef60` at `0x807BEF60` (1,096 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bef60_FUN_807bef60.c`
///
/// # Arguments
/// * `this` - the screen object: layout owner A `+0x184`, animation A `+0x20C`
///   and its clip list `+0x244`, owner B `+0x294` with clip `+0x354`,
///   animation B `+0x31C`, rects `+0x3A4`/`+0x48C`, third owner `+0x404`,
///   registry id `+0x4A8`, colour block `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both transform copies, both count pairs (`+0x214`/`+0x218`,
/// `+0x324`/`+0x328`), both dirty flags (`+0x240`, `+0x350`), the colour block
/// `+0x468..+0x488`, and calls `0x802BE880`, `0x802C6C70`, `0x802D1210`,
/// `0x802BF420`, `0x802BFFF0`, `0x802C0150`.
///
/// # Safety
/// `this` and `[0x8042A480]` must be live; the four owners at `+0x184`,
/// `+0x294`, `+0x3A4` and `+0x404` are dispatched through `ptr_at`.
///
/// # Confidence
/// medium - every offset, copy and constant is literal. The wave-143 prose
/// listed four layout owners and left their pane roles open; this body
/// transcribes the calls without assigning a role to `0x802D1210`'s argument
/// tail, which is why the row is `medium` rather than `high`.
pub unsafe fn fn_807bef60(this: usize) {
    // observed: +0x4C8..+0x4E8 -> +0x1E8..+0x208, rotated by three floats.
    for index in 0..9usize {
        let source = this + 0x4C8 + ((index + 3) % 9) * 4;
        let word = platform::read_u32(source);
        platform::write_u32(this + 0x1E8 + index * 4, word);
    }
    for index in 0..6usize {
        let word = platform::read_u32(this + 0x628 + index * 4);
        platform::write_u32(this + 0x2F8 + index * 4, word);
    }
    for index in 0..3usize {
        let word = platform::read_u32(this + 0x4C8 + index * 4);
        platform::write_u32(this + 0x310 + index * 4, word);
    }

    let mut handle = crate::platform::GuestLocal::new( [abi_call1!(0x8016_4B20, platform::read_u32(this + 0x4A8))]);
    let vtable = platform::read_u32(this + 0x184) as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x184);
    abi_call2!(0x802B_E880, this + 0x184, handle.as_mut_ptr());

    let a = platform::read_u16(0x8035_04E0) as f32;
    let b = platform::read_u16(0x8035_04E2) as f32;
    let c = platform::read_u16(0x8035_04EC) as f32;
    let d = platform::read_u16(0x8035_04EE) as f32;

    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
    let settings = call0_ret(0x800B_54B0) as u8;
    if settings == 0 {
        // "wide" arm: shrink both animations to a multiple of four texels.
        let holder = platform::read_u32(0x8042_A480) as usize;
        let frame = platform::read_u32(holder) as usize;
        let e = platform::read_u16(frame + 6) as f32;
        let n = (a * (d / c)) as i32;
        let n4 = (n / 4) as f32 * platform::read_f32(crate::platform::rel(0x807D_0AF4)); // 4.0
        let f = platform::read_f32(crate::platform::rel(0x807D_0AC0)) * (e - n4); // 0.5
        call_f32x4_u32x2(
            0x802D_1210,
            zero,
            f,
            a,
            n4,
            (this + 0x20C) as u32,
            1u32,
        );
        call_f32x4_u32x2(
            0x802D_1210,
            zero,
            f,
            a,
            n4,
            (this + 0x31C) as u32,
            1u32,
        );
    } else {
        // "narrow" arm: publish the raw rectangle counts.
        let flags = platform::read_u16(this + 0x240);
        platform::write_u16(this + 0x240, flags | 1);
        let flags = platform::read_u16(this + 0x350);
        platform::write_u16(this + 0x350, flags | 1);
        platform::write_f32(this + 0x214, c);
        platform::write_f32(this + 0x218, d);
        platform::write_f32(this + 0x324, c);
        platform::write_f32(this + 0x328, d);
    }

    // observed: animation owner A is ticked at 16.0 and its clip list run.
    let rate = platform::read_f32(crate::platform::rel(0x8082_1548)); // 16.0
    call_f32_u32(0x802C_6C70, rate, (this + 0x20C) as u32);
    let clip_vtable = platform::read_u32(this + 0x244) as usize;
    abi_call2!(
        ptr_at(clip_vtable + 0x10),
        this + 0x20C,
        handle.as_mut_ptr()
    );

    handle[0] = abi_call1!(0x8016_4B20, 3u32);
    let vtable = platform::read_u32(this + 0x294) as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x294);
    abi_call2!(0x802B_E880, this + 0x294, handle.as_mut_ptr());
    call_f32_u32(0x802C_6C70, rate, (this + 0x31C) as u32);
    let clip_vtable = platform::read_u32(this + 0x354) as usize;
    abi_call2!(
        ptr_at(clip_vtable + 0x10),
        this + 0x31C,
        handle.as_mut_ptr()
    );

    let mut rect_handle = crate::platform::GuestLocal::new( [abi_call1!(0x8016_4B20, 1u32)]);
    let holder = platform::read_u32(0x8042_A480) as usize;
    let frame = platform::read_u32(holder) as usize;
    let e = platform::read_u16(frame + 6) as f32;
    let f = platform::read_u16(frame + 4) as f32;
    let scaled = if call0_ret(0x800B_54B0) as u8 == 0 {
        f
    } else {
        call_f32_i32(0x802D_CC4C, f * platform::read_f32(0x8042_8750)) as u32 as f32
    };
    call_f32x4_u32(0x802B_F420, e, zero, zero, scaled, (this + 0x3A4) as u32);
    call_f32x4_u32(0x802B_FFF0, zero, zero, f, e, (this + 0x48C) as u32);

    // observed: colour block: 0, 0, 6000, 0, 0, 0, 0, 1, 0.
    platform::write_f32(this + 0x468, zero);
    platform::write_f32(this + 0x46C, zero);
    platform::write_f32(this + 0x470, platform::read_f32(crate::platform::rel(0x807D_0AF8))); // 6000.0
    platform::write_f32(this + 0x474, zero);
    platform::write_f32(this + 0x478, zero);
    platform::write_f32(this + 0x47C, zero);
    platform::write_f32(this + 0x480, zero);
    platform::write_f32(this + 0x484, platform::read_f32(crate::platform::rel(0x807D_0AC8))); // 1.0
    platform::write_f32(this + 0x488, zero);

    abi_call2!(0x802C_0150, this + 0x48C, rect_handle.as_ptr());
    let vtable = platform::read_u32(this + 0x3A4) as usize;
    abi_call2!(
        ptr_at(vtable + 0x28),
        this + 0x3A4,
        rect_handle.as_ptr()
    );
    let vtable = platform::read_u32(this + 0x404) as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x404);
    abi_call2!(0x802B_E880, this + 0x404, rect_handle.as_ptr());
}


/// Snapshots the actor's start position and arms the interpolation state.
///
/// # Original
/// - Ghidra: `FUN_807bf560` at `0x807bf560` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf560_FUN_807bf560.c`
///
/// # Arguments
/// * `actor` - object built by the `0x807BF...` family; position at
///   `+0x4BC..+0x4C4`, saved copy at `+0x610..+0x618`, extra word `+0x5EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the float constant at `0x807D0A6C` into `+0x60C` and `+0x620`, the
/// position `+0x4BC..+0x4C4` into `+0x610..+0x618`, `+0x5EC` into `+0x61C`,
/// and sets the state word `+0x608` to `1`.
///
/// # Safety
/// `actor` must point to at least `0x624` writable bytes.
///
/// # Confidence
/// high - all seven stores and the constant address are literal; the constant
/// is copied as a raw word because the C does not convert it.
pub unsafe fn fn_807bf560(actor: usize) {
    let constant = platform::read_u32(crate::platform::rel(0x807D_0A6C));
    platform::write_u32(actor + 0x60C, constant);
    platform::write_u32(actor + 0x620, constant);
    platform::write_u32(actor + 0x610, platform::read_u32(actor + 0x4BC));
    platform::write_u32(actor + 0x614, platform::read_u32(actor + 0x4C0));
    platform::write_u32(actor + 0x618, platform::read_u32(actor + 0x4C4));
    platform::write_u32(actor + 0x61C, platform::read_u32(actor + 0x5EC));
    platform::write_u32(actor + 0x608, 1);
}

/// Rebuilds both position triples from the aim reach and angle.
///
/// The reach is `+0x6FC + 2400.0`; the angle is
/// `0x807D0B08 (0.7111111) * 0x80821544 (28.0)`. The cosine term is added to
/// the z pair (`+0x4B8`, `+0x630`) and the sine term to the y pair (`+0x4B4`,
/// `+0x62C`); the x pair copies `+0x4BC`/`+0x634` with `0.0` added.
///
/// # Original
/// - Ghidra: `FUN_807bf5a0` at `0x807B_F5A0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807bf5a0_FUN_807bf5a0.c`
/// - Raw words: the export's `ldexpf`/`GQR` lines are the `psq_st`/`psq_l`
///   register saves (GQR0 scalar `f32`), not arithmetic. `lfs 0x1540(r5)` is
///   `2400.0`, `lfs 0x4(r4)` is `28.0`; `fmuls f2,f31,f1` (first call,
///   `0x80237C40`) lands in `0x4B8`/`0x630` and `fmuls f4,f31,f1` (second
///   call, `0x80237BD0`) lands in `0x4B4`/`0x62C`.
///
/// # Arguments
/// * `this` - object whose aim reach is `+0x6FC`; source triples
///   `+0x4BC..+0x4C4` and `+0x634..+0x63C`; outputs `+0x4B0..+0x4B8` and
///   `+0x628..+0x630`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six floats.
///
/// # Safety
/// `this` must expose all twelve floats and both trig helpers must be callable.
///
/// # Confidence
/// medium - every load, store and constant is literal; which of
/// `0x80237BD0`/`0x80237C40` is sine follows the `fn_807669b0` convention
/// (sine feeds the rotated axis), and the axis assignment here is read directly
/// from the store order.
pub unsafe fn fn_807bf5a0(this: usize) {
    let reach = platform::read_f32(this + 0x6FC) + platform::read_f32(crate::platform::rel(0x8082_1540)); // 2400.0
    let angle = platform::read_f32(crate::platform::rel(0x807D_0B08)) * platform::read_f32(crate::platform::rel(0x8082_1544)); // 28.0
    // inferred: 0x80237C40 is the cosine helper (it feeds the z pair).
    let cosine = f32_of_f32(0x8023_7C40, angle);
    // inferred: 0x80237BD0 is the sine helper (it feeds the y pair).
    let sine = f32_of_f32(0x8023_7BD0, angle);
    let dy = reach * sine;
    let dz = reach * cosine;
    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0

    platform::write_f32(this + 0x4B0, platform::read_f32(this + 0x4BC) + zero);
    platform::write_f32(this + 0x4B4, platform::read_f32(this + 0x4C0) + dy);
    platform::write_f32(this + 0x4B8, platform::read_f32(this + 0x4C4) + dz);
    platform::write_f32(this + 0x628, platform::read_f32(this + 0x634) + zero);
    platform::write_f32(this + 0x62C, platform::read_f32(this + 0x638) + dy);
    platform::write_f32(this + 0x630, platform::read_f32(this + 0x63C) + dz);
}

/// Re-samples the ride pose on a fresh state and always runs the tail update.
///
/// States `0` and `1` of `+0x608` reach the body (state `0` first snapshots the
/// start pose through [`fn_807bf560`]); every other state skips the body and
/// runs only the tail call `0x807BF5A0`. The body resolves the shared context
/// object from `0x8042A1A0` and samples its `+0x29C` record twice through
/// [`fn_8079a310`] and [`fn_8079a330`], publishing the first sample to
/// `+0x4BC..+0x4C4` and the second to `+0x634..+0x63C`.
///
/// # Original
/// - Ghidra: `FUN_807bf6b0` at `0x807B_F6B0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf6b0_FUN_807bf6b0.c`
///
/// # Arguments
/// * `this` - the ride actor; state `+0x608`, position `+0x4BC..+0x4C4`,
///   second sample `+0x634..+0x63C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_807bf560`] on state `0`, writes the two three-word samples, and
/// always calls `0x807BF5A0(this)` (not yet translated; it is the family's
/// per-frame update).
///
/// # Safety
/// `this` must be a live actor with at least `0x640` writable bytes and
/// `0x8042A1A0` must hold a live context object whose `+0x29C` record is live.
///
/// # Confidence
/// high - the two-state gate, both sample calls (`&local, context` in `r3`/`r4`)
/// and the six word stores are literal; the shared tail is unconditional on the
/// `beq` at `0x807BF6E0`, exactly as `fn_807bfe20` models it.
pub unsafe fn fn_807bf6b0(this: usize) {
    let context = platform::read_u32(0x8042_A1A0);
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    }

    let mut pose = crate::platform::GuestLocal::new( [0u32; 3]);
    fn_8079a310(pose.as_mut_ptr() as usize, context as usize);
    platform::write_u32(this + 0x4BC, pose[0]);
    platform::write_u32(this + 0x4C0, pose[1]);
    platform::write_u32(this + 0x4C4, pose[2]);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    fn_8079a330(sample.as_mut_ptr() as usize, context as usize);
    platform::write_u32(this + 0x634, sample[0]);
    platform::write_u32(this + 0x638, sample[1]);
    platform::write_u32(this + 0x63C, sample[2]);

    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Follows a tracked actor and publishes the smoothed ride position.
///
/// States `0`/`1` of `+0x608` run the body (state `0` first snapshots the pose
/// through [`fn_807bf560`]); every other state skips to the tail. The actor
/// behind `+0x5F0` is resolved with `0x80162D00`; its position `+0xAC..+0xB4`
/// (plus the offset triple at `+0x5F4` when that pointer is non-null) is
/// written into `+0x4BC..+0x4C4`. With byte `+0x624` clear the write goes
/// through `0x80160AE0(0.1, 5.0, 1.0, &+0x4BC, &local)`, otherwise the three
/// floats are copied directly. [`fn_807bf5a0`] always runs last.
///
/// # Original
/// - Ghidra: `FUN_807bf760` at `0x807B_F760` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf760_FUN_807bf760.c`
/// - Raw words: the state gate is `lwz 0x608` + `cmpi 0/1` + `beq` to the tail;
///   the constant base is `0x807D0A68`, so the three `lfs` are `+0x88`
///   (`0x807D0AF0`, `0.1`), `+0xA4` (`0x807D0B0C`, `5.0`) and `+0x60`
///   (`0x807D0AC8`, `1.0`); `addi r3,r30,0x4BC` / `addi r4,r1,8` fix the
///   destination/source pair; the else arm is three `stfs` to `+0x4BC`.
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, target `+0x5F0`, offset `+0x5F4`,
///   position `+0x4BC..+0x4C4`, direct-copy flag `+0x624`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the target actor and writes `+0x4BC..+0x4C4`, then runs
/// [`fn_807bf5a0`].
///
/// # Safety
/// `this` must be live and `0x80162D00` must return a valid actor whose
/// `+0xAC..+0xB4` is readable whenever the body runs.
///
/// # Confidence
/// high - the state gate, the three tuning constants, the offset add and the
/// direct-copy arm are literal; the `0x80160AE0` destination/source order
/// matches the already-translated [`fn_807bfd00`].
pub unsafe fn fn_807bf760(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
        return;
    }

    let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x5F0)) as usize;
    if target != 0 {
        let mut position = crate::platform::GuestLocal::new( [
            platform::read_f32(target + 0xAC),
            platform::read_f32(target + 0xB0),
            platform::read_f32(target + 0xB4),
        ]);
        let offset = platform::read_u32(this + 0x5F4) as usize;
        if offset != 0 {
            position[0] += platform::read_f32(offset);
            position[1] += platform::read_f32(offset + 4);
            position[2] += platform::read_f32(offset + 8);
        }

        if platform::read_u8(this + 0x624) == 0 {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x807D_0AF0)), // 0.1
                platform::read_f32(crate::platform::rel(0x807D_0B0C)), // 5.0
                platform::read_f32(crate::platform::rel(0x807D_0AC8)), // 1.0
                (this + 0x4BC) as u32,
                position.as_mut_ptr() as u32,
            );
        } else {
            platform::write_f32(this + 0x4BC, position[0]);
            platform::write_f32(this + 0x4C0, position[1]);
            platform::write_f32(this + 0x4C4, position[2]);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
}

/// Measures the pending ride target and releases it on arrival.
///
/// States `0`/`1` of `+0x608` run the body (state `0` first snapshots through
/// [`fn_807bf560`]); every other state skips to the tail. While `+0x5F4` is
/// set, `0x80160AE0` is fed either the triple at `0x808215B4..0x808215BC`
/// (`0.1`, `10.0`, `1.0`) when `+0x71C` is null, or the three floats behind
/// `+0x71C`; it writes `+0x4BC..+0x4C4`. When the returned length, as `f32`,
/// is within `FLT_EPSILON` of zero, `+0x5F4` and `+0x71C` are cleared.
/// [`fn_807bf5a0`] always runs last.
///
/// # Original
/// - Ghidra: `FUN_807bf860` at `0x807B_F860` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf860_FUN_807bf860.c`
/// - Raw words: `lis/addi 0x8082,0x1540` makes the constant triple `+0x74`,
///   `+0x78`, `+0x7C` (`0x808215B4/B8/BC`); `lfs r0,0xB10(0x807D)` is
///   `1.1920929e-7`; the compare is `fabs` + `frsp` + `fcmpo` + `cror 2,0,2`
///   + `rlwinm ... 3,31,31` + `beq`, i.e. `<=`; the two clears are `stw 0` to
///   `+0x5F4` and `+0x71C`. `r3 = this+0x4BC` and `r4 = [+0x5F4]` fix the
///   `0x80160AE0` destination/source pair, which Ghidra omits.
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, gate `+0x5F4`, anchor `+0x71C`,
///   position `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Possibly one `0x80160AE0` measure (which rewrites `+0x4BC..+0x4C4`), two
/// clears, and always one [`fn_807bf5a0`] call.
///
/// # Safety
/// `this` must be live; the `+0x5F4` and `+0x71C` triples must be readable
/// whenever they are non-null.
///
/// # Confidence
/// high - the state gate, both constant sources, the `FLT_EPSILON` fold and the
/// two clears are literal; the source pointer is the still-live `r4`.
pub unsafe fn fn_807bf860(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
        return;
    }

    if platform::read_u32(this + 0x5F4) != 0 {
        let anchor = platform::read_u32(this + 0x71C) as usize;
        let distance = if anchor == 0 {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x8082_15B4)), // 0.1
                platform::read_f32(crate::platform::rel(0x8082_15B8)), // 10.0
                platform::read_f32(crate::platform::rel(0x8082_15BC)), // 1.0
                (this + 0x4BC) as u32,
                platform::read_u32(this + 0x5F4),
            )
        } else {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(anchor),
                platform::read_f32(anchor + 4),
                platform::read_f32(anchor + 8),
                (this + 0x4BC) as u32,
                platform::read_u32(this + 0x5F4),
            )
        };

        if (distance as f32).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_u32(this + 0x5F4, 0);
            platform::write_u32(this + 0x71C, 0);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
}

/// Advances the `cobKoopaShip` ride interpolation state machine.
///
/// State `0` snapshots the start pose through [`fn_807bf560`] and switches to
/// state `2` unless the saved speed `+0x5EC` is still the `2750.0` sentinel.
/// States `0` and `1` drive the parameter block at `+0x60C` with
/// `0x8015F140(1.0, 0.03, 0.07, 0.015, +0x60C)` and complete when
/// `|+0x60C - 1.0| <= FLT_EPSILON`. State `2` either runs
/// `0x8015F140(1.0, 0.05, 0.09, 0.03, +0x60C)` when the byte at `0x80821568`
/// is clear, or ramps `+0x620` by `1 / 30` and feeds the `0x807BE3D0` ease
/// curve into `+0x60C`; it then drives `0x801610B0`, republishes the speed
/// `+0x5EC = +0x61C + +0x60C * (2750.0 - +0x61C)` and runs the same completion
/// test. Every path ends in `0x807BF5A0`.
///
/// # Original
/// - Ghidra: `FUN_807bf930` at `0x807BF930` (488 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf930_FUN_807bf930.c`
///
/// # Arguments
/// * `this` - the ship ride actor; state `+0x608`, active word `+0x5F4`,
///   parameter block `+0x60C`, matrix `+0x610`, speed `+0x5EC`, history
///   `+0x61C`, accumulator `+0x620`, pose source `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5EC`, `+0x5F4`, `+0x608`, `+0x60C` and `+0x620`, runs up to
/// three `0x8015F140`/`0x801610B0`/`0x807BE3D0` calls and the `0x807BF5A0`
/// tail.
///
/// # Safety
/// `this` must be a live actor with at least `0x624` bytes.
///
/// # Confidence
/// high - the state ladder, the `2750.0` (`0x8082155C`) sentinel, the two
/// tint tuples, the `30` (`0x8082156C`) ramp divisor and the
/// `|anim - 1.0| <= 0x807D0B10` completion folds are literal; the export
/// swaps the two `0x8015F140` argument tuples (`0x807BF9A4` and `0x807BFA78`)
/// and drops the `f2` operand of `0x80070BA0`-style calls, so the words were
/// used. The `0x807BE3D0` second argument (`0.2` at `0x807D0B20`) is loaded
/// but never read, as in the translated sibling [`fn_807bfe20`].
pub unsafe fn fn_807bf930(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
        if platform::read_f32(this + 0x5EC) != 2750.0 {
            platform::write_i32(this + 0x608, 2);
            abi_call1!(crate::platform::rel(0x807B_F5A0), this);
            return;
        }
    } else if state == 2 {
        if platform::read_i32(this + 0x5F4) == 0 {
            abi_call1!(crate::platform::rel(0x807B_F5A0), this);
            return;
        }

        if platform::read_u8(crate::platform::rel(0x8082_1568)) == 0 {
            call_f32x4_u32(0x8015_F140, 1.0, 0.05, 0.09, 0.03, (this + 0x60C) as u32);
        } else {
            // observed: fctiwz truncates the 30.0 at 0x8082156C to an int.
            let frames = platform::read_f32(crate::platform::rel(0x8082_156C)) as i32;
            let value = platform::read_f32(this + 0x620) + 1.0 / frames as f32;
            platform::write_f32(this + 0x620, value);
            let eased = crate::platform::guest_fn!(crate::platform::rel(0x807B_E3D0usize), fn(f64, f64, u32) -> f64)(value as f64, platform::read_f32(crate::platform::rel(0x807D_0B20usize)) as f64, 0) as f32;
            platform::write_f32(this + 0x60C, eased);
        }

        let anim = platform::read_f32(this + 0x60C);
        call_f32_u32x3(
            0x8016_10B0,
            anim,
            (this + 0x610) as u32,
            platform::read_u32(this + 0x5F4),
            (this + 0x4BC) as u32,
        );
        let base = platform::read_f32(this + 0x61C);
        platform::write_f32(this + 0x5EC, base + anim * (2750.0 - base));
        if (anim - 1.0).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_i32(this + 0x5F4, 0);
        }
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    } else if state != 1 {
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    }

    // State 0 with the untouched sentinel speed, and state 1.
    if platform::read_i32(this + 0x5F4) != 0 {
        call_f32x4_u32(0x8015_F140, 1.0, 0.03, 0.07, 0.015, (this + 0x60C) as u32);
        call_f32_u32x3(
            0x8016_10B0,
            platform::read_f32(this + 0x60C),
            (this + 0x610) as u32,
            platform::read_u32(this + 0x5F4),
            (this + 0x4BC) as u32,
        );
        if (platform::read_f32(this + 0x60C) - 1.0).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_i32(this + 0x5F4, 0);
        }
    }
    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Integrates the two position triples by the pending step and clears the step.
///
/// States `0` and `1` of `+0x608` reach the body (state `0` first arms the ride
/// through [`fn_807bf560`]); every other state returns immediately. The body
/// adds the pending step `+0x5F8..+0x600` to both the `+0x4B0..+0x4B8` and the
/// `+0x4BC..+0x4C4` triples, then resets the step from the zero vector
/// `0x80377DC8..0x80377DD0`.
///
/// # Original
/// - Ghidra: `FUN_807bfb20` at `0x807B_FB20` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfb20_FUN_807bfb20.c`
///
/// # Arguments
/// * `this` - the ride actor; state `+0x608`, previous position
///   `+0x4B0..+0x4B8`, current position `+0x4BC..+0x4C4`, pending step
///   `+0x5F8..+0x600`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_807bf560`] on state `0` and writes six floats plus the three-word
/// step.
///
/// # Safety
/// `this` must be a live actor with at least `0x604` writable bytes.
///
/// # Confidence
/// high - the six `fadds` pairs, the three reset loads from
/// `0x80377DC8..0x80377DD0` (the family's zero vector, a `main.dol` cell copied
/// as raw words because its value is not in the REL image) and the early
/// `bclr` for the other states are literal.
pub unsafe fn fn_807bfb20(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        return;
    }

    let dx = platform::read_f32(this + 0x5F8);
    let dy = platform::read_f32(this + 0x5FC);
    let dz = platform::read_f32(this + 0x600);

    platform::write_f32(this + 0x4B0, platform::read_f32(this + 0x4B0) + dx);
    platform::write_f32(this + 0x4B4, platform::read_f32(this + 0x4B4) + dy);
    platform::write_f32(this + 0x4B8, platform::read_f32(this + 0x4B8) + dz);
    platform::write_f32(this + 0x4BC, platform::read_f32(this + 0x4BC) + dx);
    platform::write_f32(this + 0x4C0, platform::read_f32(this + 0x4C0) + dy);
    platform::write_f32(this + 0x4C4, platform::read_f32(this + 0x4C4) + dz);

    platform::write_u32(this + 0x5F8, platform::read_u32(0x8037_7DC8));
    platform::write_u32(this + 0x5FC, platform::read_u32(0x8037_7DCC));
    platform::write_u32(this + 0x600, platform::read_u32(0x8037_7DD0));
}

/// Runs the lazy initialiser once, then the per-frame body.
///
/// The word at `+0x608` is the "initialised" state: while it is zero,
/// `0x807BF560` runs with `this` (the export loses the argument but the
/// register is untouched). `0x807BF5A0` then always runs with `this`.
///
/// # Original
/// - Ghidra: `FUN_807bfbe0` at `0x807BFBE0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfbe0_FUN_807bfbe0.c`
///
/// # Arguments
/// * `this` - actor: state word `+0x608`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one initialiser and always one update call.
///
/// # Safety
/// `this` must be a live actor accepted by both callees.
///
/// # Confidence
/// medium - both calls and the gate are literal; the initialiser's argument is
/// recovered from `r3`, which Ghidra prints as absent.
pub unsafe fn fn_807bfbe0(this: usize) {
    if platform::read_i32(this + 0x608) == 0 {
        abi_call1!(crate::platform::rel(0x807B_F560), this);
    }
    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Eases the ride along the actor's `+0x10C` value and releases on arrival.
///
/// States `0`/`1` of `+0x608` run the body (state `0` first snapshots through
/// [`fn_807bf560`]); every other state skips to the tail. The actor behind
/// `+0x5F0` is resolved with `0x80162D00`. While `+0x5F4` is set, its
/// `+0x10C` float is compared with `FLT_EPSILON`: above it the pair
/// `(value, 0.1 * value)` is used, otherwise `(5.0, 1.0)`. The pair is fed to
/// `0x80160AE0(0.05, pair.0, pair.1, &+0x4BC, [+0x5F4])`; when the returned
/// length is within `FLT_EPSILON`, `+0x5F4` is cleared. [`fn_807bf5a0`] always
/// runs last.
///
/// # Original
/// - Ghidra: `FUN_807bfc20` at `0x807B_FC20` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfc20_FUN_807bfc20.c`
/// - Raw words: the constant base is `0x807D0A68`, so `+0xA8` is
///   `0x807D0B10` (`1.1920929e-7`), `+0xA4` is `0x807D0B0C` (`5.0`), `+0x60`
///   is `0x807D0AC8` (`1.0`), `+0x88` is `0x807D0AF0` (`0.1`) and `+0xC4` is
///   `0x807D0B2C` (`0.05`); the two multiplies are
///   `fmuls f3,f0,f2` (0.1 * value) and the two `fcmpo`+`cror`+`mfcr` folds are
///   `<=` and `>`; `r4` still holds `[+0x5F4]` at the `bl`, giving the fifth
///   argument Ghidra drops.
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, target `+0x5F0`, gate `+0x5F4`,
///   position `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Possibly one `0x80160AE0` step (rewriting `+0x4BC..+0x4C4`), one clear, and
/// always one [`fn_807bf5a0`] call.
///
/// # Safety
/// `this` must be live, `0x80162D00` must resolve the target (it is
/// dereferenced without a null test), and `[+0x5F4]` must be a readable
/// `Vec3` while set.
///
/// # Confidence
/// high - the state gate, the epsilon branch, both tuning pairs, the `0.05`
/// rate and the release test are literal; the dropped fifth argument is
/// recovered from the live `r4`.
pub unsafe fn fn_807bfc20(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
        return;
    }

    let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x5F0)) as usize;
    if platform::read_u32(this + 0x5F4) != 0 {
        let value = platform::read_f32(target + 0x10C);
        let (rate, step) = if platform::read_f32(crate::platform::rel(0x807D_0B10)) < value.abs() {
            (value, platform::read_f32(crate::platform::rel(0x807D_0AF0)) * value) // (value, 0.1 * value)
        } else {
            (
                platform::read_f32(crate::platform::rel(0x807D_0B0C)), // 5.0
                platform::read_f32(crate::platform::rel(0x807D_0AC8)), // 1.0
            )
        };

        let distance = call_f32x3_u32x2_f64(
            0x8016_0AE0,
            platform::read_f32(crate::platform::rel(0x807D_0B2C)), // 0.05
            rate,
            step,
            (this + 0x4BC) as u32,
            platform::read_u32(this + 0x5F4),
        );
        if (distance as f32).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_u32(this + 0x5F4, 0);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
}

/// Arms the ride state, measures the aim distance and releases on arrival.
///
/// State `0` of `+0x608` is promoted to `1`; any other state except `1` skips
/// straight to the position refresh. While `+0x5F4` is set, the anchor pair
/// `+0x610..+0x618` (or the three floats behind `+0x71C` when that pointer is
/// non-null) is measured against `+0x4BC` through `0x80160AE0`; when the result
/// is within `FLT_EPSILON` the ride releases: `+0x71C`, `+0x604`, `+0x5F4`,
/// `+0x5F0`, byte `+0x624` and `+0x608` are cleared. [`fn_807bf5a0`] always
/// runs last.
///
/// # Original
/// - Ghidra: `FUN_807bfd00` at `0x807B_FD00` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807bfd00_FUN_807bfd00.c`
/// - Raw words: the two `0x80160AE0` argument tuples are `(0.1, 12.0, 1.0)`
///   from `0x808215C0..0x808215C8` and `([pf], [pf+4], [pf+8])`; the compare is
///   `fabs` + `frsp` + `fcmpo` + `cror 2,0,2` + `bne`, i.e. `<=`, against
///   `0x807D0B10` (`1.1920929e-7`).
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, gate `+0x5F4`, anchor pointer
///   `+0x71C`, anchor `+0x610..+0x618`, position `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Possibly one `0x80160AE0` measure (which rewrites the output vector) plus
/// six clears, and always one [`fn_807bf5a0`] call.
///
/// # Safety
/// `this` must be live; `0x80160AE0` must be callable and the anchor must be
/// readable whenever `+0x5F4` is set.
///
/// # Confidence
/// high - the two-state gate, both argument tuples, the `FLT_EPSILON` compare
/// and the six clears are literal.
pub unsafe fn fn_807bfd00(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        platform::write_u32(this + 0x608, 1);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
        return;
    }

    if platform::read_u32(this + 0x5F4) != 0 {
        let target = platform::read_u32(this + 0x71C) as usize;
        let mut anchor = crate::platform::GuestLocal::new( [
            platform::read_f32(this + 0x610),
            platform::read_f32(this + 0x614),
            platform::read_f32(this + 0x618),
        ]);
        let distance = if target == 0 {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x8082_15C0)), // 0.1
                platform::read_f32(crate::platform::rel(0x8082_15C4)), // 12.0
                platform::read_f32(crate::platform::rel(0x8082_15C8)), // 1.0
                (this + 0x4BC) as u32,
                anchor.as_mut_ptr() as u32,
            )
        } else {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(target),
                platform::read_f32(target + 4),
                platform::read_f32(target + 8),
                (this + 0x4BC) as u32,
                anchor.as_mut_ptr() as u32,
            )
        };

        if (distance.abs() as f32) <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_u32(this + 0x71C, 0);
            platform::write_u32(this + 0x604, 0);
            platform::write_u32(this + 0x5F4, 0);
            platform::write_u32(this + 0x5F0, 0);
            platform::write_u8(this + 0x624, 0);
            platform::write_u32(this + 0x608, 0);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
}

/// Advances the `cobKoopaShip` ride animation and clears it when it completes.
///
/// States `0` and `1` of `+0x608` reach the body (state `0` first calls
/// `0x807BF560`); every other state skips straight to the tail call
/// `0x807BF5A0`. While `+0x5F4` is set the routine either drives the parameter
/// block at `+0x60C` through `0x8015F140` (fast path, gated by the byte at
/// `0x80821568` being zero) or ramps `+0x620` by `1 / (int)0x8082156C` and runs
/// the `0x807BE3D0` ease curve into `+0x60C`.
///
/// # Original
/// - Ghidra: `FUN_807bfe20` at `0x807BFE20` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfe20_FUN_807bfe20.c`
///
/// # Arguments
/// * `this` - the ship ride actor; state `+0x608`, active flag `+0x5F4`, timer
///   `+0x604`, parameter block `+0x60C`, matrix `+0x610`, history `+0x61C`,
///   accumulator `+0x620`, ready byte `+0x624`, speed `+0x5EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5EC..+0x624`, updates the `+0x60C` animation, and may reset the
/// five completion fields.
///
/// # Safety
/// `this` must be a live actor and `0x8042A1A0` a live render object.
///
/// # Confidence
/// high - the state gate, the two tuning paths and the completion test
/// (`abs(this[+0x60C] - 1.0) <= 1.1920929e-7`) are literal. `0x807BE3D0` takes a
/// single `f64`; the caller's dead `0.2` (`f2` at `0x807BFEAC`) is not read by
/// the callee and is dropped here.
pub unsafe fn fn_807bfe20(this: usize) {
    let context = platform::read_u32(0x8042_A1A0);
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    }

    if platform::read_i32(this + 0x5F4) != 0 {
        if platform::read_u8(crate::platform::rel(0x8082_1568)) == 0 {
            call_f32x4_u32(
                0x8015_F140,
                1.0,
                0.05,
                0.09,
                0.03,
                (this + 0x60C) as u32,
            );
        } else {
            // observed: fctiwz turns the float at 0x8082156C into an int.
            let frames = platform::read_f32(crate::platform::rel(0x8082_156C)) as i32;
            let value = platform::read_f32(this + 0x620) + 1.0f32 / frames as f32;
            platform::write_f32(this + 0x620, value);
            let eased = crate::platform::guest_fn!(crate::platform::rel(0x807B_E3D0usize), fn(f64, f64, u32) -> f64)(value as f64, platform::read_f32(crate::platform::rel(0x807D_0B20usize)) as f64, 0) as f32;
            platform::write_f32(this + 0x60C, eased);
        }

        let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
        fn_8079a310(sample.as_mut_ptr() as usize, context as usize);
        call_f32_u32x3(
            0x8016_10B0,
            platform::read_f32(this + 0x60C),
            (this + 0x610) as u32,
            sample.as_mut_ptr() as u32,
            (this + 0x4BC) as u32,
        );

        let base = platform::read_f32(this + 0x61C);
        platform::write_f32(
            this + 0x5EC,
            base + platform::read_f32(this + 0x60C) * (2400.0 - base),
        );

        if (platform::read_f32(this + 0x60C) - 1.0).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_i32(this + 0x604, 0);
            platform::write_i32(this + 0x5F4, 0);
            platform::write_i32(this + 0x5F0, 0);
            platform::write_u8(this + 0x624, 0);
            platform::write_i32(this + 0x608, 0);
        }
    }

    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Rebuilds the world-map object's six-float bounds box and hands it to the
/// display object.
///
/// The box `+0x658..+0x66C` is seeded with the `±99999` sentinels, refreshed
/// from one position per area slot (`area->+0x33A0`), then from the area's own
/// two probe points when `0x807C13A0` is true, copied into the previous-frame
/// box `+0x670..+0x684` and handed to the display object's vtable slot `+0x28`
/// with the `150`/`300` clamps. A `±30`/`±40` clamp pass against `0x807C0C10`
/// follows, and the body ends by poking audio bank 6.
///
/// # Original
/// - Ghidra: `FUN_807bffa0` at `0x807BFFA0` (904 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bffa0_FUN_807bffa0.c`
///
/// # Arguments
/// * `this` - object; box `+0x658..+0x66C`, previous box `+0x670..+0x684`,
///   vectors `+0x688`/`+0x694`, cleared word `+0x6A0`, tail vector `+0x6A4`.
///
/// # Returns
/// `1`. The export's `void` is the `__savegprlr_26` artefact.
///
/// # Side effects
/// Writes the whole bounds block, the display object's state through its vtable,
/// the three `0x80377DC8..0x80377DD0` copies and audio bank 6.
///
/// # Safety
/// `this` must be live; the scene at `0x8042A18C` and the controller at
/// `0x8042A1A0` must be mapped and the display object must be live.
///
/// # Confidence
/// medium - the seed, the sweep, both probe paths and all ten clamps are literal;
/// `0x807C0B20`/`0x807C0330`/`0x807C13A0`/`0x807C1410`/`0x807C0C10` stay
/// address-only and are called with explicit registers.
pub unsafe fn fn_807bffa0(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let controller = platform::read_u32(0x8042_A1A0) as usize;
    let plus = platform::read_f32(crate::platform::rel(0x807D_0B30)); // 99999.0
    let minus = platform::read_f32(crate::platform::rel(0x807D_0B34)); // -99999.0
    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C));

    // observed: sentinel seed of the box and of the two helper vectors.
    platform::write_f32(this + 0x658, plus);
    platform::write_f32(this + 0x65C, plus);
    platform::write_f32(this + 0x660, minus);
    platform::write_f32(this + 0x664, minus);
    platform::write_f32(this + 0x668, minus);
    platform::write_f32(this + 0x66C, plus);
    platform::write_f32(this + 0x688, plus);
    platform::write_f32(this + 0x68C, minus);
    platform::write_f32(this + 0x690, zero);
    platform::write_f32(this + 0x694, minus);
    platform::write_f32(this + 0x698, plus);
    platform::write_f32(this + 0x69C, zero);

    // observed: area record stride 0x16518, slot count at +0x33A0.
    let area = scene + platform::read_i32(scene + 0x338C) as usize * 0x16518;
    let count = platform::read_i32(area + 0x33A0);
    for index in 0..count.max(0) as usize {
        if abi_call2!(crate::platform::rel(0x807C_0B20), this, index as u32) != 0 {
            let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call3!(
                0x8010_0200,
                point.as_mut_ptr() as u32,
                scene,
                index as u32
            );
            abi_call2!(crate::platform::rel(0x807C_0330), this, point.as_ptr() as u32);
        }
    }

    if abi_call1!(crate::platform::rel(0x807C_13A0), this) != 0 {
        // observed: the camera record uses the 0xBF8 stride, not 0x16518.
        let camera = scene + platform::read_i32(scene + 0x338C) as usize * 0xBF8 + 0x1A0;
        let mut origin = crate::platform::GuestLocal::new( [0.0f32; 3]);
        let mut probe = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(0x800F_1040, camera, origin.as_mut_ptr() as u32);
        abi_call2!(0x800F_1160, camera, probe.as_mut_ptr() as u32);
        abi_call2!(crate::platform::rel(0x807C_0330), this, probe.as_ptr() as u32);
        let display = platform::read_u32(controller + 0x29C) as usize;
        let kind = platform::read_u32(display + 8);
        if kind == 2 || kind == 4 {
            // observed: raw `lfs 84(r1)` / `lfs 72(r1)` - the second component
            // of each probe vector.
            platform::write_f32(this + 0x668, probe[1]);
            platform::write_f32(this + 0x65C, origin[1]);
        }
    }

    if abi_call1!(crate::platform::rel(0x807C_1410), this) != 0 {
        platform::write_f32(this + 0x668, zero);
        platform::write_f32(this + 0x65C, zero);
    }

    // observed: publish the live box into the previous-frame copy.
    platform::write_u32(this + 0x670, platform::read_u32(this + 0x658));
    platform::write_u32(this + 0x674, platform::read_u32(this + 0x65C));
    platform::write_u32(this + 0x678, platform::read_u32(this + 0x660));
    platform::write_u32(this + 0x67C, platform::read_u32(this + 0x664));
    platform::write_u32(this + 0x680, platform::read_u32(this + 0x668));
    platform::write_u32(this + 0x684, platform::read_u32(this + 0x66C));

    // observed: display object - its vtable pointer lives at `display + 4`.
    let display = platform::read_u32(controller + 0x29C) as usize;
    let vtable = platform::read_u32(display + 4) as usize;
    call_f32x2_u32x3(
        ptr_at(vtable + 0x28),
        150.0,
        300.0,
        display as u32,
        (this + 0x658) as u32,
        (this + 0x664) as u32,
    );

    platform::write_u32(this + 0x6A0, 0);
    platform::write_f32(this + 0x6A4, platform::read_f32(0x8037_7DC8));
    platform::write_f32(this + 0x6A8, platform::read_f32(0x8037_7DCC));
    platform::write_f32(this + 0x6AC, platform::read_f32(0x8037_7DD0));

    // observed: clamp pass. The last four tests are the `cror 2,0,2` /
    // `cror 2,1,2` NaN-safe idioms, i.e. `<=` and `>=` against the constants.
    let clamp = call_f32_1(crate::platform::rel(0x807C_0C10), this as u32);
    let thirty = platform::read_f32(crate::platform::rel(0x8082_15DC)); // 30.0
    let forty = platform::read_f32(crate::platform::rel(0x8082_15E0)); // 40.0
    if clamp < zero && platform::read_f32(this + 0x66C) > clamp {
        platform::write_f32(this + 0x66C, clamp - forty);
    }
    if clamp > zero && platform::read_f32(this + 0x660) < clamp {
        platform::write_f32(this + 0x660, clamp + forty);
    }
    if platform::read_f32(this + 0x658) > zero {
        platform::write_f32(this + 0x658, zero);
    }
    if platform::read_f32(this + 0x664) < zero {
        platform::write_f32(this + 0x664, zero);
    }
    if platform::read_f32(this + 0x65C) > zero {
        platform::write_f32(this + 0x65C, zero);
    }
    if platform::read_f32(this + 0x668) < zero {
        platform::write_f32(this + 0x668, zero);
    }
    if platform::read_f32(this + 0x664) <= thirty {
        platform::write_f32(this + 0x664, thirty);
    }
    if platform::read_f32(this + 0x658) >= -thirty {
        platform::write_f32(this + 0x658, -thirty);
    }
    if platform::read_f32(this + 0x66C) >= -forty {
        platform::write_f32(this + 0x66C, -forty);
    }
    if platform::read_f32(this + 0x660) <= forty {
        platform::write_f32(this + 0x660, forty);
    }

    abi_call2!(0x8019_CA00, platform::read_u32(0x8042_A4A8), 6u32);
    1
}

/// Grows the world-map aim window from one transformed probe point.
///
/// Copies the probe through `0x800F9CD0(&local, point)`, zeroes the local z
/// slot (`0x807D0A6C` is `0.0`), transforms both `point` and the local copy with
/// `0x80238540(ptr, 1, 0)` and then widens the axis-aligned window:
/// `+0x658`/`+0x664` track the min/max x, `+0x660`/`+0x66C` the min/max z, and
/// `+0x65C`/`+0x668` remember the y paired with the current max-z/min-z.
///
/// # Original
/// - Ghidra: `FUN_807c0330` at `0x807C_0330` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0330_FUN_807c0330.c`
/// - Raw words: `addi r3,r1,8` + `bl 0x800F9CD0` (the second argument is the
///   still-live `r4`, i.e. `point`, as in the already-translated caller at
///   `0x807C05xx`); `lfs r0,0xA6C(0x807D)` then `stfs` to `r1+0x10`; two
///   `bl 0x80238540(ptr, 1, 0)`; the four compare/branch pairs use
///   `bc 4,0`/`bc 4,1` and the `+0x658`/`+0x660`/`+0x664`/`+0x66C` fields with
///   the y copies to `+0x65C`/`+0x668`.
///
/// # Arguments
/// * `this` - aim object; window `+0x658..+0x66C`.
/// * `point` - a `Vec3` (12 bytes) transformed in place and folded into the
///   window.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F9CD0` and twice `0x80238540`; writes up to six window floats.
///
/// # Safety
/// `point` must point at three writable floats and the `0x80238540` transform
/// must accept the `(ptr, 1, 0)` triple.
///
/// # Confidence
/// high - both call tuples, the zero store and all four window updates are
/// literal; the local copy is transformed but never read again, exactly as in
/// the raw words.
pub unsafe fn fn_807c0330(this: usize, point: usize) {
    let mut local = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x800F_9CD0, local.as_mut_ptr() as u32, point as u32);
    local[2] = platform::read_u32(crate::platform::rel(0x807D_0A6C)); // 0.0
    abi_call3!(0x8023_8540, point as u32, 1, 0);
    abi_call3!(0x8023_8540, local.as_mut_ptr() as u32, 1, 0);

    let x = platform::read_f32(point);
    let y = platform::read_f32(point + 4);
    let z = platform::read_f32(point + 8);

    if x < platform::read_f32(this + 0x658) {
        platform::write_f32(this + 0x658, x);
    }
    if platform::read_f32(this + 0x660) < z {
        platform::write_f32(this + 0x660, z);
        platform::write_f32(this + 0x65C, y);
    }
    if platform::read_f32(this + 0x664) < x {
        platform::write_f32(this + 0x664, x);
    }
    if z < platform::read_f32(this + 0x66C) {
        platform::write_f32(this + 0x66C, z);
        platform::write_f32(this + 0x668, y);
    }
}

/// Runs one frame of the world-map aim object's eight-state machine.
///
/// The state word is `+0x6A0`. State `0` seeds the three floats at
/// `+0x6B0..+0x6B8` from `0x80377DC8..0x80377DD0` and arms the object through
/// [`fn_807c0d30`]. State `1` waits for `0x807C0EB0(this)`, state `2` waits
/// until the five bytes `+0x511..+0x515` of the singleton at `0x80834470` are
/// all clear (publishing `0xF` to its `+0x4FC` byte every frame), state `3`
/// clears `+0x604` and waits for `0x807C0600(this)`, then runs `0x807C0FD0(this)`.
/// State `4` waits for `0x807C10A0(this)`, derives the tolerance `+0x73C` from
/// the aim-vector length, resets the manager through `0x807C3A10`/`0x807C3A90`
/// and advances. State `5` waits for `0x807C07A0(this)` and loads the `20`-frame
/// delay `+0x720`; state `6` counts it down and advances when it reaches zero
/// and `+0x511` is clear; state `7` reports completion.
///
/// # Original
/// - Ghidra: `FUN_807c0400` at `0x807C_0400` (500 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0400_FUN_807c0400.c`
///
/// # Arguments
/// * `this` - aim object (`+0x6A0` state, `+0x6A4..+0x6AC` aim vector,
///   `+0x604`, `+0x6FC`, `+0x720` delay, `+0x73C` tolerance).
///
/// # Returns
/// `1` in state `7`, otherwise `0`.
///
/// # Side effects
/// Writes the state and aim words, the manager byte `+0x4FC`, and calls
/// [`fn_807c0d30`], `0x807C0EB0`, [`fn_807c0600`], `0x807C0FD0`,
/// `0x807C10A0`, `0x801C14C0`, `0x807C07A0`, [`fn_807c3a10`] and
/// [`fn_807c3a90`].
///
/// # Safety
/// `this` must be live and `[0x80834470]` must point to the live manager.
///
/// # Confidence
/// high - the jump table at `0x808218A4` maps indices `0..7` onto
/// `0x807C043C`, `0x807C046C`, `0x807C0484`, `0x807C04D4`, `0x807C04FC`,
/// `0x807C0570`, `0x807C0590`, `0x807C05D0`, matching the eight arms; every
/// offset, constant and call target was read from the raw words. `0x807C0AC4`
/// is `2.0`, `0x807D0A6C` is `0.0`, and the flag byte `0x808215E4` is read at
/// runtime.
pub unsafe fn fn_807c0400(this: usize) -> u32 {
    let state = platform::read_u32(this + 0x6A0);
    match state {
        0 => {
            // observed: the three floats come from the main-DOL vector.
            platform::write_f32(this + 0x6B0, platform::read_f32(0x8037_7DC8));
            platform::write_f32(this + 0x6B4, platform::read_f32(0x8037_7DCC));
            platform::write_f32(this + 0x6B8, platform::read_f32(0x8037_7DD0));
            crate::platform::in_frame(crate::platform::rel(0x807C_0D30u32), || fn_807c0d30(this));
            platform::write_u32(this + 0x6A0, 1);
            0
        }
        1 => {
            if abi_call1!(crate::platform::rel(0x807C_0EB0), this) != 0 {
                platform::write_u32(this + 0x6A0, 2);
            }
            0
        }
        2 => {
            let manager = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
            // observed: a byte-wise OR of `+0x511..+0x515`.
            let busy = platform::read_u8(manager + 0x511)
                | platform::read_u8(manager + 0x512)
                | platform::read_u8(manager + 0x513)
                | platform::read_u8(manager + 0x514)
                | platform::read_u8(manager + 0x515);
            if busy == 0 {
                platform::write_u32(this + 0x6A0, 3);
            }
            platform::write_u8(manager + 0x4FC, 0xF);
            0
        }
        3 => {
            platform::write_u32(this + 0x604, 0);
            if crate::platform::in_frame(crate::platform::rel(0x807C_0600u32), || fn_807c0600(this)) != 0 {
                platform::write_u32(this + 0x6A0, 4);
                abi_call1!(crate::platform::rel(0x807C_0FD0), this);
            }
            0
        }
        4 => {
            if abi_call1!(crate::platform::rel(0x807C_10A0), this) != 0 {
                // observed: `0x801C14C0` returns the f32 length of the
                // three-float vector at `+0x6A4`.
                let length = call_f32_1(0x801C_14C0, (this + 0x6A4) as u32);
                let mut ratio = (platform::read_f32(crate::platform::rel(0x807D_0AC4)) // 2.0
                    * platform::read_f32(this + 0x6FC)
                    / length)
                    .abs();
                if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
                    ratio = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
                }
                platform::write_f32(this + 0x73C, ratio);
                let manager = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                fn_807c3a10(manager);
                fn_807c3a90(manager);
                platform::write_u32(this + 0x6A0, 5);
            }
            0
        }
        5 => {
            if abi_call1!(crate::platform::rel(0x807C_07A0), this) != 0 {
                platform::write_u32(this + 0x720, 0x14);
                platform::write_u32(this + 0x6A0, 6);
            }
            0
        }
        6 => {
            if platform::read_i32(this + 0x720) > 0 {
                platform::write_i32(this + 0x720, platform::read_i32(this + 0x720) - 1);
            }
            if platform::read_i32(this + 0x720) == 0
                && platform::read_u8(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize + 0x511) == 0
            {
                platform::write_u32(this + 0x6A0, 7);
            }
            0
        }
        7 => 1,
        _ => 0,
    }
}

/// Applies the per-player stick to a cannon-style aim pair.
///
/// The `+0x1C` status word of the active pad rejects the frame with
/// `0x8019CC70([0x8042A4A8])` and result `1` when bit `0x800` or bit `0x200` is
/// set. Otherwise the horizontal step is `[0x808215B0]` (`11.0`), or `4.0` at
/// `0x807D0AF4` while `[0x8042A24D] == 6`, and the vertical step is `10.0` at
/// `0x808215AC`; `+0x6AC` moves on buttons `0x2`/`0x1` and `+0x6A4` on
/// `0x8`/`0x4`. When the two angle words `+0x66C` and `+0x660` differ, `+0x6A8`
/// is refreshed from `0x807C1130(this)`, and the `0x807C08B0(this, 0xF)`
/// classification byte is published to `[0x80834470] + 0x4FC`.
///
/// # Original
/// - Ghidra: `FUN_807c0600` at `0x807C_0600` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0600_FUN_807c0600.c`
///
/// # Arguments
/// * `this` - aim object; X `+0x6AC`, Y `+0x6A4`, angle `+0x6A8`, window
///   `+0x660`/`+0x66C`.
///
/// # Returns
/// `1` on the rejected frame, otherwise `0`.
///
/// # Side effects
/// Moves up to both aim axes, may run `0x8019CC70` and `0x807C1130`, and writes
/// one byte of the player record.
///
/// # Safety
/// `this` must be live and `[0x80429F50]` must hold the pad table with a live
/// `+4 + index*4` entry.
///
/// # Confidence
/// high - the four `rlwinm` bit tests, the two `0x800`/`0x200` reject masks, the
/// pad record chain (`[0x80429F50] + [0x8042A464]*4 + 4`), the `0x1C`/`0x14`
/// fields, the `0x807C1130` store and the `stb` to `+0x4FC` all decode
/// literally. `0x808215B0`, `0x808215AC` and `0x807D0AF4` were read out of the
/// image (`11.0`, `10.0`, `4.0`). `0x807C1130` is a void wrapper whose live `f1`
/// is the `0x807C1190` result, so it is called as an `f32` return.
pub unsafe fn fn_807c0600(this: usize) -> u32 {
    let pads = platform::read_u32(0x8042_9F50) as usize;
    let index = platform::read_u32(0x8042_A464) as usize;
    let pad = platform::read_u32(pads + index * 4 + 4) as usize;

    let status = platform::read_u32(pad + 0x1C);
    if (status & 0x800) != 0 || (status & 0x200) != 0 {
        abi_call1!(0x8019_CC70, platform::read_u32(0x8042_A4A8));
        return 1;
    }

    let mut step = platform::read_f32(crate::platform::rel(0x8082_15B0)); // 11.0
    if platform::read_u8(0x8042_A24D) == 6 {
        step = platform::read_f32(crate::platform::rel(0x807D_0AF4)); // 4.0
    }
    let buttons = platform::read_u32(pad + 0x14);

    if (buttons & 2) != 0 {
        platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x6AC) - step);
    }
    if (buttons & 1) != 0 {
        platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x6AC) + step);
    }
    let rise = platform::read_f32(crate::platform::rel(0x8082_15AC)); // 10.0
    if (buttons & 8) != 0 {
        platform::write_f32(this + 0x6A4, platform::read_f32(this + 0x6A4) - rise);
    }
    if (buttons & 4) != 0 {
        platform::write_f32(this + 0x6A4, platform::read_f32(this + 0x6A4) + rise);
    }

    if platform::read_f32(this + 0x660) != platform::read_f32(this + 0x66C) {
        platform::write_f32(this + 0x6A8, call_f32_1(crate::platform::rel(0x807C_1130), this as u32));
    }

    let class = abi_call2!(crate::platform::rel(0x807C_08B0), this, 0xF);
    platform::write_u8(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize + 0x4FC, class as u8);
    0
}

/// Decays the aim offset and reports when the aim has settled.
///
/// Every offset component (`+0x6A4`, `+0x6A8`, `+0x6AC`) and the interpolated
/// frame `+0x6FC` are scaled by `1.0 - 0.2`; the scaled vector is measured with
/// `0x801C14C0` and, when the length is below `2.0` and the remaining frame
/// delta `|+0x6F8 - +0x6FC|` is at most `+0x73C`, the offset is reset from the
/// `0x80377DC8..0x80377DD0` zero vector, `+0x6FC` is set to `0.0` and the body
/// returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807c07a0` at `0x807C_07A0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c07a0_FUN_807c07a0.c`
/// - Raw words: `lfd 0x8(r31)` (`r31 = 0x807D0A68`) is the double `1.0` and
///   `lfs 0x68(r4)` (`r4 = 0x80821540`) is `0.2`; the single multiplies
///   (`fmuls`) decay the vector, the `fmul`/`frsp` pair decays `+0x6F8` into
///   `+0x6FC` in double then rounds. The two branch tests are `bge` on
///   `length < 2.0` (`lfs 0x5c(r31)` = `0x807D0AC4`) and `bne` on the
///   `cror 2,0,2` `<=` fold against `+0x73C`.
///
/// # Arguments
/// * `this` - world-map aim object; offset `+0x6A4..+0x6AC`, frame
///   `+0x6F8`/`+0x6FC`, tolerance `+0x73C`.
///
/// # Returns
/// `1` when the aim settled and the offset was reset, `0` otherwise.
///
/// # Side effects
/// Scales four floats, possibly resets the offset vector and `+0x6FC`.
///
/// # Safety
/// `this` must expose the seven floats and `0x801C14C0` must be callable.
///
/// # Confidence
/// high - the decay factor, the `2.0` length gate, the `<=` tolerance fold and
/// the zero-vector reset are literal.
pub unsafe fn fn_807c07a0(this: usize) -> u32 {
    let decay = 1.0f64 - platform::read_f32(crate::platform::rel(0x8082_15A8)) as f64; // 1.0 - 0.2
    let decay32 = decay as f32;

    platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x6AC) * decay32);
    platform::write_f32(this + 0x6A8, platform::read_f32(this + 0x6A8) * decay32);
    platform::write_f32(this + 0x6A4, platform::read_f32(this + 0x6A4) * decay32);
    // observed: `fmul` (double) + `frsp`, not an `fmuls`.
    platform::write_f32(
        this + 0x6FC,
        (platform::read_f32(this + 0x6F8) as f64 * decay) as f32,
    );

    let length = call_f32_1(0x801C_14C0, (this + 0x6A4) as u32);
    if length < platform::read_f32(crate::platform::rel(0x807D_0AC4)) // 2.0
        && (platform::read_f32(this + 0x6F8) - platform::read_f32(this + 0x6FC)).abs()
            <= platform::read_f32(this + 0x73C)
    {
        platform::write_f32(this + 0x6A4, platform::read_f32(0x8037_7DC8));
        platform::write_f32(this + 0x6A8, platform::read_f32(0x8037_7DCC));
        platform::write_f32(this + 0x6AC, platform::read_f32(0x8037_7DD0));
        platform::write_f32(this + 0x6FC, platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
        return 1;
    }
    0
}

/// Clamps the aim offset to the tracked window and returns the class mask.
///
/// The cached offset (`+0x6A4` x, `+0x6AC` z, `+0x6A8` y) is clamped with the
/// cached value itself against the window `+0x658..+0x66C`, then the live
/// offset is compared for equality with all four window edges: `+0x6A4` clear
/// of max-x drops bit `0x08`, clear of min-x drops `0x04`; `+0x6AC` clear of
/// max-z drops `0x02`, clear of min-z drops `0x01`. When max-z differs from
/// min-z, the cached y is clamped against `+0x668`/`+0x65C`.
///
/// # Original
/// - Ghidra: `FUN_807c08b0` at `0x807C_08B0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c08b0_FUN_807c08b0.c`
/// - Raw words: the three initial `lfs` are cached in `f3`/`f2`/`f1` and
///   spilled to `r1+8`/`r1+0xC`/`r1+0x10`, and every clamp re-loads the spill
///   (`lfs r1,0x8(r1)` etc.), so all four bounds tests use the pre-clamp value;
///   the equality block re-loads `+0x6A4`/`+0x6AC` from the object. The mask
///   updates are `andi. 0xF7`, `andi. 0xFB`, `andi. 0xFD` and
///   `rlwinm r4,r4,0,24,30` (`&= 0xFE`); the z-window guard is
///   `fcmpo` + `bc 12,2` (skip when equal).
///
/// # Arguments
/// * `this` - aim object; offset `+0x6A4..+0x6AC`, window `+0x658..+0x66C`.
/// * `mask` - incoming class bits.
///
/// # Returns
/// `mask` with the bits of every offset axis that ended up on a window edge
/// cleared.
///
/// # Side effects
/// May write up to three offset floats.
///
/// # Safety
/// `this` must expose the two float blocks.
///
/// # Confidence
/// high - the spills prove the cached-value semantics, and all four mask
/// constants and both clamp pairs are literal.
pub unsafe fn fn_807c08b0(this: usize, mut mask: u32) -> u32 {
    let x = platform::read_f32(this + 0x6A4);
    let z = platform::read_f32(this + 0x6AC);
    let y = platform::read_f32(this + 0x6A8);

    if platform::read_f32(this + 0x664) < x {
        platform::write_f32(this + 0x6A4, platform::read_f32(this + 0x664));
    }
    if x < platform::read_f32(this + 0x658) {
        platform::write_f32(this + 0x6A4, platform::read_f32(this + 0x658));
    }
    if z < platform::read_f32(this + 0x66C) {
        platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x66C));
    }
    if platform::read_f32(this + 0x660) < z {
        platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x660));
    }

    if platform::read_f32(this + 0x6A4) == platform::read_f32(this + 0x664) {
        mask &= 0xF7;
    }
    if platform::read_f32(this + 0x6A4) == platform::read_f32(this + 0x658) {
        mask &= 0xFB;
    }
    if platform::read_f32(this + 0x6AC) == platform::read_f32(this + 0x660) {
        mask &= 0xFD;
    }
    if platform::read_f32(this + 0x6AC) == platform::read_f32(this + 0x66C) {
        mask &= 0xFE;
    }

    if platform::read_f32(this + 0x660) != platform::read_f32(this + 0x66C) {
        if platform::read_f32(this + 0x668) < y {
            platform::write_f32(this + 0x6A8, platform::read_f32(this + 0x668));
        }
        if y < platform::read_f32(this + 0x65C) {
            platform::write_f32(this + 0x6A8, platform::read_f32(this + 0x65C));
        }
    }

    mask
}

/// Tests whether the current course object's 4-byte name is one of the three
/// "W4A0" / "W6A0" / "W8C0" table entries and its id resolves through the
/// per-player table.
///
/// Exact signature: `(u32, u32) -> u32`. The caller `fn_807c0a80` passes
/// `(r3 = its own first argument, r4 = loop index)`; `r3` is dead because
/// `lis r3,1` at `0x807C09C8` overwrites it before any read, while `r4` is
/// forwarded untouched as the second argument of `0x800F56B0`.
///
/// # Original
/// - Ghidra: `FUN_807c09b0` at `0x807C09B0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c09b0_FUN_807c09b0.c`
/// - Raw words: `lwz r0,0x1538(r31)` (`0x80821538` = count 3) bounds the
///   `lwz r27,0(r28)` / `addi r28,r28,4` walk over `0x8082152C`; `bl 0x802E1BD0`
///   with `r5=4` is the 4-byte compare; `bc 4,2` after `cmpi cr0,3` is the
///   "continue when non-zero" arm.
///
/// # Arguments
/// * `_unused` - dead first argument (the original `this` of `fn_807c0a80`).
/// * `id` - course-object id forwarded to `0x800F56B0`.
///
/// # Returns
/// `1` when a table entry matches and `0x800FAD10` answers `0`, else `0`.
///
/// # Side effects
/// Reads the scene at `0x8042A18C`, the name table at `0x8082152C`, its count at
/// `0x80821538` and the byte at `0x8042A24D`; calls `0x800F56B0`,
/// `0x802E1BD0`, `0x800F9530` and `0x800FAD10`.
///
/// # Safety
/// The scene and its per-course block must be initialised and
/// `0x8042A24D` must be readable.
///
/// # Confidence
/// high - the three fixed 8-byte names (`W4A0`, `W6A0`, `W8C0`), the count and
/// every branch are literal; only the meaning of the `0x800FAD10` lookup is
/// unnamed.
pub unsafe fn fn_807c09b0(_unused: u32, id: u32) -> u32 {
    // observed: `r3` is overwritten by `lis r3,1` before use, so the first
    // argument never reaches `0x800F56B0`; `r4` is still the incoming `id`.
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let index = platform::read_i32(scene + 0x338C) as usize;
    let course = scene + index * 0x16518 + 0x3394;
    let name = abi_call2!(0x800F_56B0, course, id);

    // observed: the bound at `0x80821538` is re-read on every iteration
    // (`lwz r0,0x1538(r31)` sits at the loop condition).
    let mut slot = 0usize;
    while slot < platform::read_u32(crate::platform::rel(0x8082_1538)) as usize {
        let candidate = platform::read_u32(crate::platform::rel(0x8082_152C) + slot * 4);
        if abi_call3!(0x802E_1BD0, name, candidate, 4) == 0 {
            let token = abi_call1!(0x800F_9530, candidate);
            if abi_call2!(0x800F_AD10, platform::read_u8(0x8042_A24D), token) == 0 {
                return 1;
            }
        }
        slot += 1;
    }
    0
}

/// Repeats the scene tag probe until it succeeds or the record's count runs out.
///
/// Resolves the active stage record `scene + scene[+0x338C] * 0x16518` from the
/// scene singleton `0x8042A18C` and calls `0x807C09B0` at most
/// `record[+0x33A0]` times, returning `1` at the first non-zero result and `0`
/// once the counter reaches the bound. `0x807C09B0` loads its own scene name and
/// the four-entry tag table at `0x8082152C`, and overwrites `r3`/`r4` before
/// using them (`lis r3,0x1` at `0x807C09C8`), so the two forwarded arguments are
/// dead at the call but are still passed to match the C.
///
/// # Original
/// - Ghidra: `FUN_807c0a80` at `0x807C_0A80` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0a80_FUN_807c0a80.c`
///
/// # Arguments
/// * `this` - forwarded unchanged to `0x807C09B0`.
///
/// # Returns
/// `1` as soon as `0x807C09B0` returns non-zero, otherwise `0`.
///
/// # Side effects
/// Up to `record[+0x33A0]` calls to `0x807C09B0`; no stores of its own.
///
/// # Safety
/// `0x8042A18C` must hold the live scene manager and its `+0x338C` index must
/// select a live record.
///
/// # Confidence
/// high - the `lis 0x1`/`addi 0x6518` stride product, the `+0x33A0` bound and
/// the unsigned `blt` back edge at `0x807C0AF0` are literal; the dead arguments
/// are proven from the callee's first six words.
pub unsafe fn fn_807c0a80(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let record = scene + platform::read_i32(scene + 0x338C) as usize * 0x16518;
    let count = platform::read_i32(record + 0x33A0);

    let mut index = 0i32;
    while index < count {
        if crate::platform::in_frame(crate::platform::rel(0x807C_09B0u32), || fn_807c09b0(this as u32, index as u32)) != 0 {
            return 1;
        }
        index += 1;
    }
    0
}

/// Decides whether the course object for `id` is a "W" course in one of the
/// three special states.
///
/// # Original
/// - Ghidra: `FUN_807c0b20` at `0x807C0B20` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0b20_FUN_807c0b20.c`
/// - Raw words: `bl 0x800F56B0` with `r3 = scene + idx*0x16518 + 0x3394` and
///   the incoming `r4` still live; `bl 0x807C09B0`; `addi r0,r3,-2` +
///   `cmpli cr0,0,r0,2` + `bc 4,1` is the unsigned `kind - 2 <= 2` window;
///   the two `bl 0x800F57A0` calls pass `0x400` then `0x800`.
///
/// # Arguments
/// * `unused` - forwarded unchanged to [`fn_807c09b0`]'s dead first slot.
/// * `id` - course-object id.
///
/// # Returns
/// `1` when [`fn_807c09b0`] rejects the object and the kind is `2..=4` or one
/// of the `0x400`/`0x800` anchor probes hits; `0` otherwise.
///
/// # Side effects
/// Same scene reads as [`fn_807c09b0`], plus `0x800F9970` and two
/// `0x800F57A0` probes.
///
/// # Safety
/// The scene and its per-course block must be initialised; `id` must name a
/// live course object.
///
/// # Confidence
/// high - the call order, both masks and the unsigned window test are literal.
pub unsafe fn fn_807c0b20(unused: u32, id: u32) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let index = platform::read_i32(scene + 0x338C) as usize;
    let course = scene + index * 0x16518 + 0x3394;
    let element = abi_call2!(0x800F_56B0, course, id);

    if crate::platform::in_frame(crate::platform::rel(0x807C_09B0u32), || fn_807c09b0(unused, id)) != 0 {
        return 0;
    }
    let kind = abi_call1!(0x800F_9970, element);
    if kind.wrapping_sub(2) < 3 {
        return 1;
    }
    if abi_call3!(0x800F_57A0, course, id, 0x400) != 0 {
        return 1;
    }
    if abi_call3!(0x800F_57A0, course, id, 0x800) != 0 {
        return 1;
    }
    0
}

/// Solves the crossing of two aim lines and returns the remaining z gap.
///
/// Two slopes are formed from the previous/current position pairs:
/// `m1 = (+0x4C0 - +0x4B4) / (+0x4C4 - +0x4B8)` along the travel axis and
/// `m2 = (+0x668 - +0x65C) / (+0x66C - +0x660)` along the aim axis, with
/// intercept `c1 = +0x4C0 - m1 * +0x4C4`. The aim frame is sampled twice
/// through [`fn_807c1190`] (frame `0`), the previous x is copied to `+0x710`,
/// and the crossing `z` is stored in `+0x718` with `c1 + m1 * z` in `+0x714`.
/// The return value is `z - +0x4B8`, or `0.0` when `+0x66C == +0x660`.
///
/// # Original
/// - Ghidra: `FUN_807c0c10` at `0x807C_0C10` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0c10_FUN_807c0c10.c`
/// - Raw words: `fcmpu`/`bne` guards the degenerate span; `fdivs f31,f5,f3` is
///   `m1`, `fdivs f30,f2,f1` is `m2`, `fsubs f29,f6,f0` is `c1`; the two
///   `bl 0x807C1190` calls pass `r4 = 0` and only the second result is used;
///   `stfs 0x710` precedes `0x718`/`0x714`; the `ldexpf`/`GQR` lines are the
///   `psq_st`/`psq_l` float saves (GQR0 scalar).
///
/// # Arguments
/// * `this` - world-map object; travel pair `+0x4B0..+0x4C4`, aim pair
///   `+0x65C..+0x66C`, outputs `+0x710`/`+0x714`/`+0x718`.
///
/// # Returns
/// `z - +0x4B8` in `f1`, or `0.0` when `+0x66C == +0x660`.
///
/// # Side effects
/// Two [`fn_807c1190`] samples and three stores.
///
/// # Safety
/// `this` must expose the floats and `+0x66C != +0x660` must imply
/// `m1 != m2` for the final divide.
///
/// # Confidence
/// high - the two slopes, the intercept, the two calls with frame `0`, the
/// three stores and the single-precision arithmetic are literal; the export's
/// `double` is the missing-prototype artefact (`fn_807bffa0` reads the result
/// with `call_f32_1`).
pub unsafe fn fn_807c0c10(this: usize) -> f32 {
    let top = platform::read_f32(this + 0x66C);
    let bottom = platform::read_f32(this + 0x660);
    if top == bottom {
        return platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
    }

    let travel_z = platform::read_f32(this + 0x4C4) - platform::read_f32(this + 0x4B8);
    let m1 = (platform::read_f32(this + 0x4C0) - platform::read_f32(this + 0x4B4)) / travel_z;
    let m2 = (platform::read_f32(this + 0x668) - platform::read_f32(this + 0x65C)) / (top - bottom);
    let c1 = platform::read_f32(this + 0x4C0) - m1 * platform::read_f32(this + 0x4C4);

    fn_807c1190(this, 0);
    let lift = fn_807c1190(this, 0);

    platform::write_f32(this + 0x710, platform::read_f32(this + 0x4B0));
    let z =
        ((platform::read_f32(this + 0x4B4) + lift) - m2 * platform::read_f32(this + 0x4B8) - c1)
            / (m1 - m2);
    platform::write_f32(this + 0x718, z);
    platform::write_f32(this + 0x714, c1 + m1 * z);

    z - platform::read_f32(this + 0x4B8)
}

/// Re-seeds the world-map object's floor probe and spin state.
///
/// # Original
/// - Ghidra: `FUN_807c0d30` at `0x807C_0D30` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0d30_FUN_807c0d30.c`
///
/// # Arguments
/// * `this` - world-map object; probe words `+0x660`/`+0x66C`, previous copy
///   `+0x4B0..+0x4B8`, current copy `+0x710..+0x718`, state `+0x6B8`,
///   `+0x6F8`, `+0x6FC`, `+0x700`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits audio bank event `0x6B` through `0x80105240`, writes the state words and
/// re-arms the object through `0x807C3A70`/`0x807C3B00`/`0x807C3AF0`.
///
/// # Safety
/// `this` must be live; `0x801C1650`, `0x802BE470` and `0x807C0C10` must be
/// callable.
///
/// # Confidence
/// medium - every offset, the `0x6B` event and the three `0x807D_0AC8`/
/// `0x807D_0B38` signs are literal; `0x807C0C10` returns in `f1` and is called
/// through `call_f32_1`. The `fcmpo` at `0x807C0E44` is a plain `fcmpu`, so the
/// factor is `+1.0` when the first `0x802BE470` result exceeds the second.
pub unsafe fn fn_807c0d30(this: usize) {
    let zero = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call4!(
        0x8010_5240,
        platform::read_u32(0x8042_A27C),
        0x6B,
        zero.as_ptr() as u32,
        1
    );

    if platform::read_u8(crate::platform::rel(0x8082_15E4)) != 0 {
        platform::write_f32(this + 0x6F8, -platform::read_f32(crate::platform::rel(0x8082_1594))); // 600.0
    }

    let left = platform::read_f32(this + 0x66C);
    let right = platform::read_f32(this + 0x660);
    platform::write_f32(this + 0x6FC, platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
    platform::write_u8(this + 0x700, 0);

    if left == right {
        platform::write_u32(this + 0x710, platform::read_u32(this + 0x4B0));
        platform::write_u32(this + 0x714, platform::read_u32(this + 0x4B4));
        platform::write_u32(this + 0x718, platform::read_u32(this + 0x4B8));
        platform::write_f32(this + 0x6B8, platform::read_f32(crate::platform::rel(0x807D_0A6C)));
        return;
    }

    platform::write_f32(this + 0x6B8, call_f32_1(crate::platform::rel(0x807C_0C10), this as u32));
    if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
        // observed: each 0x801C1650 returns a squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x710) as u32, (this + 0x4BC) as u32);
        let first = f32_of_f32(0x802B_E470, squared);
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x4B0) as u32, (this + 0x4BC) as u32);
        let second = f32_of_f32(0x802B_E470, squared);
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x710) as u32, (this + 0x4B0) as u32);
        let distance = f32_of_f32(0x802B_E470, squared);
        let factor = if first > second {
            platform::read_f32(crate::platform::rel(0x807D_0AC8)) // 1.0
        } else {
            platform::read_f32(crate::platform::rel(0x807D_0B38)) // -1.0
        };
        platform::write_u8(this + 0x700, 1);
        platform::write_f32(this + 0x6F8, factor * distance);
    }

    abi_call1!(crate::platform::rel(0x807C_3A70), platform::read_u32(crate::platform::rel(0x8083_4470)));
    if abi_call1!(crate::platform::rel(0x807C_3B00), platform::read_u32(crate::platform::rel(0x8083_4470))) != 0 {
        abi_call1!(crate::platform::rel(0x807C_3AF0), platform::read_u32(crate::platform::rel(0x8083_4470)));
    }
}

/// Steps the aim frame and finishes the ride when it stops changing.
///
/// Runs `0x8015F140(+0x6F8, 0.4, 100.0, 0.5, &+0x6FC)`. When `+0x6FC` equals
/// `+0x6F8` it first pokes the world object through `0x807C3B10` (only when
/// `0x808215E4` is clear), then either completes the ride (byte `+0x700` set):
/// snap `+0x6AC` to `+0x6B8`, `+0x6A8 = fn_807c1190(this, trunc(+0x6B8))`,
/// `+0x6FC = 0.0`, `+0x604 = 9` and `[0x80834470]+0x4FC = 0x0F`, returning `1`;
/// or (byte clear) copy `+0x4B0` into `+0x710` through `0x801C1650`, add the
/// `0x802BE470` length to `+0x6F8`, set `+0x700` and re-arm the world object.
/// While `+0x700` is set the display byte `[0x80834470]+0x4FC` is set to `0x0F`
/// and the body returns `0`.
///
/// # Original
/// - Ghidra: `FUN_807c0eb0` at `0x807C_0EB0` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0eb0_FUN_807c0eb0.c`
/// - Raw words: `lfs 0x58/0x5c/0x60(r31)` (`r31 = 0x80821540`) are
///   `0.4`/`100.0`/`0.5`; `fctiwz` + `stfd`/`lwz 0xc(r1)` build the signed
///   frame for `0x807C1190`; `li r5,9` stores the state; `li r0,15`
///   (`0x0F`) is the display byte; `lbz 0xa4(r31)` is `0x808215E4`.
///
/// # Arguments
/// * `this` - world-map object; aim frame `+0x6F8`/`+0x6FC`, snapped angle
///   `+0x6B8`/`+0x6AC`, output `+0x6A8`, positions `+0x4B0`/`+0x710`, mode
///   `+0x700`, state `+0x604`.
///
/// # Returns
/// `1` when the ride completed, `0` otherwise.
///
/// # Side effects
/// One `0x8015F140` step, one `0x807C3B10` arming at most twice, optionally one
/// `0x801C1650` copy and one `0x802BE470` length, and four field stores.
///
/// # Safety
/// `this` must be live, `0x80834470` must hold the world/display object, and
/// `0x8015F140`/`0x801C1650`/`0x802BE470`/`0x807C3B10` must be callable.
///
/// # Confidence
/// high - the tuple, the equality gate, the `fctiwz` truncation, the `9`/`0x0F`
/// stores and the two `+0x700` branches are literal; `0x802BE470` is
/// address-only (see [`fn_807bec10`]), the added value is its `f1` result.
pub unsafe fn fn_807c0eb0(this: usize) -> u32 {
    call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(this + 0x6F8),
        platform::read_f32(crate::platform::rel(0x8082_1598)), // 0.4
        platform::read_f32(crate::platform::rel(0x8082_159C)), // 100.0
        platform::read_f32(crate::platform::rel(0x8082_15A0)), // 0.5
        (this + 0x6FC) as u32,
    );

    if platform::read_f32(this + 0x6FC) == platform::read_f32(this + 0x6F8) {
        if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
            fn_807c3b10(ptr_at(crate::platform::rel(0x8083_4470)));
        }

        if platform::read_u8(this + 0x700) != 0 {
            platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x6B8));
            // observed: `fctiwz` rounds toward zero into the integer frame.
            let frame = platform::read_f32(this + 0x6B8) as i32;
            platform::write_f32(this + 0x6A8, fn_807c1190(this, frame as u32));
            platform::write_f32(this + 0x6FC, platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
            platform::write_u32(this + 0x604, 9);
            // observed: `li r0,15` stored into the display byte.
            platform::write_u8(ptr_at(crate::platform::rel(0x8083_4470)) + 0x4FC, 0x0F);
            return 1;
        }

        // observed: 0x801C1650 returns the squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x710) as u32, (this + 0x4B0) as u32);
        let step = f32_of_f32(0x802B_E470, squared);
        platform::write_u8(this + 0x700, 1);
        platform::write_f32(this + 0x6F8, platform::read_f32(this + 0x6F8) + step);
        fn_807c3b10(ptr_at(crate::platform::rel(0x8083_4470)));
    }

    if platform::read_u8(this + 0x700) != 0 {
        platform::write_u8(ptr_at(crate::platform::rel(0x8083_4470)) + 0x4FC, 0x0F);
    }
    0
}

/// Resets the `dCourseSelectManager_c` view state after a selection change.
///
/// # Original
/// - Ghidra: `FUN_807c0fd0` at `0x807C0FD0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0fd0_FUN_807c0fd0.c`
/// - Raw words: three `stfs` of `0x807D0A6C` (= `0.0`) to `r1+8/+0xc/+0x10`
///   feed `bl 0x80105240` with `r4 = 0x6C`; `lbz r0,0xA4(r3)` on the
///   `0x80821540` block is the `0x808215E4` test; `fc000050 fneg` negates the
///   `+0x54` (`0x80821594` = 600.0) copy; `cmpi cr0,4` + `bc 12,0` is the
///   `>= 0` guard around `0x801055D0`.
///
/// # Arguments
/// * `this` - `dCourseSelectManager_c`; the singleton at `0x80834470` is the
///   same object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Pushes a zero vector to sound slot `0x6C` through `0x80105240`, writes
/// `+0x6F8`, `+0x6FC`, `+0x700` and `+0x604`, stops the `+0x740` handle via
/// `0x801055D0` and raises `+0x507`/`+0x50F` of the singleton with
/// [`fn_807c3b30`].
///
/// # Safety
/// `this` must be the live manager and `0x80834470` must point at it.
///
/// # Confidence
/// high - every store, both guards and both globals are literal.
pub unsafe fn fn_807c0fd0(this: usize) {
    let mut angles = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807D_0A6C)); 3]);
    abi_call4!(
        0x8010_5240,
        platform::read_u32(0x8042_A27C),
        0x6C,
        angles.as_mut_ptr() as u32,
        1
    );

    if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
        platform::write_f32(this + 0x6F8, platform::read_f32(crate::platform::rel(0x807D_0A6C)));
    } else {
        // observed: `+0x54` of the `0x80821540` block is 600.0.
        platform::write_f32(this + 0x6F8, -platform::read_f32(crate::platform::rel(0x8082_1594)));
    }

    if platform::read_i32(this + 0x740) >= 0 {
        abi_call2!(0x8010_55D0, platform::read_u32(0x8042_A27C), platform::read_u32(this + 0x740));
        platform::write_i32(this + 0x740, -1);
    }

    platform::write_f32(this + 0x6FC, platform::read_f32(crate::platform::rel(0x807D_0A6C)));
    platform::write_u8(this + 0x700, 0);
    platform::write_u32(this + 0x604, 0);
    fn_807c3b30(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize);
}

/// Steps the aim parameter and reports when it has stopped changing.
///
/// Returns `1` immediately while the 3D-mode byte `0x808215E4` is clear.
/// Otherwise it advances `+0x6F8` with `0x8015F140(value, 0.4, 100.0, 0.5,
/// &+0x6FC)`; when the produced `+0x6FC` equals the old `+0x6F8` the routine
/// writes `0.0` into `+0x6F8` and returns `1`, else it returns `0`.
///
/// # Original
/// - Ghidra: `FUN_807c10a0` at `0x807C_10A0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c10a0_FUN_807c10a0.c`
///
/// # Arguments
/// * `this` - the world-map aim object; the parameter lives at `+0x6F8` and the
///   scratch result at `+0x6FC`.
///
/// # Returns
/// `1` when the 3D mode is off or the step produced no change, `0` otherwise.
///
/// # Side effects
/// One `0x8015F140` call that writes `+0x6FC`, and the `0.0` reset of `+0x6F8`.
///
/// # Safety
/// `this` must be live; `0x8015F140` must be callable.
///
/// # Confidence
/// high - the `lbz` gate, the `f1..f4` tuple `(+0x6F8, 0.4, 100.0, 0.5)` read
/// from `0x80821598..0x808215A0`, the `r3` output pointer `+0x6FC` and the
/// `fcmpu`/`bne` pair at `0x807C10F0` are literal; the reset word is
/// `0x807D0A6C` (= `0.0`), copied as a raw float load/store.
pub unsafe fn fn_807c10a0(this: usize) -> u32 {
    if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
        return 1;
    }

    call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(this + 0x6F8),
        platform::read_f32(crate::platform::rel(0x8082_1598)), // 0.4
        platform::read_f32(crate::platform::rel(0x8082_159C)), // 100.0
        platform::read_f32(crate::platform::rel(0x8082_15A0)), // 0.5
        (this + 0x6FC) as u32,
    );

    if platform::read_f32(this + 0x6FC) == platform::read_f32(this + 0x6F8) {
        platform::write_f32(this + 0x6F8, platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
        return 1;
    }
    0
}

/// Recomputes the player's aim offset from the current display mode.
///
/// # Original
/// - Ghidra: `FUN_807c1130` at `0x807C_1130` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1130_FUN_807c1130.c`
///
/// # Arguments
/// * `this` - player; frame position `+0x6AC`.
///
/// # Returns
/// The [`fn_807c1190`] interpolation for `trunc(this + 0x6AC)` in `f1`, or `0.0`
/// (`0x807D0A6C`) when the display mode is not `1`, `2` or `4`.
///
/// # Side effects
/// None; reads the mode word at `[0x8042A1A0] + 0x29C + 8` and the `+0x6AC`
/// float only.
///
/// # Safety
/// `[0x8042A1A0]` and its `+0x29C` display object must be live; `this` must
/// expose the `0x65C..0x66C` floats used by [`fn_807c1190`].
///
/// # Confidence
/// high - the mode chain, the `blt`/`bng`/`bne` combination
/// (`1..=2` or `4`), the `lfs 0x6AC` + `fctiwz` + `lwz` low-word truncation and
/// the `bl 0x807C1190` are literal. The export types the function `void`; the
/// live `f1` after the `bl` is the callee result, which is why
/// [`fn_807c0600`] consumes it through `call_f32_1`.
pub unsafe fn fn_807c1130(this: usize) -> f32 {
    let display = ptr_at(ptr_at(0x8042_A1A0) + 0x29C);
    let kind = platform::read_u32(display + 8);
    if (1..=2).contains(&kind) || kind == 4 {
        // observed: `fctiwz` - round toward zero into the 32-bit GPR.
        let frame = platform::read_f32(this + 0x6AC) as i32;
        return fn_807c1190(this, frame as u32);
    }
    0.0 // observed: 0x807D0A6C
}

/// Interpolates one of the player's aim floats from a frame count.
///
/// # Original
/// - Ghidra: `FUN_807c1190` at `0x807C_1190` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1190_FUN_807c1190.c`
///
/// # Arguments
/// * `this` - player; window `+0x660`/`+0x66C`, output range `+0x65C`/`+0x668`.
/// * `frame` - frame counter, converted through the `xoris`/`0x4330` ladder.
///
/// # Returns
/// `0.0` when `+0x66C == +0x660`; otherwise
/// `+0x65C + ((frame - +0x660) / (+0x66C - +0x660)) * (+0x668 - +0x65C)` in `f1`.
///
/// # Side effects
/// None; leaf, no stores.
///
/// # Safety
/// `this` must expose the six floats.
///
/// # Confidence
/// high - the `lfs 0xA6C = 0.0` seed, the `fcmpu cr0,f1,f5` `beq` guard, the
/// `xoris 0x8000`/`0x4330`/`fsubs` signed-integer conversion and the
/// `fsubs`/`fdivs`/`fmuls`/`fadds` sequence in instruction order are literal.
/// The export types the result `double`; the arithmetic is single precision and
/// `f1` is the return register.
pub unsafe fn fn_807c1190(this: usize, frame: u32) -> f32 {
    let start = platform::read_f32(this + 0x660);
    let span = platform::read_f32(this + 0x66C) - start;
    if span == 0.0 {
        return 0.0; // observed: 0x807D0A6C
    }
    let low = platform::read_f32(this + 0x65C);
    // observed: `xoris`/`0x4330` ladder = `(i32)frame as f32`.
    let ratio = (frame as i32 as f32 - start) / span;
    low + ratio * (platform::read_f32(this + 0x668) - low)
}

/// Stores the `1.0f32` constant at `+0x720`, `+0x724` and `+0x72C`.
///
/// # Original
/// - Ghidra: `FUN_807c1200` at `0x807C1200` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1200_FUN_807c1200.c`
///
/// # Arguments
/// * `this` - object with the three fields.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two word stores and one `stfs`, all from `0x807D0AC8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the constant is exactly `1.0f32`; the dead `li r0,0` is
/// overwritten by the `lfs` and is omitted.
pub unsafe fn fn_807c1200(this: usize) {
    let bits = platform::read_u32(crate::platform::rel(0x807D_0AC8));
    platform::write_u32(this + 0x720, bits);
    platform::write_f32(this + 0x724, f32::from_bits(bits));
    platform::write_u32(this + 0x72C, bits);
}

/// Ramps the per-frame aim speed and derives the three random offsets.
///
/// Mode `2` of `+0x72C` returns immediately. Mode `0` bumps the counter
/// `+0x720`; once it exceeds `10` it adds `1.0` to `+0x724`, clamps it to `8.0`
/// and subtracts `10` from the counter. Every other mode (the `1` arm) decays
/// `+0x724` by `+0x728` while it is positive and clamps at `0.0`. The three
/// offsets `+0x730`/`+0x734`/`+0x738` are then `+0x724 * rand()`.
///
/// # Original
/// - Ghidra: `FUN_807c1220` at `0x807C_1220` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1220_FUN_807c1220.c`
/// - Raw words: `lha 0x8c(r4)` (`r4 = 0x80821540`) is the signed halfword `10`
///   at `0x808215CC`; `lfs 0x90` is `1.0` and `lfs 0x94` is `8.0`; the clamps
///   are `bng` on `+0x724 > 0.0` and `bge` on `speed < 0.0` (mode `1`) and
///   `bng` on `speed > 8.0` (mode `0`); `bl 0x800B2F00` supplies `f1` three
///   times and `0x807D0A6C` is the `0.0` seed.
///
/// # Arguments
/// * `this` - world-map object; mode `+0x72C`, counter `+0x720`, speed
///   `+0x724`, step `+0x728`, offsets `+0x730..+0x738`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the counter, speed and three offsets; three `0x800B2F00` calls.
///
/// # Safety
/// `this` must expose the six words and `0x800B2F00` must be callable.
///
/// # Confidence
/// high - the mode gates, the `10` halfword, the `1.0`/`8.0` clamps, the
/// counter subtraction and the three multiplies are literal; the counter is
/// compared with a signed `cmp` and the mode-1 arm is the fall-through case.
pub unsafe fn fn_807c1220(this: usize) {
    let mode = platform::read_i32(this + 0x72C);
    if mode == 2 {
        return;
    }

    if mode == 0 {
        let count = platform::read_i32(this + 0x720) + 1;
        platform::write_i32(this + 0x720, count);
        if count > 10 {
            // observed: signed halfword 10 at 0x808215CC.
            let mut speed = platform::read_f32(this + 0x724) + platform::read_f32(crate::platform::rel(0x8082_15D0)); // 1.0
            platform::write_f32(this + 0x724, speed);
            let cap = platform::read_f32(crate::platform::rel(0x8082_15D4)); // 8.0
            if speed > cap {
                speed = cap;
            }
            platform::write_f32(this + 0x724, speed);
            platform::write_i32(this + 0x720, count - 10);
        }
    } else if platform::read_f32(this + 0x724) > platform::read_f32(crate::platform::rel(0x807D_0A6C)) {
        let mut speed = platform::read_f32(this + 0x724) - platform::read_f32(this + 0x728);
        platform::write_f32(this + 0x724, speed);
        if speed < platform::read_f32(crate::platform::rel(0x807D_0A6C)) {
            speed = platform::read_f32(crate::platform::rel(0x807D_0A6C));
        }
        platform::write_f32(this + 0x724, speed);
    }

    platform::write_f32(
        this + 0x730,
        platform::read_f32(this + 0x724) * call0_f32(0x800B_2F00),
    );
    platform::write_f32(
        this + 0x734,
        platform::read_f32(this + 0x724) * call0_f32(0x800B_2F00),
    );
    platform::write_f32(
        this + 0x738,
        platform::read_f32(this + 0x724) * call0_f32(0x800B_2F00),
    );
}

/// Starts the frame-counter ramp-down of the per-frame aim speed.
///
/// # Original
/// - Ghidra: `FUN_807c1330` at `0x807C_1330` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1330_FUN_807c1330.c`
///
/// # Arguments
/// * `this` - player; speed `+0x724`, step `+0x728`, mode `+0x72C`.
///
/// # Returns
/// Nothing (`f1` holds the `60.0` conversion; no caller consumes it).
///
/// # Safety
/// `this` must expose the three words.
///
/// # Side effects
/// Writes mode `1` to `+0x72C` and `+0x724 / 60.0` to `+0x728`, so the
/// [`fn_807c1220`] mode-1 arm subtracts one sixtieth of the current speed per
/// frame and returns to `0.0` after about 60 frames.
///
/// # Confidence
/// high - the `li r0,1` store to `+0x72C`, the `lfs 0x724` / `lfd`+`fsubs` 60.0
/// conversion of the `lha` at `0x808215D8` (= `60`), the `fdivs` and the
/// `stfs 0x728` are literal, as is the `0x807C1220` mode-1 consumer.
pub unsafe fn fn_807c1330(this: usize) {
    platform::write_u32(this + 0x72C, 1);
    // observed: `lha 0x98(0x80821540)` = s16 60 at 0x808215D8.
    platform::write_f32(this + 0x728, platform::read_f32(this + 0x724) / 60.0);
}

/// Tests whether `+0x724` is exactly `0.0f32`.
///
/// # Original
/// - Ghidra: `FUN_807c1380` at `0x807C1380` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1380_FUN_807c1380.c`
///
/// # Arguments
/// * `this` - object with the float at `+0x724`.
///
/// # Returns
/// `1` when the field is `0.0`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `fcmpu`, `mfcr` and the `rlwinm` bit extract implement equality
/// against the zero constant at `0x807D0A6C`; the export agrees.
pub unsafe fn fn_807c1380(this: usize) -> u32 {
    if platform::read_f32(this + 0x724) == 0.0 {
        1
    } else {
        0
    }
}

/// Returns 1 when the boss/level probe fails or the world id is 3 or 5.
///
/// # Original
/// - Ghidra: `FUN_807c13a0` at `0x807C13A0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c13a0_FUN_807c13a0.c`
///
/// # Arguments
/// * `this` - object forwarded unchanged to `0x807C0A80`.
///
/// # Returns
/// `1` when `0x807C0A80(this)` returns 0, or when the byte at `0x8042A24D`
/// equals the word at `0x807D0B40` (=3) or `0x807D0B44` (=5); otherwise `0`.
///
/// # Side effects
/// Calls `0x807C0A80(this)`, which scans the `0x16518`-stride scene records.
///
/// # Safety
/// `this` must be valid for `0x807C0A80`; the scene manager global at
/// `0x8042A18C` must hold a live object.
///
/// # Confidence
/// high - the `beq` guard, the `lbz`/`cmp` pairs and both table words are
/// literal; the caller `fn_807bffa0` confirms the single `r3` argument.
pub unsafe fn fn_807c13a0(this: usize) -> u32 {
    if abi_call1!(crate::platform::rel(0x807C_0A80), this) == 0 {
        return 1;
    }
    let world = platform::read_u8(0x8042_A24D) as u32;
    if world == platform::read_u32(crate::platform::rel(0x807D_0B40)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B44)) {
        return 1;
    }
    0
}

/// Returns 1 when the world id at `0x8042A24D` is 0, 2, 3 or 4.
///
/// # Original
/// - Ghidra: `FUN_807c1410` at `0x807C1410` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1410_FUN_807c1410.c`
///
/// # Arguments
/// * `_this` - unused; the caller (`fn_807bffa0`) passes the object in `r3` but
///   the body only reads the global world byte.
///
/// # Returns
/// `1` on a match against any of the four words at `0x807D0B48..0x807D0B54`
/// (0, 2, 3, 4), otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements; the global is always mapped.
///
/// # Confidence
/// high - four `lbz`/`cmp`/`bclr` early-outs and the `4c820020` `bclr` tail are
/// literal.
pub unsafe fn fn_807c1410(_this: usize) -> u32 {
    let world = platform::read_u8(0x8042_A24D) as u32;
    if world == platform::read_u32(crate::platform::rel(0x807D_0B48)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B4C)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B50)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B54)) {
        return 1;
    }
    0
}

/// Tests whether `+0x6A0` equals `3`.
///
/// # Original
/// - Ghidra: `FUN_807c1470` at `0x807C1470` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1470_FUN_807c1470.c`
///
/// # Arguments
/// * `this` - object with the state word at `+0x6A0`.
///
/// # Returns
/// `1` when the word is `3`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `addi -3`, `cntlzw` and `rlwinm 27,5,31` compute `value == 3`;
/// the export's `countLeadingZeros >> 5` agrees.
pub unsafe fn fn_807c1470(this: usize) -> u32 {
    if platform::read_u32(this + 0x6A0) == 3 {
        1
    } else {
        0
    }
}

/// Returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807c5b00` at `0x807C5B00` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c5b00_FUN_807c5b00.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body performs no memory access.
///
/// # Confidence
/// high - `li r3,1` and `blr`.
pub unsafe fn fn_807c5b00() -> u32 {
    1
}

/// Rebuilds the panel transform from the offset position and the three stored
/// angles.
///
/// # Original
/// - Ghidra: `FUN_807c5b10` at `0x807C5B10` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c5b10_FUN_807c5b10.c`
/// - Raw words: `addi r4,r4,19760` (`0x80834D30`) feeds `lfs 0x10/0x14/0x18` =
///   the `0x80834D40/44/48` BSS offsets; `ec61002a`, `ec42002a`, `ec21002a`
///   are the three `fadds` against `+0xAC/+0xB0/+0xB4`; `addi r3,r3,124` +
///   `bl 0x801C0BD0` is `MTXTrans(this+0x7C, x, y, z)`; the three `lha`/
///   `sth`/`lhz` round trips feed `bl 0x8016EF50`.
/// - Note: the Ghidra C stops after the `0x8016EF50` call, but the raw words
///   `0x807C5BA8..0x807C5BF0` still belong to the 248-byte body (the epilogue
///   at `0x807C5BF4` restores this frame) and are executed on return.
///
/// # Arguments
/// * `this` - panel actor: position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Translates and rotates `+0x7C` via `0x801C0BD0` and `0x8016EF50`; the tail
/// loads the global at `0x80429E00` and the constants `0.5`/`1000.0`.
///
/// # Safety
/// `this` must be a live panel actor; `0x80429E00` may be null (checked).
///
/// # Confidence
/// high for the transform; the `0x807C5BA8` tail is `medium` because Ghidra
/// dropped it as unreachable (it treats `0x8016EF50` as non-returning) - the
/// arithmetic is kept verbatim but its results land in stack slots that
/// nothing reads afterwards.
pub unsafe fn fn_807c5b10(this: usize) {
    let x = platform::read_f32(this + 0xAC) + platform::read_f32(crate::platform::rel(0x8083_4D40));
    let y = platform::read_f32(this + 0xB0) + platform::read_f32(crate::platform::rel(0x8083_4D44));
    let z = platform::read_f32(this + 0xB4) + platform::read_f32(crate::platform::rel(0x8083_4D48));
    call_f32x3_u32(0x801C_0BD0, x, y, z, (this + 0x7C) as u32);

    let mut angle_x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_z = crate::platform::GuestLocal::new( [0u16; 2]);
    angle_x[0] = platform::read_u16(this + 0x100);
    angle_y[0] = platform::read_u16(this + 0x102);
    angle_z[0] = platform::read_u16(this + 0x104);
    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        angle_x.as_mut_ptr() as u32,
        angle_y.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32
    );

    // observed: the tail scales four floats of the object at `0x80429E00` and
    // writes them into `r1+0x30/+0x34/+0x20`, which nothing reads before the
    // epilogue; only the four loads are observable.
    let object = platform::read_u32(0x8042_9E00) as usize;
    if object != 0 {
        let half = platform::read_f32(crate::platform::rel(0x807D_0BB8)); // 0.5
        let _y = half * platform::read_f32(object + 0x40) + platform::read_f32(object + 0x38);
        let _z = platform::read_f32(object + 0x3C) - half * platform::read_f32(object + 0x44);
        let _scale = platform::read_f32(crate::platform::rel(0x807D_0BBC)); // 1000.0
    }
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
