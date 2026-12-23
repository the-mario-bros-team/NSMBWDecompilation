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

// DynamicModuleControl
pub const DYNAMIC_MODULE_CONTROL_GET_MODULE_NAME: usize = 0xC; // name inferred from the function body

// EGG::DvdFile
pub const EGG_DVD_FILE_CLOSE: usize = 0x10;
pub const EGG_DVD_FILE_READ_DATA: usize = 0x14; // name inferred from the function body
pub const EGG_DVD_FILE_GET_FILE_SIZE: usize = 0x1C; // name inferred from the function body
pub const EGG_DVD_FILE_OPEN_BY_ENTRY_NUM: usize = 0x20;

// EGG::Heap
pub const EGG_HEAP_DTOR: usize = 0x8; // name inferred from the function body
pub const EGG_HEAP_ALLOC: usize = 0x14; // name inferred from the function body
pub const EGG_HEAP_FREE: usize = 0x18; // name inferred from the function body
pub const EGG_HEAP_GET_ALLOCATABLE_SIZE: usize = 0x28; // name inferred from the function body

// LytBase_c
pub const LYT_BASE_COPY_TRANSLATED_MATRIX: usize = 0x10; // name inferred from the function body
pub const LYT_BASE_BUILD: usize = 0x14; // name inferred from the function body

// NMSndObjectBase
pub const NM_SND_OBJECT_BASE_PUBLISH_CUE_FIRST_FREE: usize = 0x30; // name inferred from the function body
pub const NM_SND_OBJECT_BASE_PUBLISH_CUE_REUSE: usize = 0x34; // name inferred from the function body

// NonUniqueFumiCheck_c
pub const FUMI_CHECK_DTOR: usize = 0x8;

// dActor_c
pub const D_ACTOR_GET_PLR_NO: usize = 0x6C; // name inferred from the function body

// dBgGlobal_c
pub const D_BG_GLOBAL_DTOR: usize = 0x8; // name inferred from the function body

// dDvd::loader_c
pub const D_DVD_LOADER_RELEASE_RESOURCE: usize = 0xC; // name inferred from the function body

// dEnJrClownBase_c
pub const D_EN_JR_CLOWN_BASE_GET_UNK_738: usize = 0x2D8; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_GET_UNK_738_ALT: usize = 0x2DC; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_DIE_STEER_STEP: usize = 0x2E0; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_SELECT_DIE_DELAY_FRAMES: usize = 0x30C; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_CREATE_MODEL: usize = 0x324;
pub const D_EN_JR_CLOWN_BASE_RESET_MOTION_FIELDS: usize = 0x32C; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_CALC_MODEL_MATRIX: usize = 0x330; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_SUBMIT_SPIN_EFFECTS: usize = 0x334; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_CALC_PROP_EFFECT_ONLY_FOLLOW: usize = 0x338;
pub const D_EN_JR_CLOWN_BASE_CALC_PROPELLER_ROT: usize = 0x33C;
pub const D_EN_JR_CLOWN_BASE_CLAMP_SWING_ANGLE_AND_STEP: usize = 0x340; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_SPEED_REDUCTION: usize = 0x344;
pub const D_EN_JR_CLOWN_BASE_GET_FACING_SIGNED_VALUE: usize = 0x370; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_SET_FACE_FRAME: usize = 0x378; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_START_WINK_CLIP: usize = 0x37C; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_WINK_COUNTDOWN_TICK: usize = 0x380; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_REBIND_DAMAGE_CLIP: usize = 0x390; // name inferred from the function body
pub const D_EN_JR_CLOWN_BASE_RESET_DAMAGE_CLIP: usize = 0x394; // name inferred from the function body

// dEnTorideKokoopa_c
pub const D_EN_TORIDE_KOKOOPA_TRIGGER_CUE_ENTRY_07: usize = 0x590; // name inferred from the function body

// dEn_c
pub const D_EN_FORWARD_TO_ACTOR_SLOT_3F4: usize = 0x220; // name inferred from the function body

// dEnemyCarry_c
pub const D_ENEMY_CARRY_SET_THROW_SPEED: usize = 0x280; // name inferred from the function body
pub const D_ENEMY_CARRY_CLEAR_524_AND_CHANGE_STATE: usize = 0x284; // name inferred from the function body
pub const D_ENEMY_CARRY_SET_524_AND_CHANGE_STATE: usize = 0x288; // name inferred from the function body

