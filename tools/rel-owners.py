"""Owner classes for the REL functions the name table leaves without one.

    python -I tools/rel-owners.py <d_profileNP.elf> <d_basesNP.elf> <d_enemiesNP.elf> <d_en_bossNP.elf> [main.elf]

The ELFs come from `node tools/rel2elf.mjs` (analysis addresses, relocations applied; docs/REL.md).
Writes docs/rust-plan/phase1-rel-owners.tsv: one row per REL function the name table has no owner
for and that a rule below places, with the rule (`how`) and its evidence. Also writes
docs/rust-plan/phase1-rel-profiles.tsv: every profile, its classInit and the class it builds. The
profile names come from main.elf (the game's own name table); without it that column is empty.

What the binaries give:
  - profiles: d_profileNP's profile list (one pointer per profile id) points to each profile, whose
    first word is its classInit. A classInit opens its class's source file. A run of classInits
    with nothing between them is one file with several profiles: byte-identical ones build one
    class; different ones mean the file holds several classes (no file rule places there).
  - __sinit: each REL's .ctors lists its static initialisers; the compiler puts one after a file's
    code (then the file's sFStateID_c<T> template code). Followed by constant propagation, it loads
    the names of the states it builds ("daEnBuku_c::StateID_Swim") and their member-function
    pointers ({0, -1, function} in .data): the state functions.
  - a classInit closes the previous class: no class the symbols name has code on both sides of one.
A file below is the code from one file-opening classInit to the next.

Rules, in order (each only for functions still unplaced):
  classInit      - `<Class>_classInit` (the profile's create function, from the class table's evidence).
  state-function - a target of a state's member-function pointer, built by a __sinit whose state
                   names all name one class.
  sinit-states   - the __sinit itself goes to the class whose states it builds.
  sinit-vtable   - after a __sinit, inside its file: a slot of a vtable the __sinit stores
                   (sFStateID_c<T> template code).
  file-vtable    - in a file, a slot of the vtable its classInit (or the constructor it calls)
                   stores; inherited slots point into other files.
  file-inner     - in a file, before its __sinit, where every owner the symbols, state functions,
                   __sinit state names and the classInit give is one class, and a function that
                   class owns (symbols or states) follows before the __sinit.
  vtable         - the function is a slot of the vtable(s) a class's constructor stores at +0x60
                   (docs/rust-plan/phase1-class-bases.tsv); its owner is the most basic of those classes,
                   when one of them is a base (or the same) of all the others, and that class is also
                   the class of a placed neighbour by address (an inherited slot of a base whose vtable
                   is not known would otherwise land in the derived class).
  between        - by address, the nearest placed functions on both sides belong to one class and no
                   file-opening classInit lies between them: the compiler emits one file together.
  tail           - it sits after class A's functions with no file-opening classInit between, and
                   before the next placed function (of another class) comes a file-opening classInit,
                   named or not, or that function is B's named constructor or classInit: the tail of
                   A's file, or of A's code (until 2026-12-01 it also crossed classInits the symbols
                   don't name, into other files: 191 rows were wrong).
  profile-vtable - a piece whose classInit is no symbol's names its class by the constructor's own
                   vtable (the last constant +0x60 store in the classInit body or in the ctor it
                   calls): every named profile storing that vtable must agree on one class and
                   the allocation sizes must match, or the piece abstains (sibling classes that
                   share a vtable are exactly the abstentions).
  sinits-string  - before a piece's only __sinit (whose states name one class C), a function whose
                   own whole-body StateID references all name C. (file-inner's after-test cannot
                   fire there: no owned function of C sits between it and the __sinit.)
  data-pure      - in a mixed-evidence piece, a function whose whole-body data references are
                   shared only with known functions of one class that the piece evidence also
                   names, with no sole caller contradicting it.
  sole-caller    - every BL caller (excluding self) already has one owner C, and C is in the
                   piece's leave-self-out evidence or is the piece's named class. The strict
                   form (every caller owned) is what keeps member-object constructors out:
                   the ungated callers rule is 8/102 wrong on the symbols.
  head-gap       - in a piece whose evidence is a single class C, a function after the piece
                   start and before the __sinit (or anywhere if it has none) that sits before
                   the first pre-__sinit C anchor; or, with no such anchor, when C is named
                   both by the __sinit's states and by the piece's class. The tail twin of
                   this rule stays out: past the last anchor an alien inline can sit there
                   (dInfo_c::clearGameFlag), which is file-inner's one historical wrong.
  span-pmf       - a listed function whose span holds >=2 state-function pointers (PMF
                   sub-starts) of one class, all in its piece: the span is that class's
                   code. (Unguarded, one sub-start is the clearGameFlag alien's shape.)
  handler-slot   - in a multi-class __sinit segmented into registration blocks, a slot of
                   a handler vtable stored by one block takes the block's class.
  ci-elim        - consecutive classInit stubs whose file's __sinit names exactly as many
                   classes as there are stubs, all but one known: the rest is the last stub.
  ci-ctor        - a classInit's own constructor takes the singleton evidence class of the
                   classInit's piece, when every such vote for it agrees.
  descriptor-ref - in a multi-class __sinit piece, a function whose whole-body references
                   hit only descriptors stored by one registration block takes that
                   block's class (same-piece only; globally it has 2 wrongs).
  vt-slot-aug    - a slot of a class's own vtable (holders from the class-bases table
                   union classInit-extracted own vtables, vt_pred namings excluded)
                   whose holder class is the piece evidence's singleton.
  sinit-stub     - a tiny const-return stub (lis/addi r3 ... blr) whose only BL sites
                   all lie in __sinit registration blocks of one class takes that
                   class: its return value is stored into those blocks' descriptors.
  ext-profile    - a piece whose classInit is in EXT_PROFILE: named by the external
                   mkwcat/nsmbw-project header, verified in-build by ci address
                   (per-module delta exact over 642 named controls) and alloc size.
  ext-tu5        - the TU5 segment of the Wendy piece (external TU range converting
                   exactly onto [ctor, segment end), vt slots' containing spans):
                   dWmPyCamBase_c, daWmPlayer's mPyCamera member type.
  ext-tu         - the TU3 VecHelper segment [0x80c508a0,0x80c50aa0): own TU
                   d_wm_camera_move in the external source, range converting
                   exactly onto the segment (dWmCameraMove_c, lane BZ).
  ext-head       - head-gap tier C: anchorless head of an ext-named singleton-evidence
                   piece, vetoed when the next piece's __sinit references the function.
  invented-*     - NO evidence: user-authorized invented names (2026-12-14) for
                   the segments every source leaves unnamed (TU3 demo segment,
                   TU4 Wendy subclasses, CAMERA/MD_CAMERA pieces + their global
                   pairs). Placed LAST, just before the OUT write, after
                   ext-head, so first-wins protects every evidence placement;
                   unowned only. Every such row's evidence starts "INVENTED
                   name (user-authorized 2026-12-14; no source evidence)".
                   Never add invented names to EXT_PROFILE: ext-* means
                   ci-verified external naming.
  sinit-vtable also places before-__sinit slots of a stored vtable when the same
  vtable has a slot trailing the __sinit (the adaptor block sits just before it).
  BL callers are attributed to the nearest canonical start (listed function,
  __sinit or classInit), not just the previous listed function: a site inside a
  __sinit/classInit body between listed functions is that body's call.
  The tail rule also abstains when the candidate's span holds PMF sub-starts unanimous
  for another class, or when the next piece's __sinit calls/registers it (that piece's
  global ctor/dtor pair, tailed wrongly from the piece before).
`between` repeats until nothing changes. Tried and left out, as checked against the symbols:
  - by callers: 8 of 102 wrong (constructors of member objects, called by the class holding them);
  - by the data a function references (a source file's constants sit together): 125 of 299 wrong
    at class boundaries;
  - a constructor found by the vtable it stores, as the start of its class's file: 15 of 92 wrong
    (inherited slots);
  - file-inner past the class's last owned function (up to its __sinit): 1 wrong,
    `dInfo_c::clearGameFlag` (an out-of-line inline of another class sits there);
  - a classInit's own symbol as its file's class when it is one of several identical classInits:
    4 wrong (alias profiles such as EN_SEARCH_MAGNUM_KILLER build daEnKiller_c).
Every rule is scored against the functions whose owner the name table gives (the symbols), leaving
the function out of its own evidence: the counts are printed.
"""
import collections
import os
import re
import struct
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TABLE = os.path.join(ROOT, 'docs', 'rust-plan', 'phase1-name-table.tsv')
CLASSES = os.path.join(ROOT, 'docs', 'rust-plan', 'phase1-class-bases.tsv')
OUT = os.path.join(ROOT, 'docs', 'rust-plan', 'phase1-rel-owners.tsv')
PROFILES_OUT = os.path.join(ROOT, 'docs', 'rust-plan', 'phase1-rel-profiles.tsv')
MODULES = ['d_profileNP', 'd_basesNP', 'd_enemiesNP', 'd_en_bossNP']
PROFILE_LIST = 0x80502288   # d_profileNP: one profile pointer per profile id
PROFILE_NAMES = 0x80320840  # main: one name pointer per profile id
PROFILES = 750
STATE = re.compile(r'^([A-Za-z_]\w*)::StateID_\w+$')

