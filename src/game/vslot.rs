//! Byte offsets of virtual functions in the game's virtual tables, named after the
//! function the class holds there. A table starts with two zero words.

// daBullet_c
pub const DA_BULLET_SET_LAUNCH_MOTION: usize = 0x150; // name inferred from the function body

// dActor_c
pub const D_ACTOR_POST_EFFECT_AND_SOUND_AT_POINT: usize = 0xCC; // name inferred from the function body
pub const D_ACTOR_HAND_OFF_TO_MEMBER: usize = 0xD4; // name inferred from the function body

// daPlBase_c
pub const DA_PL_BASE_IS_ITEM_KINOPIO: usize = 0xE0;
pub const DA_PL_BASE_CHANGE_STATE: usize = 0x294;
pub const DA_PL_BASE_GET_HEAD_TOP_POS_P: usize = 0x3C0;
pub const DA_PL_BASE_GET_UNK_1070: usize = 0x3D4; // name inferred from the function body
pub const DA_PL_BASE_SET_FLAG_GET_EFFECT: usize = 0x41C;

// dEn_c
pub const D_EN_PLAY_SE_BY_BIT_158: usize = 0x158; // name inferred from the function body
pub const D_EN_PLAY_SE_379: usize = 0x15C; // name inferred from the function body
pub const D_EN_SET_DEATH_SOUND_SLIP: usize = 0x160;
pub const D_EN_PLAY_SE_BY_BIT: usize = 0x164; // name inferred from the function body
pub const D_EN_SPAWN_IMPACT_EFFECT: usize = 0x20C; // name inferred from the function body

// dHanaBodyBase_c
pub const D_HANA_BODY_BASE_MOVE_PROC: usize = 0x28;
pub const D_HANA_BODY_BASE_ANGRY_PROC: usize = 0x30;

// dWipeFader_c
pub const D_WIPE_FADER_STORE_THREE_WORDS: usize = 0x24; // name inferred from the function body

// DynamicModuleControl
pub const DYNAMIC_MODULE_CONTROL_GET_REGION_NAME: usize = 0x14; // name inferred from the function body
pub const DYNAMIC_MODULE_CONTROL_RELEASE_MODULE_READER: usize = 0x24; // name inferred from the function body

// dYoshiMdl_c
pub const D_YOSHI_MDL_COPY_JOINT_MATRIX: usize = 0x50; // name inferred from the function body

// EGG::ArcPlayer
pub const EGG_ARC_PLAYER_OPEN_DVD_ARCHIVE: usize = 0x10;
pub const EGG_ARC_PLAYER_OPEN_NAND_ARCHIVE: usize = 0x14;

// EGG::Effect
pub const EGG_EFFECT_RESET: usize = 0x98;

// EGG::EffectCreator
pub const EGG_EFFECT_CREATOR_STOP_ALL_EFFECT: usize = 0x10;

// EGG::EffectResource
pub const EGG_EFFECT_RESOURCE_SET_RESOURCE: usize = 0xC;

// EGG::ExEffectParam
pub const EGG_EX_EFFECT_PARAM_RESET: usize = 0xC;

// EGG::ExOneEmitter
pub const EGG_EX_ONE_EMITTER_ONE_EMITTER_STATE_BEGIN: usize = 0x20; // name inferred from the function body

// fBase_c
pub const F_BASE_EXECUTE: usize = 0x20;

// m3d::mdl_c
pub const M3D_MDL_REMOVE_MDL_CALLBACK_AND_BMDL: usize = 0x10; // name inferred from the function body

// mEf::effect_c
pub const M_EF_EFFECT_COPY_MATRIX_TO_FIELD44_AND_FLAG2: usize = 0x8C; // name inferred from the function body
pub const M_EF_EFFECT_UPDATE: usize = 0x94;

// NMSndObjectBase
pub const NM_SND_OBJECT_BASE_COUNT_CUES_BY_ID: usize = 0x1C; // name inferred from the function body