// dPlayerMdl_c
pub const D_PLAYER_MDL_GET_FIELD_780: usize = 0xA0; // name inferred from the function body

// dRide_ctr_c
pub const D_RIDE_CTR_ADVANCE_CHILD_NODES: usize = 0x10; // name inferred from the function body

// dWmEnemy_c
pub const D_WM_ENEMY_SET_STAGE_FLAG: usize = 0x60; // name inferred from the function body
pub const D_WM_ENEMY_GET_ENEMY_RECORD_VALUE: usize = 0x70; // name inferred from the function body
pub const D_WM_ENEMY_CHECK_REACHED_POINT: usize = 0xBC; // name inferred from the function body
pub const D_WM_ENEMY_IS_PLAYER_COMING_CORE_THUNK: usize = 0xD4; // name inferred from the function body

// daEnBlockMain_c
pub const D_EN_BLOCK_MAIN_STEP_SCALE_BY_SPEED_SIGN: usize = 0x2A0; // name inferred from the function body

// fBase_c
pub const F_BASE_CREATE_HEAP: usize = 0x44; // name inferred from the function body

// m3d::anmTexPat_c
pub const M3D_ANM_TEX_PAT_REMOVE: usize = 0x10;
pub const M3D_ANM_TEX_PAT_PLAY_ALL: usize = 0x14; // name inferred from the function body

// m3d::anmTexSrt_c
pub const M3D_ANM_TEX_SRT_PLAY: usize = 0x14; // name inferred from the function body

// m3d::anmVis_c
pub const M3D_BANM_REMOVE: usize = 0x10;

// m3d::bmdl_c
pub const M3D_BMDL_SET_ANM: usize = 0x18;

// m3d::fanm_c
pub const M3D_FANM_PLAY: usize = 0x14; // name inferred from the function body

// m3d::mdl_c
pub const M3D_MDL_PUSH_BACK_BMDL: usize = 0x14; // name inferred from the function body
pub const M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE: usize = 0x18; // name inferred from the function body
pub const M3D_MDL_PLAY_BMDL_AND_CALC_BLEND: usize = 0x1C; // name inferred from the function body

// m3d::scnLeaf_c subclass
pub const M3D_SCN_LEAF_DRAW_CAPTURED_TEXTURE: usize = 0x20; // name inferred from the function body

// m3d::smdl_c
pub const M3D_SMDL_PUSH_BACK: usize = 0x14; // name inferred from the function body

// mEf::effect_c
pub const EGG_EFFECT_SET_EMIT_RATIO: usize = 0x2C; // name inferred from the function body
pub const M_EF_EFFECT_CREATE_EFFECT: usize = 0xA0;
pub const M_EF_EFFECT_CREATE_EFFECT_AT_MTX: usize = 0xA4;
pub const M_EF_EFFECT_FOLLOW: usize = 0xB0;

// mEf::levelEffect_c
pub const M_EF_LEVEL_EFFECT_CREATE_EFFECT: usize = 0xA0;

// mWipeFader_c
pub const M_WIPE_FADER_CALC_MTX: usize = 0x28; // name inferred from the function body

// nw4r::ef::DrawStrategyImpl
pub const NW4R_EF_DRAW_STRATEGY_GET_FIRST_PARTICLE_FUNC: usize = 0x10; // name inferred from the function body
pub const NW4R_EF_DRAW_STRATEGY_GET_NEXT_PARTICLE_FUNC: usize = 0x14; // name inferred from the function body
pub const NW4R_EF_DRAW_STRATEGY_GET_CALC_AHEAD_FUNC: usize = 0x18; // name inferred from the function body

// nw4r::g3d::AnmObj
pub const NW4R_G3D_ANM_OBJ_UPDATE_FRAME: usize = 0x24;

// nw4r::g3d::AnmObjChr
pub const NW4R_G3D_ANM_OBJ_CHR_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjChrNode
pub const NW4R_G3D_ANM_OBJ_CHR_NODE_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjMatClr
pub const NW4R_G3D_ANM_OBJ_MAT_CLR_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjMatClrNode
pub const NW4R_G3D_ANM_OBJ_MAT_CLR_NODE_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjTexPat
pub const NW4R_G3D_ANM_OBJ_TEX_PAT_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjTexPatNode
pub const NW4R_G3D_ANM_OBJ_TEX_PAT_NODE_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjTexSrt
pub const NW4R_G3D_ANM_OBJ_TEX_SRT_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjTexSrtNode
pub const NW4R_G3D_ANM_OBJ_TEX_SRT_NODE_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjVis
pub const NW4R_G3D_ANM_OBJ_VIS_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::AnmObjVisRes
pub const NW4R_G3D_ANM_OBJ_VIS_RES_G3D_PROC: usize = 0xC; // name inferred from the function body