# EXT_PROFILE: unnamed profiles named by the external mkwcat/nsmbw-project
# source (lane AR/AW/BC). Calibration: per-module ci deltas are unanimous
# over 642 named controls (bases +0x16d680, enemies -0x5d360, boss
# -0xe36e0, profile +0x2684c0); every entry below is ci-exact after its
# module delta and alloc-equal. WORLD_CAMERA is tier B (TU-range
# containment only, no ci annotation). Keyed by profile name; the runtime
# guard is ci-address equality via EXT_BY_CI.
EXT_PROFILE = {
    'AUTO_SELECT': ('dScAutoSelect_c', 'd_basesNP', 2155549920, 'source\\wiimj2d\\d_bases\\d_scenes\\d_s_auto_select.h:5'),
    'SELECT': ('dScSelect_c', 'd_basesNP', 2155570400, 'source\\wiimj2d\\d_bases\\d_scenes\\d_s_select.h:5'),
    'RIVER_PAIPO': ('daRiverPaipo_c', 'd_basesNP', 2155000368, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_river_paipo.h:5'),
    'RIVER_ITEM': ('daRiverItem_c', 'd_basesNP', 2154999728, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_river_item.h:5'),
    'RIVER_COIN': ('daRiverCoin_c', 'd_basesNP', 2154999552, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_river_coin.h:5'),
    'RIVER_STARCOIN': ('daRiverStarCoin_c', 'd_basesNP', 2155000896, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_river_starcoin.h:5'),
    'RIVER_LIFT': ('daRiverLift_c', 'd_basesNP', 2154999904, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_river_lift.h:5'),
    'RIVER_PUKU': ('daRiverPuku_c', 'd_basesNP', 2155000720, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_river_puku.h:5'),
    'RIVER_PAKKUN': ('daRiverPakkun_c', 'd_basesNP', 2155000544, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_river_pakkun.h:5'),
    'RIVER_MGR': ('daRiverMgr_c', 'd_basesNP', 2155000080, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_river_mgr.h:5'),
    'EN_MAME_KURIBO': ('daEnMameKuribo_c', 'd_enemiesNP', 2158743840, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_mame_kuribo.h:5'),
    'EN_BKBLOCK': ('daEnBrickBlock_c', 'd_enemiesNP', 2158154736, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_brick_block.h:5'),
    'EN_FIREBROS': ('daEnFireBros_c', 'd_enemiesNP', 2158320144, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_fire_bros.h:5'),
    'TAG_WIND': ('daTagWind_c', 'd_basesNP', 2155082528, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_tag_wind.h:5'),
    'TAG_THUNDER': ('daTagThunder_c', 'd_basesNP', 2155081968, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_tag_thunder.h:5'),
    'TAG_WATER': ('daTagWater_c', 'd_basesNP', 2155082224, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_tag_water.h:5'),
    'OBJ_GRASS': ('daObjGrass_c', 'd_basesNP', 2154859104, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_obj_grass.h:6'),
    'BARNAR_MGR': ('daBarnarMgr_c', 'd_basesNP', 2154084384, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_barnar_mgr.h:5'),
    'EN_REVERSE': ('daEnReverse_c', 'd_enemiesNP', 2158972560, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_reverse.h:5'),
    'EN_BIGPILE_UNDER': ('daEnBigPileUnder_c', 'd_enemiesNP', 2158066160, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_bigpile_under.h:5'),
    'EN_BIGPILE_UPPER': ('daEnBigPileUpper_c', 'd_enemiesNP', 2158067008, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_bigpile_upper.h:5'),
    'EN_BIGPILE_RIGHT': ('daEnBigPileRight_c', 'd_enemiesNP', 2158065136, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_bigpile_right.h:5'),
    'DUMMY_DOOR_PARENT': ('daDummyDoorParent_c', 'd_basesNP', 2154265744, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_dummy_door_parent.h:5'),
    'DUMMY_DOOR_CHILD': ('daDummyDoorChild_c', 'd_basesNP', 2154265568, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_dummy_door_child.h:5'),
    'DUMMY_DOOR': ('daDummyDoor_c', 'd_basesNP', 2154264576, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_dummy_door.h:5'),
    'SINKDOKAN_UP': ('daSinkDokan_Up_c', 'd_basesNP', 2155049360, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_sinkdokan_up.h:5'),
    'SINKDOKAN_DOWN': ('daSinkDokan_Down_c', 'd_basesNP', 2155041760, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_sinkdokan_down.h:5'),
    'SINKDOKAN_LEFT': ('daSinkDokan_Left_c', 'd_basesNP', 2155044320, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_sinkdokan_left.h:5'),
    'SINKDOKAN_RIGHT': ('daSinkDokan_Right_c', 'd_basesNP', 2155046832, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_sinkdokan_right.h:5'),
    'FLYDOKAN_UP': ('daFlyDokan_Up_c', 'd_basesNP', 2154331952, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_flydokan_up.h:5'),
    'FLYDOKAN_LEFT': ('daFlyDokan_Left_c', 'd_basesNP', 2154330704, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_flydokan_left.h:5'),
    'FLYDOKAN_RIGHT': ('daFlyDokan_Right_c', 'd_basesNP', 2154331424, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_flydokan_right.h:5'),
    'EN_MAX_UE_LEFT': ('daEnMaxUELeft_c', 'd_enemiesNP', 2158759872, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_max_ue.h:23'),
    'EN_MAX_UE_RIGHT': ('daEnMaxUERight_c', 'd_enemiesNP', 2158759952, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_max_ue.h:36'),
    'EN_MAX_UE2_LEFT': ('daEnMaxUE2Left_c', 'd_enemiesNP', 2158760032, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_max_ue.h:49'),
    'EN_MAX_UE2_RIGHT': ('daEnMaxUE2Right_c', 'd_enemiesNP', 2158760112, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_max_ue.h:62'),
    'EN_ZOOM': ('daEnZoom_c', 'd_enemiesNP', 2159190480, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_zoom.h:5'),
    'JR_FLOOR_FIRE': ('daJrFloorFire_c', 'd_basesNP', 2154464656, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_jr_floor_fire.h:35'),
    'WAKI_KERONPA': ('daWakiKeronpa_c', 'd_basesNP', 2155119520, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_waki_keronpa.h:5'),
    'MIST_INTERMITTENT': ('daMistIntermittent_c', 'd_basesNP', 2154820208, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_mist_intermittent.h:5'),
    'EN_LR_STOP_UP': ('daEnLRStopUp_c', 'd_enemiesNP', 2158973840, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_rl_stop.h:35'),
    'EN_LR_STOP_DW': ('daEnLRStopDw_c', 'd_enemiesNP', 2158973920, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_rl_stop.h:22'),
    'EN_BUBBLE_CONTROL': ('daEnBubbleCtrl_c', 'd_enemiesNP', 2158164528, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_bubble_control.h:5'),
    'OBJ_SPARKS': ('daObjSparks_c', 'd_basesNP', 2154933936, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_obj_sparks.h:5'),
    'OBJ_SNOW': ('daObjSnow_c', 'd_basesNP', 2154930880, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_obj_snow.h:5'),
    'TAG_SCROLL': ('daTagScroll_c', 'd_basesNP', 2155081632, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_tag_scroll.h:5'),
    'AC_BLOCK_GROUP': ('daBlockGroup_c', 'd_basesNP', 2154113568, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_block_group.h:5'),
    'EN_CLOUDLT': ('daEnCloudLight_c', 'd_enemiesNP', 2158218176, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_cloudlight.h:5'),
    'UNIT_RAIL': ('daUnitRail_c', 'd_basesNP', 2155106288, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_unit_rail.h:5'),
    'CAGE_BLOCK': ('daCageBlock_c', 'd_basesNP', 2154202592, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_cage_block.h:5'),
    'LIFT_ZEN_KAITEN_KANAAMI': ('daLiftZenKaiheiKanaami_c', 'd_basesNP', 2154711104, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_lift_zen_kaiten_kanaami.h:5'),
    'MOUSE_HOLE': ('daMouseHole_c', 'd_basesNP', 2154820688, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_mouse_hole.h:5'),
    'EN_OBJ_POL_NEEDLE_R': ('daEnOPNeedleR_c', 'd_enemiesNP', 2158847152, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_obj_pol_needle.h:25'),
    'EN_OBJ_POL_NEEDLE_LR': ('daEnOPNeedleLR_c', 'd_enemiesNP', 2158847456, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_obj_pol_needle.h:45'),
    'EN_OBJ_POL_NEEDLE_U': ('daEnOPNeedleU_c', 'd_enemiesNP', 2158847840, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_obj_pol_needle.h:65'),
    'WAKI_ICE_ASHIBA_WATER': ('daWakiIceAshibaWater_c', 'd_basesNP', 2155118944, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_waki_ice_ashiba_water.h:5'),
    'ICE_ASHIBA_RAIL': ('daIceAshibaRail_c', 'd_basesNP', 2154371008, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_ice_ashiba_rail.h:5'),
    'EN_TRPLN_WALL': ('daEnTrplnWall_c', 'd_enemiesNP', 2159106144, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_trpln_wall.h:5'),
    'AC_WAKILIFT_STEP': ('daWakiLiftStep_c', 'd_basesNP', 2154699552, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_lift_wakilift_step.h:5'),
    'TARZAN_TSUTA': ('daTarzanTsuta_c', 'd_basesNP', 2155083536, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_tarzan_tsuta.h:5'),
    'EN_LIFT_BURANKO': ('daEnLiftBuranko_c', 'd_enemiesNP', 2158724032, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_lift_buranko.h:5'),
    'EN_RAIL_POLY_ICE': ('daEnRailPolyIce_c', 'd_enemiesNP', 2158940144, 'source\\wiimj2d\\d_bases\\d_enemies\\d_a_en_rail_poly_ice.h:5'),
    'AC_LIFT_ICE_SPRING': ('daLiftIceSpring_c', 'd_basesNP', 2154610496, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_lift_ice_spring.h:5'),
    'TARZAN_ROPE': ('daTarzanRope_c', 'd_basesNP', 2155083344, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_tarzan_rope.h:5'),
    'OBJ_SPIN_PARENT': ('daObjSpinParent_c', 'd_basesNP', 2154938032, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_obj_spin_parent.h:5'),
    'OBJ_SPIN_ASHIBA': ('daObjSpinAshiba_c', 'd_basesNP', 2154936400, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_obj_spin_ashiba.h:5'),
    'ZOOM_PIPE_DOWN': ('daZoomPipeDown_c', 'd_basesNP', 2155505008, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_zoom_pipe_down.h:5'),
    'OBJ_PIPE_UP': ('daObjPipeUp_c', 'd_basesNP', 2154923648, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_obj_pipe_up.h:5'),
    'OBJ_PIPE_UP_NG': ('daObjPipeUpNg_c', 'd_basesNP', 2154924176, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_obj_pipe_up_ng.h:5'),
    'OBJ_PIPE_DOWN': ('daObjPipeDown_c', 'd_basesNP', 2154922064, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_obj_pipe_down.h:5'),
    'OBJ_PIPE_RIGHT': ('daObjPipeRight_c', 'd_basesNP', 2154923120, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_obj_pipe_right.h:5'),
    'OBJ_PIPE_LEFT': ('daObjPipeLeft_c', 'd_basesNP', 2154922592, 'source\\wiimj2d\\d_bases\\d_actors\\d_a_obj_pipe_left.h:5'),
    'DTEST': ('daDTest_c', 'd_basesNP', 2155632864, 'source\\wiimj2d\\d_static\\d_actor\\d_a_dtest.h:5'),
    'EN_KARON': ('daEnKanon_c', 'd_enemiesNP', 2158617712, 'mkwcat header decl (lane AW/BB: ci-exact; vt/sinit/knowns corroborate Kanon)'),
    'WM_BOSS_LARRY': ('daWmBossLarry_c', 'd_basesNP', 2155394400, 'source\\wiimj2d\\d_bases\\d_wm_actors\\d_a_wm_boss_larry.h:5'),
    'WM_BOSS_ROY': ('daWmBossRoy_c', 'd_basesNP', 2155396576, 'source\\wiimj2d\\d_bases\\d_wm_actors\\d_a_wm_boss_roy.h:5'),
    'WM_BOSS_WENDY': ('daWmBossWendy_c', 'd_basesNP', 2155397136, 'source\\wiimj2d\\d_bases\\d_wm_actors\\d_a_wm_boss_wendy.h:5'),
    'WM_BOSS_IGGY': ('daWmBossIggy_c', 'd_basesNP', 2155389776, 'source\\wiimj2d\\d_bases\\d_wm_actors\\d_a_wm_boss_iggy.h:5'),
    'WM_BOSS_LEMMY': ('daWmBossLemmy_c', 'd_basesNP', 2155394944, 'source\\wiimj2d\\d_bases\\d_wm_actors\\d_a_wm_boss_lemmy.h:5'),
    'WM_BOSS_MORTON': ('daWmBossMorton_c', 'd_basesNP', 2155396032, 'source\\wiimj2d\\d_bases\\d_wm_actors\\d_a_wm_boss_morton.h:5'),
    'WM_BOSS_LUDWIG': ('daWmBossLudwig_c', 'd_basesNP', 2155395488, 'source\\wiimj2d\\d_bases\\d_wm_actors\\d_a_wm_boss_ludwig.h:5'),
    'WM_BOSS_KAMECK': ('daWmBossKameck_c', 'd_basesNP', 2155390320, 'source\\wiimj2d\\d_bases\\d_wm_actors\\d_a_wm_boss_kameck.h:5'),
    'WORLD_CAMERA': ('dWCamera_c', 'd_basesNP', 2155603088, 'source\\wiimj2d\\d_bases\\d_world_camera.h:5 (TU-range containment, tier B)'),
}
EXT_BY_CI = {ci: (pname, cls, mod, decl) for pname, (cls, mod, ci, decl) in EXT_PROFILE.items()}

# INVENTED_PROFILE (lane CA fork): user-authorized invented names (2026-12-14),
# keyed by ci, mirroring EXT_PROFILE for profiles.tsv naming only. Owner rows
# for these classes are NOT placed beside ext-profile (no cascade): they are
# placed last, just before the OUT write (see the lane CA block at the end of
# main()), with how='invented-camera'/'invented-mdcamera'.
INVENTED_PROFILE = {
    'CAMERA': ('dCamera_c', 'd_basesNP', 0x807a67d0, 'user-authorized invented name'),
    'MD_CAMERA': ('dMdCamera_c', 'd_basesNP', 0x807a8110, 'user-authorized invented name'),
}
INVENTED_BY_CI = {ci: (pname, cls, mod, decl) for pname, (cls, mod, ci, decl) in INVENTED_PROFILE.items()}



def base_class(owner):
    """`sFStateID_c<daYoshi_c>` -> `daYoshi_c`; `dWmLib::Foo_t` -> `dWmLib` (as tools/layout-map.mjs)."""
    o = owner.strip()
    m = re.match(r'^s[A-Za-z]*State[A-Za-z]*_c<([^>]+)>$', o)
    if m:
        o = m.group(1)
    return o.split('::')[0]


class Elf:
    def __init__(self, path):
        b = open(path, 'rb').read()
        phoff = struct.unpack('>I', b[0x1c:0x20])[0]
        size, count = struct.unpack('>HH', b[0x2a:0x2e])
        self.b, self.segs, self.text, self.loads = b, [], [], []
        for i in range(count):
            t, off, va, _, fsz, msz, flags, _ = struct.unpack('>8I', b[phoff + i * size:phoff + i * size + 32])
            if t != 1:
                continue
            self.loads.append((va, fsz, msz, flags))
            if fsz:
                self.segs.append((va, off, fsz, flags))
                if flags & 1:
                    self.text.append((va, va + fsz))

    def word(self, a):
        for va, off, fsz, _ in self.segs:
            if va <= a and a + 4 <= va + fsz:
                return struct.unpack('>I', self.b[off + a - va:off + a - va + 4])[0]
        return None

    def cstr(self, a, n=200):
        for va, off, fsz, _ in self.segs:
            if va <= a < va + fsz:
                o = off + a - va
                e = self.b.find(b'\0', o, o + n)
                try:
                    return self.b[o:e].decode('ascii') if e >= 0 else None
                except UnicodeDecodeError:
                    return None
        return None

    def is_code(self, a):
        return any(s <= a < e for s, e in self.text)

    def is_data(self, a):
        return not self.is_code(a) and any(va <= a < va + max(f, m) for va, f, m, _ in self.loads)

    def ctors(self):
        """The .ctors entries: the second loadable segment of a tools/rel2elf.mjs image."""
        va, fsz, _, flags = self.loads[1]
        out = [self.word(va + 4 * i) for i in range(fsz // 4)]
        out = [w for w in out if w]
        assert all(self.is_code(w) for w in out), '.ctors is not where tools/rel2elf.mjs puts it'
        return out


def sext16(x):
    return x - 0x10000 if x & 0x8000 else x


def refs_of(elf, start, limit=4000):
    """Constant propagation (lis/addi/ori/li/mr) from `start` to its first blr. Returns the addresses
    it computes or loads from/stores to, its calls [(target, known registers)] and its end."""
    reg, refs, calls, pc = {}, [], [], start
    for _ in range(limit):
        w = elf.word(pc)
        if w is None:
            break
        if w == 0x4e800020:
            return refs, calls, pc + 4
        op, d, a, imm = w >> 26, (w >> 21) & 31, (w >> 16) & 31, w & 0xffff
        if op == 15:
            if a == 0 or a in reg:
                reg[d] = ((imm << 16) + (reg[a] if a else 0)) & 0xffffffff
            else:
                reg.pop(d, None)
        elif op == 14:
            if a == 0:
                reg[d] = sext16(imm) & 0xffffffff
            elif a in reg:
                reg[d] = (reg[a] + sext16(imm)) & 0xffffffff
                refs.append(reg[d])
            else:
                reg.pop(d, None)
        elif op == 24:
            if d in reg:
                reg[a] = reg[d] | imm
                refs.append(reg[a])
            else:
                reg.pop(a, None)
        elif 32 <= op <= 55:
            if a in reg:
                refs.append((reg[a] + sext16(imm)) & 0xffffffff)
                if op & 1 and a:
                    reg[a] = (reg[a] + sext16(imm)) & 0xffffffff
            if op in (32, 33, 34, 35, 40, 41, 42, 43, 46):  # integer loads write rD
                reg.pop(d, None)
        elif op == 18:
            li = w & 0x03fffffc
            if li & 0x02000000:
                li -= 0x04000000
            if w & 1:
                calls.append(((pc + li) & 0xffffffff, dict(reg)))
                for r in [0] + list(range(3, 13)):
                    reg.pop(r, None)
        elif op == 31:
            xo, b = (w >> 1) & 0x3ff, (w >> 11) & 31
            if xo == 444 and d == b:
                if d in reg:
                    reg[a] = reg[d]
                else:
                    reg.pop(a, None)
            elif xo not in (151, 215, 407, 183, 247, 439, 663, 695, 727, 759, 983, 662, 918):
                reg.pop(d, None)
                reg.pop(a, None)
        elif op not in (16, 19, 11, 10, 46, 47, 62, 58):
            reg.pop(d, None)
            reg.pop(a, None)
        pc += 4
    return refs, calls, pc


def refs_range(elf, start, end):
    """Constant-propagated data references over [start, end), continuing past
    nested blrs (unlike refs_of, which stops at the first blr): the whole-body
    scan the sinits-string rule needs."""
    reg, refs, pc = {}, [], start
    while pc < end:
        w = elf.word(pc)
        if w is None:
            break
        op, d, a, imm = w >> 26, (w >> 21) & 31, (w >> 16) & 31, w & 0xffff
        if op == 15:
            if a == 0 or a in reg:
                reg[d] = ((imm << 16) + (reg[a] if a else 0)) & 0xffffffff
            else:
                reg.pop(d, None)
        elif op == 14:
            if a == 0:
                reg[d] = sext16(imm) & 0xffffffff
            elif a in reg:
                reg[d] = (reg[a] + sext16(imm)) & 0xffffffff
                refs.append(reg[d])
            else:
                reg.pop(d, None)
        elif op == 24:
            if d in reg:
                reg[a] = reg[d] | imm
                refs.append(reg[a])
            else:
                reg.pop(a, None)
        elif 32 <= op <= 55:
            if a in reg:
                refs.append((reg[a] + sext16(imm)) & 0xffffffff)
                if op & 1 and a:
                    reg[a] = (reg[a] + sext16(imm)) & 0xffffffff
            if op in (32, 33, 34, 35, 40, 41, 42, 43, 46):
                reg.pop(d, None)
        elif op == 18:
            if w & 1:
                for r in [0] + list(range(3, 13)):
                    reg.pop(r, None)
        elif op == 31:
            xo, b = (w >> 1) & 0x3ff, (w >> 11) & 31
            if xo == 444 and d == b:
                if d in reg:
                    reg[a] = reg[d]
                else:
                    reg.pop(a, None)
            elif xo not in (151, 215, 407, 183, 247, 439, 663, 695, 727, 759, 983, 662, 918):
                reg.pop(d, None)
                reg.pop(a, None)
        elif op not in (16, 19, 11, 10, 46, 47, 62, 58):
            reg.pop(d, None)
            reg.pop(a, None)
        pc += 4
    return refs


def scan_this(elf, all_elfs, start, func_starts, this_at_entry=False, mark_alloc=False, limit=8000):
    """Const-prop scan with a symbolic `this` (the fresh allocation), in the
    shape of the lane-A research scanner: registers hold ('c', value) or
    ('t', offset-from-this) or None. Records stw/stwx stores at this+0x60
    with a constant source, the calls (with r3's symbolic value before the
    call), and the allocation call/size when mark_alloc is set (first call
    made with a constant size in r3 - _save_gpr pre-calls have r3 unknown).
    A bctrl with LK=1 is a call, not a terminator; a blr (or a tail `b` to
    another function) stops the scan. Returns a dict like refs_of's."""
    THIS0 = ('t', 0)
    reg = [None] * 32
    if this_at_entry:
        reg[3] = THIS0
    res = {'stores60': [], 'calls': [], 'alloc_idx': -1, 'alloc_size': None, 'tail': None, 'end': None}
    pc = start
    def word_any(a):
        for e in all_elfs:
            w = e.word(a)
            if w is not None:
                return w
        return None
    for _ in range(limit):
        w = elf.word(pc)
        if w is None:
            break
        if w == 0x4e800020:
            res['end'] = pc + 4
            break
        op, d, a, b = w >> 26, (w >> 21) & 31, (w >> 16) & 31, (w >> 11) & 31
        imm = w & 0xffff
        def pop(r):
            if r:
                reg[r] = None
        if op == 15:  # lis/addis
            if a == 0:
                reg[d] = ('c', (imm << 16) & 0xffffffff)
            elif reg[a] and reg[a][0] == 'c':
                reg[d] = ('c', (reg[a][1] + (imm << 16)) & 0xffffffff)
            else:
                pop(d)
        elif op in (14, 12, 13):  # addi/addic/addic.
            if a == 0:
                reg[d] = ('c', sext16(imm) & 0xffffffff)
            elif reg[a] and reg[a][0] == 'c':
                reg[d] = ('c', (reg[a][1] + sext16(imm)) & 0xffffffff)
            elif reg[a] and reg[a][0] == 't':
                reg[d] = ('t', reg[a][1] + sext16(imm))
            else:
                pop(d)
        elif op == 24:  # ori rA,rS,imm (rt=d src, ra=a dst)
            if reg[d] and reg[d][0] == 'c':
                reg[a] = ('c', reg[d][1] | imm)
            else:
                pop(a)
        elif op == 25:  # oris
            if reg[d] and reg[d][0] == 'c':
                reg[a] = ('c', reg[d][1] | (imm << 16))
            else:
                pop(a)
        elif op in (32, 33):  # lwz/lwzu
            ea_c = ea_t = None
            if a == 0:
                ea_c = sext16(imm) & 0xffffffff
            elif reg[a] and reg[a][0] == 'c':
                ea_c = (reg[a][1] + sext16(imm)) & 0xffffffff
            elif reg[a] and reg[a][0] == 't':
                ea_t = reg[a][1] + sext16(imm)
            if ea_c is not None:
                v = word_any(ea_c)
                reg[d] = ('c', v) if v is not None else None
            else:
                reg[d] = None
            if op == 33 and a:
                reg[a] = ('c', ea_c) if ea_c is not None else (('t', ea_t) if ea_t is not None else None)
        elif op == 36 or op == 37:  # stw/stwu
            total = ea_c = None
            if a == 0:
                total, ea_c = sext16(imm), sext16(imm) & 0xffffffff
            elif reg[a] and reg[a][0] == 't':
                total = reg[a][1] + sext16(imm)
            elif reg[a] and reg[a][0] == 'c':
                ea_c = (reg[a][1] + sext16(imm)) & 0xffffffff
            if total == 0x60:
                res['stores60'].append((pc, reg[d]))
            if op == 37 and a:
                reg[a] = ('c', ea_c) if ea_c is not None else (('t', total) if total is not None else None)
        elif op == 18:  # b/bl
            li = w & 0x03fffffc
            if li & 0x02000000:
                li -= 0x04000000
            aa, lk = (w >> 1) & 1, w & 1
            tgt = (((0 if aa else pc) + li) & 0xffffffff)
            if lk:
                r3b = reg[3]
                res['calls'].append({'pc': pc, 'target': tgt, 'r3': r3b, 'idx': len(res['calls'])})
                reg[0] = None
                for r in range(3, 13):
                    reg[r] = None
                if mark_alloc and res['alloc_idx'] < 0 and r3b and r3b[0] == 'c':
                    reg[3] = THIS0
                    res['alloc_idx'] = len(res['calls']) - 1
                    res['alloc_size'] = r3b[1]
                elif r3b and r3b[0] == 't':
                    reg[3] = r3b
            else:
                if tgt in func_starts and tgt != start:
                    res['tail'] = tgt
                    res['end'] = pc + 4
                    break
        elif op == 16:
            pass  # bc: fall through linearly (as refs_of does)
        elif op == 19:
            xo, lk = (w >> 1) & 0x3ff, w & 1
            if xo in (528, 16):
                if lk:  # bctrl/bclrl: indirect call, keep scanning
                    r3b = reg[3]
                    res['calls'].append({'pc': pc, 'target': None, 'r3': r3b, 'idx': len(res['calls'])})
                    reg[0] = None
                    for r in range(3, 13):
                        reg[r] = None
                    if r3b and r3b[0] == 't':
                        reg[3] = r3b
                else:
                    res['end'] = pc + 4
                    break
        elif op == 31:
            xo = (w >> 1) & 0x3ff
            if xo == 444:  # or / mr
                if d == b:
                    reg[a] = reg[d]
                elif reg[d] and reg[d][0] == 'c' and reg[b] and reg[b][0] == 'c':
                    reg[a] = ('c', reg[d][1] | reg[b][1])
                elif reg[d] and reg[d][0] == 't' and reg[b] and reg[b][0] == 'c' and reg[b][1] == 0:
                    reg[a] = reg[d]
                elif reg[b] and reg[b][0] == 't' and reg[d] and reg[d][0] == 'c' and reg[d][1] == 0:
                    reg[a] = reg[b]
                else:
                    pop(a)
            elif xo == 151:  # stwx rS,rA,rB
                total = None
                if reg[a] and reg[a][0] == 't' and reg[b] and reg[b][0] == 'c':
                    total = reg[a][1] + (reg[b][1] | 0)
                elif reg[b] and reg[b][0] == 't' and reg[a] and reg[a][0] == 'c':
                    total = reg[b][1] + (reg[a][1] | 0)
                if total == 0x60:
                    res['stores60'].append((pc, reg[d]))
            elif xo == 23:  # lwzx
                if reg[a] and reg[a][0] == 'c' and reg[b] and reg[b][0] == 'c':
                    v = word_any((reg[a][1] + reg[b][1]) & 0xffffffff)
                    reg[d] = ('c', v) if v is not None else None
                else:
                    pop(d)
            elif xo == 266:  # add
                if reg[a] and reg[a][0] == 'c' and reg[b] and reg[b][0] == 'c':
                    reg[d] = ('c', (reg[a][1] + reg[b][1]) & 0xffffffff)
                elif reg[a] and reg[a][0] == 't' and reg[b] and reg[b][0] == 'c':
                    reg[d] = ('t', reg[a][1] + (reg[b][1] | 0))
                elif reg[b] and reg[b][0] == 't' and reg[a] and reg[a][0] == 'c':
                    reg[d] = ('t', reg[b][1] + (reg[a][1] | 0))
                else:
                    pop(d)
            elif xo in (28, 60, 316, 284):
                if reg[d] and reg[d][0] == 'c' and reg[b] and reg[b][0] == 'c':
                    v = (reg[d][1] & reg[b][1]) if xo == 28 else (reg[d][1] & ~reg[b][1]) if xo == 60 else (reg[d][1] ^ reg[b][1]) if xo == 316 else ~(reg[d][1] ^ reg[b][1])
                    reg[a] = ('c', v & 0xffffffff)
                else:
                    pop(a)
            elif xo in (0, 32):
                pass  # cmp/cmpl
            elif xo in (20, 55, 87, 119):
                pop(d)
            elif xo in (24, 536, 792, 26, 824):
                pop(a)
            else:
                pop(d); pop(a)
        elif op == 7:  # mulli
            if reg[a] and reg[a][0] == 'c':
                reg[d] = ('c', (reg[a][1] * sext16(imm)) & 0xffffffff)
            else:
                pop(d)
        elif op == 8:  # subfic
            if reg[a] and reg[a][0] == 'c':
                reg[d] = ('c', (sext16(imm) - reg[a][1]) & 0xffffffff)
            else:
                pop(d)
        elif op in (10, 11):
            pass  # cmpi/cmpli
        elif op in (20, 21, 23):
            pop(a)
        elif op == 46:  # lmw
            for r in range(d, 32):
                reg[r] = None
        elif op == 47:
            pass  # stmw
        elif op == 17:
            break  # sc
        else:
            pop(d)
        pc += 4
    return res


def own_vtable(elfs_all, elf, ci, func_starts):
    """The class's own vtable from its classInit: the last constant +0x60
    store in the classInit body (ctor inlined), else in the first
    post-alloc constructor it calls with r3 == this. Returns (vtable,
    alloc_size) or (None, size)."""
    def last_const(stores):
        for _pc, src in reversed(stores):
            if src and src[0] == 'c':
                return src[1]
        return None
    scan = scan_this(elf, elfs_all, ci, func_starts, mark_alloc=True)
    v = last_const(scan['stores60'])
    if v is not None:
        return v, scan['alloc_size']
    own = None
    for c in scan['calls']:
        if c['idx'] <= scan['alloc_idx']:
            continue
        if c['r3'] == ('t', 0):
            own = c
            break
    if own is None and scan['alloc_idx'] >= 0 and len(scan['calls']) > scan['alloc_idx'] + 1:
        own = scan['calls'][scan['alloc_idx'] + 1]
    if own is None and scan['tail'] is not None:
        v = last_const(scan_this(elf, elfs_all, scan['tail'], func_starts, this_at_entry=True)['stores60'])
        return v, scan['alloc_size']
    if own is None or own['target'] is None:
        return None, scan['alloc_size']
    tgt = own['target']
    telf = next((e for e in elfs_all if e.is_code(tgt)), None)
    if telf is None:
        return None, scan['alloc_size']
    v = last_const(scan_this(telf, elfs_all, tgt, func_starts, this_at_entry=True)['stores60'])
    return v, scan['alloc_size']


def vtable_slots(elf, r, other=None):
    """Code words of the vtable at `r` ({0, 0, slots...}), stopping at the first word that is not code."""
    if elf.word(r) != 0 or elf.word(r + 4) != 0:
        return []
    out, k = [], 2
    while k < 400:
        w = elf.word(r + 4 * k)
        if w is None or not (elf.is_code(w) or (other and other.is_code(w))):
            break
        out.append(w)
        k += 1
    return out


def main():
    elfs = {m: Elf(p) for m, p in zip(MODULES, sys.argv[1:5])}
    main_elf = Elf(sys.argv[5]) if len(sys.argv) > 5 else None

    # REL functions: module -> sorted [(address, row)]
    funcs = collections.defaultdict(list)
    known = {}       # address -> owner class from the name table
    name_of = {}
    for line in open(TABLE, encoding='utf-8'):
        p = line.rstrip('\r\n').split('\t')
        if len(p) < 10 or p[1] not in MODULES or not p[2].startswith('0x'):
            continue
        a = int(p[2], 16)
        funcs[p[1]].append(a)
        name_of[a] = p[7] or p[6] or p[5]
        if p[8] and p[9] == 'class':
            known[a] = base_class(p[8])
    for m in funcs:
        funcs[m].sort()
    func_starts_all = {a for l in funcs.values() for a in l}
    starts_of = {}   # address -> class whose source file it opens (constructor or classInit)
    for a, c in known.items():
        bare = re.escape(c.split('<')[0])
        if re.search(r'(^|::)%s\(' % bare, name_of[a]) or 'classInit' in name_of[a]:
            starts_of[a] = c
    module_of = {a: m for m, l in funcs.items() for a in l}

    # Classes: base, and the vtables stored at +0x60 (the last is the class's own).
    base, vtables = {}, collections.defaultdict(list)
    class_init = {}  # classInit address -> class
    rows = [l.rstrip('\r\n').split('\t') for l in open(CLASSES, encoding='utf-8')][1:]
    for p in rows:
        cls, mod, b = p[0], p[1], p[3]
        if b:
            base[cls] = b
        ev = p[5] if len(p) > 5 else ''
        m = re.search(r'vtable stores at \+0x60: (.*)$', ev)
        if mod in MODULES and m and m.group(1) != 'none':
            vts = [int(v, 16) for v in re.findall(r'=0x([0-9A-Fa-f]+)', m.group(1))]
            # inlined base constructors store their vtables first: walk up the base chain
            c = cls
            for v in reversed(vts):
                if c and v not in vtables[c]:
                    vtables[c].append(v)
                c = base.get(c)
        for a, c in re.findall(r'([0-9A-F]{8}) (\w+?)_classInit\b', ev):
            if c == cls:
                class_init[int(a, 16)] = cls
                starts_of[int(a, 16)] = cls

    def ancestors(c):
        seen = []
        while c and c not in seen:
            seen.append(c)
            c = base.get(c)
        return seen

    vt_start = {v for vs in vtables.values() for v in vs}
    in_vtable = collections.defaultdict(set)
    for cls, vs in vtables.items():
        for v in vs:
            elf = next((e for e in elfs.values() if e.word(v) is not None), None)
            if not elf:
                continue
            k = 2
            while True:
                a = v + 4 * k
                if k > 2 and a in vt_start:
                    break
                w = elf.word(a)
                if w is None or not any(e.is_code(w) for e in elfs.values()) and not (0x80004000 <= w < 0x80400000):
                    break
                if w in module_of:
                    in_vtable[w].add(cls)
                k += 1

    # ---- file markers: classInits (from the profiles) and __sinits (from .ctors)
    pe = elfs['d_profileNP']
    pnames = [main_elf.cstr(main_elf.word(PROFILE_NAMES + 4 * i) or 0) if main_elf else '' for i in range(PROFILES)]
    cinit = {}       # classInit -> {'m', 'profiles', 'ctor', 'sig', 'len'}
    profiles = []    # (id, name, module, profile address, classInit)
    for i in range(PROFILES):
        p = pe.word(PROFILE_LIST + 4 * i)
        m = next((mm for mm, e in elfs.items() if e.is_data(p or 0)), None)
        e = elfs[m] if m else main_elf
        ci = e.word(p) if e and p else None
        profiles.append((i, pnames[i] or '', m or 'main', p, ci))
        if not m or not ci or not e.is_code(ci):
            continue
        if ci not in cinit:
            refs, calls, end = refs_of(e, ci, 400)
            size = next((r[3] for t, r in calls if not e.is_code(t) and 3 in r), None)
            ctors = tuple(t for t, r in calls if e.is_code(t))
            data = tuple(sorted({x for x in refs if e.is_data(x)}))
            cinit[ci] = {'m': m, 'profiles': [], 'ctor': ctors[0] if ctors else None,
                         'sig': (size, ctors, data), 'len': end - ci}
            all_elfs = list(elfs.values()) + ([main_elf] if main_elf else [])
            vt, asz = own_vtable(all_elfs, e, ci, func_starts_all)
            cinit[ci]['vtable'] = vt
            cinit[ci]['alloc_size'] = size if size is not None else asz
        cinit[ci]['profiles'].append(pnames[i] or f'#{i}')
    sinit_names, ptmf = {}, {}   # __sinit -> classes of its states; state function -> (class, __sinit)
    sinits = collections.defaultdict(list)
    for m, e in elfs.items():
        for s in e.ctors():
            refs, calls, end = refs_of(e, s)
            names, targets = set(), set()
            for r in set(refs):
                st = e.cstr(r)
                if st and STATE.match(st):
                    names.add(STATE.match(st).group(1))
                for b in (r, r - 4, r - 8):
                    w2 = e.word(b + 8)
                    if e.word(b) == 0 and e.word(b + 4) == 0xffffffff and w2 is not None and e.is_code(w2):
                        targets.add(w2)
            sinit_names[s] = names
            sinits[m].append(s)
            if len(names) == 1:
                for f in targets:
                    ptmf[f] = (next(iter(names)), s)

    # Multi-class __sinits (JR_FLOOR_FIRE, LemmyFoothold in the corpus): segment
    # into registration blocks at calls to the module registrator; each block's
    # StateID strings name its class. PMF targets and handler vtables stored per
    # block take the block's class, so a mixed piece's state functions land on
    # the right class instead of the whole piece tailing to one of them.
    REGISTRATOR = {'d_profileNP': 0x80500160, 'd_basesNP': 0x80600160,
                   'd_enemiesNP': 0x80a00160, 'd_en_bossNP': 0x80c00160}

    def sinit_events(elf, s):
        """refs [(pc, ea)], stores [(pc, ea, const-src-or-None)], calls [(pc, target, regs)]
        over a __sinit body, const-prop like refs_of but keeping positions."""
        reg, refs, stores, calls, pc = {}, [], [], [], s
        for _ in range(4000):
            w = elf.word(pc)
            if w is None or w == 0x4e800020:
                break
            op, d, a, imm = w >> 26, (w >> 21) & 31, (w >> 16) & 31, w & 0xffff
            if op == 15:
                if a == 0 or a in reg:
                    reg[d] = ((imm << 16) + (reg[a] if a else 0)) & 0xffffffff
                else:
                    reg.pop(d, None)
            elif op == 14:
                if a == 0:
                    reg[d] = sext16(imm) & 0xffffffff
                elif a in reg:
                    reg[d] = (reg[a] + sext16(imm)) & 0xffffffff
                    refs.append((pc, reg[d]))
                else:
                    reg.pop(d, None)
            elif op == 24:
                if d in reg:
                    reg[a] = reg[d] | imm
                    refs.append((pc, reg[a]))
                else:
                    reg.pop(a, None)
            elif 32 <= op <= 55:
                if a in reg:
                    ea = (reg[a] + sext16(imm)) & 0xffffffff
                    refs.append((pc, ea))
                    if op in (36, 37, 38, 39, 44, 45, 47):
                        stores.append((pc, ea, reg.get(d)))
                    if op & 1 and a:
                        reg[a] = (reg[a] + sext16(imm)) & 0xffffffff
                if op in (32, 33, 34, 35, 40, 41, 42, 43, 46):
                    reg.pop(d, None)
            elif op == 18:
                li = w & 0x03fffffc
                if li & 0x02000000:
                    li -= 0x04000000
                if w & 1:
                    calls.append((pc, (pc + li) & 0xffffffff, dict(reg)))
                    for r in [0] + list(range(3, 13)):
                        reg.pop(r, None)
            elif op == 31:
                xo, b = (w >> 1) & 0x3ff, (w >> 11) & 31
                if xo == 444 and d == b:
                    if d in reg:
                        reg[a] = reg[d]
                    else:
                        reg.pop(a, None)
                elif xo not in (151, 215, 407, 183, 247, 439, 663, 695, 727, 759, 983, 662, 918):
                    reg.pop(d, None)
                    reg.pop(a, None)
            elif op not in (16, 19, 11, 10, 46, 47, 62, 58):
                reg.pop(d, None)
                reg.pop(a, None)
            pc += 4
        return refs, stores, calls

    handler_vt = {}   # vtable -> (class, __sinit), from multi-__sinit blocks
    for m, e in elfs.items():
        for s in sinits[m]:
            if len(sinit_names[s]) <= 1:
                continue
            refs, stores, calls = sinit_events(e, s)
            cuts = [pc for pc, t, _r in calls if t == REGISTRATOR[m]] + [1 << 32]
            prev = s
            for rpc in cuts:
                block_refs = [ea for pc, ea in refs if prev <= pc < rpc]
                block_stores = [v for pc, _ea, v in stores if prev <= pc < rpc and v is not None]
                names = set()
                for ea in block_refs + block_stores:
                    st = e.cstr(ea)
                    mm = STATE.match(st) if st else None
                    if mm:
                        names.add(mm.group(1))
                if len(names) == 1:
                    c = next(iter(names))
                    for r in set(block_refs):
                        for b in (r, r - 4, r - 8):
                            w2 = e.word(b + 8)
                            if e.word(b) == 0 and e.word(b + 4) == 0xffffffff and w2 is not None and e.is_code(w2):
                                if w2 not in ptmf or ptmf[w2][0] == c:
                                    ptmf[w2] = (c, s)
                    for v in block_stores:
                        if v not in handler_vt and vtable_slots(e, v, main_elf):
                            handler_vt[v] = (c, s)
                prev = rpc + 4

    # Files: pieces from one classInit to the next.
    pieces = []
    for m, e in elfs.items():
        lo, hi = e.text[0]
        cuts = sorted({lo, hi} | {a for a, d in cinit.items() if d['m'] == m})
        for k in range(len(cuts) - 1):
            a, b = cuts[k], cuts[k + 1]
            pieces.append({'m': m, 'lo': a, 'hi': b, 'start': a if a in cinit else None,
                           'fs': [x for x in funcs[m] if a <= x < b],
                           'ends': [s for s in sinits[m] if a <= s < b]})
    for p in pieces:
        p['cls'] = None
        if p['start']:
            d = cinit[p['start']]
            # the constructor it calls names the class only when the classInit is just `new` and
            # that call: a classInit with the constructor inlined calls the base constructor first
            stub = d['len'] <= 0x40 and len(d['sig'][1]) == 1
            p['cls'] = class_init.get(p['start']) or known.get(p['start']) or (known.get(d['ctor']) if stub else None)

    def only_classinit(i):
        p = pieces[i]
        if not p['start'] or p['ends'] or any(a != p['start'] for a in p['fs']):
            return False
        return p['hi'] - p['lo'] <= (cinit[p['start']]['len'] + 15) & ~15

    def run_before(i):
        """Indexes of the classInit-only pieces right before piece i, and i."""
        out, j = [i], i - 1
        while j >= 0 and pieces[j]['m'] == pieces[i]['m'] and only_classinit(j):
            out.append(j)
            j -= 1
        return out

    for i, p in enumerate(pieces):
        run = run_before(i)
        sigs = {cinit[pieces[j]['start']]['sig'] for j in run if pieces[j]['start']}
        p['multi'] = len(sigs) > 1                 # several classes in one file
        p['alias'] = len(run) > 1 and len(sigs) == 1  # several profiles, one class
        p['leader'] = bool(p['start']) and not (i > 0 and pieces[i - 1]['m'] == p['m'] and only_classinit(i - 1))
    leaders = collections.defaultdict(list)
    for p in pieces:
        if p['leader']:
            leaders[p['m']].append(p['start'])

    # profile-vtable: name a piece by its constructor's own vtable when every
    # named profile storing that vtable agrees on one class and the
    # allocation sizes match. Sibling classes that share a vtable (the
    # confusions in the leave-one-out score below) abstain by the purity guard.
    def evidence(p, skip=None):
        ev = set()
        for a in p['fs']:
            if a == skip:
                continue
            if a in known:
                ev.add(known[a])
            if a in ptmf:
                ev.add(ptmf[a][0])
        for s in p['ends']:
            ev |= sinit_names[s]
        if p['cls'] and not p['alias']:
            ev.add(p['cls'])
        return ev

    def own_vtable_slots(p):
        e = elfs[p['m']]
        refs, calls, end = refs_of(e, p['start'], 400)
        allrefs = set(refs)
        for t, r in calls:
            if e.is_code(t):
                allrefs |= set(refs_of(e, t, 2000)[0])
        out = set()
        for r in allrefs:
            if e.is_data(r):
                out.update(w for w in vtable_slots(e, r, main_elf) if p['lo'] <= w < p['hi'])
        return out

    # Profiles: the class each classInit builds.
    piece_of = {p['start']: i for i, p in enumerate(pieces) if p['start']}

    def built(ci):
        i = piece_of.get(ci)
        if i is None:
            return '', ''
        p = pieces[i]
        if p.get('vt_pred'):
            return p['cls'], 'ctor vtable (profile-vtable rule)'
        if p.get('ext_pred'):
            return p['cls'], 'external profile table (ci-verified)'
        if p.get('invented_pred'):
            return p['cls'], 'invented name (user-authorized)'
        if p['cls'] and not p['alias']:
            return p['cls'], 'symbols (classInit or constructor)'
        # identical classInits run on to the piece that holds the code
        j = i
        while only_classinit(j) and j + 1 < len(pieces) and pieces[j + 1]['m'] == p['m'] and pieces[j + 1]['start'] \
                and cinit[pieces[j + 1]['start']]['sig'] == cinit[ci]['sig']:
            j += 1
        q = pieces[j]
        if (j == i or cinit[q['start']]['sig'] == cinit[ci]['sig']) and not q['multi'] and len(q['ends']) <= 1:
            ev = evidence(q)
            if len(ev) == 1:
                c = next(iter(ev))
                if j != i:
                    return c, f'same code as the classInit at 0x{q["start"]:08x}, whose file is {c}'
                return c, ('its file\'s __sinit builds its states' if any(c in sinit_names[s] for s in q['ends']) else 'the symbols in its file')
        return (p['cls'] or ''), ('symbols (classInit or constructor)' if p['cls'] else '')

    def named_cls(p):
        # The class built() names this piece by, before any profile-vtable
        # prediction: symbols, stub ctor, or a singleton evidence set.
        if p['start']:
            c, _w = built(p['start'])
            if c:
                return c
        return p['cls']

    vt_votes = collections.defaultdict(list)
    for p in pieces:
        c = named_cls(p)
        if c and p['start'] and cinit[p['start']].get('vtable') is not None:
            d = cinit[p['start']]
            vt_votes[d['vtable']].append((p['start'], c, d.get('alloc_size')))

    def vt_predict(p, exclude_ci=None):
        d = cinit.get(p['start']) if p['start'] else None
        vt = d.get('vtable') if d else None
        if vt is None or d.get('alloc_size') is None:
            return None
        vs = [(c, s) for ci_, c, s in vt_votes.get(vt, []) if ci_ != exclude_ci]
        if not vs or len({c for c, _s in vs}) != 1:
            return None
        if any(s != d['alloc_size'] for _c, s in vs):
            return None
        return vs[0][0]

    for p in pieces:
        p['cls0'] = p['cls']   # pre-prediction naming, for holder credit below

    vt_named_pieces = []
    ext_named_pieces = []
    for p in pieces:
        if not p['cls'] and p['start']:
            ext = EXT_BY_CI.get(p['start'])
            if ext is not None and ext[2] == p['m']:
                p['cls'] = ext[1]
                p['ext_pred'] = True
                ext_named_pieces.append(p)
                continue
            pred = vt_predict(p)
            if pred is not None:
                p['cls'] = pred
                p['vt_pred'] = True
                vt_named_pieces.append(p)

    # vt-slot-aug holders: class-bases in_vtable holders union own-vtable slot
    # holders extracted from each classInit, credited to the classInit's
    # pre-prediction naming (vt_pred pieces excluded: their holder class would
    # be the very prediction being tested).
    holders_aug = collections.defaultdict(set)
    for w, cs in in_vtable.items():
        holders_aug[w] |= {c for c in cs if re.match(r'^[A-Za-z_]\w*$', c)}
    for ci, d in cinit.items():
        vt = d.get('vtable')
        if vt is None:
            continue
        pi = piece_of.get(ci)
        if pi is None or pieces[pi].get('vt_pred'):
            continue
        holder = pieces[pi].get('cls0')
        if not holder or not re.match(r'^[A-Za-z_]\w*$', holder):
            continue
        e = elfs[d['m']]
        if e.word(vt) is None:
            e = next((x for x in elfs.values() if x.word(vt) is not None), e)
        for w in vtable_slots(e, vt, main_elf):
            holders_aug[w].add(holder)

    owner, how, evidence_of = {}, {}, {}
    score = collections.defaultdict(lambda: [0, 0])  # rule -> [agrees, disagrees] on known owners

    def place(a, c, rule, ev):
        if a in known:
            score[rule][0 if known[a] == c else 1] += 1
            return
        if a in module_of and a not in owner:
            owner[a], how[a], evidence_of[a] = c, rule, ev

    for a, c in class_init.items():
        if a in module_of:
            place(a, c, 'classInit', f'{c}_classInit (phase1-class-bases.tsv)')
    for p in vt_named_pieces:
        d = cinit[p['start']]
        place(p['start'], p['cls'], 'profile-vtable',
              f"constructor vtable 0x{d['vtable']:08x} (pure named vote, alloc {d.get('alloc_size')})")
    for p in ext_named_pieces:
        _pname, _cls, _mod, _decl = EXT_BY_CI[p['start']]
        place(p['start'], p['cls'], 'ext-profile',
              f'external mkwcat/nsmbw-project header {_decl}' if _decl else 'external nsmbw-project header (ci-verified)')
    known_or_init = lambda x: known.get(x) or (owner.get(x) if how.get(x) == 'classInit' else None)
    cur = lambda a: known.get(a) or owner.get(a)

    def cinit_words(a):
        d = cinit[a]
        return 'classInit of ' + '/'.join(d['profiles'])

    # State functions, the __sinit, its template code.
    for f, (c, s) in ptmf.items():
        place(f, c, 'state-function', f'a state function of {c}: the __sinit at 0x{s:08x} builds its member-function pointer with {c}::StateID_*')
    for p in pieces:
        for s in p['ends']:
            if len(sinit_names[s]) == 1:
                c = next(iter(sinit_names[s]))
                place(s, c, 'sinit-states', f'the __sinit that builds {c}::StateID_*')
        # Per-__sinit template slots, bounded by the next __sinit in the piece
        # (multi-__sinit pieces: each __sinit's template code trails it until
        # the next __sinit's TU begins - the Wendy piece's first template zone
        # ends well before its second __sinit).
        ends_sorted = sorted(p['ends'])
        fs_set = set(p['fs'])
        e = elfs[p['m']]
        for i, s in enumerate(ends_sorted):
            if len(sinit_names[s]) != 1:
                continue
            c = next(iter(sinit_names[s]))
            bound = ends_sorted[i + 1] if i + 1 < len(ends_sorted) else p['hi']
            prev_bound = ends_sorted[i - 1] if i else p['lo']
            for r in set(refs_of(e, s)[0]):
                if not e.is_data(r):
                    continue
                slots = [w for w in vtable_slots(e, r, main_elf) if w in fs_set]
                after = [w for w in slots if s < w < bound]
                for f in after:
                    place(f, c, 'sinit-vtable', f'after the __sinit at 0x{s:08x} ({c} states), a slot of a vtable it stores')
                # Before the __sinit, template adaptors of the same vtable sit
                # just ahead of it; the trailing slot is the witness that this
                # head is the __sinit's own template vtable (lane AB: the
                # witness set is 120 agree / 0 disagree on placed rows).
                if after:
                    for f in slots:
                        if prev_bound <= f < s:
                            place(f, c, 'sinit-vtable',
                                  f'before the __sinit at 0x{s:08x} ({c} states), a slot of a vtable it stores whose slots also trail that __sinit')

    # Mixed-piece corrections (lane Q): exact per-block signals ahead of the
    # file/between/tail stages, which otherwise sweep a mixed piece's later
    # class to the earlier class wholesale.
    piece_of_addr = {}
    for p in pieces:
        for a in p['fs']:
            piece_of_addr[a] = p

    def piece_at(m, a):
        for p in pieces:
            if p['m'] == m and p['lo'] <= a < p['hi']:
                return p
        return None

    for vt, (c, s) in handler_vt.items():
        sm = next((m for m, e in elfs.items() if e.is_code(s)), None)
        sp = piece_at(sm, s) if sm else None
        if not sp:
            continue
        for w in vtable_slots(elfs[sm], vt, main_elf):
            if s < w < sp['hi'] and piece_of_addr.get(w) is sp:
                place(w, c, 'handler-slot',
                      f'a slot of handler vtable 0x{vt:08x} stored by the {c} block of the __sinit at 0x{s:08x}')

    for m, l in funcs.items():
        for i, a in enumerate(l):
            end = l[i + 1] if i + 1 < len(l) else elfs[m].text[-1][1]
            subs = [t for t in ptmf if a < t < end]
            if len(subs) < 2:
                continue
            classes = {ptmf[t][0] for t in subs}
            pa = piece_of_addr.get(a)
            if len(classes) != 1 or pa is None or any(piece_at(m, t) is not pa for t in subs):
                continue
            c = next(iter(classes))
            place(a, c, 'span-pmf',
                  f'span holds {len(subs)} PMF sub-starts of {c} ({", ".join(hex(t) for t in subs[:4])}), all in its piece')

    for i, p in enumerate(pieces):
        if not p['start']:
            continue
        run = run_before(i)
        cis = [pieces[j]['start'] for j in run if pieces[j]['start']]
        if len(cis) < 2:
            continue
        names = set()
        for j in run:
            for s in pieces[j]['ends']:
                names |= sinit_names[s]
        if len(names) != len(cis):
            continue
        for a in cis:
            others = {class_init.get(x) or known.get(x) for x in cis if x != a}
            if None in others or len(others) != len(cis) - 1:
                continue
            rest = names - others
            if len(rest) == 1:
                c = next(iter(rest))
                place(a, c, 'ci-elim',
                      f'classInit run of {len(cis)} stubs; its __sinit names {sorted(names)}, the others are {sorted(others)}')

    def ci_own_ctor(elf, ci):
        # The constructor a classInit calls with r3 == this (or its tail call),
        # mirroring own_vtable; None when the ctor is inlined in the classInit.
        all_elfs = list(elfs.values()) + ([main_elf] if main_elf else [])
        scan = scan_this(elf, all_elfs, ci, func_starts_all, mark_alloc=True)
        for _pc, src in reversed(scan['stores60']):
            if src and src[0] == 'c':
                return None
        own = None
        for c in scan['calls']:
            if c['idx'] <= scan['alloc_idx']:
                continue
            if c['r3'] == ('t', 0):
                own = c
                break
        if own is None and scan['alloc_idx'] >= 0 and len(scan['calls']) > scan['alloc_idx'] + 1:
            own = scan['calls'][scan['alloc_idx'] + 1]
        if own is not None:
            return own['target']
        return scan['tail']

    ctor_votes = collections.defaultdict(set)
    for ci, d in cinit.items():
        ctor = ci_own_ctor(elfs[d['m']], ci)
        if ctor is None:
            continue
        pi = piece_of.get(ci)
        if pi is None:
            continue
        ev = evidence(pieces[pi], ctor)
        if len(ev) == 1:
            ctor_votes[ctor].add(next(iter(ev)))
    for ctor, cs in ctor_votes.items():
        if len(cs) == 1:
            c = next(iter(cs))
            place(ctor, c, 'ci-ctor',
                  f'constructor called by a classInit whose piece evidence is {c} alone')

    # descriptor-ref: descriptors (registrator r3 / block store targets) of a
    # multi-class __sinit's blocks; a same-piece function referencing only
    # one block class's descriptors takes that class.
    descriptor_class = {}
    for m, e in elfs.items():
        for s in sinits[m]:
            if len(sinit_names[s]) <= 1:
                continue
            refs, stores, calls = sinit_events(e, s)
            cuts = [pc for pc, t, _r in calls if t == REGISTRATOR[m]] + [1 << 32]
            prev = s
            for rpc in cuts:
                names = set()
                for pc, ea in refs:
                    if prev <= pc < rpc:
                        st = e.cstr(ea)
                        mm = STATE.match(st) if st else None
                        if mm:
                            names.add(mm.group(1))
                for pc, ea, v in stores:
                    if prev <= pc < rpc and v is not None:
                        st = e.cstr(v)
                        mm = STATE.match(st) if st else None
                        if mm:
                            names.add(mm.group(1))
                if len(names) == 1:
                    c = next(iter(names))
                    eas = {ea for pc, ea, _v in stores if prev <= pc < rpc}
                    eas |= {regs.get(3) for pc, t, regs in calls
                            if pc == rpc and t == REGISTRATOR[m] and regs.get(3) is not None}
                    for ea in eas:
                        if descriptor_class.get(ea) in (None, c):
                            descriptor_class[ea] = c
                        else:
                            descriptor_class[ea] = None
                prev = rpc + 4
    for p in pieces:
        if not any(len(sinit_names[s]) > 1 for s in p['ends']):
            continue
        el = elfs[p['m']]
        for a in p['fs']:
            nxt = next((x for x in funcs[p['m']] if x > a), p['hi'])
            hits = {descriptor_class[r] for r in refs_range(el, a, nxt) if descriptor_class.get(r)}
            if len(hits) == 1:
                c = next(iter(hits))
                place(a, c, 'descriptor-ref',
                      f'references only {c} registration descriptors of its piece\'s multi-class __sinit')

    # vt-slot-aug: own-vtable slot whose holder class is the piece evidence.
    for w, hs in holders_aug.items():
        p = piece_of_addr.get(w)
        if p is None:
            continue
        cand = hs & evidence(p, w)
        if len(cand) == 1:
            c = next(iter(cand))
            place(w, c, 'vt-slot-aug',
                  f'a slot of {c}\'s own vtable (class-bases + classInit-extracted holders); piece evidence agrees')

    # ext-tu5: the TU5 segment of the Wendy piece is dWmPyCamBase_c in the
    # external source (mkwcat TU range converts exactly onto
    # [0x80c55db0, 0x80c5711c); the ctor at the range start stores vt
    # 0x80c6c820 at +4, and daWmPlayer stores the object at +0x29c, its
    # mPyCamera member). TU4's derived classes stay unnamed there.
    tu5_spans = set()
    for w in vtable_slots(elfs['d_en_bossNP'], 0x80c6c820, main_elf):
        prev = None
        for a in funcs['d_en_bossNP']:
            if a <= w:
                prev = a
            else:
                break
        if prev is not None:
            tu5_spans.add(prev)
    for a in funcs['d_en_bossNP']:
        if a == 0x80c55db0 or 0x80c55db0 <= a < 0x80c5711c or a in tu5_spans:
            place(a, 'dWmPyCamBase_c', 'ext-tu5',
                  'TU5 segment of the external mkwcat TU range (range start == ctor 0x80c55db0 storing vt 0x80c6c820; daWmPlayer mPyCamera at +0x29c)')

    # Inside a file.
    for p in pieces:
        if p['multi'] or len(p['ends']) > 1:
            continue
        where = f'file from 0x{p["start"]:08x} ({cinit_words(p["start"])})' if p['start'] else f'code before 0x{p["hi"]:08x}'
        if p['start']:
            for x in own_vtable_slots(p):
                ev = evidence(p, x)
                if len(ev) == 1:
                    c = next(iter(ev))
                    place(x, c, 'file-vtable', f'{where}: a slot of the vtable its classInit stores; every owner there is {c}')
        sin = min(p['ends'] or [p['hi']])
        for x in p['fs']:
            if x >= sin:
                continue
            ev = evidence(p, x)
            if len(ev) != 1:
                continue
            c = next(iter(ev))
            after = next((a for a in p['fs'] if x < a < sin and (known.get(a) == c or ptmf.get(a, (None,))[0] == c)), None)
            if after:
                place(x, c, 'file-inner', f'{where}: every owner there is {c}; 0x{after:08x} ({c}) follows before its __sinit')
            elif x in known:
                score['file past the last owned function (not used)'][0 if known[x] == c else 1] += 1
        # sinits-string: before the __sinit, a function whose own whole-body
        # StateID references all name the piece's __sinit class. (The
        # file-inner after-test cannot fire here: no owned function of the
        # class sits between x and the __sinit; the references are the
        # function's own evidence.) Scored on known owners by place().
        if len(p['ends']) == 1 and len(sinit_names[p['ends'][0]]) == 1:
            c = next(iter(sinit_names[p['ends'][0]]))
            s = p['ends'][0]
            el = elfs[p['m']]
            for x in p['fs']:
                if x >= s:
                    continue
                names = set()
                for r in refs_range(el, x, next((a for a in funcs[p['m']] if a > x), p['hi'])):
                    st = el.cstr(r)
                    mm = STATE.match(st) if st else None
                    if mm:
                        names.add(mm.group(1))
                if names and names <= {c}:
                    place(x, c, 'sinits-string',
                          f'before the __sinit at 0x{s:08x}: references {c}::StateID_* only')

    pending_vtable = []
    for a, cs in in_vtable.items():
        cs = {c for c in cs if re.match(r'^[A-Za-z_]\w*$', c)}
        roots = [c for c in cs if all(c in ancestors(d) for d in cs)]
        if len(roots) == 1:
            pending_vtable.append((a, roots[0], 'slot of ' + ', '.join(sorted(cs))))

    # Callers: bl targets by calling function. Sites attribute to the nearest
    # preceding canonical start (listed function, __sinit or classInit): a
    # site inside a __sinit/classInit body between listed functions is that
    # body's call, not the previous listed function's (lane AF).
    union_starts = {m: sorted(set(funcs[m]) | set(sinits[m]) |
                              {a for a, d in cinit.items() if d['m'] == m})
                    for m in MODULES}
    callers = collections.defaultdict(set)
    for m, elf in elfs.items():
        starts = union_starts[m]
        for s, e in elf.text:
            idx = 0
            for pc in range(s, e, 4):
                w = elf.word(pc)
                if w is None or w >> 26 != 18 or w & 3 != 1:
                    continue
                li = w & 0x03FFFFFC
                if li & 0x02000000:
                    li -= 0x04000000
                t = (pc + li) & 0xFFFFFFFF
                if t not in module_of:
                    continue
                while idx + 1 < len(starts) and starts[idx + 1] <= pc:
                    idx += 1
                if starts and starts[idx] <= pc:
                    callers[t].add(starts[idx])

    pos = {a: (m, i) for m, l in funcs.items() for i, a in enumerate(l)}

    def neighbours(a, have):
        m, i = pos[a]
        l, out = funcs[m], set()
        for step in (-1, 1):
            j = i + step
            while 0 <= j < len(l) and not have(l[j]):
                j += step
            if 0 <= j < len(l):
                out.add(have(l[j]))
        return out

    def opens_between(m, lo, hi):
        return any(lo < s < hi for s in leaders[m])

    def fill(guard_callers=False):
        changed = 0
        for m, l in funcs.items():
            for i, a in enumerate(l):
                if cur(a):
                    continue
                p = i - 1
                while p >= 0 and not cur(l[p]):
                    p -= 1
                n = i + 1
                while n < len(l) and not cur(l[n]):
                    n += 1
                if p >= 0 and n < len(l) and cur(l[p]) == cur(l[n]) and not opens_between(m, l[p], l[n]):
                    if guard_callers:
                        # After data-pure seeds a mixed piece, a sole caller
                        # of another class (e.g. the BigKanon classInit calling
                        # its own helpers between Kanon placements) vetoes the
                        # neighbour fill for that function.
                        co = {cur(x) for x in callers.get(a, ()) if cur(x)}
                        if len(co) == 1 and cur(l[p]) not in co:
                            continue
                    place(a, cur(l[p]), 'between', f'0x{l[p]:08x} and 0x{l[n]:08x}')
                    changed += 1
        return changed

    # Score `between`, `callers` and `tail` against known owners (leave-one-out on the symbols).
    for p in pieces:
        c0 = named_cls(p)
        if c0 and p['start'] and not p.get('vt_pred'):
            vt = cinit[p['start']].get('vtable')
            full = vt_votes.get(vt, []) if vt is not None else []
            if len({c for _ci, c, _s in full}) != 1:
                continue  # impure group: application abstains, LOO mirrors it
            pred = vt_predict(p, exclude_ci=p['start'])
            if pred is not None:
                score['profile-vtable (leave-one-out)'][0 if pred == c0 else 1] += 1
    for m, l in funcs.items():
        for i, a in enumerate(l):
            if a not in known:
                continue
            p, n = i - 1, i + 1
            while p >= 0 and l[p] not in known:
                p -= 1
            while n < len(l) and l[n] not in known:
                n += 1
            if p >= 0 and n < len(l) and known[l[p]] == known[l[n]] and not opens_between(m, l[p], l[n]):
                score['between (symbols only)'][0 if known[a] == known[l[p]] else 1] += 1
            if p >= 0 and not opens_between(m, l[p], a + 1) and (n == len(l) or known[l[n]] != known[l[p]]) \
                    and (opens_between(m, a, l[n] + 1 if n < len(l) else 0xffffffff) or (n < len(l) and l[n] in starts_of)):
                score['tail (symbols only)'][0 if known[a] == known[l[p]] else 1] += 1
            if p >= 0 and n < len(l) and opens_between(m, l[p], l[n]):
                score['a classInit closes a class (symbols)'][0 if known[l[p]] != known[l[n]] else 1] += 1
    for a, cs in callers.items():
        if a in known:
            owners = {known.get(c) for c in cs}
            if len(owners) == 1 and None not in owners:
                c = next(iter(owners))
                if c in neighbours(a, lambda x: known.get(x) if x != a else None):
                    score['callers (symbols only)'][0 if known[a] == c else 1] += 1
    for p in pieces:
        if p['cls'] and not p['multi'] and len(p['ends']) <= 1:
            ev = set()
            for a in p['fs']:
                if a in known and a != p['start']:
                    ev.add(known[a])
                if a in ptmf:
                    ev.add(ptmf[a][0])
            for s in p['ends']:
                ev |= sinit_names[s]
            if len(ev) == 1:
                key = 'classInit named by its file (symbols; alias profiles)' if p['alias'] else 'classInit named by its file (symbols)'
                score[key][0 if next(iter(ev)) == p['cls'] else 1] += 1

    for a, c, ev in pending_vtable:
        if c in neighbours(a, lambda x: known_or_init(x) if x != a else None):
            place(a, c, 'vtable', ev)

    while fill():
        pass

    # Tail vetoes (lane Q): span PMF sub-starts unanimous for another class, or
    # the next piece's __sinit calls/registers the candidate (its global
    # ctor/dtor pair, which sits in the previous piece).
    sinit_regrefs = collections.defaultdict(list)   # addr -> [(__sinit, 'bl'|'r4')]
    for m, e in elfs.items():
        for s in sinits[m]:
            _refs, scalls, _end = refs_of(e, s)
            for t, regs in scalls:
                if e.is_code(t):
                    sinit_regrefs[t].append((s, 'bl'))
                if t == REGISTRATOR[m] and regs.get(4) is not None:
                    sinit_regrefs[regs[4]].append((s, 'r4'))

    def next_piece_sinit_ref(a, m):
        nxt = next((p for p in pieces if p['m'] == m and p['lo'] > a), None)
        if nxt is None:
            return False
        return any(piece_at(m, s) is nxt for s, _k in sinit_regrefs.get(a, ()))

    # Tail rule: A's file runs until the next file-opening classInit.
    for c in set(starts_of.values()):
        mine = [x for x in known if known[x] == c] + [x for x in starts_of if starts_of[x] == c]
        if len(mine) > 1:
            score['tail: first function opens the file (symbols)'][0 if starts_of.get(min(mine)) == c else 1] += 1
    for m, l in funcs.items():
        for i, a in enumerate(l):
            if cur(a):
                continue
            p = i - 1
            while p >= 0 and not cur(l[p]):
                p -= 1
            n = i + 1
            while n < len(l) and not cur(l[n]):
                n += 1
            nxt = l[n] if n < len(l) else 0xffffffff
            if p >= 0 and cur(l[p]):
                tc = cur(l[p])
                end_a = l[i + 1] if i + 1 < len(l) else elfs[m].text[-1][1]
                sclasses = {ptmf[t][0] for t in ptmf if a < t < end_a}
                if len(sclasses) == 1 and tc not in sclasses:
                    continue
                if next_piece_sinit_ref(a, m):
                    continue
            if p >= 0 and not opens_between(m, l[p], a + 1) and (n == len(l) or cur(l[n]) != cur(l[p])):
                s = next((s for s in leaders[m] if a < s <= nxt), None)
                if s is not None:
                    place(a, cur(l[p]), 'tail', f'after 0x{l[p]:08x}, before the file opened at 0x{s:08x}' + (f' ({cinit_words(s)})' if s in cinit else ''))
                elif n < len(l) and l[n] in starts_of:
                    place(a, cur(l[p]), 'tail', f'after 0x{l[p]:08x}, before {starts_of[l[n]]} opens its code at 0x{l[n]:08x}')
    while fill():
        pass

    # data-pure: in a mixed-evidence piece, a function whose whole-body data
    # references are shared only with known functions of one class, that
    # class is in the piece's (leave-self-out) evidence, and no sole caller
    # contradicts it. Referrers are built from the symbol owners only.
    data_referrers = collections.defaultdict(set)
    for a, c in known.items():
        m = module_of.get(a)
        if not m:
            continue
        li = funcs[m]
        j = li.index(a)
        nxt = li[j + 1] if j + 1 < len(li) else a
        for r in set(refs_range(elfs[m], a, nxt)):
            data_referrers[r].add(c)
    piece_of_addr = {}
    for p in pieces:
        for a in p['fs']:
            piece_of_addr[a] = p
    for m, l in funcs.items():
        el = elfs[m]
        for i, a in enumerate(l):
            p = piece_of_addr.get(a)
            if p is None:
                continue
            ev = evidence(p, a)
            if len(ev) < 2:
                continue
            nxt = l[i + 1] if i + 1 < len(l) else p['hi']
            votes = set()
            for r in set(refs_range(el, a, nxt)):
                rc = data_referrers.get(r)
                if rc and len(rc) == 1:
                    votes |= rc
            cand = votes & ev
            if len(cand) != 1:
                continue
            c = next(iter(cand))
            caller_owners = {cur(x) for x in callers.get(a, ()) if cur(x)}
            if len(caller_owners) == 1 and c not in caller_owners:
                continue
            place(a, c, 'data-pure',
                  f'data refs shared only with {c} functions; piece evidence agrees; callers {sorted(caller_owners) or "none known"}')

    while fill(guard_callers=True):
        pass

    # sinit-stub: a tiny const-return stub whose only BL sites (corpus-wide
    # in its module, raw scan) all lie in __sinit registration blocks of one
    # class takes that class; the block stores its return into the block's
    # descriptor at +0x30. Staged before sole-caller, whose span/canonical
    # attribution of those sites is exactly what misleads it.
    stub_ranges = []   # (lo, hi, class, module)
    for m, e in elfs.items():
        for s in sinits[m]:
            send = refs_of(e, s)[2]
            if len(sinit_names[s]) == 1:
                stub_ranges.append((s, send, next(iter(sinit_names[s])), m))
            elif len(sinit_names[s]) > 1:
                ev_refs, ev_stores, ev_calls = sinit_events(e, s)
                cuts = [pc for pc, t, _r in ev_calls if t == REGISTRATOR[m]] + [1 << 32]
                prev = s
                for rpc in cuts:
                    bnames = set()
                    for pc, ea in ev_refs:
                        if prev <= pc < rpc:
                            st = e.cstr(ea)
                            mm = STATE.match(st) if st else None
                            if mm:
                                bnames.add(mm.group(1))
                    for pc, ea, v in ev_stores:
                        if prev <= pc < rpc and v is not None:
                            st = e.cstr(v)
                            mm = STATE.match(st) if st else None
                            if mm:
                                bnames.add(mm.group(1))
                    if len(bnames) == 1:
                        stub_ranges.append((prev, rpc if rpc < (1 << 32) else send,
                                            next(iter(bnames)), m))
                    prev = rpc + 4

    def stub_shaped(elf, a):
        words = []
        for k in range(5):
            w = elf.word(a + 4 * k)
            if w is None:
                return False
            words.append(w)
            if w == 0x4e800020:
                break
        else:
            return False
        if len(words) < 3 or words[-1] != 0x4e800020:
            return False
        for j, w in enumerate(words[:-1]):
            op, d, aa = w >> 26, (w >> 21) & 31, (w >> 16) & 31
            if j == 0 and not (op == 15 and d == 3):
                return False
            if j == 1 and not (op == 14 and d == 3 and aa == 3):
                return False
            if j >= 2 and not (d == 3 and aa in (0, 3) and op in (14, 15, 24)):
                return False
        return True

    stub_targets = {a for m, l in funcs.items() for a in l if stub_shaped(elfs[m], a)}
    stub_sites = collections.defaultdict(list)
    for m, elf in elfs.items():
        for s0, e0 in elf.text:
            for pc in range(s0, e0, 4):
                w = elf.word(pc)
                if w is None or w >> 26 != 18 or w & 3 != 1:
                    continue
                li = w & 0x03fffffc
                if li & 0x02000000:
                    li -= 0x04000000
                t = (pc + li) & 0xFFFFFFFF
                if t in stub_targets and module_of.get(t) == m:
                    stub_sites[t].append(pc)
    for a in sorted(stub_targets):
        m = module_of[a]
        sites = stub_sites.get(a, [])
        if not sites:
            continue
        classes = set()
        for pc in sites:
            hit = [c for lo, hi, c, mm in stub_ranges if mm == m and lo <= pc < hi]
            if len(hit) != 1:
                classes = set()
                break
            classes.add(hit[0])
        if len(classes) == 1:
            c = next(iter(classes))
            place(a, c, 'sinit-stub',
                  f'const-return stub called only from {c} __sinit blocks (return stored into their descriptors)')

    # sole-caller: every BL caller (excluding self) already has one owner C,
    # and C is in the piece's leave-self-out evidence or is the piece's named
    # class. Strict form over a snapshot of the owners placed so far, so new
    # sole-caller placements cannot chain into each other; scored against the
    # symbols by place() (213/0 in lane K: the gate filters all 140 ungated
    # wrongs, the member-object-constructor calls). This is what places the
    # four BIGKARON helpers only the BigKanon classInit calls.
    owner_snapshot = {a: cur(a) for a in module_of}
    for m, l in funcs.items():
        for a in l:
            p = piece_of_addr.get(a)
            if p is None:
                continue
            cs = [x for x in callers.get(a, ()) if x != a]
            if not cs:
                continue
            owners = {owner_snapshot.get(x) for x in cs}
            if None in owners or len(owners) != 1:
                continue
            c = next(iter(owners))
            if c not in evidence(p, a) and c != named_cls(p):
                continue
            place(a, c, 'sole-caller',
                  f'every BL caller is {c} (strict sole-caller); piece evidence/named class agrees; '
                  f'callers {[hex(x) for x in sorted(set(cs))]}')

    # head-gap: singleton-evidence piece, function after the piece start and
    # before the __sinit, ahead of the first pre-__sinit anchor of the
    # evidence class (tier A; 104/0 on the symbols, 53/0 with no known
    # anchors at all), or with no such anchor when the class is named by
    # both the __sinit's states and the piece's class (tier B; 61/0 broader
    # pattern). Anchors are a snapshot so placements cannot chain.
    head_snapshot = {a: cur(a) for a in module_of}
    for m, l in funcs.items():
        for a in l:
            p = piece_of_addr.get(a)
            if p is None or p['multi'] or p['alias'] or len(p['ends']) > 1:
                continue
            ev = evidence(p, a)
            if len(ev) != 1:
                continue
            c = next(iter(ev))
            lo = p['start'] if p['start'] else p['lo']
            if a <= lo:
                continue
            first_end = p['ends'][0] if p['ends'] else None
            if first_end is not None and a >= first_end:
                continue
            anchors = [b for b in p['fs'] if b != a and head_snapshot.get(b) == c
                       and (first_end is None or b < first_end)]
            if anchors and min(anchors) > a:
                place(a, c, 'head-gap',
                      f'singleton-evidence piece; before the first pre-__sinit {c} anchor at '
                      f'0x{min(anchors):08x}; piece {p["lo"]:#x}..{p["hi"]:#x}')
            elif not anchors and named_cls(p) == c and any(sinit_names[s] == {c} for s in p['ends']):
                place(a, c, 'head-gap',
                      f'singleton-evidence piece named {c} by both its __sinit states and its class; '
                      f'before the __sinit at 0x{first_end:08x}; piece {p["lo"]:#x}..{p["hi"]:#x}')
            elif not anchors and named_cls(p) == c and p.get('ext_pred') and not next_piece_sinit_ref(a, m):
                # Tier C: the ext naming is the witness tier B gets from the
                # __sinit states; anchorless head of an ext-named piece, unless
                # the next piece's __sinit references the function (then it is
                # that piece's global, cf. the CAMERA pair in ZOOM_PIPE_DOWN).
                place(a, c, 'ext-head',
                      f'ext-named singleton-evidence piece; head before any {c} anchor; '
                      f'next piece __sinit does not reference it; piece {p["lo"]:#x}..{p["hi"]:#x}')

    # lane CA fork (invented names, user-authorized 2026-12-14): placed LAST,
    # just before the OUT write and after ext-head/head-gap, so place()
    # first-wins protects every evidence placement above (ext-tu5 included).
    # Unowned only: every tier skips symbol-known addresses, so the invented
    # rules stay unscored (place() scores knowns only) and the ext-head /
    # head-gap snapshots above are unchanged. VecHelper funcs are placed
    # source-named by the ext-tu tier below (lane BZ), not invented.
    _INV_PREFIX = 'INVENTED name (user-authorized 2026-12-14; no source evidence): '
    # CAMERA/MD_CAMERA (lane BX signal, BY how/evidence): ci-keyed naming
    # mirroring EXT_PROFILE for profiles.tsv (built() above); owner rows for
    # the piece's listed funcs, plus the __sinit's prev-piece global pair
    # (bl + registrator r4 via sinit_regrefs). Invented-only guard, as BX B1:
    # generalised sinit-global swept module-head glue (BX B2, rejected).
    _inv_piece_ev = {
        'dCamera_c': 'CAMERA profile 18 piece (ci 0x807a67d0) named dCamera_c; spelling attested only as main-DOL param type dScStage_c::setCamera(int, dCamera_c*) (RootCubed symbols; linkage to profile 18 unproven, laneAX)',
        'dMdCamera_c': 'MD_CAMERA profile 395 piece (ci 0x807a8110) named dMdCamera_c; no token for this spelling in any source searched (lanes AR/AX/AY)',
    }
    _inv_pair_ev = {
        'dCamera_c': 'CAMERA global pair in ZOOM_PIPE_DOWN piece 0x807a6570..0x807a67d0, referenced by CAMERA sinit 0x807a6fb0 -> dCamera_c',
        'dMdCamera_c': 'MD_CAMERA global pair at tail of WM_CS_SEQ_MNG piece 0x807a7000..0x807a8110, referenced by MD sinit 0x807a8a10 -> dMdCamera_c',
    }
    _inv_how = {'dCamera_c': 'invented-camera', 'dMdCamera_c': 'invented-mdcamera'}
    _sinit_targets = collections.defaultdict(list)
    for _t, _lst in sinit_regrefs.items():
        for _s, _kind in _lst:
            _sinit_targets[_s].append((_t, _kind))
    for _p in pieces:
        if not _p['cls'] and _p['start']:
            _inv = INVENTED_BY_CI.get(_p['start'])
            if _inv is not None and _inv[2] == _p['m']:
                _p['cls'] = _inv[1]
                _p['invented_pred'] = True
    for _idxp, _p in enumerate(pieces):
        if not _p.get('invented_pred'):
            continue
        _c = _p['cls']
        for _a in _p['fs']:
            if _a not in known:
                place(_a, _c, _inv_how[_c], _INV_PREFIX + _inv_piece_ev[_c])
        if not _p['ends'] or _idxp == 0 or pieces[_idxp - 1]['m'] != _p['m']:
            continue
        _prev = pieces[_idxp - 1]
        for _s in _p['ends']:
            for _t, _kind in _sinit_targets.get(_s, ()):
                if piece_at(_p['m'], _t) is _prev and _t not in known:
                    _pair_extra = '; RootCubed-token caveat as CAMERA piece rows' if _c == 'dCamera_c' else ''
                    place(_t, _c, _inv_how[_c],
                          _INV_PREFIX + _inv_pair_ev[_c] + f' ({_kind} reference from __sinit 0x{_s:08x} via sinit_regrefs{_pair_extra})')
    # TU4 (lane BW tiers, ctor-address order; t2 ctor before t4 ctor resolves
    # inherited t2/t4 exact slots; an unlisted ctor never claims its containing
    # span -- only a ctor whose own address is listed is placed, tier 2).
    # ext-tu5 already placed above, so shared/base slots (0x80c55a90 et al.)
    # and the shared TU5 slots stay dWmPyCamBase_c by first-wins.
    _boss = elfs['d_en_bossNP']
    _boss_funcs = set(funcs['d_en_bossNP'])
    _tu4_types = [(0x80c51ce0, 0x80c6c760, 0), (0x80c51e80, 0x80c6c6d8, 1),
                  (0x80c537c0, 0x80c6c650, 2), (0x80c552f0, 0x80c6c5c8, 3),
                  (0x80c55490, 0x80c6c540, 5), (0x80c555c0, 0x80c6c4b8, 4)]
    for _ctor, _vt, _typ in _tu4_types:
        for _i, _slot in enumerate(vtable_slots(_boss, _vt, main_elf)):
            if _slot in _boss_funcs and _slot not in known:
                place(_slot, f'dWmPyCam{_typ}_c', 'invented-tu4',
                      _INV_PREFIX + f'TU4 type{_typ} (vt 0x{_vt:08x}, ctor 0x{_ctor:08x}) -> dWmPyCam{_typ}_c; derived from dWmPyCamBase_c (ext-tu5); exact slot {_i} of vt 0x{_vt:08x} (ctor-address order resolves inherited slots)')
    for _ctor, _vt, _typ in _tu4_types:
        if _ctor in _boss_funcs and _ctor not in known:
            place(_ctor, f'dWmPyCam{_typ}_c', 'invented-tu4',
                  _INV_PREFIX + f'TU4 type{_typ} (vt 0x{_vt:08x}, ctor 0x{_ctor:08x}) -> dWmPyCam{_typ}_c; derived from dWmPyCamBase_c (ext-tu5); listed ctor storing vt 0x{_vt:08x} at +4 (type{_typ}); ctor addr itself listed')
    # ext-tu (lane BZ, source-named, not invented): the TU3 VecHelper segment
    # is its own TU d_wm_camera_move in the external source; the converted
    # TU range [0x80c508a0, 0x80c50aa0) tiles exactly with the demo TU start.
    for _a in funcs['d_en_bossNP']:
        if 0x80c508a0 <= _a < 0x80c50aa0 and _a not in known:
            place(_a, 'dWmCameraMove_c', 'ext-tu',
                  'external mkwcat TU range [0x80c508a0,0x80c50aa0) converts exactly (d_wm_camera_move); header d_wm_camera_move.h:5 class dWmCameraMove_c; layout fingerprint mPrevChange/mIsMove (lane BZ)')

    # TU3 demo (lane BW): vt-exact slot, then segment [demo ctor, first TU4
    # ctor). VecHelper addrs < demo ctor are excluded -- the unlisted demo
    # ctor's containing span (0x80c509b0) is NOT claimed.
    for _i, _slot in enumerate(vtable_slots(_boss, 0x80c6c474, main_elf)):
        if _slot in _boss_funcs and _slot not in known:
            place(_slot, 'dWmKameckDemoCamera_c', 'invented-tu3',
                  _INV_PREFIX + 'TU3 segment of the Wendy piece (laneJ/N segmentation: VecHelper head + WmDemoClass vt 0x80c6c474) named dWmKameckDemoCamera_c; TU5 base is dWmPyCamBase_c (ext-tu5); vt-exact slot 0 of vt 0x80c6c474 (ctor 0x80c50aa0 stores vt at +0)')
    for _a in funcs['d_en_bossNP']:
        if 0x80c50aa0 <= _a < 0x80c51ce0 and _a not in known:
            place(_a, 'dWmKameckDemoCamera_c', 'invented-tu3',
                  _INV_PREFIX + 'TU3 segment of the Wendy piece (laneJ/N segmentation: VecHelper head + WmDemoClass vt 0x80c6c474) named dWmKameckDemoCamera_c; TU5 base is dWmPyCamBase_c (ext-tu5); segment [0x80c50aa0,0x80c51ce0): >= demo ctor (vt 0x80c6c474 store), < first TU4 ctor')
    # TU4 segment fallback (lane BW tier 5; adds 0 after tiers 1-2 here):
    # still-unowned listed funcs in (first TU4 ctor, TU5 ctor) by nearest
    # preceding ctor in address order, inclusive.
    for _a in funcs['d_en_bossNP']:
        if not (0x80c51ce0 < _a < 0x80c55db0) or _a in known or _a in owner:
            continue
        _seg = None
        for _ctor, _vt, _typ in _tu4_types:
            if _ctor <= _a:
                _seg = (_ctor, _vt, _typ)
        if _seg is not None:
            place(_a, f'dWmPyCam{_seg[2]}_c', 'invented-tu4',
                  _INV_PREFIX + f'TU4 type{_seg[2]} (vt 0x{_seg[1]:08x}, ctor 0x{_seg[0]:08x}) -> dWmPyCam{_seg[2]}_c; derived from dWmPyCamBase_c (ext-tu5); segment fallback: nearest preceding ctor 0x{_seg[0]:08x} type{_seg[2]} (address order, inclusive)')

    with open(OUT, 'w', encoding='utf-8', newline='\n') as o:
        o.write('module\taddress\towner\thow\tevidence\n')
        for a in sorted(owner):
            o.write(f'{module_of[a]}\t0x{a:08x}\t{owner[a]}\t{how[a]}\t{evidence_of[a]}\n')

    named_new = 0
    with open(PROFILES_OUT, 'w', encoding='utf-8', newline='\n') as o:
        o.write('id\tprofile\tmodule\tprofileAddress\tclassInit\tclass\thow\n')
        for i, name, m, p, ci in profiles:
            c, w = ('', '')
            if m == 'main':
                c = class_init.get(ci, '') if ci else ''
                w = 'symbols (classInit)' if c else ''
            else:
                c, w = built(ci)
                if c and not w.startswith('symbols'):
                    named_new += 1
            o.write(f'{i}\t{name}\t{m}\t' + (f'0x{p:08x}' if p else '') + '\t' + (f'0x{ci:08x}' if ci else '') + f'\t{c}\t{w}\n')

    total = {m: sum(1 for a in l if a not in known) for m, l in funcs.items()}
    print('rules against the symbols (agree, disagree):')
    for k, v in sorted(score.items()):
        print(f'  {k}: {v[0]}, {v[1]}')
    by = collections.Counter((module_of[a], how[a]) for a in owner)
    for m in MODULES:
        placed = sum(v for (mm, _), v in by.items() if mm == m)
        print(f'{m}: {placed} of {total.get(m, 0)} unowned placed', {h: v for (mm, h), v in by.items() if mm == m})
    print(f'profiles: {len(profiles)}, {len(cinit)} REL classInits, {sum(1 for p in pieces if p["start"] and not p["cls"])} without a name in the symbols, {named_new} of those given a class here')


main()