// nw4r::g3d::AnmObjChrNode
pub const NW4R_G3D_ANM_OBJ_CHR_NODE_DETACH_CHILD: usize = 0x40; // name inferred from the function body

// nw4r::g3d::AnmObjChrRes
pub const NW4R_G3D_ANM_OBJ_CHR_RES_GET_W278_TYPE: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjMatClrNode
pub const NW4R_G3D_ANM_OBJ_MAT_CLR_NODE_DETACH_CHILD: usize = 0x40; // name inferred from the function body

// nw4r::g3d::AnmObjMatClrRes
pub const NW4R_G3D_ANM_OBJ_MAT_CLR_RES_GET_W290_MATCLR_RES_TYPE: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjTexPatNode
pub const NW4R_G3D_ANM_OBJ_TEX_PAT_NODE_DETACH_CHILD: usize = 0x40; // name inferred from the function body

// nw4r::g3d::G3dObj
pub const NW4R_G3D_G3D_OBJ_DTOR: usize = 0x10;

// nw4r::g3d::ScnGroup
pub const NW4R_G3D_SCN_GROUP_REMOVE: usize = 0x38;

// nw4r::g3d::ScnLeaf
pub const NW4R_G3D_SCN_LEAF_CALC_WORLD_MATRIX: usize = 0x30; // name inferred from the function body

// nw4r::g3d::ScnMdl
pub const NW4R_G3D_SCN_MDL_GET_W285_SCNMDL_TYPE: usize = 0x14; // name inferred from the function body

// nw4r::g3d::ScnMdlSimple
pub const NW4R_G3D_SCN_MDL_SIMPLE_REMOVE_ANM_OBJ: usize = 0x38;

// nw4r::g3d::ScnObj
pub const NW4R_G3D_SCN_OBJ_SET_GROUP_FLAG: usize = 0x20; // name inferred from the function body

// nw4r::ut::NandFileStream
pub const NW4R_UT_NAND_FILE_STREAM_CLOSE: usize = 0x10;

// nw4r::ut::ResFont
pub const NW4R_UT_RES_FONT_GET_FIELD_14_7: usize = 0x58; // name inferred from the function body

// nw4r::ut::RomFont
pub const NW4R_UT_ROM_FONT_GET_FIELD_10_10: usize = 0x24; // name inferred from the function body
pub const NW4R_UT_ROM_FONT_GET_FIELD_10_C: usize = 0x28; // name inferred from the function body
pub const NW4R_UT_ROM_FONT_GET_BYTES_PER_CODE_UNIT: usize = 0x58; // name inferred from the function body

// sFStateID_c<daEnTogezoBase_c>
pub const SF_STATE_IDC_DA_EN_TOGEZO_BASE_C_GET_NAME: usize = 0x20; // name inferred from the function body

// sFStateID_c<daFireBall_Base_c>
pub const SF_STATE_IDC_DA_FIRE_BALL_BASE_C_GET_NAME: usize = 0x20; // name inferred from the function body

// sFStateID_c<daLiftDownOnBase_c>
pub const SF_STATE_IDC_DA_LIFT_DOWN_ON_BASE_C_GET_NAME: usize = 0x20; // name inferred from the function body

// sFStateID_c<daNetEnemy_c>
pub const SF_STATE_IDC_DA_NET_ENEMY_C_GET_NAME: usize = 0x20; // name inferred from the function body

// sFStateID_c<dEnemyCarry_c>
pub const SF_STATE_IDCD_ENEMY_CARRY_C_GET_NAME: usize = 0x20; // name inferred from the function body

// sStateID_c
pub const S_STATE_ID_IS_EQUAL: usize = 0x10;