// nw4r::g3d::G3dObj
pub const NW4R_G3D_G3D_OBJ_IS_DERIVED_FROM: usize = 0x8; // name inferred from the function body
pub const NW4R_G3D_G3D_OBJ_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::ScnMdlSimple
pub const NW4R_G3D_SCN_MDL_SIMPLE_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::g3d::ScnObj
pub const NW4R_G3D_SCN_OBJ_G3D_PROC: usize = 0xC; // name inferred from the function body
pub const NW4R_G3D_SCN_OBJ_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body
pub const NW4R_G3D_SCN_OBJ_GET_SCN_OBJ_OPTION: usize = 0x24; // name inferred from the function body

// nw4r::g3d::ScnProc
pub const NW4R_G3D_SCN_PROC_GET_TYPE_OBJ: usize = 0x14; // name inferred from the function body

// nw4r::lyt::Layout
pub const NW4R_LYT_LAYOUT_FORWARD_TO_ROOT_VSLOT14: usize = 0x34; // name inferred from the function body

// nw4r::lyt::Pane
pub const NW4R_LYT_PANE_GET_RUNTIME_TYPE_INFO: usize = 0xC; // name inferred from the function body

// nw4r::lyt::TextBox
pub const NW4R_LYT_PANE_SET_VTX_COLOR: usize = 0x28; // name inferred from the function body
pub const NW4R_LYT_TEXT_BOX_ALLOC_STRING_BUFFER: usize = 0x74;
pub const NW4R_LYT_TEXT_BOX_SET_STRING_2: usize = 0x7C; // name inferred from the function body
pub const NW4R_LYT_TEXT_BOX_SET_STRING: usize = 0x80;

// nw4r::lyt::Window
pub const NW4R_LYT_WINDOW_GET_FRAME_MATERIAL: usize = 0x78; // name inferred from the function body

// nw4r::snd::FxChorus
pub const NW4R_SND_FX_CHORUS_RELEASE_WORK_BUFFER: usize = 0x20;

// nw4r::snd::FxDelay
pub const NW4R_SND_FX_DELAY_RELEASE_WORK_BUFFER: usize = 0x20;

// nw4r::snd::FxReverbHi
pub const NW4R_SND_FX_REVERB_HI_RELEASE_WORK_BUFFER: usize = 0x20;

// nw4r::snd::FxReverbStd
pub const NW4R_SND_FX_REVERB_STD_RELEASE_WORK_BUFFER: usize = 0x20;

// nw4r::snd::Sound3DEngine
pub const NW4R_SND_SOUND_3D_ENGINE_UPDATE_AMBIENT_PARAM: usize = 0x18;

// nw4r::ut::Font
pub const NW4R_UT_FONT_GET_WIDTH: usize = 0xC; // name inferred from the function body
pub const NW4R_UT_FONT_GET_FIELD_14_14: usize = 0x10; // name inferred from the function body
pub const NW4R_UT_FONT_GET_CELL_ENTRY_HIGH_BYTE: usize = 0x48; // name inferred from the function body

// sFStateID_c<Pausewindow_c>
pub const SF_STATE_IDC_PAUSEWINDOW_C_GET_NAME: usize = 0x20; // name inferred from the function body

// sFStateID_c<dGameDisplay_c>
pub const SF_STATE_IDC_D_GAME_DISPLAY_C_GET_NAME: usize = 0x20; // name inferred from the function body

// sFStateID_c<dLineMng_c>
pub const S_STATE_ID_INITIALIZE_STATE: usize = 0x28;
pub const S_STATE_ID_EXECUTE_STATE: usize = 0x2C;
pub const S_STATE_ID_FINALIZE_STATE: usize = 0x30;

// sFStateID_c<dScBoot_c>
pub const SF_STATE_IDC_D_SC_BOOT_C_GET_NAME: usize = 0x20; // name inferred from the function body

