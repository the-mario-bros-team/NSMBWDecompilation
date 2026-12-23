//! Engine functions the world-map classes call, named from the symbol map.

// Engine functions, named from docs/rust-plan/phase1-name-table.tsv (game symbols).
/// `dHeapAllocator_c::__ct( void )`.
pub(crate) const D_HEAP_ALLOCATOR_CT: usize = 0x8006_9020;
/// `dHeapAllocator_c::createFrmHeap( unsigned long, EGG::Heap*, const char*, unsigned long )`.
pub(crate) const D_HEAP_ALLOCATOR_CREATE_FRM_HEAP: usize = 0x8006_90C0;
/// `dHeapAllocator_c::adjustFrmHeap( void )`.
pub(crate) const D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP: usize = 0x8006_90E0;
/// `dRes_c::getRes( const char*, const char* ) const`.
pub(crate) const D_RES_GET_RES: usize = 0x800D_F180;
/// `dWmDemoActor_c::__ct`.
pub(crate) const D_WM_DEMO_ACTOR_CT: usize = 0x800F_5FD0;
/// `m3d::scnLeaf_c::setScale( const nw4r::math::VEC3& )`.
pub(crate) const SCN_LEAF_SET_SCALE: usize = 0x8016_A150;
/// `m3d::scnLeaf_c::setLocalMtx( const nw4r::math::MTX34* )`.
pub(crate) const SCN_LEAF_SET_LOCAL_MTX: usize = 0x8016_A170;
/// `m3d::scnLeaf_c::calc( bool )`.
pub(crate) const SCN_LEAF_CALC: usize = 0x8016_A1A0;
/// `m3d::smdl_c::__ct( void )`.
pub(crate) const SMDL_CT: usize = 0x8016_A2F0;
/// `m3d::smdl_c::create( nw4r::g3d::ResMdl, mAllocator_c*, unsigned long, int, unsigned long* )`.
pub(crate) const SMDL_CREATE: usize = 0x8016_A3A0;
/// `mMtx_c::ZXYrotM( mAng, mAng, mAng )`.
pub(crate) const M_MTX_ZX_YROT_M: usize = 0x8016_EF50;
/// `PSMTXTrans`.
pub(crate) const PSMTX_TRANS: usize = 0x801C_0BD0;
/// `nw4r::g3d::ResFile::GetResMdl( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_MDL: usize = 0x8023_9E30;
/// The resource manager singleton pointer; its `dRes_c` member is at +4.
pub(crate) const G_RES_MNG: usize = 0x8042_A038;
/// The first game heap pointer, handed to `createFrmHeap`.
pub(crate) const G_GAME_HEAP: usize = 0x8037_7C48;
/// `dWmMapModel_c::setAnchorShadow( bool )`.
pub(crate) const D_WM_MAP_MODEL_SET_ANCHOR_SHADOW: usize = 0x800F_17B0;
/// `daWmMap_c::GetNodePos( const char*, mVec3_c& )`.
pub(crate) const DA_WM_MAP_GET_NODE_POS: usize = 0x8010_06E0;
/// `__construct_array`.
pub(crate) const CONSTRUCT_ARRAY: usize = 0x802D_C9A0;
/// `m3d::anmChr_c::create( nw4r::g3d::ResMdl, nw4r::g3d::ResAnmChr, mAllocator_c*, unsigned long* )`.
pub(crate) const ANM_CHR_CREATE: usize = 0x8016_50D0;
/// `m3d::anmTexSrt_c::create( nw4r::g3d::ResMdl, nw4r::g3d::ResAnmTexSrt, mAllocator_c*, unsigned long*, long )`.
pub(crate) const ANM_TEX_SRT_CREATE: usize = 0x8016_7420;
/// `m3d::anmTexSrt_c::setFrame( float, long )`.
pub(crate) const ANM_TEX_SRT_SET_FRAME: usize = 0x8016_7B20;
/// `m3d::anmTexSrt_c::setRate( float, long )`.
pub(crate) const ANM_TEX_SRT_SET_RATE: usize = 0x8016_7B40;
/// `m3d::anmTexSrt_c::setPlayMode( m3d::playMode_e, long )`.
pub(crate) const ANM_TEX_SRT_SET_PLAY_MODE: usize = 0x8016_7B60;
/// `m3d::banm_c::getRate( void ) const`.
pub(crate) const BANM_GET_RATE: usize = 0x8016_80C0;
/// `m3d::banm_c::setRate( float )`.
pub(crate) const BANM_SET_RATE: usize = 0x8016_80E0;
/// `m3d::fanm_c::__ct( void )`.
pub(crate) const FANM_CT: usize = 0x8016_8D10;
/// `m3d::fanm_c::setFrame( float )`.
pub(crate) const FANM_SET_FRAME: usize = 0x8016_8FE0;
/// `m3d::fanm_c::isStop( void ) const`.
pub(crate) const FANM_IS_STOP: usize = 0x8016_9020;
/// `m3d::mdl_c::__ct( void )`.
pub(crate) const MDL_CT: usize = 0x8016_9CD0;
/// `m3d::mdl_c::create( nw4r::g3d::ResMdl, mAllocator_c*, unsigned long, int, unsigned long* )`.
pub(crate) const MDL_CREATE: usize = 0x8016_9D90;
/// `mAllocator_c::__ct( void )`.
pub(crate) const M_ALLOCATOR_CT: usize = 0x8016_A5E0;
/// `nw4r::g3d::ResFile::GetResAnmChr( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_ANM_CHR: usize = 0x8023_A0B0;
/// `nw4r::g3d::ResFile::GetResAnmTexSrt( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_ANM_TEX_SRT: usize = 0x8023_A270;
/// `dBase_c::searchBaseByProfName( unsigned short, const dBase_c* )`.
pub(crate) const D_BASE_SEARCH_BASE_BY_PROF_NAME: usize = 0x8006_C500;
/// `dGameCom::getRandom( unsigned long )`.
pub(crate) const D_GAME_COM_GET_RANDOM: usize = 0x800B_2ED0;
/// `dInfo_c::SetMapEnemyInfo( int, int, int, int )`.
pub(crate) const D_INFO_SET_MAP_ENEMY_INFO: usize = 0x800B_BBD0;
/// `dInfo_c::GetMapEnemyInfo( int, int, dInfo_c::enemy_s& )`.
pub(crate) const D_INFO_GET_MAP_ENEMY_INFO: usize = 0x800B_BC10;
/// `dWmMapModel_c::setAntlion( bool, int, bool )`.
pub(crate) const D_WM_MAP_MODEL_SET_ANTLION: usize = 0x800E_F570;
/// `dCsvData_c::GetPointName( int ) const`.
pub(crate) const D_CSV_DATA_GET_POINT_NAME: usize = 0x800F_56B0;
/// `dWmLib::getEnemyRevivalCount( int, int )`.
pub(crate) const D_WM_LIB_GET_ENEMY_REVIVAL_COUNT: usize = 0x800F_C140;
/// `dWmLib::setEnemyRevivalCount( int, int, int )`.
pub(crate) const D_WM_LIB_SET_ENEMY_REVIVAL_COUNT: usize = 0x800F_C190;
/// `dWmSeManager_c::playSound( int, const mVec3_c&, int )`.
pub(crate) const D_WM_SE_MANAGER_PLAY_SOUND: usize = 0x8010_5240;
/// `d3d::setNodeVisibility( m3d::bmdl_c*, int, int )`.
pub(crate) const D3D_SET_NODE_VISIBILITY: usize = 0x8000_D660;
/// `dHeapAllocator_c::__dt( void )`.
pub(crate) const D_HEAP_ALLOCATOR_DT: usize = 0x8006_9060;
/// `dWmActor_c::__dt( void )`.
pub(crate) const D_WM_ACTOR_DT: usize = 0x800F_2770;
/// `dWmLib::isSpecialWorldCourseOpen( int )`.
pub(crate) const D_WM_LIB_IS_SPECIAL_WORLD_COURSE_OPEN: usize = 0x800F_C470;
/// `dCsSeqMng_c::GetCutName( void )`.
pub(crate) const D_CS_SEQ_MNG_GET_CUT_NAME: usize = 0x8010_15E0;
/// `fBase_c::__dl( void* )`.
pub(crate) const F_BASE_DL: usize = 0x8016_2920;
/// `m3d::anmTexSrt_c::__dt( void )`.
pub(crate) const ANM_TEX_SRT_DT: usize = 0x8016_76A0;
/// `m3d::smdl_c::__dt( void )`.
pub(crate) const SMDL_DT: usize = 0x8016_A340;
/// `mHeapAllocator_c::__dt( void )`.
pub(crate) const M_HEAP_ALLOCATOR_DT: usize = 0x8016_A780;
/// `nw4r::g3d::ResMdl::GetResNode( const char* ) const`.
pub(crate) const RES_MDL_GET_RES_NODE: usize = 0x8023_B200;
/// `snprintf`.
pub(crate) const SNPRINTF: usize = 0x802E_16E8;
/// `dWmLib::isKoopaShipOnCurrentWorld( void )`.
pub(crate) const D_WM_LIB_IS_KOOPA_SHIP_ON_CURRENT_WORLD: usize = 0x800F_BFB0;
/// `dWmLib::hasKoopaShipStop( void )`.
pub(crate) const D_WM_LIB_HAS_KOOPA_SHIP_STOP: usize = 0x800F_C0A0;
/// `dWmLib::getModelNodePos( const m3d::bmdl_c*, const char* )`.
pub(crate) const D_WM_LIB_GET_MODEL_NODE_POS: usize = 0x800F_C4F0;
/// `fManager_c::searchBaseByProfName( unsigned short, const fBase_c* )`.
pub(crate) const F_MANAGER_SEARCH_BASE_BY_PROF_NAME: usize = 0x8016_2D50;
/// `m3d::bmdl_c::removeAnm( nw4r::g3d::ScnMdlSimple::AnmObjType )`.
pub(crate) const BMDL_REMOVE_ANM: usize = 0x8016_8520;
/// `dWmViewClip_c::CheckClipSphere( const mSphere_c* )`.
pub(crate) const D_WM_VIEW_CLIP_CHECK_CLIP_SPHERE: usize = 0x800F_E040;
/// `m3d::getNodeID( nw4r::g3d::ResMdl, const char* )`.
pub(crate) const M3D_GET_NODE_ID: usize = 0x8016_4F00;
/// `m3d::bmdl_c::getResMdl( void ) const`.
pub(crate) const BMDL_GET_RES_MDL: usize = 0x8016_8400;
/// `m3d::scnLeaf_c::setPriorityDraw( int, int )`.
pub(crate) const SCN_LEAF_SET_PRIORITY_DRAW: usize = 0x8016_A2A0;
/// `nw4r::g3d::ResMdl::GetResNode( int ) const`.
pub(crate) const RES_MDL_GET_RES_NODE_8023B2A0: usize = 0x8023_B2A0;
/// `dWmLib::GetCourseTypeFromCourseNo( int )`.
pub(crate) const D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO: usize = 0x800F_9840;
/// `dWmLib::IsCourseUraOtasukeClearSimple( int, int )`.
pub(crate) const D_WM_LIB_IS_COURSE_URA_OTASUKE_CLEAR_SIMPLE: usize = 0x800F_B1A0;
/// `m3d::anmMatClr_c::create( nw4r::g3d::ResMdl, nw4r::g3d::ResAnmClr, mAllocator_c*, unsigned long*, long )`.
pub(crate) const ANM_MAT_CLR_CREATE: usize = 0x8016_5C30;
/// `m3d::anmMatClr_c::getFrame( long ) const`.
pub(crate) const ANM_MAT_CLR_GET_FRAME: usize = 0x8016_62E0;
/// `m3d::anmMatClr_c::setFrame( float, long )`.
pub(crate) const ANM_MAT_CLR_SET_FRAME: usize = 0x8016_62F0;
/// `m3d::anmMatClr_c::setRate( float, long )`.
pub(crate) const ANM_MAT_CLR_SET_RATE: usize = 0x8016_6310;
/// `m3d::anmMatClr_c::setPlayMode( m3d::playMode_e, long )`.
pub(crate) const ANM_MAT_CLR_SET_PLAY_MODE: usize = 0x8016_6340;
/// `nw4r::g3d::ResFile::GetResAnmClr( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_ANM_CLR: usize = 0x8023_A190;
/// `dWmBgmSync_c::getAnmRate( float )`.
pub(crate) const D_WM_BGM_SYNC_GET_ANM_RATE: usize = 0x8010_2DB0;
/// `dWmActor_c::__ct( void )`.
pub(crate) const D_WM_ACTOR_CT: usize = 0x800F_2710;
