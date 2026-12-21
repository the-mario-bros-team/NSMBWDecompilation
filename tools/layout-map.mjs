#!/usr/bin/env node
// Writes docs/rust-plan/layout-map.tsv: for every class (or namespace) that
// owns functions in the game files, the module path its functions move to
// (see tools/reorganize.mjs and docs/LAYOUT.md).
//
//   node tools/layout-map.mjs
//
// Folders follow what the class is; file names are English where the
// character is certain, otherwise the internal name in snake_case. Each file
// names its internal class in its header, so nothing is lost. Edit the rules
// here (not the TSV) and rerun.
//
// Owners come from the name table, else docs/rust-plan/phase1-rel-owners.tsv.
// Classes already in layout-map.tsv keep their path exactly (their functions
// may have moved already): a rerun only adds classes. A new class whose file
// name an existing class already has gets its whole internal name instead.
//
// NSMBW_ROOT=<folder> runs both tools on a copy of the repo (for testing).

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const ROOT = process.env.NSMBW_ROOT ? path.resolve(process.env.NSMBW_ROOT)
  : path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const OUT = path.join(ROOT, 'docs', 'rust-plan', 'layout-map.tsv');

/// `0x80A01234` / `80a01234` -> one key form.
export const addrKey = (a) => parseInt(a, 16).toString(16);

/// docs/rust-plan/phase1-rel-owners.tsv as `module\0addrKey` -> owner
/// (empty when the table isn't there).
export function relOwners() {
  const f = path.join(ROOT, 'docs', 'rust-plan', 'phase1-rel-owners.tsv');
  const owners = new Map();
  if (!fs.existsSync(f)) return owners;
  const [head, ...lines] = fs.readFileSync(f, 'utf8').replace(/\r\n/g, '\n').replace(/\n+$/, '').split('\n');
  const cols = head.split('\t');
  const [m, a, o] = ['module', 'address', 'owner'].map((c) => {
    const k = cols.indexOf(c);
    if (k < 0) throw new Error(`${f}: no ${c} column`);
    return k;
  });
  for (const l of lines) {
    const r = l.split('\t');
    const owner = (r[o] || '').trim();
    if (!owner) continue;
    const key = `${r[m]}\0${addrKey(r[a])}`;
    if (owners.has(key) && owners.get(key) !== owner) throw new Error(`${f}: ${r[m]} ${r[a]} has two owners (${owners.get(key)}, ${owner})`);
    owners.set(key, owner);
  }
  return owners;
}

/// The game files whose functions move (engine/runtime files stay put).
export const GAME_FILES = new Set([
  'src/game/bases.rs', 'src/game/enemies.rs', 'src/game/bosses.rs', 'src/game/stage.rs',
  'src/game/worldmap.rs', 'src/game/player.rs', 'src/game/profile.rs', 'src/game/actor.rs',
  'src/game/scene.rs', 'src/game/path.rs', 'src/game/interaction.rs', 'src/game/yoshi.rs',
  'src/game/boot_scene.rs', 'src/game/task.rs', 'src/ui/hud.rs',
]);

/// `sFStateID_c<daYoshi_c>` -> `daYoshi_c`; `dWmLib::Foo_t` -> `dWmLib`.
export function baseClass(owner) {
  let o = owner.trim();
  const t = o.match(/^s[A-Za-z]*State[A-Za-z]*_c<([^>]+)>$/);
  if (t) o = t[1];
  return o.split('::')[0];
}

const snake = (s) => s
  .replace(/_c$|_t$|_s$/, '')
  .replace(/^(daEn|dEn|daWm|dWm|da|d|m|f|c)(?=[A-Z0-9])/, '')
  .replace(/([a-z0-9])([A-Z])/g, '$1_$2')
  .replace(/([A-Z]+)([A-Z][a-z])/g, '$1_$2')
  .replace(/[^A-Za-z0-9]+/g, '_')
  .replace(/^_|_$/g, '')
  .toLowerCase() || 'misc';

