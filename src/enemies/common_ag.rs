//! Virtual calls that the enemy classes in this folder share.
//!
//! Every enemy is a `dEn_c`, which is a `dActorMultiState_c`: its behaviour is
//! a state machine (`sFStateStateMgr_c`) embedded in the actor at `+0x394`.
//! Each state is a `sStateID_c` object in the module's `.bss`; the actor
//! changes state by passing the address of one to `changeState`.
//!
//! Slots, from the state manager's vtable in `main.dol` (`0x8030ebb8` is the
//! actor's): `+0x14` is `finalizeState` by symbol, so the manager lists
//! `initializeState`, `executeState`, `finalizeState`, `changeState` from
//! `+0xC`; the actor's `changeState` (vtable `+0xD4`, `0x800675C0`) is a tail
//! call to the manager's `+0x18`. `+0x28` and `+0x2C` are inferred to return
//! the current and previous state IDs from how the results are used.

use crate::platform;

/// Offset of the state manager inside `dActorState_c` / `dActorMultiState_c`.
pub(crate) const STATE_MGR: usize = 0x394;

/// Offset of the vtable pointer in every `fBase_c`.
pub(crate) const VPTR: usize = 0x60;

/// Address of the virtual method at `slot` of the object whose vtable pointer
/// is at `object + vptr_offset`.
///
/// # Safety
/// `object` and its vtable must be mapped.
#[inline]
pub(crate) unsafe fn vmethod(object: usize, vptr_offset: usize, slot: usize) -> usize {
    let vtable = platform::read_u32(object + vptr_offset) as usize;
    // `lwz r12,slot(r12)`: the address stays in 32 bits, like the original's.
    platform::read_u32((vtable as u32).wrapping_add(slot as u32) as usize) as usize
}

/// Runs the current state's execute function (`executeState`).
///
/// # Safety
/// `actor` must be a live state actor.
#[inline]
pub(crate) unsafe fn execute_state(actor: usize) {
    platform::call1(vmethod(actor + STATE_MGR, 0, 0x10), (actor + STATE_MGR) as u32);
}

/// The ID of the state the actor is in now (a `sStateID_c*`).
///
/// # Safety
/// `actor` must be a live state actor.
#[inline]
pub(crate) unsafe fn state_id(actor: usize) -> u32 {
    platform::call1(vmethod(actor + STATE_MGR, 0, 0x28), (actor + STATE_MGR) as u32)
}

/// The ID of the state the actor was in before this one.
///
/// # Safety
/// `actor` must be a live state actor.
#[inline]
pub(crate) unsafe fn previous_state_id(actor: usize) -> u32 {
    platform::call1(vmethod(actor + STATE_MGR, 0, 0x2C), (actor + STATE_MGR) as u32)
}

/// `true` when the state ID object `state` equals the one at `other`
/// (`sStateID_c::operator==`, vtable `+0x14`).
///
/// # Safety
/// Both addresses must hold state ID objects.
#[inline]
pub(crate) unsafe fn is_same_state(state: u32, other: u32) -> bool {
    platform::call2(vmethod(state as usize, 0, 0x14), state, other) != 0
}

/// `dRes_c*`: the resource manager (`getRes` takes `*this + 4`).
pub(crate) const RES_MANAGER: usize = 0x8042_A038;
/// `EGG::Heap*` that actors create their frame heaps from.
pub(crate) const GAME_HEAP: usize = 0x8037_7C48;
/// `SndObjctCmnEmy*`: the sound object enemy sounds are played on.
pub(crate) const ENEMY_SOUND: usize = 0x8042_9D5C;
/// The player manager pointer that enemies search for a target.
pub(crate) const PLAYER_MANAGER: usize = 0x8042_9D40;
/// Global frame counter.
pub(crate) const FRAME_COUNTER: usize = 0x8042_A200;
/// Sound object that map objects (ice, blocks) play their sounds on.
pub(crate) const MAP_SOUND: usize = 0x8042_9D60;
/// Vtable every m3d animation is first constructed with.
pub(crate) const ANM_BASE_VTABLE: usize = 0x8032_95D8;