pub const DA_PL_BASE_START_CUE_ROW_IF_SOUND_ON: usize = 0x434; // name inferred from the function body // daPlBase_c
pub const D_EF_FOLLOW_EFFECT_CREATE_EFFECT: usize = 0xA0; // dEf::followEffect_c
pub const D_EF_FOLLOW_EFFECT_FOLLOW: usize = 0xB0; // dEf::followEffect_c
pub const M_EF_LEVEL_EFFECT_CREATE_EFFECT: usize = 0xA0; // mEf::levelEffect_c
pub const M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE: usize = 0x18; // name inferred from the function body // m3d::mdl_c
pub const DA_PL_BASE_SET_RIDE_JR_CROWN: usize = 0x3B0; // daPlBase_c
pub const DA_PL_BASE_SET_RIDE_JR_CROWN_ANM: usize = 0x3BC; // daPlBase_c
pub const DA_PL_BASE_SET_RIDE_JR_CROWN_MTX: usize = 0x3B8; // daPlBase_c
pub const D_EN_JR_CLOWN_BASE_GET_W255B_F_1_0: usize = 0x3AC; // name inferred from the function body // dEnJrClownBase_c
pub const D_EN_JR_CLOWN_BASE_GET_W259A_TBL_F_8: usize = 0x384; // name inferred from the function body // dEnJrClownBase_c
pub const D_EN_JR_CLOWN_BASE_GET_W256B_TBL_RATE_20: usize = 0x2FC; // name inferred from the function body // dEnJrClownBase_c
pub const D_EN_JR_CLOWN_BASE_GET_W256B_TBL_FACTOR_0_6: usize = 0x300; // name inferred from the function body // dEnJrClownBase_c
pub const M3D_MDL_PLAY_BMDL_AND_CALC_BLEND: usize = 0x1C; // name inferred from the function body // m3d::mdl_c
pub const M3D_SCN_LEAF_REMOVE: usize = 0x10; // m3d::scnLeaf_c
// dActor_c
pub const D_ACTOR_GET_PLR_NO_PTR: usize = 0x6C; // name inferred from the function body
pub const D_ACTOR_RELEASE_CC: usize = 0x98; // name inferred from the function body

// daPlBase_c
pub const DA_PL_BASE_SET_DAMAGE: usize = 0x3F4;

// daEnHammerBros_c
pub const DA_EN_HAMMER_BROS_RETURN_ONE: usize = 0x2C8; // name inferred from the function body
pub const DA_EN_HAMMER_BROS_RETURN_THIRTY: usize = 0x2CC; // name inferred from the function body
pub const DA_EN_HAMMER_BROS_PLACE_HELD_HAMMER: usize = 0x2E8; // name inferred from the function body
pub const DA_EN_HAMMER_BROS_ATTACH_HAMMER: usize = 0x2EC; // name inferred from the function body
pub const DA_EN_HAMMER_BROS_RELEASE_HELD_HAMMER: usize = 0x2F0; // name inferred from the function body
pub const DA_EN_HAMMER_BROS_TICK_COUNTER_84C: usize = 0x300; // name inferred from the function body

// daEnIceBros_c
pub const DA_EN_ICE_BROS_RETURN_FRAME_CONSTANT: usize = 0x2CC; // name inferred from the function body
pub const DA_EN_ICE_BROS_SPAWN_PROFILE_118_AT_HAND: usize = 0x2F0; // name inferred from the function body

// daEnNoko_c
pub const DA_EN_NOKO_GET_FACING_AND_TABLE_ANGLE: usize = 0x304;
pub const DA_EN_NOKO_GET_POS: usize = 0x330; // name inferred from the function body

// daEnOP_c
pub const DA_EN_OP_NOOP_280: usize = 0x280; // name inferred from the function body
pub const DA_EN_OP_RETURN_ZERO_28C: usize = 0x28C; // name inferred from the function body
pub const DA_EN_OP_RETURN_ZERO_290: usize = 0x290; // name inferred from the function body

// dEn_c
pub const D_EN_ARM_BOYO_SCALE: usize = 0x224;
pub const D_EN_FORWARD_SHARED_STUB_24C: usize = 0x24C; // name inferred from the function body

