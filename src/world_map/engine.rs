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
/// `dGameCom::rndInt( unsigned long )`.
pub(crate) const D_GAME_COM_RND_INT: usize = 0x800B_2EE0;
/// `dInfo_c::FUN_800bbc40( int, int, int )`.
pub(crate) const D_INFO_FUN_800BBC40: usize = 0x800B_BBF0;
/// `dInfo_c::SetIbaraNow( int, dInfo_c::IbaraMode_e )`.
pub(crate) const D_INFO_SET_IBARA_NOW: usize = 0x800B_BC50;
/// `dInfo_c::SetIbaraOld( int, dInfo_c::IbaraMode_e )`.
pub(crate) const D_INFO_SET_IBARA_OLD: usize = 0x800B_BC60;
/// `dInfo_c::GetIbaraNow( int )`.
pub(crate) const D_INFO_GET_IBARA_NOW: usize = 0x800B_BC70;
/// `dMj2dGame_c::getCSEnemyRevivalCnt( int, int ) const`.
pub(crate) const D_MJ2D_GAME_GET_CS_ENEMY_REVIVAL_CNT: usize = 0x800C_E450;
/// `dsChrLib::setNodeVisible( m3d::bmdl_c*, int, bool, nw4r::g3d::AnmObjChr::BindOption )`.
pub(crate) const DS_CHR_LIB_SET_NODE_VISIBLE: usize = 0x800D_FF30;
/// `dSaveMng_c::getSaveGame( signed char )`.
pub(crate) const D_SAVE_MNG_GET_SAVE_GAME: usize = 0x800E_0380;
/// `dWmMapModel_c::playExMaskRouteAnim( const char*, float, float )`.
pub(crate) const D_WM_MAP_MODEL_PLAY_EX_MASK_ROUTE_ANIM: usize = 0x800F_0090;
/// `dWmMapModel_c::SetRouteMaskAnim( const char*, float )`.
pub(crate) const D_WM_MAP_MODEL_SET_ROUTE_MASK_ANIM: usize = 0x800F_0580;
/// `dWmMapModel_c::setRate_ChrAnm( const char*, float, float )`.
pub(crate) const D_WM_MAP_MODEL_SET_RATE_CHR_ANM: usize = 0x800F_0630;
/// `dWmMapModel_c::isStop_ChrAnm( void )`.
pub(crate) const D_WM_MAP_MODEL_IS_STOP_CHR_ANM: usize = 0x800F_0730;
/// `dWmMapModel_c::setRate_ClrAnm( const char*, float, float )`.
pub(crate) const D_WM_MAP_MODEL_SET_RATE_CLR_ANM: usize = 0x800F_09E0;
/// `dWmMapModel_c::isStop_ClrAnm( const char* )`.
pub(crate) const D_WM_MAP_MODEL_IS_STOP_CLR_ANM: usize = 0x800F_0AD0;
/// `dWmMapModel_c::checkEntryTexSrtAnim( const char* )`.
pub(crate) const D_WM_MAP_MODEL_CHECK_ENTRY_TEX_SRT_ANIM: usize = 0x800F_0B60;
/// `dWmMapModel_c::checkEntryColorAnim( const char* )`.
pub(crate) const D_WM_MAP_MODEL_CHECK_ENTRY_COLOR_ANIM: usize = 0x800F_0C10;
/// `dWmMapModel_c::checkEntryChrAnim( const char* )`.
pub(crate) const D_WM_MAP_MODEL_CHECK_ENTRY_CHR_ANIM: usize = 0x800F_0CC0;
/// `dWmMapModel_c::checkExistMaskAnim( const char* )`.
pub(crate) const D_WM_MAP_MODEL_CHECK_EXIST_MASK_ANIM: usize = 0x800F_0D50;
/// `dWmMapModel_c::GetNodePos( const char*, mVec3_c& )`.
pub(crate) const D_WM_MAP_MODEL_GET_NODE_POS: usize = 0x800F_0EC0;
/// `dWmConnect_c::GetPointFromIndex( int )`.
pub(crate) const D_WM_CONNECT_GET_POINT_FROM_INDEX: usize = 0x800F_32F0;
/// `dWmConnect_c::dPnt_c::GetLink( int )`.
pub(crate) const D_PNT_GET_LINK: usize = 0x800F_33C0;
/// `dCsvData_c::GetIndexFromPointName( const char* )`.
pub(crate) const D_CSV_DATA_GET_INDEX_FROM_POINT_NAME: usize = 0x800F_53A0;
/// `dCsvData_c::GetOpenRouteName( bool, int, int ) const`.
pub(crate) const D_CSV_DATA_GET_OPEN_ROUTE_NAME: usize = 0x800F_5730;
/// `dCsvData_c::GetOpenRouteNum( bool, int ) const`.
pub(crate) const D_CSV_DATA_GET_OPEN_ROUTE_NUM: usize = 0x800F_5770;
/// `dWmLib::GetStartPointNameFromRouteName( const char*, char* )`.
pub(crate) const D_WM_LIB_GET_START_POINT_NAME_FROM_ROUTE_NAME: usize = 0x800F_9270;
/// `dWmLib::GetEndPointNameFromRouteName( const char*, char* )`.
pub(crate) const D_WM_LIB_GET_END_POINT_NAME_FROM_ROUTE_NAME: usize = 0x800F_92C0;
/// `dWmLib::MakePointNameFromCourseNo( int, int, char* )`.
pub(crate) const D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO: usize = 0x800F_9370;
/// `dWmLib::GetCourseNoFromPointName( const char* )`.
pub(crate) const D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME: usize = 0x800F_9530;
/// `dWmLib::GetPointTypeFromPointName( const char* )`.
pub(crate) const D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME: usize = 0x800F_9970;
/// `dWmLib::IsCourseOmoteClear( int, int )`.
pub(crate) const D_WM_LIB_IS_COURSE_OMOTE_CLEAR: usize = 0x800F_AD60;
/// `dWmLib::IsCourseUraClear( int, int )`.
pub(crate) const D_WM_LIB_IS_COURSE_URA_CLEAR: usize = 0x800F_ADB0;
/// `dWmLib::IsCourseFirstOmoteClear( int, int, int )`.
pub(crate) const D_WM_LIB_IS_COURSE_FIRST_OMOTE_CLEAR: usize = 0x800F_AE80;
/// `dWmLib::IsCourseFirstUraClear( int, int, int )`.
pub(crate) const D_WM_LIB_IS_COURSE_FIRST_URA_CLEAR: usize = 0x800F_AF70;
/// `dWmLib::IsFinalCourseForWorldCleared`.
pub(crate) const D_WM_LIB_IS_FINAL_COURSE_FOR_WORLD_CLEARED: usize = 0x800F_C970;
/// `dWmLib::IsKoopaJrEvent( int, int )`.
pub(crate) const D_WM_LIB_IS_KOOPA_JR_EVENT: usize = 0x800F_D310;
/// `daWmMap_c::GetPos( const char* )`.
pub(crate) const DA_WM_MAP_GET_POS: usize = 0x8010_0270;
/// `daWmMap_c::GetIndex( const char* )`.
pub(crate) const DA_WM_MAP_GET_INDEX: usize = 0x8010_02C0;
/// `daWmMap_c::GetStartPointName( void )`.
pub(crate) const DA_WM_MAP_GET_START_POINT_NAME: usize = 0x8010_02F0;
/// `daWmMap_c::GetNodeCount( int )`.
pub(crate) const DA_WM_MAP_GET_NODE_COUNT: usize = 0x8010_0720;
/// `m3d::fanm_c::__dt( void )`.
pub(crate) const FANM_DT: usize = 0x8016_8D80;
/// `nw4r::g3d::ResMdl::GetResNodeNumEntries( void ) const`.
pub(crate) const RES_MDL_GET_RES_NODE_NUM_ENTRIES: usize = 0x8023_B360;
/// `strncpy`.
pub(crate) const STRNCPY: usize = 0x802E_19F8;
/// `strlen`.
pub(crate) const STRLEN: usize = 0x802D_C69C;
/// `strncmp`.
pub(crate) const STRNCMP: usize = 0x802E_1BD0;
/// `strcmp`.
pub(crate) const STRCMP: usize = 0x802E_1AB4;
/// `atoi`.
pub(crate) const ATOI: usize = 0x802E_2108;
/// `daWmMap_c: position of the resource node at an index`.
pub(crate) const DA_WM_MAP_GET_NODE_POS_BY_INDEX: usize = 0x8010_06C0;
/// `m3d::banm_c::__dt( void )`.
pub(crate) const BANM_DT: usize = 0x8016_7EC0;
/// `m3d::banm_c::getFrame( void ) const`.
pub(crate) const BANM_GET_FRAME: usize = 0x8016_8080;
/// `m3d::mdl_c::__dt( void )`.
pub(crate) const MDL_DT: usize = 0x8016_9D20;
/// `dSimpleCapture_c::__ct( void )`.
pub(crate) const D_SIMPLE_CAPTURE_CT: usize = 0x8001_4970;
/// `dFader_c::startFadeIn( unsigned short )`.
pub(crate) const D_FADER_START_FADE_IN: usize = 0x800B_0A20;
/// `dFader_c::startFadeOut( unsigned short )`.
pub(crate) const D_FADER_START_FADE_OUT: usize = 0x800B_0A90;
/// `dFader_c::setFader( dFader_c::fader_type_e )`.
pub(crate) const D_FADER_SET_FADER: usize = 0x800B_0DB0;
/// `dMj2dGame_c::getTotalWorldCollectCoin( int )`.
pub(crate) const D_MJ2D_GAME_GET_TOTAL_WORLD_COLLECT_COIN: usize = 0x800C_E190;
/// `dsChrLib::countChildNum( const nw4r::g3d::ResNode& )`.
pub(crate) const DS_CHR_LIB_COUNT_CHILD_NUM: usize = 0x800D_FD20;
/// `dsChrLib::getChildNode( const nw4r::g3d::ResNode&, int )`.
pub(crate) const DS_CHR_LIB_GET_CHILD_NODE: usize = 0x800D_FDD0;
/// `dWmLib::IsCourseClear( int, int )`.
pub(crate) const D_WM_LIB_IS_COURSE_CLEAR: usize = 0x800F_AE40;
/// `dWmLib::IsCourseFirstClear( int, int )`.
pub(crate) const D_WM_LIB_IS_COURSE_FIRST_CLEAR: usize = 0x800F_B040;
/// `dWmLib::getMaxCollectionCoinNum( int )`.
pub(crate) const D_WM_LIB_GET_MAX_COLLECTION_COIN_NUM: usize = 0x800F_C390;
/// `m3d::scnLeaf_c::__ct( void )`.
pub(crate) const SCN_LEAF_CT: usize = 0x8016_A010;
/// `mHeapAllocator_c::createFrmHeapToCurrent( unsigned long, EGG::Heap*, const char*, unsigned long, mHeap::AllocOptBit_t )`.
pub(crate) const M_HEAP_ALLOCATOR_CREATE_FRM_HEAP_TO_CURRENT: usize = 0x8016_A960;
/// `mHeapAllocator_c::adjustFrmHeapRestoreCurrent( void )`.
pub(crate) const M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP_RESTORE_CURRENT: usize = 0x8016_A9B0;
/// `cM::atan2s( float, float )`.
pub(crate) const C_M_ATAN2S: usize = 0x8016_11C0;
/// `m3d::scnLeaf_c::setScale( float, float, float )`.
pub(crate) const SCN_LEAF_SET_SCALE_8016A130: usize = 0x8016_A130;
/// `dWmEffectManager_c::endEffect( int )`.
pub(crate) const D_WM_EFFECT_MANAGER_END_EFFECT: usize = 0x8010_34E0;
/// `m3d::anmTexSrt_c::isStop( long ) const`.
pub(crate) const ANM_TEX_SRT_IS_STOP: usize = 0x8016_7B50;
/// `dWmEnemy_c::init_exec( void )`.
pub(crate) const D_WM_ENEMY_INIT_EXEC: usize = 0x800F_78E0;
/// `EGG::Math<float>::sqrt( float )`.
pub(crate) const MATH_F32_SQRT: usize = 0x802B_E470;
/// `dBaseActor_c::calcSpeed( void )`.
pub(crate) const D_BASE_ACTOR_CALC_SPEED: usize = 0x8006_CC00;
/// `dBaseActor_c::posMove( void )`.
pub(crate) const D_BASE_ACTOR_POS_MOVE: usize = 0x8006_CD40;
/// `dWmDemoActor_c::rotDirectionX( short, bool )`.
pub(crate) const D_WM_DEMO_ACTOR_ROT_DIRECTION_X: usize = 0x800F_64E0;
/// `dWmDemoActor_c::_procDemoJumpBase( void )`.
pub(crate) const D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE: usize = 0x800F_6AB0;
/// `daWmPlayer_c::attackMapEnemy( bool )`.
pub(crate) const DA_WM_PLAYER_ATTACK_MAP_ENEMY: usize = 0x8010_1230;
/// `dWmEffectManager_c::playEffect( int, const mVec3_c*, const mAng3_c*, const mVec3_c* )`.
pub(crate) const D_WM_EFFECT_MANAGER_PLAY_EFFECT: usize = 0x8010_3390;
/// `dsChrLib::bindAnimToNode( m3d::bmdl_c*, m3d::anmChr_c*, const char*, nw4r::g3d::AnmObjChr::BindOption )`.
pub(crate) const DS_CHR_LIB_BIND_ANIM_TO_NODE: usize = 0x800D_F990;
/// `dsChrLib::releaseAnim( m3d::anmChr_c* )`.
pub(crate) const DS_CHR_LIB_RELEASE_ANIM: usize = 0x800D_FBE0;
/// `m3d::anmChr_c::setAnm( m3d::bmdl_c&, nw4r::g3d::ResAnmChr, m3d::playMode_e )`.
pub(crate) const ANM_CHR_SET_ANM: usize = 0x8016_51F0;
/// `m3d::anmChrBlend_c::create( nw4r::g3d::ResMdl, int, mAllocator_c*, unsigned long* )`.
pub(crate) const ANM_CHR_BLEND_CREATE: usize = 0x8016_5520;
/// `m3d::anmChrBlend_c::attach( int, m3d::anmChr_c*, float )`.
pub(crate) const ANM_CHR_BLEND_ATTACH: usize = 0x8016_56C0;
/// `m3d::mdl_c::setAnm( m3d::banm_c&, float )`.
pub(crate) const MDL_SET_ANM: usize = 0x8016_9F80;
/// `dPyMdlBase_c::isFootStepTiming( void )`.
pub(crate) const D_PY_MDL_BASE_IS_FOOT_STEP_TIMING: usize = 0x800D_6AB0;
/// `dPyMdlMng_c::__ct( dPyMdlMng_c::ModelType_e )`.
pub(crate) const D_PY_MDL_MNG_CT: usize = 0x800D_6CC0;
/// `dPyMdlMng_c::create( unsigned char, unsigned char, dPyMdlMng_c::SceneType_e )`.
pub(crate) const D_PY_MDL_MNG_CREATE: usize = 0x800D_6DF0;
/// `dPyMdlMng_c::play( void )`.
pub(crate) const D_PY_MDL_MNG_PLAY: usize = 0x800D_6E90;
/// `dPyMdlMng_c::calc( mVec3_c, mAng3_c, mVec3_c )`.
pub(crate) const D_PY_MDL_MNG_CALC: usize = 0x800D_6F40;
/// `dWmSeManager_c::playPlySound( WmSound_e sound, dPyMdlMng_c::ModelType_e player, PLAYER_MODE_e playerMode, f32 param4 )`.
pub(crate) const D_WM_SE_MANAGER_PLAY_PLY_SOUND: usize = 0x8010_5060;
/// `dWmDemoActor_c::adjustHeightBase( const mVec3_c&, const mVec3_c&, int )`.
pub(crate) const D_WM_DEMO_ACTOR_ADJUST_HEIGHT_BASE: usize = 0x800F_6CD0;
/// `m3d::fanm_c::checkFrame( float ) const`.
pub(crate) const FANM_CHECK_FRAME: usize = 0x8016_90E0;
/// `dWmDemoActor_c::initJumpBase( mVec3_c, int, float )`.
pub(crate) const D_WM_DEMO_ACTOR_INIT_JUMP_BASE: usize = 0x800F_6320;
/// `dWmDemoActor_c::procJumpBase( void )`.
pub(crate) const D_WM_DEMO_ACTOR_PROC_JUMP_BASE: usize = 0x800F_6390;
/// `sLib::addCalcAngle( short*, short, short, short, short )`.
pub(crate) const S_LIB_ADD_CALC_ANGLE: usize = 0x8015_F200;
/// `cLib::chasePos( mVec3_c*, const mVec3_c&, float )`.
pub(crate) const C_LIB_CHASE_POS: usize = 0x8016_0D10;
/// `m3d::bmdl_c::getNodeWorldMtxMultVecZero( unsigned long, nw4r::math::VEC3& ) const`.
pub(crate) const BMDL_GET_NODE_WORLD_MTX_MULT_VEC_ZERO: usize = 0x8016_8230;
/// `m3d::mdl_c::setCallback( m3d::mdl_c::callback_c* )`.
pub(crate) const MDL_SET_CALLBACK: usize = 0x8016_A000;
/// `dWmEnemy_c::doWalk( void )`.
pub(crate) const D_WM_ENEMY_DO_WALK: usize = 0x800F_7DA0;
/// `dWmEnemy_c::deleteSound( void )`.
pub(crate) const D_WM_ENEMY_DELETE_SOUND: usize = 0x800F_8A80;
/// `m3d::anmTexPat_c::create( nw4r::g3d::ResMdl, nw4r::g3d::ResAnmTexPat, mAllocator_c*, unsigned long*, long )`.
pub(crate) const ANM_TEX_PAT_CREATE: usize = 0x8016_6830;
/// `m3d::anmTexPat_c::setFrame( float, long )`.
pub(crate) const ANM_TEX_PAT_SET_FRAME: usize = 0x8016_6EF0;
/// `m3d::anmTexPat_c::setRate( float, long )`.
pub(crate) const ANM_TEX_PAT_SET_RATE: usize = 0x8016_6F10;
/// `m3d::anmTexPat_c::setPlayMode( m3d::playMode_e, long )`.
pub(crate) const ANM_TEX_PAT_SET_PLAY_MODE: usize = 0x8016_6F40;
/// `nw4r::g3d::ResFile::GetResAnmTexPat( const char* ) const`.
pub(crate) const RES_FILE_GET_RES_ANM_TEX_PAT: usize = 0x8023_A200;
/// `dWmDemoActor_c::CalcShadow( float, float )`.
pub(crate) const D_WM_DEMO_ACTOR_CALC_SHADOW: usize = 0x800F_6910;
/// `m3d::anmTexSrt_c::setAnm( m3d::bmdl_c&, nw4r::g3d::ResAnmTexSrt, long, m3d::playMode_e )`.
pub(crate) const ANM_TEX_SRT_SET_ANM: usize = 0x8016_7800;
/// `m3d::bmdl_c::getNodeWorldMtx( unsigned long, nw4r::math::MTX34* ) const`.
pub(crate) const BMDL_GET_NODE_WORLD_MTX: usize = 0x8016_8180;
/// `dWmDemoActor_c::CalcShadow( float, float, float, float )`.
pub(crate) const D_WM_DEMO_ACTOR_CALC_SHADOW_800F6810: usize = 0x800F_6810;
/// `dWmLib::ProjectScreenPos`.
pub(crate) const D_WM_LIB_PROJECT_SCREEN_POS: usize = 0x800F_9CD0;
/// `dWmLib::getWorldBossProfID( int )`.
pub(crate) const D_WM_LIB_GET_WORLD_BOSS_PROF_ID: usize = 0x800F_D180;
/// `dWmRouteManager_c::calculate( void )`.
pub(crate) const D_WM_ROUTE_MANAGER_CALCULATE: usize = 0x8010_3B40;
/// `dWmRouteManager_c::updateEndPos( const mVec3_c& )`.
pub(crate) const D_WM_ROUTE_MANAGER_UPDATE_END_POS: usize = 0x8010_3D90;
/// `dWmSeManager_c::playSound( int, int, const mVec3_c&, int, int )`.
pub(crate) const D_WM_SE_MANAGER_PLAY_SOUND_80105440: usize = 0x8010_5440;
/// `dWmSpline_c::calcCurrentPoint( float )`.
pub(crate) const D_WM_SPLINE_CALC_CURRENT_POINT: usize = 0x8010_6B40;
/// `sLib::addCalc( float*, float, float, float, float )`.
pub(crate) const S_LIB_ADD_CALC: usize = 0x8015_F140;
/// `cLib::targetAngleY( const mVec3_c&, const mVec3_c& )`.
pub(crate) const C_LIB_TARGET_ANGLE_Y: usize = 0x8016_0E80;
/// `EGG::Math<float>::sqrt( float )`.
pub(crate) const MATH_FLOAT_SQRT: usize = 0x802B_E470;
/// `dWmEnemy_c::procDemoAnger( void )`.
pub(crate) const D_WM_ENEMY_PROC_DEMO_ANGER: usize = 0x800F_8540;
/// `dWmEnemy_c::isDead( void )`.
pub(crate) const D_WM_ENEMY_IS_DEAD: usize = 0x800F_87E0;
/// `fBase_c::deleteRequest( void )`.
pub(crate) const F_BASE_DELETE_REQUEST: usize = 0x8016_2510;
/// `fBase_c::getConnectParent( void ) const`.
pub(crate) const F_BASE_GET_CONNECT_PARENT: usize = 0x8016_2590;
/// `dMj2dGame_c::onCourseDataFlag( int, int, unsigned long )`.
pub(crate) const D_MJ2D_GAME_ON_COURSE_DATA_FLAG: usize = 0x800C_E3F0;
/// `dWmEnPath_c::SetStartPoint( int )`.
pub(crate) const D_WM_EN_PATH_SET_START_POINT: usize = 0x800F_71A0;
/// `dWmEnPath_c::GetNextPointInfo( bool )`.
pub(crate) const D_WM_EN_PATH_GET_NEXT_POINT_INFO: usize = 0x800F_7270;
/// `dWmEnemy_c::getNextPointInfo( void )`.
pub(crate) const D_WM_ENEMY_GET_NEXT_POINT_INFO: usize = 0x800F_8050;
/// `sStateID_c::__dt( void )`.
pub(crate) const S_STATE_ID_DT: usize = 0x8015_F800;
/// `sStateMethod_c::__dt( void )`.
pub(crate) const S_STATE_METHOD_DT: usize = 0x8015_F9F0;
/// `sStateMethodUsr_FI_c::__ct( sStateIDChkIf_c&, sStateFctIf_c&, const sStateIDIf_c& )`.
pub(crate) const S_STATE_METHOD_USR_FI_CT: usize = 0x8015_FC90;
/// `EGG::Effect::__ct( void )`.
pub(crate) const EFFECT_CT: usize = 0x802D_7AA0;
/// `dWmLib::setStartPointKinokoHouseKindNum( unsigned char )`.
pub(crate) const D_WM_LIB_SET_START_POINT_KINOKO_HOUSE_KIND_NUM: usize = 0x800F_B380;
/// `dWmMapModel_c::playSwitchAnim( bool, bool )`.
pub(crate) const D_WM_MAP_MODEL_PLAY_SWITCH_ANIM: usize = 0x800E_EFF0;
/// `dWmMapModel_c::isSwitchAnimStop( void )`.
pub(crate) const D_WM_MAP_MODEL_IS_SWITCH_ANIM_STOP: usize = 0x800E_F230;
/// `m3d::anmTexSrt_c::getFrameMax( long ) const`.
pub(crate) const ANM_TEX_SRT_GET_FRAME_MAX: usize = 0x8016_7B80;
/// `nw4r::g3d::ResMdl::GetResNode( unsigned long ) const`.
pub(crate) const RES_MDL_GET_RES_NODE_8023B300: usize = 0x8023_B300;
/// `nw4r::g3d::ChrAnmResult::GetRotateDeg( nw4r::math::VEC3* ) const`.
pub(crate) const CHR_ANM_RESULT_GET_ROTATE_DEG: usize = 0x8024_1710;
/// `nw4r::g3d::ChrAnmResult::GetTranslate( nw4r::math::VEC3* ) const`.
pub(crate) const CHR_ANM_RESULT_GET_TRANSLATE: usize = 0x8024_18B0;
/// `nw4r::g3d::ChrAnmResult::SetRotateDeg( const nw4r::math::VEC3* )`.
pub(crate) const CHR_ANM_RESULT_SET_ROTATE_DEG: usize = 0x8024_1AA0;
/// `nw4r::g3d::ChrAnmResult::SetTranslate( const nw4r::math::VEC3* )`.
pub(crate) const CHR_ANM_RESULT_SET_TRANSLATE: usize = 0x8024_1BE0;
/// `fBase_c::__nw( unsigned long )`.
pub(crate) const F_BASE_NW: usize = 0x8016_28C0;
/// `dInfo_c::startGame( const dInfo_c::StartGameInfo_s& )`.
pub(crate) const D_INFO_START_GAME: usize = 0x800B_B780;
/// `dInfo_c::SetWorldMapEnemy( int, int, const dInfo_c::enemy_s& )`.
pub(crate) const D_INFO_SET_WORLD_MAP_ENEMY: usize = 0x800B_BB70;
/// `dInfo_c::GetWorldMapEnemy( int, int )`.
pub(crate) const D_INFO_GET_WORLD_MAP_ENEMY: usize = 0x800B_BBB0;
/// `dMj2dGame_c::isCourseDataFlag( int, int, unsigned long ) const`.
pub(crate) const D_MJ2D_GAME_IS_COURSE_DATA_FLAG: usize = 0x800C_E3C0;
/// `dWmMapModel_c::GetStartNodeType( void )`.
pub(crate) const D_WM_MAP_MODEL_GET_START_NODE_TYPE: usize = 0x800F_0FC0;
/// `dWmConnect_c::GetDir( int, int )`.
pub(crate) const D_WM_CONNECT_GET_DIR: usize = 0x800F_3330;
/// `dCsvData_c::initRouteStruct( dCsvData_c::Route_s*, int )`.
pub(crate) const D_CSV_DATA_INIT_ROUTE_STRUCT: usize = 0x800F_59E0;
/// `dCsvData_c::destroyRouteStruct( dCsvData_c::Route_s* )`.
pub(crate) const D_CSV_DATA_DESTROY_ROUTE_STRUCT: usize = 0x800F_5A80;
/// `dCsvData_c::appendChildFromSubRoute( const char*, const char*, dCsvData_c::Route_s*, int, bool )`.
pub(crate) const D_CSV_DATA_APPEND_CHILD_FROM_SUB_ROUTE: usize = 0x800F_5A90;
/// `dCsvData_c::adjustChildInfo( dCsvData_c::Route_s* )`.
pub(crate) const D_CSV_DATA_ADJUST_CHILD_INFO: usize = 0x800F_5E60;
/// `dWmDemoActor_c::InitJumpParam( const mVec3_c&, const mVec3_c&, int, float, float )`.
pub(crate) const D_WM_DEMO_ACTOR_INIT_JUMP_PARAM: usize = 0x800F_6110;
/// `dWmDemoActor_c::CrrPosSimple( int, float )`.
pub(crate) const D_WM_DEMO_ACTOR_CRR_POS_SIMPLE: usize = 0x800F_6C40;
/// `dWmLib::SearchMapObjFromCourseNo( int, int )`.
pub(crate) const D_WM_LIB_SEARCH_MAP_OBJ_FROM_COURSE_NO: usize = 0x800F_9BA0;
/// `dWmLib::CheckHalfAreaY( const mVec3_c& )`.
pub(crate) const D_WM_LIB_CHECK_HALF_AREA_Y: usize = 0x800F_A0E0;
/// `dWmLib::GetCurrentPlayResultStatus( int, int, int )`.
pub(crate) const D_WM_LIB_GET_CURRENT_PLAY_RESULT_STATUS: usize = 0x800F_A9C0;
/// `dWmLib::getPointDir( const mVec3_c&, const mVec3_c& )`.
pub(crate) const D_WM_LIB_GET_POINT_DIR: usize = 0x800F_C1F0;
/// `dWmLib::getSpecialWorldMessageId( int )`.
pub(crate) const D_WM_LIB_GET_SPECIAL_WORLD_MESSAGE_ID: usize = 0x800F_D130;
/// `daWmPlayer_c::checkWalkPlayers( void )`.
pub(crate) const DA_WM_PLAYER_CHECK_WALK_PLAYERS: usize = 0x8010_0900;
/// `dScWMap_c::setNextWorldScene( unsigned char, unsigned char, unsigned char )`.
pub(crate) const D_SC_W_MAP_SET_NEXT_WORLD_SCENE: usize = 0x8010_2690;
/// `dWmSeManager_c::playPlyVoice( WmPlyVoice_e voice, dPyMdlMng_c::ModelType_e player, PLAYER_MODE_e playerMode )`.
pub(crate) const D_WM_SE_MANAGER_PLAY_PLY_VOICE: usize = 0x8010_4FD0;
/// `mVec3_c::normalize( void )`.
pub(crate) const M_VEC3_NORMALIZE: usize = 0x8017_0980;
/// `daWmPlayer_c::getSubPlayerNum( void )`.
pub(crate) const DA_WM_PLAYER_GET_SUB_PLAYER_NUM: usize = 0x8010_0940;
/// `mMtx_c::YrotS( mAng )`.
pub(crate) const M_MTX_YROT_S: usize = 0x8016_ED10;
/// `__nwa( unsigned long, EGG::Heap*, int )`.
pub(crate) const NWA: usize = 0x802B_9270;