// Internal (Japanese) names whose English character is certain.
const ENGLISH = [
  [/^(daEn)?Kuribo(Base)?$/, (m) => 'goomba' + (m[2] ? '_base' : '')],
  [/^daEnPataKuribo$/, () => 'paragoomba'],
  [/^daEnBeansKuribo$/, () => 'mini_goomba'],
  [/^daEnMiddleKuribo$/, () => 'goomba_middle'],
  [/^daEnLkuriboBase$/, () => 'goomba_large_base'],
  [/^dBeansKuriboMng$/, () => 'mini_goomba_manager'],
  [/^daEnNoko$/, () => 'koopa_troopa'],
  [/^daEnPata$/, () => 'koopa_paratroopa'],
  [/^daEnNetNoko(LR|UD)?$/, (m) => 'climbing_koopa' + (m[1] ? '_' + m[1].toLowerCase() : '')],
  [/^daEnGakeNoko$/, () => 'cliff_koopa'],
  [/^daEnTogezo(Base)?$/, (m) => 'spiny' + (m[1] ? '_base' : '')],
  [/^daEnSakasaTogezo$/, () => 'ceiling_spiny'],
  [/^daEnJugem$/, () => 'lakitu'],
  [/^daEnJugemBody$/, () => 'lakitu_body'],
  [/^daEnWakiJugem$/, () => 'lakitu_spawner'],
  [/^daEnCoinJugem$/, () => 'lakitu_coin'],
  [/^daEnTeresa$/, () => 'boo'],
  [/^daEnDosun$/, () => 'thwomp'],
  [/^daEnKiller$/, () => 'bullet_bill'],
  [/^daEnKingKiller$/, () => 'banzai_bill'],
  [/^daWakiKiller$/, () => 'bullet_bill_spawner'],
  [/^daEnKanon$/, () => 'bill_blaster'],
  [/^daEnKanonHead$/, () => 'bill_blaster_head'],
  [/^daEnGesso$/, () => 'blooper'],
  [/^daEnGessoChild$/, () => 'blooper_baby'],
  [/^daEnBaramakiGesso$/, () => 'blooper_nanny'],
  [/^daEnPuku$/, () => 'cheep_cheep'],
  [/^daEnJumpPuku$/, () => 'cheep_cheep_jumping'],
  [/^daEnTobiPuku$/, () => 'cheep_cheep_flying'],
  [/^daEnPukuPukuParent$/, () => 'cheep_cheep_school'],
  [/^daWakiPukuPuku$/, () => 'cheep_cheep_spawner'],
  [/^daWakiTobiPuku$/, () => 'cheep_cheep_flying_spawner'],
  [/^daTeamPukuPuku$/, () => 'cheep_cheep_team'],
  [/^daEnHanachan$/, () => 'wiggler'],
  [/^daEnBigHanachan$/, () => 'wiggler_big'],
  [/^daEnBomhei$/, () => 'bob_omb'],
  [/^daEnParaBomhei$/, () => 'para_bomb'],
  [/^daWakiParabom$/, () => 'para_bomb_spawner'],
  [/^daEnMet$/, () => 'buzzy_beetle'],
  [/^daEnBigMet$/, () => 'buzzy_beetle_big'],
  [/^daEnPataMet$/, () => 'para_beetle'],
  [/^daEnTogeMet$/, () => 'spike_top'],
  [/^daEnWanWan$/, () => 'chain_chomp'],
  [/^daEnWanPile$/, () => 'chain_chomp_stake'],
  [/^dWanKusari(Piece)?$/, (m) => 'chain_chomp_chain' + (m[1] ? '_piece' : '')],
  [/^daEnSanbo(El)?$/, (m) => 'pokey' + (m[1] ? '_el' : '')],
  [/^daEnBasa$/, () => 'swoop'],
  [/^daEnCrow$/, () => 'crowber'],
  [/^daEnGabon$/, () => 'spike'],
  [/^daGabonRock$/, () => 'spike_ball'],
  [/^daEnBrosBase$/, () => 'bro_base'],
  [/^daEnHammerBros$/, () => 'hammer_bro'],
  [/^daEnIceBros$/, () => 'ice_bro'],
  [/^daEnHimanBros$/, () => 'sledge_bro'],
  [/^daEnLiftHammerBros$/, () => 'hammer_bro_lift'],
  [/^daEnChoropu$/, () => 'monty_mole'],
  [/^daEnManholeChoropu$/, () => 'monty_mole_manhole'],
  [/^daEnIbaramushi$/, () => 'bramball'],
  [/^daEnUnizoo$/, () => 'urchin'],
  [/^daEnFireBar$/, () => 'fire_bar'],
  [/^daEnFireSnake$/, () => 'fire_snake'],
  [/^daEnBubble$/, () => 'podoboo'],
  [/^daEnBirikyu$/, () => 'amp'],
  [/^daEnLineBirikyu$/, () => 'amp_line'],
  [/^daEnSnakeBlock$/, () => 'snake_block'],
  [/^daEnMechaKoopa$/, () => 'mechakoopa'],
  [/^daEnSlipPenguin2$/, () => 'cooligan'],
  [/^daEnIcicle$/, () => 'icicle'],
  [/^daEnBigIcicle$/, () => 'icicle_big'],
  [/^daEnAkoya$/, () => 'clampy'],
  [/^daEnKanibo$/, () => 'huckit_crab'],
  [/^daEnJellyFish$/, () => 'jellybeam'],
  [/^daEnPakkun$/, () => 'piranha_plant'],
  [/^daEnBlackPakkun$/, () => 'muncher'],
  [/^daEnWalkPakkun$/, () => 'stalking_piranha_plant'],
  [/^daEnWaterPakkun$/, () => 'piranha_plant_water'],
  [/^daEnJimenPakkunBase$/, () => 'piranha_plant_ground_base'],
  [/^daEnJimenFPakkun$/, () => 'fire_piranha_plant_ground'],
  [/^daEnDpakkun(Base)?$/, (m) => 'piranha_plant_pipe' + (m[1] ? '_base' : '')],
  [/^daEnDfpakkun$/, () => 'fire_piranha_plant_pipe'],
  [/^daEnShell$/, () => 'shell'],
  [/^daEnBlockMain$/, () => 'block_base'],
  [/^daEnObjCoinBlock$/, () => 'coin_block'],
  [/^daEnBlueCoin$/, () => 'coin_blue'],
  [/^daEnRedcoin$/, () => 'coin_red'],
  [/^daEnRedRing$/, () => 'red_ring'],
  [/^daEnGreenCoin$/, () => 'coin_green'],
  [/^daEnStarCoin$/, () => 'star_coin'],
  [/^daEnCoin$/, () => 'coin'],
  [/^daEnItem$/, () => 'item'],
  [/^daEnJumpdai$/, () => 'springboard'],
  [/^daEnDoor$/, () => 'door'],
  [/^daPowBlock$/, () => 'pow_block'],
  [/^daEnHatenaBalloon$/, () => 'question_balloon'],
  [/^daAcPy$|^dAcPy$/, () => 'player'],
  [/^daPlBase$/, () => 'player_base'],
  [/^daYoshi$/, () => 'yoshi'],
  [/^daYoshiEgg$/, () => 'yoshi_egg'],
  [/^dYoshiMdl$/, () => 'yoshi_model'],
  [/^dPlayerMdl$/, () => 'player_model'],
  [/^dMarioMdl$/, () => 'mario_model'],
  [/^dKinopioMdl$/, () => 'toad_model'],
  [/^daEnBossKoopa$/, () => 'bowser'],
  [/^daEnBossKoopaJr([ABC])$/, (m) => 'bowser_jr_' + m[1].toLowerCase()],
  [/^dEnBossKoopaJrBase$/, () => 'bowser_jr_base'],
  [/^daEnBossKameck$/, () => 'kamek'],
  [/^daEnBoss(Castle)?(Iggy|Larry|Lemmy|Ludwig|Morton|Roy|Wendy)$/, (m) => m[2].toLowerCase() + (m[1] ? '_castle' : '_tower')],
  [/^dEnTorideKokoopa$/, () => 'koopaling_tower_base'],
  [/^dEnJrClownBase$/, () => 'junior_clown_car_base'],
  [/^daJrClown([ABC])$/, (m) => 'junior_clown_car_' + m[1].toLowerCase()],
  [/^dGameDisplay$/, () => 'game_display'],
];