// daEnHanachan_c
pub const DA_EN_HANACHAN_FORWARD_TO_STATE_MGR: usize = 0x260; // name inferred from the function body

// dHanaBodyBase_c
pub const D_HANA_BODY_BASE_LOAD_BIND_ASSETS: usize = 0xC; // name inferred from the function body
pub const D_HANA_BODY_BASE_ANIM_SPEED_ZERO: usize = 0x14; // name inferred from the function body

// mEf::effect_c
pub const M_EF_EFFECT_CREATE_EFFECT: usize = 0xA0;
pub const M_EF_EFFECT_FOLLOW: usize = 0xB0;

// mEf::levelEffect_c
pub const M_EF_LEVEL_EFFECT_BUILD_RECIPROCAL_PAIR_AND_PUBLISH: usize = 0x7C; // name inferred from the function body
pub const M_EF_LEVEL_EFFECT_SET_VECTOR_80: usize = 0x74; // name inferred from the function body
pub const M_EF_LEVEL_EFFECT_CREATE_EFFECT: usize = 0xA0;

// mEf::levelOneEffect_c
pub const M_EF_LEVEL_ONE_EFFECT_RESET: usize = 0x98;

// m3d::anmTexPat_c
pub const M3D_ANM_TEX_PAT_RUN_INDEXED_HELPER_LOOP: usize = 0x14; // name inferred from the function body
// DynamicModuleControl
pub const DYNAMIC_MODULE_CONTROL_MODULE_SIZE: usize = 0x10; // name inferred from the function body

// EGG::Allocator
pub const EGG_ALLOCATOR_RELAY_FIELDS: usize = 0xC; // name inferred from the function body

// EGG::Archive
pub const EGG_ARCHIVE_REMOVE_FROM_LIST_AND_RELEASE: usize = 0x8; // name inferred from the function body

// EGG::CoreControllerMgr
pub const EGG_CORE_CONTROLLER_MGR_BEGIN_FRAME: usize = 0x8;
pub const EGG_CORE_CONTROLLER_MGR_END_FRAME: usize = 0xC;

// EGG::Effect
pub const EGG_EFFECT_REFRESH_CHILD_EFFECT: usize = 0xC; // name inferred from the function body
pub const EGG_EFFECT_UPDATE: usize = 0x94;

// EGG::EffectCreator
pub const EGG_EFFECT_CREATOR_EFFECT_INSTALL_STATE_AND_DRAW: usize = 0x1C; // name inferred from the function body
pub const EGG_EFFECT_CREATOR_CREATE_EFFECT_BY_EMITTER_NAME: usize = 0x20; // name inferred from the function body

// EGG::ExEffect
pub const EGG_EX_EFFECT_RESET: usize = 0x24;

// EGG::ExEmitter
pub const EGG_EX_EMITTER_RESET: usize = 0x2C;

// EGG::ExParticle
pub const EGG_EX_PARTICLE_RESET: usize = 0x18;

// EGG::ExParticleManager
pub const EGG_EX_PARTICLE_MANAGER_RESET: usize = 0x24;

// EGG::ExpHeap
pub const EGG_EXP_HEAP_HEAP_DESTROY_VIA_DESTRUCTOR: usize = 0x1C; // name inferred from the function body

// EGG::FrmHeap
pub const EGG_FRM_HEAP_DESTROY_AND_FREE_IN_PARENT: usize = 0x1C; // name inferred from the function body

// EGG::LightManager
pub const EGG_LIGHT_MANAGER_ROW_TABLE_UPDATE_PASS: usize = 0x20; // name inferred from the function body
pub const EGG_LIGHT_MANAGER_ROW_TABLE_CLEAR_UPDATE_FLAGS: usize = 0x28; // name inferred from the function body

// EGG::Screen
pub const EGG_SCREEN_COPY_TO_G3_D: usize = 0x10;