// Engine functions, named from docs/rust-plan/phase1-name-table.tsv (game symbols).
/// `dActor_c::changePosAngle( mVec3_c*, mAng3_c*, int )`.
pub(crate) const D_ACTOR_CHANGE_POS_ANGLE: usize = 0x8006_4AF0;
/// `dActor_c::setSoftLight_Enemy( m3d::bmdl_c& )`.
pub(crate) const D_ACTOR_SET_SOFT_LIGHT_ENEMY: usize = 0x8006_4BD0;
/// `dActor_c::ActorScrOutCheck( unsigned short )`.
pub(crate) const D_ACTOR_ACTOR_SCR_OUT_CHECK: usize = 0x8006_4F50;
/// `dHeapAllocator_c::__ct( void )`.
pub(crate) const D_HEAP_ALLOCATOR_CT: usize = 0x8006_9020;
/// `dHeapAllocator_c::createFrmHeap( unsigned long, EGG::Heap*, const char*, unsigned long )`.
pub(crate) const D_HEAP_ALLOCATOR_CREATE_FRM_HEAP: usize = 0x8006_90C0;
/// `dHeapAllocator_c::adjustFrmHeap( void )`.
pub(crate) const D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP: usize = 0x8006_90E0;
/// `dAudio::cvtSndObjctPos( const mVec3_c& )`.
pub(crate) const D_AUDIO_CVT_SND_OBJCT_POS: usize = 0x8006_A4B0;
/// `dEn_c::__ct( void )`.
pub(crate) const D_EN_CT: usize = 0x8009_4E80;
/// `dRes_c::getRes( const char*, const char* ) const`.
pub(crate) const D_RES_GET_RES: usize = 0x800D_F180;
/// `sStateID_c::__dt( void )`.
pub(crate) const S_STATE_ID_DT: usize = 0x8015_F800;
/// `fBase_c::__nw( unsigned long )`.
pub(crate) const F_BASE_NW: usize = 0x8016_28C0;
/// `m3d::anmChr_c::create( nw4r::g3d::ResMdl, nw4r::g3d::ResAnmChr, mAllocator_c*, unsigned long* )`.
pub(crate) const ANM_CHR_CREATE: usize = 0x8016_50D0;
/// `m3d::anmChr_c::setAnm( m3d::bmdl_c&, nw4r::g3d::ResAnmChr, m3d::playMode_e )`.
pub(crate) const ANM_CHR_SET_ANM: usize = 0x8016_51F0;
/// `m3d::anmMatClr_c::create( nw4r::g3d::ResMdl, nw4r::g3d::ResAnmClr, mAllocator_c*, unsigned long*, long )`.
pub(crate) const ANM_MAT_CLR_CREATE: usize = 0x8016_5C30;
/// `m3d::anmMatClr_c::setAnm( m3d::bmdl_c&, nw4r::g3d::ResAnmClr, long, m3d::playMode_e )`.
pub(crate) const ANM_MAT_CLR_SET_ANM: usize = 0x8016_5FD0;
/// `m3d::anmMatClr_c::setFrame( float, long )`.
pub(crate) const ANM_MAT_CLR_SET_FRAME: usize = 0x8016_62F0;
/// `m3d::anmMatClr_c::setRate( float, long )`.
pub(crate) const ANM_MAT_CLR_SET_RATE: usize = 0x8016_6310;
/// `m3d::banm_c::setRate( float )`.
pub(crate) const BANM_SET_RATE: usize = 0x8016_80E0;
/// `m3d::bmdl_c::getNodeWorldMtx( unsigned long, nw4r::math::MTX34* ) const`.
pub(crate) const BMDL_GET_NODE_WORLD_MTX: usize = 0x8016_8180;
/// `m3d::bmdl_c::getResMdl( void ) const`.
pub(crate) const BMDL_GET_RES_MDL: usize = 0x8016_8400;
/// `m3d::fanm_c::__ct( void )`.
pub(crate) const FANM_CT: usize = 0x8016_8D10;
/// `m3d::fanm_c::isStop( void ) const`.
pub(crate) const FANM_IS_STOP: usize = 0x8016_9020;
/// `m3d::mdl_c::__ct( void )`.
pub(crate) const MDL_CT: usize = 0x8016_9CD0;
/// `m3d::mdl_c::create( nw4r::g3d::ResMdl, mAllocator_c*, unsigned long, int, unsigned long* )`.
pub(crate) const MDL_CREATE: usize = 0x8016_9D90;
/// `m3d::mdl_c::setAnm( m3d::banm_c&, float )`.
pub(crate) const MDL_SET_ANM: usize = 0x8016_9F80;
/// `m3d::scnLeaf_c::setScale( const nw4r::math::VEC3& )`.
pub(crate) const SCN_LEAF_SET_SCALE: usize = 0x8016_A150;
/// `m3d::scnLeaf_c::setLocalMtx( const nw4r::math::MTX34* )`.
pub(crate) const SCN_LEAF_SET_LOCAL_MTX: usize = 0x8016_A170;
/// `m3d::scnLeaf_c::calc( bool )`.
pub(crate) const SCN_LEAF_CALC: usize = 0x8016_A1A0;
/// `mAllocator_c::__ct( void )`.
pub(crate) const M_ALLOCATOR_CT: usize = 0x8016_A5E0;
/// `mMtx_c::XrotM( mAng )`.
pub(crate) const M_MTX_XROT_M: usize = 0x8016_ECB0;
/// `mMtx_c::YrotM( mAng )`.
pub(crate) const M_MTX_YROT_M: usize = 0x8016_EDD0;
/// `mMtx_c::ZrotM( mAng )`.
pub(crate) const M_MTX_ZROT_M: usize = 0x8016_EEF0;
/// `mMtx_c::multVecZero( nw4r::math::VEC3& ) const`.
pub(crate) const M_MTX_MULT_VEC_ZERO: usize = 0x8016_F130;
/// `SndObjctCmnEmy::holdSound( unsigned long, int, const nw4r::math::VEC2&, unsigned long )`.
pub(crate) const SND_OBJCT_CMN_EMY_HOLD_SOUND: usize = 0x8019_8660;
/// `nw4r::g3d::ResFile::GetResMdl( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_MDL: usize = 0x8023_9E30;
/// `nw4r::g3d::ResFile::GetResAnmChr( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_ANM_CHR: usize = 0x8023_A0B0;
/// `nw4r::g3d::ResFile::GetResAnmClr( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_ANM_CLR: usize = 0x8023_A190;
/// `EGG::Effect::__ct( void )`.
pub(crate) const EFFECT_CT: usize = 0x802D_7AA0;
/// `dActor_c::searchNearPlayer( mVec2_c& )`.
pub(crate) const D_ACTOR_SEARCH_NEAR_PLAYER: usize = 0x8006_4740;
/// `dActor_c::getTrgToSrcDir_Main( float, float )`.
pub(crate) const D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN: usize = 0x8006_4A30;
/// `dActor_c::slideComboSE( int, bool )`.
pub(crate) const D_ACTOR_SLIDE_COMBO_SE: usize = 0x8006_5B80;
/// `dActorMng_c::createUpCoin( const mVec3_c&, unsigned char, unsigned char, unsigned char )`.
pub(crate) const D_ACTOR_MNG_CREATE_UP_COIN: usize = 0x8006_6630;
/// `dBaseActor_c::posMove( void )`.
pub(crate) const D_BASE_ACTOR_POS_MOVE: usize = 0x8006_CD40;
/// `dBaseActor_c::calcSpeedX( void )`.
pub(crate) const D_BASE_ACTOR_CALC_SPEED_X: usize = 0x8006_CD90;
/// `dBaseActor_c::getCenterPos( void ) const`.
pub(crate) const D_BASE_ACTOR_GET_CENTER_POS: usize = 0x8006_CED0;
/// `dBc_c::checkWater( float, float, unsigned char, float* )`.
pub(crate) const D_BC_CHECK_WATER: usize = 0x8007_5270;
/// `dCc_c::release( void )`.
pub(crate) const D_CC_RELEASE: usize = 0x8008_C380;
/// `dEn_c::hitdamageEffect( const mVec3_c& )`.
pub(crate) const D_EN_HITDAMAGE_EFFECT: usize = 0x8009_54D0;
/// `dEn_c::posMove( void )`.
pub(crate) const D_EN_POS_MOVE: usize = 0x8009_55F0;
/// `dEn_c::getPl_LRflag( const mVec3_c& )`.
pub(crate) const D_EN_GET_PL_L_RFLAG: usize = 0x8009_6240;
/// `dEnCombo_c::calcPlStarCnt( dActor_c* )`.
pub(crate) const D_EN_COMBO_CALC_PL_STAR_CNT: usize = 0x8009_F630;
/// `dIceMng_c::createIce( dIceInfo*, int )`.
pub(crate) const D_ICE_MNG_CREATE_ICE: usize = 0x800B_8700;
/// `dScoreMng_c::ScoreSet( dActor_c*, unsigned long, int, float, float )`.
pub(crate) const D_SCORE_MNG_SCORE_SET: usize = 0x800E_20A0;
/// `sLib::chaseAngle( short*, short, short )`.
pub(crate) const S_LIB_CHASE_ANGLE: usize = 0x8015_F4F0;
/// `cM::atan2s( float, float )`.
pub(crate) const C_M_ATAN2S: usize = 0x8016_11C0;
/// `fBase_c::getConnectParent( void ) const`.
pub(crate) const F_BASE_GET_CONNECT_PARENT: usize = 0x8016_2590;
/// `m3d::anmTexPat_c::create( nw4r::g3d::ResMdl, nw4r::g3d::ResAnmTexPat, mAllocator_c*, unsigned long*, long )`.
pub(crate) const ANM_TEX_PAT_CREATE: usize = 0x8016_6830;
/// `m3d::anmTexPat_c::setAnm( m3d::bmdl_c&, nw4r::g3d::ResAnmTexPat, long, m3d::playMode_e )`.
pub(crate) const ANM_TEX_PAT_SET_ANM: usize = 0x8016_6BD0;
/// `m3d::anmTexPat_c::setFrame( float, long )`.
pub(crate) const ANM_TEX_PAT_SET_FRAME: usize = 0x8016_6EF0;
/// `m3d::anmTexPat_c::setRate( float, long )`.
pub(crate) const ANM_TEX_PAT_SET_RATE: usize = 0x8016_6F10;
/// `m3d::scnLeaf_c::setOption( unsigned long, unsigned long )`.
pub(crate) const SCN_LEAF_SET_OPTION: usize = 0x8016_A0F0;
/// `SndObjctCmnEmy::startSound( unsigned long, const nw4r::math::VEC2&, unsigned long )`.
pub(crate) const SND_OBJCT_CMN_EMY_START_SOUND: usize = 0x8019_7F00;
/// `PSMTXConcat`.
pub(crate) const PSMTX_CONCAT: usize = 0x801C_0540;
/// `PSMTXTrans`.
pub(crate) const PSMTX_TRANS: usize = 0x801C_0BD0;
/// `nw4r::math::SinFIdx( float )`.
pub(crate) const MATH_SIN_F_IDX: usize = 0x8023_7BD0;
/// `nw4r::g3d::ResFile::GetResAnmTexPat( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_ANM_TEX_PAT: usize = 0x8023_A200;
/// `__dl( void* )`.
pub(crate) const DL: usize = 0x802B_9280;
/// `EGG::Math<float>::sqrt( float )`.
pub(crate) const MATH_SQRT: usize = 0x802B_E470;
/// `__destroy_arr`.
pub(crate) const DESTROY_ARR: usize = 0x802D_CA98;
/// `__shl2i`.
pub(crate) const SHL2I: usize = 0x802D_D1EC;
/// `strcmp`.
pub(crate) const STRCMP: usize = 0x802E_1AB4;
/// `strrchr`.
pub(crate) const STRRCHR: usize = 0x802E_1C40;
/// `daPlBase_c::isStatus( int )`.
pub(crate) const DA_PL_BASE_IS_STATUS: usize = 0x8005_6CF0;
/// `dActor_c::construct( unsigned short, unsigned long, const mVec3_c*, const mAng3_c*, unsigned char )`.
pub(crate) const D_ACTOR_CONSTRUCT: usize = 0x8006_4610;
/// `dActor_c::setSoftLight_MapObj( m3d::bmdl_c& )`.
pub(crate) const D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ: usize = 0x8006_4BF0;
/// `dBaseActor_c::calcSpeedY( void )`.
pub(crate) const D_BASE_ACTOR_CALC_SPEED_Y: usize = 0x8006_CDE0;
/// `dBc_c::set( dActor_c*, const sBcSensorIf_c*, const sBcSensorIf_c*, const sBcSensorIf_c* )`.
pub(crate) const D_BC_SET: usize = 0x8006_D090;
/// `dBc_c::checkWall( float* )`.
pub(crate) const D_BC_CHECK_WALL: usize = 0x8006_FA40;
/// `dBc_c::getSakaAngle( unsigned char )`.
pub(crate) const D_BC_GET_SAKA_ANGLE: usize = 0x8007_08C0;
/// `dBc_c::getUnitType( float, float, unsigned char )`.
pub(crate) const D_BC_GET_UNIT_TYPE: usize = 0x8007_0BA0;
/// `dBc_c::checkFootEnm( void )`.
pub(crate) const D_BC_CHECK_FOOT_ENM: usize = 0x8007_2BC0;
/// `dBc_c::getLinkW( dBg_ctr_c* )`.
pub(crate) const D_BC_GET_LINK_W: usize = 0x8007_5230;
/// `dBg_ctr_c::release( void )`.
pub(crate) const D_BG_CTR_RELEASE: usize = 0x8007_F950;
/// `dCc_c::entry( void )`.
pub(crate) const D_CC_ENTRY: usize = 0x8008_C330;
/// `dCc_c::set( dActor_c*, sCcDatNewF* )`.
pub(crate) const D_CC_SET: usize = 0x8008_C3E0;
/// `dEnCombo_c::getDamageScore( void ) const`.
pub(crate) const D_EN_COMBO_GET_DAMAGE_SCORE: usize = 0x8009_F6D0;
/// `dEnCombo_c::getComboScore( int )`.
pub(crate) const D_EN_COMBO_GET_COMBO_SCORE: usize = 0x8009_F710;
/// `dIceEfMaker_c::init( int, dIceEfScale_c* )`.
pub(crate) const D_ICE_EF_MAKER_INIT: usize = 0x800B_80E0;
/// `dIceEfMaker_c::execute( void )`.
pub(crate) const D_ICE_EF_MAKER_EXECUTE: usize = 0x800B_8110;
/// `dIceEfMaker_c::createEffect( dIceEfMaker_c::EfKind_e )`.
pub(crate) const D_ICE_EF_MAKER_CREATE_EFFECT: usize = 0x800B_8250;
/// `dIceEfMaker_c::hahenEffect( void )`.
pub(crate) const D_ICE_EF_MAKER_HAHEN_EFFECT: usize = 0x800B_82D0;
/// `dMultiMng_c::setClapSE( void )`.
pub(crate) const D_MULTI_MNG_SET_CLAP_SE: usize = 0x800C_E8C0;
/// `fBase_c::deleteRequest( void )`.
pub(crate) const F_BASE_DELETE_REQUEST: usize = 0x8016_2510;
/// `fManager_c::searchBaseByID( fBaseID_e )`.
pub(crate) const F_MANAGER_SEARCH_BASE_BY_ID: usize = 0x8016_2D00;
/// `m3d::anmTexSrt_c::create( nw4r::g3d::ResMdl, nw4r::g3d::ResAnmTexSrt, mAllocator_c*, unsigned long*, long )`.
pub(crate) const ANM_TEX_SRT_CREATE: usize = 0x8016_7420;
/// `m3d::anmTexSrt_c::setAnm( m3d::bmdl_c&, nw4r::g3d::ResAnmTexSrt, long, m3d::playMode_e )`.
pub(crate) const ANM_TEX_SRT_SET_ANM: usize = 0x8016_7800;
/// `m3d::anmTexSrt_c::setPlayMode( m3d::playMode_e, long )`.
pub(crate) const ANM_TEX_SRT_SET_PLAY_MODE: usize = 0x8016_7B60;
/// `SndObjctCmnMap::startSound( unsigned long, const nw4r::math::VEC2&, unsigned long )`.
pub(crate) const SND_OBJCT_CMN_MAP_START_SOUND: usize = 0x8019_8C30;
/// `nw4r::g3d::ResFile::GetResAnmTexSrt( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_ANM_TEX_SRT: usize = 0x8023_A270;
/// `daPyMng_c::getPlayer( int )`.
pub(crate) const DA_PY_MNG_GET_PLAYER: usize = 0x8005_F900;
/// `dActor_c::deleteActor( unsigned char )`.
pub(crate) const D_ACTOR_DELETE_ACTOR: usize = 0x8006_4D10;
/// `dBc_c::checkHead( unsigned long )`.
pub(crate) const D_BC_CHECK_HEAD: usize = 0x8006_EF40;
/// `dBc_c::isFoot( void )`.
pub(crate) const D_BC_IS_FOOT: usize = 0x8007_0CB0;
/// `dCc_c::__ct( void )`.
pub(crate) const D_CC_CT: usize = 0x8008_C200;
/// `dCc_c::__dt( void )`.
pub(crate) const D_CC_DT: usize = 0x8008_C260;
/// `dGameCom::rndInt( unsigned long )`.
pub(crate) const D_GAME_COM_RND_INT: usize = 0x800B_2EE0;
/// `dScoreMng_c::UnKnownScoreSet( dActor_c*, unsigned long, float, float )`.
pub(crate) const D_SCORE_MNG_UN_KNOWN_SCORE_SET: usize = 0x800E_23C0;
/// `m3d::anmTexSrt_c::__dt( void )`.
pub(crate) const ANM_TEX_SRT_DT: usize = 0x8016_76A0;
/// `m3d::anmTexSrt_c::setRate( float, long )`.
pub(crate) const ANM_TEX_SRT_SET_RATE: usize = 0x8016_7B40;
/// `m3d::mdl_c::__dt( void )`.
pub(crate) const MDL_DT: usize = 0x8016_9D20;
/// `m3d::mdl_c::setCallback( m3d::mdl_c::callback_c* )`.
pub(crate) const MDL_SET_CALLBACK: usize = 0x8016_A000;
/// `mEf::createEffect( const char*, unsigned long, const mVec3_c*, const mAng3_c*, const mVec3_c* )`.
pub(crate) const M_EF_CREATE_EFFECT: usize = 0x8016_C890;
/// `mEf::levelEffect_c::cleanup( void )`.
pub(crate) const LEVEL_EFFECT_CLEANUP: usize = 0x8016_D4B0;
/// `nw4r::g3d::ResMdl::GetResNode( const char* ) const`.
pub(crate) const RES_MDL_GET_RES_NODE: usize = 0x8023_B200;
/// `EGG::Effect::__dt( void )`.
pub(crate) const EFFECT_DT: usize = 0x802D_7B20;
/// `__construct_array`.
pub(crate) const CONSTRUCT_ARRAY: usize = 0x802D_C9A0;
/// `abs`.
pub(crate) const ABS: usize = 0x802D_E514;
/// `daEnDfpakkun_c::__ct( void )`.
pub(crate) const DA_EN_DFPAKKUN_CT: usize = 0x8002_81C0;
/// `daYoshi_c::getTongueTipMtx( mMtx_c* )`.
pub(crate) const DA_YOSHI_GET_TONGUE_TIP_MTX: usize = 0x8015_2480;
/// `daPlBase_c::setBgPressReq( dActor_c*, daPlBase_c::BgPress_e )`.
pub(crate) const DA_PL_BASE_SET_BG_PRESS_REQ: usize = 0x8005_6370;
/// `daPlBase_c::isBgPress( dActor_c* )`.
pub(crate) const DA_PL_BASE_IS_BG_PRESS: usize = 0x8005_63C0;
/// `dActor_c::construct( unsigned short, dBase_c*, unsigned long, const mVec3_c*, const mAng3_c*, unsigned char )`.
pub(crate) const D_ACTOR_CONSTRUCT_80064680: usize = 0x8006_4680;
/// `dBc_c::__ct( void )`.
pub(crate) const D_BC_CT: usize = 0x8006_CF40;
/// `dBc_c::getUnitKind( float, float, unsigned char )`.
pub(crate) const D_BC_GET_UNIT_KIND: usize = 0x8007_0BF0;
/// `dBc_c::checkWallEnm( float* )`.
pub(crate) const D_BC_CHECK_WALL_ENM: usize = 0x8007_2CB0;
/// `dBg_ctr_c::__ct( void )`.
pub(crate) const D_BG_CTR_CT: usize = 0x8007_F7A0;
/// `dBg_ctr_c::entry( void )`.
pub(crate) const D_BG_CTR_ENTRY: usize = 0x8007_F900;
/// `dBg_ctr_c::setOfsY1( float )`.
pub(crate) const D_BG_CTR_SET_OFS_Y1: usize = 0x8007_FD10;
/// `dEn_c::EnBgCheck( void )`.
pub(crate) const D_EN_EN_BG_CHECK: usize = 0x8009_6E60;
/// `dAcPy_c::setEatDieHide( void )`.
pub(crate) const D_AC_PY_SET_EAT_DIE_HIDE: usize = 0x8013_E630;
/// `dAcPy_c::setEatDieFadeOut( void )`.
pub(crate) const D_AC_PY_SET_EAT_DIE_FADE_OUT: usize = 0x8013_E6C0;
/// `dAcPy_c::setEatDieSpitOut( void )`.
pub(crate) const D_AC_PY_SET_EAT_DIE_SPIT_OUT: usize = 0x8013_E750;
/// `dAcPy_c::setEatDieScreamVoice( void )`.
pub(crate) const D_AC_PY_SET_EAT_DIE_SCREAM_VOICE: usize = 0x8013_E7C0;
/// `fBase_c::getConnectChild( void ) const`.
pub(crate) const F_BASE_GET_CONNECT_CHILD: usize = 0x8016_25B0;
/// `m3d::anmTexSrt_c::setFrame( float, long )`.
pub(crate) const ANM_TEX_SRT_SET_FRAME: usize = 0x8016_7B20;
/// `m3d::banm_c::getFrame( void ) const`.
pub(crate) const BANM_GET_FRAME: usize = 0x8016_8080;
/// `m3d::fanm_c::__dt( void )`.
pub(crate) const FANM_DT: usize = 0x8016_8D80;
/// `m3d::fanm_c::setFrame( float )`.
pub(crate) const FANM_SET_FRAME: usize = 0x8016_8FE0;
/// `dCc_c::clear( void )`.
pub(crate) const D_CC_CLEAR: usize = 0x8008_C2C0;
/// `dEn_c::Normal_VsYoshiHitCheck( dCc_c*, dCc_c* )`.
pub(crate) const D_EN_NORMAL_VS_YOSHI_HIT_CHECK: usize = 0x8009_5C80;
/// `dEn_c::Enfumi_check( dCc_c*, dCc_c*, int )`.
pub(crate) const D_EN_ENFUMI_CHECK: usize = 0x8009_64A0;
/// `DoStuffAndMarkDead`.
pub(crate) const DO_STUFF_AND_MARK_DEAD: usize = 0x8009_7170;
/// `dEn_c::setDeathInfo_Fumi( dActor_c*, mVec2_c, const sStateIDIf_c&, int )`.
pub(crate) const D_EN_SET_DEATH_INFO_FUMI: usize = 0x800A_0EA0;
/// `dAcPy_c::getRidePlayer( void )`.
pub(crate) const D_AC_PY_GET_RIDE_PLAYER: usize = 0x8013_AAA0;
/// `m3d::anmTexPat_c::releaseAnm( long )`.
pub(crate) const ANM_TEX_PAT_RELEASE_ANM: usize = 0x8016_6D10;
/// `m3d::anmTexPat_c::isStop( long ) const`.
pub(crate) const ANM_TEX_PAT_IS_STOP: usize = 0x8016_6F20;
/// `m3d::anmTexSrt_c::releaseAnm( long )`.
pub(crate) const ANM_TEX_SRT_RELEASE_ANM: usize = 0x8016_7940;
/// `m3d::anmTexSrt_c::isStop( long ) const`.
pub(crate) const ANM_TEX_SRT_IS_STOP: usize = 0x8016_7B50;
/// `m3d::banm_c::getRate( void ) const`.
pub(crate) const BANM_GET_RATE: usize = 0x8016_80C0;
/// `PSMTXCopy`.
pub(crate) const PSMTX_COPY: usize = 0x801C_0500;
/// `PSMTXScale`.
pub(crate) const PSMTX_SCALE: usize = 0x801C_0C60;
/// `PSMTXMultVec`.
pub(crate) const PSMTX_MULT_VEC: usize = 0x801C_1160;
/// `dBc_c::checkFoot( void )`.
pub(crate) const D_BC_CHECK_FOOT: usize = 0x8006_DB30;
/// `dEn_c::initializeState_DieFall( void )`.
pub(crate) const D_EN_INITIALIZE_STATE_DIE_FALL: usize = 0x800A_16A0;
/// `dWanKusari_c::getLength( void ) const`.
pub(crate) const D_WAN_KUSARI_GET_LENGTH: usize = 0x800E_9020;
/// `sStateMethod_c::__dt( void )`.
pub(crate) const S_STATE_METHOD_DT: usize = 0x8015_F9F0;
/// `dEnemyMng_c::multi_item_set( mVec3_c*, unsigned long*, unsigned long, int, unsigned long, signed char, unsigned char )`.
pub(crate) const D_ENEMY_MNG_MULTI_ITEM_SET: usize = 0x800A_77A0;
/// `dEn_c::Area_XY_check( float, float )`.
pub(crate) const D_EN_AREA_XY_CHECK: usize = 0x8009_78C0;
/// `dEn_c::setDeathSound_Slip( dActor_c* )`.
pub(crate) const D_EN_SET_DEATH_SOUND_SLIP: usize = 0x800A_1C80;
/// `dActor_c::screenCullCheck( const mVec3_c&, const sRangeDataF&, sRangeDataF, unsigned char )`.
pub(crate) const D_ACTOR_SCREEN_CULL_CHECK: usize = 0x800B_56E0;
/// `m3d::anmMatClr_c::isStop( long ) const`.
pub(crate) const ANM_MAT_CLR_IS_STOP: usize = 0x8016_6320;
/// `m3d::anmMatClr_c::setPlayMode( m3d::playMode_e, long )`.
pub(crate) const ANM_MAT_CLR_SET_PLAY_MODE: usize = 0x8016_6340;
/// `daEnCarry_c::acmShellPlayerNo( dActor_c* ) const`.
pub(crate) const DA_EN_CARRY_ACM_SHELL_PLAYER_NO: usize = 0x8002_6C00;
/// `daEnCarry_c::shellDamageEffect( dCc_c*, dActor_c* )`.
pub(crate) const DA_EN_CARRY_SHELL_DAMAGE_EFFECT: usize = 0x8002_6CA0;
/// `daFireBall_Base_c::kill( void )`.
pub(crate) const DA_FIRE_BALL_BASE_KILL: usize = 0x8004_0EC0;
/// `dActor_c::clrComboCnt( void )`.
pub(crate) const D_ACTOR_CLR_COMBO_CNT: usize = 0x8006_5CB0;
/// `dBc_c::checkWall( const mVec3_c*, const mVec3_c*, float*, unsigned char, unsigned char, dActor_c** )`.
pub(crate) const D_BC_CHECK_WALL_80075FD0: usize = 0x8007_5FD0;
/// `dBc_c::checkBombBreak( mVec2_c, mVec2_c )`.
pub(crate) const D_BC_CHECK_BOMB_BREAK: usize = 0x8007_68D0;
/// `dEn_c::Bound( float, float, float )`.
pub(crate) const D_EN_BOUND: usize = 0x8009_57B0;
/// `dEn_c::EnBgCheckFoot( void )`.
pub(crate) const D_EN_EN_BG_CHECK_FOOT: usize = 0x8009_6F60;
/// `dEn_c::EnBgCheckWall( void )`.
pub(crate) const D_EN_EN_BG_CHECK_WALL: usize = 0x8009_7050;
/// `dEn_c::calcCarryPos( const mVec3_c& )`.
pub(crate) const D_EN_CALC_CARRY_POS: usize = 0x8009_7A20;
/// `dEn_c::setDeathInfo_YoshiFumi( dActor_c* )`.
pub(crate) const D_EN_SET_DEATH_INFO_YOSHI_FUMI: usize = 0x800A_0FB0;
/// `dRc_c::setRide( dRide_ctr_c* )`.
pub(crate) const D_RC_SET_RIDE: usize = 0x800D_98F0;
/// `dAcPy_c::cancelCarry( dActor_c* )`.
pub(crate) const D_AC_PY_CANCEL_CARRY: usize = 0x8012_E510;
/// `daPlBase_c::isMameAction( void )`.
pub(crate) const DA_PL_BASE_IS_MAME_ACTION: usize = 0x8005_6BD0;
/// `dEf::createEffect_change( const char*, unsigned long, const mVec3_c*, const mAng3_c*, const mVec3_c* )`.
pub(crate) const D_EF_CREATE_EFFECT_CHANGE: usize = 0x8008_F9F0;
/// `dEn_c::FumiScoreSet( dActor_c* )`.
pub(crate) const D_EN_FUMI_SCORE_SET: usize = 0x8009_6700;
/// `dEnCombo_c::calcPlComboCnt( dActor_c* )`.
pub(crate) const D_EN_COMBO_CALC_PL_COMBO_CNT: usize = 0x8009_F690;
/// `dIceMng_c::setIceStatus( int, int, int )`.
pub(crate) const D_ICE_MNG_SET_ICE_STATUS: usize = 0x800B_86F0;
/// `dRide_ctr_c::release( void )`.
pub(crate) const D_RIDE_CTR_RELEASE: usize = 0x800D_AED0;
/// `dRide2Point_c::__ct( void )`.
pub(crate) const D_RIDE2_POINT_CT: usize = 0x800D_B450;
/// `nw4r::g3d::ResMdl::GetResNode( int ) const`.
pub(crate) const RES_MDL_GET_RES_NODE_8023B2A0: usize = 0x8023_B2A0;
/// `daPlBase_c::isDemo( void )`.
pub(crate) const DA_PL_BASE_IS_DEMO: usize = 0x8004_DD00;
/// `daPyMng_c::getCtrlPlayer( int )`.
pub(crate) const DA_PY_MNG_GET_CTRL_PLAYER: usize = 0x8005_FB90;
/// `daPyMng_c::getNumInGame( void )`.
pub(crate) const DA_PY_MNG_GET_NUM_IN_GAME: usize = 0x8005_FEF0;
/// `daPyMng_c::getItemKinopio( void )`.
pub(crate) const DA_PY_MNG_GET_ITEM_KINOPIO: usize = 0x8006_0090;
/// `daPyMng_c::addRest( int, int, bool )`.
pub(crate) const DA_PY_MNG_ADD_REST: usize = 0x8006_0460;
/// `daPyMng_c::incRestAll( bool )`.
pub(crate) const DA_PY_MNG_INC_REST_ALL: usize = 0x8006_0590;
/// `daPyMng_c::addScore( int, int )`.
pub(crate) const DA_PY_MNG_ADD_SCORE: usize = 0x8006_0690;
/// `dEnemyMng_c::breakdownSE( int, const mVec3_c& )`.
pub(crate) const D_ENEMY_MNG_BREAKDOWN_SE: usize = 0x800A_7C60;
/// `dGameCom::CreateSmallScore( const mVec3_c&, int, int, bool )`.
pub(crate) const D_GAME_COM_CREATE_SMALL_SCORE: usize = 0x800B_3540;
/// `dGameCom::CreateSmallAll1up( const mVec3_c& )`.
pub(crate) const D_GAME_COM_CREATE_SMALL_ALL1UP: usize = 0x800B_35B0;
/// `daYoshi_c::getPlayerRideOn( void ) const`.
pub(crate) const DA_YOSHI_GET_PLAYER_RIDE_ON: usize = 0x8014_E9B0;
/// `fManager_c::searchBaseByGroupType( unsigned char, const fBase_c* )`.
pub(crate) const F_MANAGER_SEARCH_BASE_BY_GROUP_TYPE: usize = 0x8016_2DB0;
/// `m3d::anmVis_c::create( nw4r::g3d::ResMdl, nw4r::g3d::ResAnmVis, mAllocator_c*, unsigned long* )`.
pub(crate) const ANM_VIS_CREATE: usize = 0x8016_7C40;
/// `m3d::anmVis_c::setAnm( m3d::bmdl_c&, nw4r::g3d::ResAnmVis, m3d::playMode_e )`.
pub(crate) const ANM_VIS_SET_ANM: usize = 0x8016_7D60;
/// `SndAudioMgr::holdSystemSe( unsigned int, unsigned long )`.
pub(crate) const SND_AUDIO_MGR_HOLD_SYSTEM_SE: usize = 0x8019_53A0;
/// `nw4r::g3d::ResFile::GetResAnmVis( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_ANM_VIS: usize = 0x8023_A120;
/// `dAudio::isBgmAccentSign( unsigned char )`.
pub(crate) const D_AUDIO_IS_BGM_ACCENT_SIGN: usize = 0x8006_A200;
/// `m3d::anmTexPat_c::setPlayMode( m3d::playMode_e, long )`.
pub(crate) const ANM_TEX_PAT_SET_PLAY_MODE: usize = 0x8016_6F40;
/// `nw4r::math::FrSqrt( float )`.
pub(crate) const MATH_FR_SQRT: usize = 0x8023_7BA0;
/// `dStageActor_c::outOfZone( Point3d, float*, unsigned char )`.
pub(crate) const D_STAGE_ACTOR_OUT_OF_ZONE: usize = 0x8006_4DA0;
/// `dEn_c::WaterLineProc( const mVec3_c&, float )`.
pub(crate) const D_EN_WATER_LINE_PROC: usize = 0x8009_7250;
/// `sLib::chase( float*, float, float )`.
pub(crate) const S_LIB_CHASE: usize = 0x8015_F470;
/// `dHeapAllocator_c::__dt( void )`.
pub(crate) const D_HEAP_ALLOCATOR_DT: usize = 0x8006_9060;
/// `dEn_c::__dt( void )`.
pub(crate) const D_EN_DT: usize = 0x8009_5130;
/// `dGameCom::rndF( float )`.
pub(crate) const D_GAME_COM_RND_F: usize = 0x800B_2F10;
/// `sLib::addCalc( float*, float, float, float, float )`.
pub(crate) const S_LIB_ADD_CALC: usize = 0x8015_F140;
/// `fBase_c::__dl( void* )`.
pub(crate) const F_BASE_DL: usize = 0x8016_2920;
/// `m3d::scnLeaf_c::__ct( void )`.
pub(crate) const SCN_LEAF_CT: usize = 0x8016_A010;
/// `m3d::scnLeaf_c::__dt( void )`.
pub(crate) const SCN_LEAF_DT: usize = 0x8016_A030;
/// `PSVECSquareDistance`.
pub(crate) const PSVEC_SQUARE_DISTANCE: usize = 0x801C_1650;
/// `sqrt`.
pub(crate) const SQRT: usize = 0x802E_8868;
/// `dBaseActor_c::calcFallSpeed( void )`.
pub(crate) const D_BASE_ACTOR_CALC_FALL_SPEED: usize = 0x8006_CE70;
/// `dEnCombo_c::calcPlFumiCnt( dActor_c* )`.
pub(crate) const D_EN_COMBO_CALC_PL_FUMI_CNT: usize = 0x8009_F5F0;
/// `m3d::anmTexPat_c::__dt( void )`.
pub(crate) const ANM_TEX_PAT_DT: usize = 0x8016_6A70;
/// `dActorState_c::__ct( void )`.
pub(crate) const D_ACTOR_STATE_CT: usize = 0x8006_6FC0;
/// `dActorState_c::__dt( void )`.
pub(crate) const D_ACTOR_STATE_DT: usize = 0x8006_71B0;
/// `dRide_ctr_c::__dt( void )`.
pub(crate) const D_RIDE_CTR_DT: usize = 0x800D_AE00;
/// `m3d::smdl_c::__ct( void )`.
pub(crate) const SMDL_CT: usize = 0x8016_A2F0;
/// `m3d::smdl_c::__dt( void )`.
pub(crate) const SMDL_DT: usize = 0x8016_A340;
/// `m3d::smdl_c::create( nw4r::g3d::ResMdl, mAllocator_c*, unsigned long, int, unsigned long* )`.
pub(crate) const SMDL_CREATE: usize = 0x8016_A3A0;
/// `SndObjctCmnMap::holdSound( unsigned long, int, const nw4r::math::VEC2&, unsigned long )`.
pub(crate) const SND_OBJCT_CMN_MAP_HOLD_SOUND: usize = 0x8019_9390;
/// `dBg_c::BgUnitChange( unsigned short, unsigned short, int, unsigned short )`.
pub(crate) const D_BG_BG_UNIT_CHANGE: usize = 0x8007_7860;
/// `dBg_ctr_c::set( dActor_c*, const sBgSetInfo*, unsigned char, unsigned char, mVec3_c* )`.
pub(crate) const D_BG_CTR_SET: usize = 0x8007_FB10;
/// `fManager_c::searchBaseByProfName( unsigned short, const fBase_c* )`.
pub(crate) const F_MANAGER_SEARCH_BASE_BY_PROF_NAME: usize = 0x8016_2D50;
/// `dBc_c::getFootAttr( void )`.
pub(crate) const D_BC_GET_FOOT_ATTR: usize = 0x8007_0720;
/// `dBc_c::getSakaType( void )`.
pub(crate) const D_BC_GET_SAKA_TYPE: usize = 0x8007_0760;
/// `dBc_c::getSakaDir( void )`.
pub(crate) const D_BC_GET_SAKA_DIR: usize = 0x8007_07E0;
/// `dBg_c::setWaterInWave( float, float, unsigned char )`.
pub(crate) const D_BG_SET_WATER_IN_WAVE: usize = 0x8007_8410;
/// `dActor_c::searchNearPlayer_Main( mVec2_c&, const mVec2_c& )`.
pub(crate) const D_ACTOR_SEARCH_NEAR_PLAYER_MAIN: usize = 0x8006_4790;
/// `dEn_c::EnWaterCheck( const mVec3_c& )`.
pub(crate) const D_EN_EN_WATER_CHECK: usize = 0x8009_76B0;
/// `daEnTogezoBase_c::createIceActor( void )`.
pub(crate) const DA_EN_TOGEZO_BASE_CREATE_ICE_ACTOR: usize = 0x8003_E6E0;
/// `dBc_c::checkTenjou( const mVec3_c*, float*, unsigned char, unsigned char )`.
pub(crate) const D_BC_CHECK_TENJOU: usize = 0x8007_5CA0;
/// `mVec3_c::normalize( void )`.
pub(crate) const M_VEC3_NORMALIZE: usize = 0x8017_0980;
/// `dEn_c::preDraw( void )`.
pub(crate) const D_EN_PRE_DRAW: usize = 0x8009_54A0;
/// `dGameCom::getDispCenterX( void )`.
pub(crate) const D_GAME_COM_GET_DISP_CENTER_X: usize = 0x800B_30C0;
/// `dGameCom::getDispCenterY( void )`.
pub(crate) const D_GAME_COM_GET_DISP_CENTER_Y: usize = 0x800B_30E0;
/// `dLineMng_c::__ct( void )`.
pub(crate) const D_LINE_MNG_CT: usize = 0x800C_0D70;
/// `dLineMng_c::init( const mVec2_c&, float, int, unsigned char )`.
pub(crate) const D_LINE_MNG_INIT: usize = 0x800C_10F0;
/// `dLineMng_c::move( void )`.
pub(crate) const D_LINE_MNG_MOVE: usize = 0x800C_1230;
/// `dLineMng_c::GetPos( void ) const`.
pub(crate) const D_LINE_MNG_GET_POS: usize = 0x800C_12B0;
/// `cUnaryTreeMg_c::add(cUnaryTreeNd_c* nd, void* owner)`.
pub(crate) const C_UNARY_TREE_MG_ADD: usize = 0x8016_1750;
/// `cUnaryTreeMg_c::remove(cUnaryTreeNd_c* nd, void* owner)`.
pub(crate) const C_UNARY_TREE_MG_REMOVE: usize = 0x8016_1800;
/// `PSVECMag`.
pub(crate) const PSVEC_MAG: usize = 0x801C_14C0;
/// `daEnJimenPakkunBase_c::setAnm( char*, m3d::playMode_e, float )`.
pub(crate) const DA_EN_JIMEN_PAKKUN_BASE_SET_ANM: usize = 0x8003_0140;
/// `mHeapAllocator_c::__ct( void )`.
pub(crate) const M_HEAP_ALLOCATOR_CT: usize = 0x8016_A740;
/// `dQuake_c::startShockAll( dQuake_c::TYPE_SHOCK_e, int, int, bool )`.
pub(crate) const D_QUAKE_START_SHOCK_ALL: usize = 0x800D_8C60;
/// `dBg_ctr_c::__dt( void )`.
pub(crate) const D_BG_CTR_DT: usize = 0x8007_F810;
/// `dEffActorMng_c::createWanChainEff( mVec3_c&, unsigned long, signed char )`.
pub(crate) const D_EFF_ACTOR_MNG_CREATE_WAN_CHAIN_EFF: usize = 0x8009_2AD0;
/// `dGameCom::getRandom( unsigned long )`.
pub(crate) const D_GAME_COM_GET_RANDOM: usize = 0x800B_2ED0;
/// `mAllocatorDummyHeap_c::getInstance( void )`.
pub(crate) const M_ALLOCATOR_DUMMY_HEAP_GET_INSTANCE: usize = 0x8016_A5D0;
/// `dScStage_c::setNextScene( unsigned short, int, dScStage_c::Exit_e, dFader_c::fader_type_e )`.
pub(crate) const D_SC_STAGE_SET_NEXT_SCENE: usize = 0x8010_2260;
/// `int sLib::chaseT<float>( float*, float, float )`.
pub(crate) const INT_S_LIB_CHASE_T: usize = 0x8015_F480;
/// `m3d::anmChrBlend_c::attach( int, m3d::anmChr_c*, float )`.
pub(crate) const ANM_CHR_BLEND_ATTACH: usize = 0x8016_56C0;
/// `daEnLkuriboBase_c::setAnm( char*, m3d::playMode_e, float )`.
pub(crate) const DA_EN_LKURIBO_BASE_SET_ANM: usize = 0x8003_4260;
/// `dActorCreateMng_c::addZposCount( void )`.
pub(crate) const D_ACTOR_CREATE_MNG_ADD_ZPOS_COUNT: usize = 0x8006_8BC0;
/// `d3d::texQuad_bubble_c::create( nw4r::g3d::ResTex, int, int, mAllocator_c* )`.
pub(crate) const TEX_QUAD_BUBBLE_CREATE: usize = 0x8000_99D0;
/// `nw4r::g3d::ResFile::GetResTex( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_TEX: usize = 0x8023_9F20;
/// `nw4r::g3d::ResMdl::GetResMat( int ) const`.
pub(crate) const RES_MDL_GET_RES_MAT: usize = 0x8023_B800;
/// `nw4r::g3d::ResMatTevColor::GXGetTevColor( _GXTevRegID, _GXColor* ) const`.
pub(crate) const RES_MAT_TEV_COLOR_GX_GET_TEV_COLOR: usize = 0x8023_D300;
/// `daEnBlockMain_c::ObjBg_PonCheck( void )`.
pub(crate) const DA_EN_BLOCK_MAIN_OBJ_BG_PON_CHECK: usize = 0x8002_14F0;
/// `daEnBlockMain_c::ObjBg_PonCheck_jump( void )`.
pub(crate) const DA_EN_BLOCK_MAIN_OBJ_BG_PON_CHECK_JUMP: usize = 0x8002_1600;
/// `dBg_ctr_c::calc( void )`.
pub(crate) const D_BG_CTR_CALC: usize = 0x8007_FDA0;
/// `daEnBrosBase_c::calcMdl( void )`.
pub(crate) const DA_EN_BROS_BASE_CALC_MDL: usize = 0x8002_4190;
/// `daEnBrosBase_c::setMoveAnm( float )`.
pub(crate) const DA_EN_BROS_BASE_SET_MOVE_ANM: usize = 0x8002_4F10;
/// `daEnBrosBase_c::dirProc( void )`.
pub(crate) const DA_EN_BROS_BASE_DIR_PROC: usize = 0x8002_4F40;
/// `m3d::fanm_c::checkFrame( float ) const`.
pub(crate) const FANM_CHECK_FRAME: usize = 0x8016_90E0;
/// `dEffActorMng_c::createWaterSplashEff( mVec3_c&, unsigned long, signed char, mVec3_c )`.
pub(crate) const D_EFF_ACTOR_MNG_CREATE_WATER_SPLASH_EFF: usize = 0x8009_29F0;
/// `dEn_c::hitCallback_Ice( dCc_c*, dCc_c* )`.
pub(crate) const D_EN_HIT_CALLBACK_ICE: usize = 0x800A_0A30;
/// `dActor_c::setSoftLight_Boss( m3d::bmdl_c& )`.
pub(crate) const D_ACTOR_SET_SOFT_LIGHT_BOSS: usize = 0x8006_4C00;
/// `dBc_c::clear( void )`.
pub(crate) const D_BC_CLEAR: usize = 0x8006_D000;
/// `dWaterManager_c::queryPosition( Point2d*, Point2d*, float*, short*, int )`.
pub(crate) const D_WATER_MANAGER_QUERY_POSITION: usize = 0x800E_B930;
/// `dAcPy_c::setUzuSpeedY(float)`.
pub(crate) const D_AC_PY_SET_UZU_SPEED_Y: usize = 0x8012_F810;
/// `dAcPy_c::setUzuSpeedF( float )`.
pub(crate) const D_AC_PY_SET_UZU_SPEED_F: usize = 0x8012_F8E0;
/// `dDvd::loader_c::request( const char*, unsigned char, EGG::Heap* )`.
pub(crate) const LOADER_REQUEST: usize = 0x8008_F1B0;
/// `dDvd::loader_c::freeResouce( void )`.
pub(crate) const LOADER_FREE_RESOUCE: usize = 0x8008_F310;
/// `dActor_c::__ct( void )`.
pub(crate) const D_ACTOR_CT: usize = 0x8006_4110;
/// `dScStage_c::getLoopPosX( float )`.
pub(crate) const D_SC_STAGE_GET_LOOP_POS_X: usize = 0x8010_1AA0;
/// `daPyMng_c::getEntryNum( void )`.
pub(crate) const DA_PY_MNG_GET_ENTRY_NUM: usize = 0x8005_FFB0;
/// `dAudio::getRemotePlayer( int )`.
pub(crate) const D_AUDIO_GET_REMOTE_PLAYER: usize = 0x8006_9530;