function english(cls) {
  const bare = cls.replace(/_c$/, '');
  for (const [re, f] of ENGLISH) {
    const m = bare.match(re);
    if (m) return f(m);
  }
  return snake(cls);
}

// [folder, test] in order; the first match wins.
const FOLDERS = [
  ['actors/base', /^(fBase|dBase|dBaseActor|dActor|dActorState|dActorMultiState|dStageActor|dEn|dActorMng|dActorCreateMng|dActorGroupIdMng|sState|sFState|sPhase)(_c)?$|^sState|^sFState/],
  ['bosses', /^(daEnBoss|dEnBoss|daBoss|dEnTorideKokoopa|dEnJrClown|daJrClown|daKoopa|daKokoopa|daKameck|daCastleKokoopa|daCastleBoss|daKoopaJr|daKoopaShip|daPeachFor|daBombJr|daLarry|daLemmy|daLudwig|daMorton|daRoy|daWendy|daIggy|daObj(Iggy|Larry|Ludwig|Morton|Roy|Wendy|Kameck)|daCastleLemmy|daJrFire|daFloorJr|daNeedleForKoopaJr|daTopBGForCastleLudwig|dIggyWan|daEnMortonBigPile|daKoopaFire)/],
  ['player', /^(dAcPy|daPlBase|daPy|dPy|dPlayer|dMarioMdl|dKinopioMdl|daPlyIce|daFireBall_Player|daIceBall|da2DPlayer|dPropelParts)/],
  ['player/yoshi', /^(daYoshi|dYoshi)/],
  ['objects/blocks', /^(daEnBlock|daEnObj.*Block|daEnRotBlock|daEnPataBlock|daEnWhiteBlock|daEnBigBlock|daEnWoodBox|daPowBlock|daPropBlock|daLightBlock|daReverseBlock|daSlideBlock|daRotBlock|daObjClearBlock|dBlockMng|dObjBlockMng|daBlockTaru|daBgmInterlocking|daNextGotoBlock|daLineKinokoBlock|daEnHatenaBalloon)/],
  ['objects/coins', /^(daEnCoin|daEnGreenCoin|daEnBlueCoin|daEnRedcoin|daEnRedRing|daEnStarCoin|daEnEatCoin|daNiceCoin|dTenCoinMng|dCollectionCoin|dCaptureCoin)/],
  ['objects/items', /^(daEnItem|daEnFruit|daItemKey|dStockItem|daEnJumpdai)/],
  ['objects/lifts', /^(daLift|daEnLift|dLift|daKinokoLift|dKinokoliftDr|daRemoLineLift|daLineSpinLift|daLineTrain|daWaterLift|daEnRailPoly|daRemocon|dRemoLineLiftFuki|daElasticKinoko|daIceAshiba|daIceLump|daNut)/],
  ['objects/pipes', /^(daObjPipe|daMovePipe|daZoomPipe|daCannonPipe|daDokan|daRotDokan|daFloorDokan|daFloorHoleDokan|daFlyDokan|daLiftDokan|daSinkDokan|daRotDokanCannon|daWarpCannon)/],
  ['enemies/common', /^(dBeansKuriboMng|dEnCombo|dEnFumi|dEnemyCarry|dEnemyMng|daEnCarry|FumiCcInfo|MugenComboFumiCheck|NonUniqueFumiCheck|daEnemyIce|dIceMng|dIceInfo|dIceEfMaker|SndObjctEmy|daEnPairObj)/],
  ['enemies', /^(daEn|daWaki|daBrosIceball|daHammer|daMegaHammer|daBoomerang|daKeronpaFire|daManta|daMantaMgr|daGabonRock|daKazan|daFallFire|daFireBlitz|daSpana|daBullet|dHana|dWanKusari)/],
  ['world_map', /^(dWm|daWm|dScWMap|dCourseSelect|dWorldSelect|dCsSeqMng|dMultiCourseSelect)/],
  ['scenes', /^(dSc|dScene|dScnGroup|dProcShare|dShareBgTex|dScEffect)/],
  ['hud', /^(dGameDisplay|dCourseClear|dCourseTimeUp|dTimeUp|dGameOver|dStageTimer|dSmallScore|dScoreMng|dfukidashi|dMessage_c|dGoalManager|dOtasukeInfo|dOtehonClear|dDemoMessage|dCharacterChangeIndicator|dStaffCreditScore)/],
  ['menus', /^(dFileSelect|dModeSelect|dSelectPlayer|dYesNoWindow|Pausewindow|PauseManager|dInfoWindow|dMessageWindow|dLetterWindow|dNumberOfPeopleChange|dCharacterChange|dContinue|dDateFile|dPointResult|dEasyPairing|dControllerInformation|dWarning|dSelectCursor|dMiniGame|dModelPlay|dLogoScreen|dTheEnd|dEventOpeningTitle|dSequenceBG|dCopyRight|daCopyRight|dPreGame|dNext)/],
  ['stage', /^(dBg|dBc|dCc|dRc|dRail|dRide|dQuake|dAttention|daFarBG|dMask|dDarkMask|dDarkSettingMask|dCaveMask|dCircleLightMask|dHandLightMask|dSwingLightMask|texMask|dWater|daWater|dCamData|dSwitchFlag|dFlagCtrl|dPSwManager|dPanelObj|dPoleRope|dPosShake|dRotShake|dPosGoAndCome|dLineMng|cLineMg|dRailScn|bgTex|daBGpolygon|dCyuukan|daChukanPoint|dBalloonMng|dDrawShadow|dMakeShadowTex|dLight|dWipe|dFader|daAutoScrool|daMask|dEf|dEff|dKADr|dRandom|dQuake|daLight|daTorchiLight|dLiftAllhitDraw2|dKinokoKasa|daIntermittent|daYoganIntermittent|daKawanagare|daGearGyration|daShip|daRot|daSpinChildBase|daObjSpinChildBase|daObjCenter2|daStrongBox|daFlagObj|daCastleBossDoor|daRemoDoor|daRemoSlideDoor|daManhole|daBeltNeedle|daBlockWindTag|daTarzanIvy|daWire|daFreezer|daIce|daNiceBoat|dBoatLog|daBattle|daBigHanaMgr|daEndingMain|daPeachCastle|daFooBall|daJrFire|BigPileMng|dRemoconMng|dMultiMng|dBgActorManager|dEnBoss)/],
  ['objects', /^(da|dPc|dAcCursor|dMdActor)/],
  ['game_data', /^(dMj2d|dSaveMng|dCdFile|dCd|dCsvData|dInfo|dStartInfo|dNandThread|dCenterSaveMng|dResMng|dRes|DbMapFile|dGameKey|dGameKeyCore|dReplayPlay|dPad|dRemocon)/],
  ['audio', /^(dAudio|Snd|NMSnd|NMNonPos|dPlayerOrchestra)/],
  ['framework', /./],
];