// EGG::TextureBuffer
pub const EGG_TEXTURE_BUFFER_CONFIGURE: usize = 0xC;

// MemoryManager
pub const MEMORY_MANAGER_ALLOC_HEAP: usize = 0x60;

// bgTex_c
pub const BG_TEX_DESTROY_OBJECT: usize = 0x8; // name inferred from the function body

// dEf::followEffect_c
pub const D_EF_FOLLOW_EFFECT_CREATE_EFFECT: usize = 0xA0;
pub const D_EF_FOLLOW_EFFECT_FOLLOW: usize = 0xB0;

// m3d::anmMatClr_c::child_c
pub const M3D_ANM_MAT_CLR_CHILD_REMOVE: usize = 0x10;
pub const M3D_ANM_MAT_CLR_CHILD_ADVANCE_FRAME_WRAPPED: usize = 0x14; // name inferred from the function body

// m3d::anmTexPat_c::child_c
pub const M3D_ANM_TEX_PAT_CHILD_REMOVE: usize = 0x10;
pub const M3D_ANM_TEX_PAT_CHILD_ADVANCE_FRAME_WRAPPED: usize = 0x14; // name inferred from the function body

// m3d::anmTexSrt_c::child_c
pub const M3D_ANM_TEX_SRT_CHILD_REMOVE: usize = 0x10;
pub const M3D_ANM_TEX_SRT_CHILD_ADVANCE_FRAME_WRAPPED: usize = 0x14; // name inferred from the function body

// m3d::mdl_c
pub const M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE: usize = 0x18; // name inferred from the function body
pub const M3D_MDL_PLAY_BMDL_AND_CALC_BLEND: usize = 0x1C; // name inferred from the function body

// mDvd_command_c
pub const M_DVD_COMMAND_DTOR: usize = 0x8;

// mEf::levelEffect_c
pub const M_EF_LEVEL_EFFECT_CREATE_EFFECT: usize = 0xA0;

// mFaderBase_c
pub const M_FADER_BASE_FADE_IN: usize = 0x14;
pub const M_FADER_BASE_FADE_OUT: usize = 0x18;
pub const M_FADER_BASE_CALC: usize = 0x1C;

// nw4r::g3d::AnmObjChr
pub const NW4R_G3D_ANM_OBJ_CHR_RELEASE: usize = 0x34;

// nw4r::g3d::AnmObjChrBlend
pub const NW4R_G3D_ANM_OBJ_CHR_BLEND_REPLACE_CHILD: usize = 0x3C; // name inferred from the function body
pub const NW4R_G3D_ANM_OBJ_CHR_BLEND_WRITE_VALUE: usize = 0x48; // name inferred from the function body

// nw4r::g3d::AnmObjChrNode
pub const NW4R_G3D_ANM_OBJ_CHR_NODE_REPLACE_CHILD: usize = 0x3C; // name inferred from the function body

// nw4r::g3d::AnmObjChrRes
pub const NW4R_G3D_ANM_OBJ_CHR_RES_BIND: usize = 0x30;

// nw4r::g3d::AnmObjMatClrOverride
pub const NW4R_G3D_ANM_OBJ_MAT_CLR_OVERRIDE_DETACH_CHILD: usize = 0x40; // name inferred from the function body

// nw4r::g3d::AnmObjTexPatOverride
pub const NW4R_G3D_ANM_OBJ_TEX_PAT_OVERRIDE_DETACH_CHILD: usize = 0x40; // name inferred from the function body

// nw4r::g3d::AnmObjTexSrtOverride
pub const NW4R_G3D_ANM_OBJ_TEX_SRT_OVERRIDE_DETACH_CHILD: usize = 0x40; // name inferred from the function body

// nw4r::g3d::ScnGroup
pub const NW4R_G3D_SCN_GROUP_APPLY_SCENE_TRANSFORM: usize = 0x30; // name inferred from the function body
pub const NW4R_G3D_SCN_GROUP_REMOVE_3C: usize = 0x3C;