// sFStateID_c<dWarningBattery_c>
pub const S_F_STATE_ID_INITIALIZE_STATE: usize = 0x28;
pub const S_F_STATE_ID_EXECUTE_STATE: usize = 0x2C;
pub const S_F_STATE_ID_FINALIZE_STATE: usize = 0x30; // name inferred from the function body

// sFStateID_c<dWarningManager_c>
pub const SF_STATE_IDC_D_WARNING_MANAGER_C_GET_NAME: usize = 0x20; // name inferred from the function body

// sFStateID_c<daEnemyIce_c>
pub const SF_STATE_IDC_DA_ENEMY_ICE_C_GET_NAME: usize = 0x20; // name inferred from the function body

// sFStateMgr_c<dActorMultiState_c, sStateMethodUsr_FI_c>
pub const S_STATE_MGR_INITIALIZE_STATE: usize = 0xC; // name inferred from the function body
pub const S_STATE_MGR_EXECUTE_STATE: usize = 0x10; // name inferred from the function body
pub const S_STATE_MGR_REFRESH_STATE: usize = 0x1C; // name inferred from the function body
pub const S_STATE_MGR_GET_STATE: usize = 0x20; // name inferred from the function body
pub const S_STATE_MGR_GET_NEW_STATE_ID: usize = 0x24; // name inferred from the function body
pub const S_STATE_MGR_GET_STATE_ID: usize = 0x28; // name inferred from the function body

// sFStateMgr_c<dActorMultiState_c>
pub const S_STATE_MGR_FINALIZE_STATE: usize = 0x14; // name inferred from the function body

// sFStateMgr_c<dLineMng_c, sStateMethodUsr_FI_c>
pub const S_STATE_MGR_GET_OLD_STATE_ID: usize = 0x2C; // name inferred from the function body

// sFStateMgr_c<dWarningBattery_c, sStateMethodUsr_FI_c>
pub const S_STATE_MGR_CHANGE_STATE: usize = 0x18; // name inferred from the function body

// sFStateMgr_c<dWarningManager_c>
pub const S_FSTATE_MGR_EXECUTE_STATE: usize = 0x10; // name inferred from the function body

// sFStateMgr_c<daPlBase_c>
pub const S_FSTATE_MGR_GET_STATE_ID: usize = 0x28; // name inferred from the function body

// sStateID_c
pub const S_STATE_ID_IS_NULL: usize = 0xC; // name inferred from the function body
pub const S_STATE_ID_OPERATOR_EQUAL: usize = 0x14; // name inferred from the function body
pub const S_STATE_ID_GET_NAME: usize = 0x20; // name inferred from the function body

// sStateMethodUsr_FI_c
pub const S_STATE_METHOD_INITIALIZE_STATE_METHOD: usize = 0xC;
pub const S_STATE_METHOD_EXECUTE_STATE_METHOD: usize = 0x10; // name inferred from the function body
pub const S_STATE_METHOD_FINALIZE_STATE_METHOD: usize = 0x14;
pub const S_STATE_METHOD_CHANGE_STATE_METHOD: usize = 0x18; // name inferred from the function body
pub const S_STATE_METHOD_REFRESH_STATE: usize = 0x1C; // name inferred from the function body
pub const S_STATE_METHOD_GET_STATE: usize = 0x20; // name inferred from the function body
pub const S_STATE_METHOD_GET_NEW_STATE_ID: usize = 0x24; // name inferred from the function body
pub const S_STATE_METHOD_GET_STATE_ID: usize = 0x28; // name inferred from the function body
pub const S_STATE_METHOD_GET_OLD_STATE_ID: usize = 0x2C; // name inferred from the function body

// sStateStateMgr_c<dActorMultiState_c>
pub const S_STATE_STATE_MGR_EXECUTE_STATE: usize = 0x10; // name inferred from the function body
pub const S_STATE_STATE_MGR_CHANGE_STATE: usize = 0x18; // name inferred from the function body
pub const S_STATE_STATE_MGR_REFRESH_STATE: usize = 0x1C; // name inferred from the function body
pub const S_STATE_STATE_MGR_GET_STATE_ID: usize = 0x28; // name inferred from the function body
pub const S_STATE_STATE_MGR_GET_OLD_STATE_ID: usize = 0x2C; // name inferred from the function body
pub const S_STATE_STATE_MGR_RETURN_STATE: usize = 0x34; // name inferred from the function body
pub const S_STATE_STATE_MGR_IS_SUB_STATE: usize = 0x38; // name inferred from the function body