function folderOf(cls) {
  for (const [folder, re] of FOLDERS) if (re.test(cls)) return folder;
  return 'framework';
}

export function destOf(owner) {
  const cls = baseClass(owner);
  if (!cls || /[<>*@ ]/.test(cls)) return null;
  const folder = folderOf(cls);
  let file = english(cls);
  if (folder === 'actors/base') {
    const base = { fBase_c: 'f_base', dBase_c: 'd_base', dBaseActor_c: 'base_actor', dActor_c: 'actor', dActorState_c: 'actor_state', dActorMultiState_c: 'actor_multi_state', dStageActor_c: 'stage_actor', dEn_c: 'enemy_base', dActorMng_c: 'actor_manager', dActorCreateMng_c: 'actor_create_manager', dActorGroupIdMng_c: 'actor_group_id_manager' }[cls];
    file = base || 'state';
  }
  if (file === 'mod' || file === 'lib' || file === 'self' || file === 'super' || file === 'crate') file += '_';
  if (/^[0-9]/.test(file)) file = 'n' + file;
  return `${folder}/${file}`;
}

if (import.meta.url === `file:///${process.argv[1].replace(/\\/g, '/')}` || process.argv[1].endsWith('layout-map.mjs')) {
  const rows = fs.readFileSync(path.join(ROOT, 'docs', 'rust-plan', 'phase1-name-table.tsv'), 'utf8')
    .replace(/\r\n/g, '\n').trim().split('\n').slice(1).map((l) => l.split('\t'));
  const rel = relOwners();
  // The classes already mapped keep their path.
  const kept = new Map();
  let eol = '\n';
  if (fs.existsSync(OUT)) {
    const t = fs.readFileSync(OUT, 'utf8');
    if (t.includes('\r\n')) eol = '\r\n';
    for (const l of t.replace(/\r\n/g, '\n').trim().split('\n').slice(1)) {
      const [c, d] = l.split('\t');
      if (c && d) kept.set(c, d);
    }
  }
  const seen = new Map();
  for (const r of rows) {
    const [, module, address, , rustFile, , , , named] = r;
    const owner = named || rel.get(`${module}\0${addrKey(address)}`);
    if (!GAME_FILES.has(rustFile) || !owner) continue;
    const cls = baseClass(owner);
    if (kept.has(cls)) continue;
    const dest = destOf(owner);
    if (!dest) continue;
    seen.set(cls, dest);
  }
  // Two different classes on one file (not just `dMask` and `dMask_c`): each
  // new one keeps its whole internal name instead (a kept class's file stays).
  const bare = (c) => c.replace(/_c$/, '');
  const taken = new Map();
  for (const [c, d] of kept) taken.set(d, [...(taken.get(d) || []), c]);
  const byDest = new Map();
  for (const [c, d] of seen) byDest.set(d, [...(byDest.get(d) || []), c]);
  for (const [d, cs] of byDest) {
    if (d === 'actors/base/state' || new Set([...(taken.get(d) || []), ...cs].map(bare)).size === 1) continue;
    for (const c of cs) seen.set(c, d.replace(/[^/]+$/, '') + bare(c).replace(/([a-z0-9])([A-Z])/g, '$1_$2').toLowerCase());
  }
  for (const [c, d] of seen) {
    const clash = [...(taken.get(d) || []), ...[...seen].filter(([c2, d2]) => d2 === d && c2 !== c).map(([c2]) => c2)]
      .filter((c2) => bare(c2) !== bare(c));
    if (d !== 'actors/base/state' && clash.length) throw new Error(`${c} and ${clash.join(', ')} would share ${d}: add a rule for it`);
  }
  const all = new Map([...kept, ...seen]);
  const lines = [...all].sort((a, b) => a[1].localeCompare(b[1]) || a[0].localeCompare(b[0])).map(([c, d]) => `${c}\t${d}`);
  fs.writeFileSync(OUT, ['class\tmodule', ...lines].join(eol) + eol);
  const oldFiles = new Set(kept.values());
  console.log(`${lines.length} classes -> ${new Set(all.values()).size} files (new: ${seen.size} classes, ${new Set([...seen.values()].filter((d) => !oldFiles.has(d))).size} files)`);
}