// nw4r::g3d::ScnMdl
pub const NW4R_G3D_SCN_MDL_ATTACH_ANM_OBJ_CHILD: usize = 0x34; // name inferred from the function body

// nw4r::g3d::ScnMdlSimple
pub const NW4R_G3D_SCN_MDL_SIMPLE_READ_FLAG_BIT8: usize = 0x24; // name inferred from the function body
pub const NW4R_G3D_SCN_MDL_SIMPLE_CALC_WORLD_MATRIX: usize = 0x30; // name inferred from the function body
pub const NW4R_G3D_SCN_MDL_SIMPLE_SET_ANM_OBJ: usize = 0x34;
pub const NW4R_G3D_SCN_MDL_SIMPLE_REMOVE_ANM_OBJ_3C: usize = 0x3C;

// nw4r::g3d::ScnObj
pub const NW4R_G3D_SCN_OBJ_READ_GROUP_FLAG: usize = 0x24; // name inferred from the function body
pub const NW4R_G3D_SCN_OBJ_GET_NEGATED_FIELD_98: usize = 0x28; // name inferred from the function body

// nw4r::g3d::ScnRoot
pub const NW4R_G3D_SCN_ROOT_DISPATCH_SCN_GROUP_TASK: usize = 0xC; // name inferred from the function body
pub const NW4R_G3D_SCN_ROOT_GET_W277_SCN_ROOT_TYPE: usize = 0x14; // name inferred from the function body
pub const NW4R_G3D_SCN_ROOT_SEARCH_CHILD_TREE: usize = 0x1C; // name inferred from the function body
pub const NW4R_G3D_SCN_ROOT_INSERT_CHILD: usize = 0x34; // name inferred from the function body
pub const NW4R_G3D_SCN_ROOT_REMOVE: usize = 0x38;

// nw4r::lyt::Layout
pub const NW4R_LYT_LAYOUT_BUILD_LAYOUT_TREE_FROM_RLYT: usize = 0xC; // name inferred from the function body

// nw4r::lyt::Material
pub const NW4R_LYT_MATERIAL_LAYOUT_RING_FIND_BY_DESCRIPTOR_KEY: usize = 0x24; // name inferred from the function body

// nw4r::lyt::Pane
pub const NW4R_LYT_PANE_DTOR: usize = 0x8;
pub const NW4R_LYT_PANE_PROPAGATE_ANIM_FLAG: usize = 0x5C; // name inferred from the function body

// nw4r::ut::TagProcessorBase<wchar_t>
pub const NW4R_UT_TAG_PROCESSOR_BASE_WCHAR_T_CALC_RECT: usize = 0x10;

// sFStateID_c<daLightBase_c>
pub const S_F_STATE_ID_DA_LIGHT_BASE_GET_NAME: usize = 0x20; // name inferred from the function body

// sFStateID_c<daRotObjsBase_c>
pub const S_F_STATE_ID_DA_ROT_OBJS_BASE_GET_NAME: usize = 0x20; // name inferred from the function body
// d2d::Multi_c
pub const D2D_MULTI_COPY_TRANSLATED_MATRIX: usize = 0x10; // name inferred from the function body
pub const D2D_MULTI_BUILD: usize = 0x14;



// daLiftRideMove_c
pub const DA_LIFT_RIDE_MOVE_UPDATE_WATER_SPLASH_LATCH: usize = 0xE0; // name inferred from the function body

// daPlBase_c
pub const DA_PL_BASE_SET_DEMO_CANNON_WARP: usize = 0x134;

// sStateMgr_c
pub const S_STATE_MGR_PUMP_STATE_MANAGER_WHILE_IDLE: usize = 0x10; // name inferred from the function body
pub const S_STATE_MGR_ACQUIRE_DESCRIPTOR: usize = 0x18; // name inferred from the function body
pub const S_STATE_MGR_GET_FIELD_1C: usize = 0x28; // name inferred from the function body
