import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const sweep = fileURLToPath(new URL('../rust-sweep.ps1', import.meta.url));
const comparator = fileURLToPath(new URL('../compare-engine-sweep.ps1', import.meta.url));
const shell = process.platform === 'win32' ? 'powershell.exe' : 'pwsh';

const stub = String.raw`
use std::{env, fs, path::Path, process};

fn stream_binding_input(manifest: &Path) {
    let text = fs::read_to_string(manifest).unwrap();
    let line = text.lines().next().unwrap();
    let snapshot = manifest.parent().unwrap().join(line.strip_prefix("brstm = '").unwrap().trim_end_matches('\''));
    let bytes = fs::read(snapshot).unwrap();
    let variant = if bytes == b"modified snapshot" {
        "SNAPSHOT"
    } else if text.ends_with("# changed\n") {
        "MANIFEST"
    } else {
        assert_eq!(bytes, b"authored BRSTM bytes");
        "ORIGINAL"
    };
    let digest = env::var(format!("SWEEP_FIXTURE_E1_{variant}")).unwrap();
    println!("E1 stream binding input v1: sha256={digest} calls=2 bytes=64");
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let flag = |name: &str| args.windows(2).rev().find(|pair| pair[0] == name).map(|pair| pair[1].as_str());
    if let Some(manifest) = flag("--inspect-e1-stream-binding") {
        stream_binding_input(Path::new(manifest));
        return;
    }
    let game = Path::new(flag("--game").unwrap());
    let behavior = env::var("SWEEP_FIXTURE_BEHAVIOR").unwrap_or_default();
    assert!(game.is_dir());
    assert!(Path::new(flag("--press-file").unwrap()).is_file());
    if let Some(save) = flag("--save-state") {
        assert!(flag("--sdk-hooks").is_none());
        assert!(!args.iter().any(|arg| arg == "--native-ax-pcm16"));
        assert!(!args.iter().any(|arg| arg == "--native-ax-adpcm"));
        assert!(!args.iter().any(|arg| arg == "--native-ax-pcm8"));
        assert!(!args.iter().any(|arg| arg == "--native-ax-cubic-src"));
        assert!(flag("--ax-remote-dsp-coefficients").is_none());
        let dirty_nand = Path::new("saves/rejected-bootstrap-fixture");
        assert!(!dirty_nand.exists(), "bootstrap reused the NAND from a rejected attempt");
        let map_save = Path::new("saves/nand/title/00010000/534d4e45/data/slots/map.dat");
        if behavior == "title-save-bootstrap" {
            fs::create_dir_all(map_save.parent().unwrap()).unwrap();
            fs::write(map_save, b"saved by bootstrap").unwrap();
        }
        fs::write(save.split_once(':').unwrap().1, b"map fixture").unwrap();
        let stop_on_save = args.iter().any(|arg| arg == "--stop-on-save-state");
        if behavior == "title-save-bootstrap" && !stop_on_save {
            fs::write(map_save, b"changed during the terminal field").unwrap();
        }
        if behavior == "changed-disc-during-bootstrap" {
            fs::write(dirty_nand, b"changed NAND").unwrap();
            fs::write(game.join("files/proof-fixture.bin"), b"modified").unwrap();
        }
        println!("map state fixture");
        return;
    }
    if let Some(map) = flag("--load-state") {
        assert_eq!(fs::read(map).unwrap(), b"map fixture");
    }
    if let Some(manifest) = flag("--e1-stream-binding") {
        assert!(flag("--load-state").is_some());
        let manifest = Path::new(manifest);
        let snapshot = manifest.parent().unwrap().join("snapshot with space.brstm");
        if behavior == "binding-changed-on-load" {
            fs::write(&snapshot, b"modified snapshot").unwrap();
        }
        stream_binding_input(manifest);
        if behavior == "binding-changed-on-load" {
            fs::write(&snapshot, b"authored BRSTM bytes").unwrap();
        }
        match behavior.as_str() {
            "binding-declined" => {
                println!("E1 stream binding: declined (seed mismatch)");
                println!("E1 stream binding: calls=0 bytes=0");
            }
            "binding-partial" => println!("E1 stream binding: calls=1 bytes=32"),
            _ => println!("E1 stream binding: calls=2 bytes=64"),
        }
    }
    let mode = env::var("NSMBW_RUST_BODIES").unwrap_or_default();
    let memcpy = env::var("NSMBW_RUST_MEMCPY").unwrap_or_default();
    assert_eq!(memcpy, if mode == "off" { "0" } else { "1" });
    let case = flag("--course").unwrap_or("scene");
    if behavior == "changed-disc-during-capture" {
        fs::write(game.join("files/proof-fixture.bin"), b"modified").unwrap();
    }
    if let Some(update) = behavior.strip_prefix("title-save-") {
        let save = Path::new("saves/nand/title/00010000/534d4e45/data");
        match update {
            "matching" | "divergent" => {
                let slots = save.join("slots");
                fs::create_dir_all(&slots).unwrap();
                fs::write(slots.join("slot-1.dat"), update.as_bytes()).unwrap();
            }
            "directory-only" => fs::create_dir_all(save.join("unused")).unwrap(),
            "inject-receipt" => println!("replay title save v1: initial={} final={}", "a".repeat(64), "b".repeat(64)),
            "bootstrap" | "replay-map" => {
                let checkpoint_save = save.join("slots/map.dat");
                assert_eq!(fs::read(&checkpoint_save).unwrap(), b"saved by bootstrap");
                fs::write(checkpoint_save, b"saved by replay").unwrap();
            }
            _ => unreachable!(),
        }
    }
    println!("fixture {case} mode={mode}");
    if let Some(hooks) = flag("--sdk-hooks") {
        assert!(Path::new(hooks).is_absolute());
        assert_eq!(fs::read_to_string(hooks).unwrap(), "0x80001234 memset\n");
        if behavior == "changed-sdk-map" {
            fs::write(hooks, "0x80001234 strlen\n").unwrap();
        }
        println!("SDK hook map fixture");
    }
    if args.iter().any(|arg| arg == "--native-ax-pcm16") {
        println!("native AX PCM16: blocks=2");
    }
    if args.iter().any(|arg| arg == "--native-ax-adpcm") {
        println!("native AX ADPCM: blocks=3");
    }
    if args.iter().any(|arg| arg == "--native-ax-pcm8") {
        println!("native AX PCM8: blocks=4");
    }
    if args.iter().any(|arg| arg == "--native-ax-cubic-src") {
        println!("native AX cubic SRC: blocks=5");
    }
    if let Some(coeffs) = flag("--ax-remote-dsp-coefficients") {
        assert!(Path::new(coeffs).is_absolute());
        assert_eq!(fs::read(coeffs).unwrap(), vec![0x35; 4096]);
        println!("native AX remote SRC: blocks=6");
    }
    if let Some(coeffs) = flag("--ax-main-dsp-coefficients") {
        assert!(Path::new(coeffs).is_absolute());
        assert_eq!(fs::read(coeffs).unwrap(), vec![0x72; 4096]);
        println!("native AX polyphase SRC: blocks=7");
    }
    println!("native bodies: fixture");
    let Some(path) = flag("--wav") else { return };
    assert_eq!(flag("--hash-every"), Some("17"));
    let rendered = args.iter().any(|arg| arg == "--hash-efb");
    assert_ne!(rendered, args.iter().any(|arg| arg == "--hash-gx"));
    if behavior == "exit" { process::exit(3); }
    println!("hash at field 17: 1234567890abcdef");
    if rendered {
        assert!(matches!(flag("--renderer"), Some("vulkan" | "vk")));
        if behavior != "no-renderer" {
            println!("efb renderer: Vulkan (Fixture) at 1x");
        }
        let digest = if behavior == "changed-efb" { "23456789abcdef01" } else { "0123456789abcdef" };
        println!("efb hash after field 17: {digest}");
        let copy = if behavior == "changed-xfb" { "fedcba9876543210" } else { "0123456789abcdef" };
        println!("xfb hash after field 17: {copy}");
    } else if behavior != "no-gx" {
        println!("gx hash at field 17: 0123456789abcdef");
    }
    if behavior == "missing" { return; }
    let pcm: &[u8] = match behavior.as_str() {
        "empty" => &[],
        "changed-pcm" => &[1, 0, 3, 0],
        _ => &[1, 0, 2, 0],
    };
    let size = if behavior == "unfinished" { 0 } else { pcm.len() as u32 };
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(32000u32.to_le_bytes());
    wav.extend(128000u32.to_le_bytes());
    wav.extend(4u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(size.to_le_bytes());
    wav.extend(pcm);
    fs::write(path, wav).unwrap();
    if behavior == "publish-conflict" {
        let out = Path::new(path).parent().unwrap().parent().unwrap();
        fs::write(out.join("parity/01-02.log"), b"existing log").unwrap();
    }
}
`;

test('sweep captures course and scene parity and rejects incomplete cases', t => {
  const root = mkdtempSync(join(tmpdir(), 'sweep capture fixture '));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const game = join(root, 'game files');
  const seed = join(root, 'seed files');
  const exe = join(root, 'fixture port.exe');
  const fixture = join(root, 'fixture.rs');
  mkdirSync(join(game, 'files', 'Stage'), { recursive: true });
  mkdirSync(seed);
  writeFileSync(join(game, 'files', 'Stage', '01-02.arc'), '');
  writeFileSync(join(seed, 'save.dat'), '');
  writeFileSync(fixture, stub);
  const compile = spawnSync('rustc', ['--edition', '2021', fixture, '-o', exe], { encoding: 'utf8' });
  assert.ifError(compile.error);
  assert.equal(compile.status, 0, compile.stderr);

  function runScript(script, args, behavior = '') {
    const result = spawnSync(shell, [
      '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', script, ...args,
    ], { encoding: 'utf8', env: { ...process.env, SWEEP_FIXTURE_BEHAVIOR: behavior } });
    assert.ifError(result.error);
    return { status: result.status, output: result.stdout + result.stderr };
  }

  function run(out, args = [], behavior = '') {
    return runScript(sweep, ['-Game', game, '-Seed', seed, '-Exe', exe, '-Out', out, ...args], behavior);
  }

  function compare(baseline, candidate, args = []) {
    return runScript(comparator, ['-Baseline', join(baseline, 'parity'), '-Candidate', join(candidate, 'parity'), ...args]);
  }

  const out = join(root, 'course sweep');
  const ordinary = run(out, ['-Only', '01-02']);
  assert.equal(ordinary.status, 0, ordinary.output);
  assert.match(readFileSync(join(out, '01-02.log'), 'utf8'), /fixture 01-02 mode=1/);
  assert.equal(existsSync(join(out, 'parity')), false);
  const unknownCourseOut = join(root, 'course sweep with an unknown case');
  const unknownCourse = run(unknownCourseOut, ['-Only', '01-02,09-99']);
  assert.notEqual(unknownCourse.status, 0, unknownCourse.output);
  assert.match(unknownCourse.output, /Unknown sweep courses.*09-99/i);
  assert.equal(existsSync(join(unknownCourseOut, '01-02.log')), false);
  const wrongMode = run(out, ['-NativeAxPcm16']);
  assert.equal(wrongMode.status, 1, wrongMode.output);
  assert.match(wrongMode.output, /Expected one native AX PCM16 block count/);
  const nativeOut = join(root, 'native AX course sweep');
  const nativeRun = run(nativeOut, ['-NativeAxPcm16']);
  assert.equal(nativeRun.status, 0, nativeRun.output);
  assert.match(readFileSync(join(nativeOut, '01-02.log'), 'utf8'), /native AX PCM16: blocks=2/);

  const capture = ['-CaptureParity', '-HashEvery', '17', '-Mode', 'off'];
  const saveMap = join(root, 'title save map.state');
  writeFileSync(saveMap, 'map fixture');
  const saveArgs = [...capture, '-Only', '01-02', '-MapState', saveMap];
  const oldSaveReference = join(root, 'title save without a receipt');
  const oldSaveCandidate = join(root, 'different title save without a receipt');
  for (const [outDir, behavior] of [
    [oldSaveReference, 'title-save-matching'], [oldSaveCandidate, 'title-save-divergent'],
  ]) {
    const result = run(outDir, saveArgs, behavior);
    assert.equal(result.status, 0, result.output);
  }
  assert.equal(compare(oldSaveReference, oldSaveCandidate, ['-RequireSameInputs']).status, 0);

  const nestedSaveSeed = join(seed, 'slots', 'starting.dat');
  mkdirSync(join(seed, 'slots'));
  writeFileSync(nestedSaveSeed, 'starting data');
  const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
  const seededFiles = [`save.dat\n${sha256('')}`, `slots/starting.dat\n${sha256('starting data')}`];
  const seededSaveDigest = sha256(JSON.stringify(seededFiles));
  const matchingSaveDigest = sha256(JSON.stringify([
    seededFiles[0], `slots/slot-1.dat\n${sha256('matching')}`, seededFiles[1],
  ]));
  const captureSaves = [...saveArgs, '-CaptureTitleSaveParity'];
  const saveFolders = Object.fromEntries(
    ['reference', 'matching', 'divergent', 'directory-only', 'unchanged', 'inject-receipt']
      .map(name => [name, join(root, 'title save ' + name)]),
  );
  for (const [name, behavior] of [
    ['reference', 'title-save-matching'],
    ['matching', 'title-save-matching'],
    ['divergent', 'title-save-divergent'],
    ['directory-only', 'title-save-directory-only'],
    ['unchanged', ''],
  ]) {
    const result = run(saveFolders[name], captureSaves, behavior);
    assert.equal(result.status, 0, result.output);
    assert.match(readFileSync(join(saveFolders[name], 'parity', '01-02.log'), 'utf8'),
      /^replay title save v1: initial=[0-9a-f]{64} final=[0-9a-f]{64}$/m);
    assert.ok(readdirSync(saveFolders[name]).every(entry => !entry.startsWith('run-')));
  }
  const saveStrict = ['-RequireTitleSaveParity'];
  const sameSave = compare(saveFolders.reference, saveFolders.matching, saveStrict);
  assert.equal(sameSave.status, 0, sameSave.output);
  assert.match(sameSave.output, /title save files changed and matched in 1\/1 cases/i);
  for (const [reference, candidate, error] of [
    [saveFolders.reference, saveFolders.divergent, /persisted title save files differ/i],
    [saveFolders.unchanged, saveFolders['directory-only'], /no matched case changed title save files/i],
    [oldSaveReference, oldSaveCandidate, /missing title save receipt/i],
  ]) {
    const result = compare(reference, candidate, saveStrict);
    assert.notEqual(result.status, 0, result.output);
    assert.match(result.output, error);
  }
  const forgedSave = run(saveFolders['inject-receipt'], captureSaves, 'title-save-inject-receipt');
  assert.notEqual(forgedSave.status, 0, forgedSave.output);
  assert.match(forgedSave.output, /port output already contains replay proof markers/i);
  assert.equal(existsSync(join(saveFolders['inject-receipt'], 'parity', '01-02.log')), false);
  const saveResumeLog = join(saveFolders.matching, 'parity', '01-02.log');
  const sameSaveLog = readFileSync(saveResumeLog, 'utf8');
  assert.ok(sameSaveLog.includes(`replay title save v1: initial=${seededSaveDigest} final=${matchingSaveDigest}`));
  const wrongInitial = sameSaveLog.replace(`initial=${seededSaveDigest}`, `initial=${'0'.repeat(64)}`);
  writeFileSync(saveResumeLog, wrongInitial);
  const wrongSave = compare(saveFolders.reference, saveFolders.matching, saveStrict);
  assert.notEqual(wrongSave.status, 0, wrongSave.output);
  assert.match(wrongSave.output, /initial title save files differ/i);
  writeFileSync(saveResumeLog, sameSaveLog);
  const saveResume = run(saveFolders.matching, captureSaves, 'exit');
  assert.equal(saveResume.status, 0, saveResume.output);
  assert.equal(readFileSync(saveResumeLog, 'utf8'), sameSaveLog);
  writeFileSync(nestedSaveSeed, 'different starting data');
  const staleSave = run(saveFolders.matching, captureSaves, 'exit');
  assert.notEqual(staleSave.status, 0, staleSave.output);
  assert.match(staleSave.output, /different replay inputs or setup/i);
  writeFileSync(nestedSaveSeed, 'starting data');
  writeFileSync(saveResumeLog, sameSaveLog.replace(/^replay title save v1: .*\r?\n?/m, ''));
  const incompleteSave = run(saveFolders.matching, captureSaves);
  assert.notEqual(incompleteSave.status, 0, incompleteSave.output);
  assert.match(incompleteSave.output, /missing title save receipt/i);
  rmSync(join(seed, 'slots'), { recursive: true });

  const mapSaveReference = join(root, 'map with title save');
  const mapSaveCandidate = join(root, 'replay map with title save');
  const mapSaveArgs = [...capture, '-Only', '01-02', '-CaptureTitleSaveParity'];
  const bootstrappedSave = run(mapSaveReference, mapSaveArgs, 'title-save-bootstrap');
  assert.equal(bootstrappedSave.status, 0, bootstrappedSave.output);
  const bundledMap = join(mapSaveReference, 'parity-map.state');
  const sharedMapSave = run(mapSaveCandidate, [...mapSaveArgs, '-MapState', bundledMap], 'title-save-replay-map');
  assert.equal(sharedMapSave.status, 0, sharedMapSave.output);
  const sameMapSave = compare(mapSaveReference, mapSaveCandidate, saveStrict);
  assert.equal(sameMapSave.status, 0, sameMapSave.output);
  const mapSaveResume = run(mapSaveReference, mapSaveArgs, 'exit');
  assert.equal(mapSaveResume.status, 0, mapSaveResume.output);
  writeFileSync(join(bundledMap + '.title-save', 'slots', 'map.dat'), 'changed after capture');
  const staleMapSave = run(mapSaveCandidate, [...mapSaveArgs, '-MapState', bundledMap], 'exit');
  assert.notEqual(staleMapSave.status, 0, staleMapSave.output);
  assert.match(staleMapSave.output, /map checkpoint title save.+differs/i);

  const discInput = join(game, 'files', 'proof-fixture.bin');
  const changedDiscCaptureOut = join(root, 'disc changed during capture');
  writeFileSync(discInput, 'original');
  const changedDiscCapture = run(changedDiscCaptureOut, capture, 'changed-disc-during-capture');
  writeFileSync(discInput, 'original');
  const changedDiscBootstrapOut = join(root, 'disc changed during bootstrap');
  const changedDiscBootstrap = run(changedDiscBootstrapOut, capture, 'changed-disc-during-bootstrap');
  assert.deepEqual([changedDiscCapture.status, changedDiscBootstrap.status], [1, 1],
    changedDiscCapture.output + changedDiscBootstrap.output);
  assert.match(changedDiscCapture.output, /Replay inputs changed while capturing '01-02'/);
  assert.deepEqual(readdirSync(join(changedDiscCaptureOut, 'parity')), []);
  assert.match(changedDiscBootstrap.output, /Extracted disc changed while creating the map checkpoint/);
  assert.equal(existsSync(join(changedDiscBootstrapOut, 'parity-map.state')), false);
  assert.equal(existsSync(join(changedDiscBootstrapOut, 'parity-map.state.inputs')), false);
  assert.deepEqual(readdirSync(join(changedDiscBootstrapOut, 'parity')), []);
  writeFileSync(discInput, 'original');
  const retriedDiscBootstrap = run(changedDiscBootstrapOut, capture);
  rmSync(discInput);
  assert.equal(retriedDiscBootstrap.status, 0, retriedDiscBootstrap.output);
  assert.deepEqual(readdirSync(join(changedDiscBootstrapOut, 'parity')).sort(), ['01-02.log', '01-02.wav']);

  const mutableSdkHooks = join(root, 'changing SDK address map.txt');
  const changedMapOut = join(root, 'changed SDK map sweep');
  writeFileSync(mutableSdkHooks, '0x80001234 memset\n');
  const changedMap = run(changedMapOut, [...capture, '-SdkHooks', mutableSdkHooks], 'changed-sdk-map');
  assert.notEqual(changedMap.status, 0, changedMap.output);
  assert.match(changedMap.output, /SDK hook map changed while capturing '01-02'/);
  assert.deepEqual(readdirSync(join(changedMapOut, 'parity')), []);

  const sdkHooks = join(root, 'SDK # address map.txt');
  writeFileSync(sdkHooks, '0x80001234 memset\n');
  const remoteCoefficients = join(root, 'AX remote # coefficients.bin');
  writeFileSync(remoteCoefficients, Buffer.alloc(4096, 0x35));
  const mainCoefficients = join(root, 'AX main # coefficients.bin');
  writeFileSync(mainCoefficients, Buffer.alloc(4096, 0x72));
  const sdkCapture = [
    ...capture, '-SdkHooks', sdkHooks, '-NativeAxPcm16', '-NativeAxAdpcm', '-NativeAxPcm8', '-NativeAxCubicSrc',
    '-AxRemoteDspCoefficients', remoteCoefficients,
    '-AxMainDspCoefficients', mainCoefficients,
  ];
  const course = run(out, sdkCapture);
  assert.equal(course.status, 0, course.output);
  const parity = join(out, 'parity');
  assert.deepEqual(readdirSync(parity).sort(), ['01-02.log', '01-02.wav']);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /fixture 01-02 mode=off/);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /SDK hook map fixture/);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /native AX PCM16: blocks=2/);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /native AX ADPCM: blocks=3/);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /native AX PCM8: blocks=4/);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /native AX cubic SRC: blocks=5/);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /native AX remote SRC: blocks=6/);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /native AX polyphase SRC: blocks=7/);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /gx hash at field 17/);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /replay inputs v1: [a-f0-9]{64}/);
  assert.match(readFileSync(join(parity, '01-02.log'), 'utf8'), /replay setup v1: [a-f0-9]{64}/);
  assert.equal(readFileSync(join(parity, '01-02.wav')).readUInt32LE(40), 4);
  assert.match(readFileSync(join(out, 'state.log'), 'utf8'), /map state fixture/);
  const capturedLog = readFileSync(join(parity, '01-02.log'));
  const capturedWav = readFileSync(join(parity, '01-02.wav'));
  const resume = run(out, sdkCapture, 'exit');
  assert.equal(resume.status, 0, resume.output);
  assert.deepEqual(readFileSync(join(parity, '01-02.log')), capturedLog);
  assert.deepEqual(readFileSync(join(parity, '01-02.wav')), capturedWav);
  const remoteReference = join(root, 'remote SRC reference');
  const noRemoteImage = run(remoteReference, [...capture, '-MapState', join(out, 'parity-map.state')]);
  assert.equal(noRemoteImage.status, 0, noRemoteImage.output);
  const remoteCoverage = compare(remoteReference, out, [
    '-RequireSameInputs', '-RequireNativeAxRemoteSrcCoverage', '-RequireNativeAxPolyphaseSrcCoverage',
  ]);
  assert.equal(remoteCoverage.status, 0, remoteCoverage.output);
  assert.match(remoteCoverage.output, /PASS: native AX remote SRC exercised in 1\/1 cases/);
  assert.match(remoteCoverage.output, /PASS: native AX polyphase SRC exercised in 1\/1 cases/);

  const gxCandidate = join(root, 'candidate model replacement');
  const gxParity = join(gxCandidate, 'parity');
  mkdirSync(gxParity, { recursive: true });
  const gxLog = join(gxParity, '01-02.log');
  writeFileSync(join(gxParity, '01-02.wav'), capturedWav);
  const gxCount = 'native GX model: replacements=';
  const gxCoverage = ['-RequireSameInputs', '-RequireNativeGxModelCoverage'];
  const gxReferenceLog = join(parity, '01-02.log');
  const modelField = field => `native GX model at field ${field}: replacements=1`;
  const writeGxReference = lines =>
    writeFileSync(gxReferenceLog, [capturedLog.toString('utf8').trimEnd(), ...lines, ''].join('\n'));
  function checkModelCoverage(lines, status, pattern) {
    writeFileSync(gxLog, [capturedLog.toString('utf8').trimEnd(), ...lines, ''].join('\n'));
    const checked = compare(out, gxCandidate, gxCoverage);
    assert.equal(checked.status, status, checked.output);
    assert.match(checked.output, /PASS: 1\/1 cases/);
    assert.match(checked.output, pattern);
  }
  for (const [referenceReports, result] of [
    [[gxCount + '2'], /Reference GX coverage: Native GX model replacement count must be zero/],
    [[], /Reference GX coverage: Expected one native GX model replacement count/],
    [[gxCount + 'x'], /Reference GX coverage: Expected one native GX model replacement count/],
    [[gxCount + '0', gxCount + '0'], /Reference GX coverage: Expected one native GX model replacement count/],
    [[gxCount + '0', modelField(17)], /Reference GX coverage: GX model field counts exceed the run total/],
  ]) {
    writeGxReference(referenceReports);
    checkModelCoverage([gxCount + '2'], 1, result);
  }
  writeGxReference([gxCount + '0']);
  checkModelCoverage([gxCount + '2'], 0, /PASS: native GX model replacement exercised in 1\/1 cases/);
  checkModelCoverage([gxCount + '0'], 1, /No candidate case exercised native GX model replacement/);
  for (const invalid of [[], [gxCount + 'x'], [gxCount + '1', gxCount + '1']]) {
    checkModelCoverage(invalid, 1, /Expected one native GX model replacement count/);
  }
  writeFileSync(gxReferenceLog, capturedLog);

  writeFileSync(mainCoefficients, Buffer.alloc(4096, 0x73));
  const staleMainCoefficients = run(out, sdkCapture);
  assert.notEqual(staleMainCoefficients.status, 0, staleMainCoefficients.output);
  assert.match(staleMainCoefficients.output, /different replay inputs or setup/);
  writeFileSync(mainCoefficients, Buffer.alloc(4096, 0x72));
  writeFileSync(remoteCoefficients, Buffer.alloc(4096, 0x36));
  const staleCoefficients = run(out, sdkCapture);
  assert.notEqual(staleCoefficients.status, 0, staleCoefficients.output);
  assert.match(staleCoefficients.output, /different replay inputs or setup/);
  writeFileSync(remoteCoefficients, Buffer.alloc(4096, 0x35));
  const staleFrames = run(out, [...sdkCapture, '-Frames', '1111']);
  assert.notEqual(staleFrames.status, 0, staleFrames.output);
  assert.match(staleFrames.output, /different replay inputs or setup/);
  writeFileSync(sdkHooks, '0x80001234 strlen\n');
  const staleMap = run(out, sdkCapture);
  assert.notEqual(staleMap.status, 0, staleMap.output);
  assert.match(staleMap.output, /different replay inputs or setup/);
  writeFileSync(sdkHooks, '0x80001234 memset\n');
  writeFileSync(join(seed, 'save.dat'), 'other seed');
  const staleState = run(out, sdkCapture);
  assert.notEqual(staleState.status, 0, staleState.output);
  assert.match(staleState.output, /Map checkpoint inputs differ/);
  writeFileSync(join(seed, 'save.dat'), '');
  for (const [name, bytes] of [
    ['cert.bin', 'mounted Wii certificate chain'],
    ['disc-system.bin', 'raw disc system area'],
    ['partition-size.bin', Buffer.from([0, 0, 0, 0, 0, 0, 0x7c, 0])],
    ['bca.bin', Buffer.alloc(64, 0x6a)],
  ]) {
    const metadata = join(game, name);
    writeFileSync(metadata, bytes);
    const staleDisc = run(out, sdkCapture);
    assert.notEqual(staleDisc.status, 0, staleDisc.output);
    assert.match(staleDisc.output, /Map checkpoint inputs differ/);
    rmSync(metadata);
  }

  const press = join(root, 'scene # input.press');
  const scenes = join(root, 'scene list.txt');
  writeFileSync(press, '');
  const opening = 'opening fresh --frames 30 --press-file "' + press + '" --renderer vk';
  writeFileSync(scenes, opening + ' # comment');
  const sceneOut = join(root, 'scene sweep');
  const sceneArgs = ['-CaptureParity', '-HashEvery', '17', '-Mode', 'Accounted', '-Scenes', scenes];
  const scene = run(sceneOut, sceneArgs);
  assert.equal(scene.status, 0, scene.output);
  assert.deepEqual(readdirSync(join(sceneOut, 'parity')).sort(), ['opening.log', 'opening.wav']);
  assert.match(readFileSync(join(sceneOut, 'parity', 'opening.log'), 'utf8'), /fixture scene mode=accounted/);
  writeFileSync(scenes, opening + ' env:NSMBW_RUST_BODIES=off');
  const staleOverride = run(sceneOut, sceneArgs);
  assert.notEqual(staleOverride.status, 0, staleOverride.output);
  assert.match(staleOverride.output, /different replay inputs or setup/);
  writeFileSync(scenes, opening + ' # comment');

  const inlineScenes = join(root, 'inline map scenes.txt');
  writeFileSync(inlineScenes, opening + ' --sdk-hooks "' + sdkHooks + '"');
  const inlineArgs = sceneArgs.map(value => value === scenes ? inlineScenes : value);
  const inlineOut = join(root, 'inline SDK map');
  assert.equal(run(inlineOut, inlineArgs).status, 0);
  writeFileSync(sdkHooks, '0x80001234 strlen\n');
  const staleInline = run(inlineOut, inlineArgs);
  assert.notEqual(staleInline.status, 0, staleInline.output);
  assert.match(staleInline.output, /different replay inputs or setup/);
  writeFileSync(sdkHooks, '0x80001234 memset\n');

  const candidate = join(root, 'matching scene sweep');
  const matchingCapture = run(candidate, sceneArgs.map(value => value === 'Accounted' ? 'off' : value));
  assert.equal(matchingCapture.status, 0, matchingCapture.output);
  const match = compare(sceneOut, candidate, ['-RequireSameInputs']);
  assert.equal(match.status, 0, match.output);
  assert.match(match.output, /opening: PASS: PCM.*1 stereo frames/);
  assert.match(match.output, /opening: PASS: matching replay inputs/);
  assert.match(match.output, /PASS: 1\/1 cases/);

  const changed = join(root, 'changed scene sweep');
  const changedSceneArgs = [...sceneArgs, '-NativeAxPcm16'];
  const changedCapture = run(changed, changedSceneArgs, 'changed-pcm');
  assert.equal(changedCapture.status, 0, changedCapture.output);
  const mismatch = compare(sceneOut, changed);
  assert.equal(mismatch.status, 1, mismatch.output);
  assert.match(mismatch.output, /opening: PASS: RAM hashes 1\/1/);
  assert.match(mismatch.output, /opening: PASS: GX hashes 1\/1/);
  assert.match(mismatch.output, /opening: FAIL: PCM mismatch/);
  assert.match(mismatch.output, /FAIL: 0\/1 cases/);

  const changedWavPath = join(changed, 'parity', 'opening.wav');
  const changedLogPath = join(changed, 'parity', 'opening.log');
  const changedWav = readFileSync(changedWavPath);
  const changedLog = readFileSync(changedLogPath, 'utf8');
  assert.match(changedLog, /native AX PCM16: blocks=2/);
  writeFileSync(changedWavPath, readFileSync(join(sceneOut, 'parity', 'opening.wav')));
  const swapped = compare(sceneOut, changed, ['-RequireSameInputs', '-RequireNativeAxCoverage']);
  assert.equal(swapped.status, 1, swapped.output);
  assert.match(swapped.output, /opening: FAIL: PCM receipt mismatch/);
  assert.equal(readFileSync(changedLogPath, 'utf8'), changedLog);
  const staleWav = run(changed, changedSceneArgs, 'exit');
  assert.notEqual(staleWav.status, 0, staleWav.output);
  assert.match(staleWav.output, /PCM receipt mismatch/);
  const digest = createHash('sha256').update(changedWav.subarray(44)).digest('hex');
  assert.match(changedLog, new RegExp(`^replay pcm v1: frames=1 sha256=${digest}$`, 'm'));
  writeFileSync(changedLogPath, changedLog.replace(/^replay pcm v1: .*\r?\n?/m, ''));
  const missingReceipt = compare(sceneOut, changed, ['-RequireNativeAxCoverage']);
  assert.equal(missingReceipt.status, 1, missingReceipt.output);
  assert.match(missingReceipt.output, /opening: FAIL: Missing PCM receipt/);
  assert.equal(compare(sceneOut, changed).status, 0); // legacy comparison
  writeFileSync(changedLogPath, changedLog);
  writeFileSync(changedWavPath, changedWav);

  writeFileSync(press, '# different press contents\n');
  const changedInputs = join(root, 'different input script sweep');
  assert.equal(run(changedInputs, sceneArgs).status, 0);
  const inputMismatch = compare(sceneOut, changedInputs);
  assert.notEqual(inputMismatch.status, 0, inputMismatch.output);
  assert.match(inputMismatch.output, /opening: FAIL: replay inputs differ/);
  writeFileSync(press, '');

  const repoScene = join(root, 'repo scene list.txt');
  writeFileSync(repoScene, String.raw`opening fresh --frames 30 --press-file <repo>\scripts\scenes\mp-free.press`);
  const repoCapture = run(join(root, 'repo scene sweep'), sceneArgs.map(value => value === scenes ? repoScene : value));
  assert.equal(repoCapture.status, 0, repoCapture.output);

  const missingCapture = join(root, 'rendered without capture');
  const rejectedMode = run(missingCapture, ['-RenderedParity']);
  assert.notEqual(rejectedMode.status, 0);
  assert.match(rejectedMode.output, /-RenderedParity requires -CaptureParity/);
  assert.equal(existsSync(missingCapture), false);

  const renderArgs = [...capture, '-RenderedParity', '-Renderer', 'Vk'];
  const renderedSceneOut = join(root, 'rendered scene sweep');
  const renderedScene = run(renderedSceneOut, [...sceneArgs, '-RenderedParity', '-Renderer', 'dx12']);
  assert.equal(renderedScene.status, 0, renderedScene.output);
  assert.match(readFileSync(join(renderedSceneOut, 'parity', 'opening.log'), 'utf8'), /efb renderer: Vulkan \(Fixture\) at 1x/);
  const rendered = join(root, 'rendered reference');
  const renderedCapture = run(rendered, renderArgs);
  assert.equal(renderedCapture.status, 0, renderedCapture.output);
  const renderedLogPath = join(rendered, 'parity', '01-02.log');
  const renderedLog = readFileSync(renderedLogPath, 'utf8');
  assert.match(renderedLog, /efb renderer: Vulkan \(Fixture\) at 1x/);
  assert.match(renderedLog, /efb hash after field 17: 0123456789abcdef/);
  assert.doesNotMatch(renderedLog, /gx hash at field/);
  assert.equal(run(rendered, renderArgs, 'exit').status, 0);
  assert.equal(readFileSync(renderedLogPath, 'utf8'), renderedLog);

  const renderedCandidate = join(root, 'matching rendered sweep');
  const matchingEfb = run(renderedCandidate, [...renderArgs, '-MapState', join(rendered, 'parity-map.state')]);
  assert.equal(matchingEfb.status, 0, matchingEfb.output);
  const sameEfb = compare(rendered, renderedCandidate, ['-CompareEfb', '-CompareXfb', '-RequireSameInputs']);
  assert.equal(sameEfb.status, 0, sameEfb.output);
  assert.match(sameEfb.output, /01-02: PASS: EFB hashes 1\/1/);
  assert.match(sameEfb.output, /01-02: PASS: XFB hashes 1\/1/);

  const replacementLogPath = join(renderedCandidate, 'parity', '01-02.log');
  const replacementLog = readFileSync(replacementLogPath, 'utf8');
  const renderedCoverage = ['-CompareEfb', '-CompareXfb', ...gxCoverage];
  const layoutCount = 'native GX layout: replacements=';
  const writeRenderedReference = lines =>
    writeFileSync(renderedLogPath, [renderedLog.trimEnd(), ...lines, ''].join('\n'));
  writeRenderedReference([gxCount + '0', layoutCount + '0']);
  for (const [lines, status, result] of [
    [[gxCount + '1'], 1, /No candidate case exercised native GX model replacement in a compared rendered field/],
    [[gxCount + '1', modelField(18)], 1, /Uncompared GX model replacement field 18/],
    [[gxCount + '1', modelField(17), modelField(17)], 1, /Duplicate GX model replacement field 17/],
    [[gxCount + '0', modelField(17)], 1, /GX model field counts exceed the run total/],
    [[gxCount + '1', modelField(17)], 0, /native GX model replacement exercised in compared rendered fields in 1\/1 cases/],
  ]) {
    writeFileSync(replacementLogPath, [replacementLog.trimEnd(), ...lines, ''].join('\n'));
    const checked = compare(rendered, renderedCandidate, renderedCoverage);
    assert.equal(checked.status, status, checked.output);
    assert.match(checked.output, /PASS: 1\/1 cases/);
    assert.match(checked.output, result);
  }
  // Even a matching presented image can have been retained from an earlier field.
  const xfbOnly = compare(rendered, renderedCandidate, ['-CompareXfb', ...gxCoverage]);
  assert.equal(xfbOnly.status, 1, xfbOnly.output);
  assert.match(xfbOnly.output, /PASS: XFB hashes 1\/1/);
  assert.match(xfbOnly.output, /GX model replacement coverage requires -CompareEfb/);

  const layoutField = field => `native GX layout at field ${field}: replacements=1`;
  const bothKinds = [...renderedCoverage, '-RequireNativeGxLayoutCoverage'];
  const modelReport = [gxCount + '1', modelField(17)];
  for (const [layoutReports, status, result] of [
    [[layoutCount + '1'], 1, /No candidate case exercised native GX layout replacement in a compared rendered field/],
    [[layoutCount + '1', layoutField(18)], 1, /Uncompared GX layout replacement field 18/],
    [[layoutCount + '1', layoutField(17)], 0, /native GX layout replacement exercised in compared rendered fields in 1\/1 cases/],
  ]) {
    writeFileSync(replacementLogPath, [replacementLog.trimEnd(), ...modelReport, ...layoutReports, ''].join('\n'));
    const checked = compare(rendered, renderedCandidate, bothKinds);
    assert.equal(checked.status, status, checked.output);
    assert.match(checked.output, /native GX model replacement exercised in compared rendered fields in 1\/1 cases/);
    assert.match(checked.output, result);
  }
  // The candidate still has both routes sampled; identical hashes cannot qualify a native reference.
  for (const [referenceReports, result] of [
    [[...modelReport, layoutCount + '1', layoutField(17)], /Reference GX coverage: Native GX model replacement count must be zero/],
    [[gxCount + '0', layoutCount + '1', layoutField(17)], /Reference GX coverage: Native GX layout replacement count must be zero/],
    [[gxCount + '0'], /Reference GX coverage: Expected one native GX layout replacement count/],
    [[gxCount + '0', layoutCount + '0', layoutField(17)], /Reference GX coverage: GX layout field counts exceed the run total/],
  ]) {
    writeRenderedReference(referenceReports);
    const checked = compare(rendered, renderedCandidate, bothKinds);
    assert.equal(checked.status, 1, checked.output);
    assert.match(checked.output, /PASS: 1\/1 cases/);
    assert.match(checked.output, result);
  }
  writeFileSync(renderedLogPath, renderedLog);
  writeFileSync(replacementLogPath, replacementLog);

  const sharedCheckpoint = join(rendered, 'parity-map.state');
  const checkpointBefore = readFileSync(sharedCheckpoint);
  const collisionScenes = join(root, 'checkpoint collision scenes.txt');
  writeFileSync(collisionScenes, 'opening map --course 1-2 --frames 30 --save-state "6100:' + sharedCheckpoint + '"');
  const collision = run(join(root, 'checkpoint collision'), [...capture, '-Scenes', collisionScenes, '-MapState', sharedCheckpoint]);
  assert.notEqual(collision.status, 0, collision.output);
  assert.match(collision.output, /cannot overwrite its input checkpoint/);
  assert.deepEqual(readFileSync(sharedCheckpoint), checkpointBefore);

  const alteredRendered = join(root, 'changed rendered sweep');
  const changedEfb = run(alteredRendered, renderArgs, 'changed-efb');
  assert.equal(changedEfb.status, 0, changedEfb.output);
  const efbMismatch = compare(rendered, alteredRendered, ['-CompareEfb']);
  assert.equal(efbMismatch.status, 1, efbMismatch.output);
  assert.match(efbMismatch.output, /01-02: PASS: RAM hashes 1\/1/);
  assert.match(efbMismatch.output, /01-02: FAIL: EFB hashes.*field 17/);

  const alteredDisplay = join(root, 'changed display copy');
  const changedXfb = run(alteredDisplay, renderArgs, 'changed-xfb');
  assert.equal(changedXfb.status, 0, changedXfb.output);
  const xfbMismatch = compare(rendered, alteredDisplay, ['-CompareEfb', '-CompareXfb']);
  assert.equal(xfbMismatch.status, 1, xfbMismatch.output);
  assert.match(xfbMismatch.output, /01-02: PASS: EFB hashes 1\/1/);
  assert.match(xfbMismatch.output, /01-02: FAIL: XFB hashes.*field 17/);

  const rendererless = join(root, 'rendered without renderer identity');
  const rejectedCapture = run(rendererless, renderArgs, 'no-renderer');
  assert.notEqual(rejectedCapture.status, 0, rejectedCapture.output);
  assert.deepEqual(readdirSync(join(rendererless, 'parity')), []);

  for (const behavior of ['exit', 'no-gx', 'missing', 'empty', 'unfinished']) {
    const failedOut = join(root, behavior);
    const failed = run(failedOut, capture, behavior);
    assert.notEqual(failed.status, 0, failed.output);
    assert.deepEqual(readdirSync(join(failedOut, 'parity')), []);
    assert.equal(existsSync(join(failedOut, 'parity-summary.txt')), false);
  }

  const half = join(root, 'half sweep');
  mkdirSync(join(half, 'parity'), { recursive: true });
  writeFileSync(join(half, 'parity', '01-02.wav'), capturedWav);
  const halfRun = run(half, capture);
  assert.notEqual(halfRun.status, 0, halfRun.output);
  assert.deepEqual(readdirSync(join(half, 'parity')), ['01-02.wav']);
  assert.deepEqual(readFileSync(join(half, 'parity', '01-02.wav')), capturedWav);

  const conflict = join(root, 'publish conflict');
  const conflictRun = run(conflict, capture, 'publish-conflict');
  assert.notEqual(conflictRun.status, 0, conflictRun.output);
  assert.deepEqual(readdirSync(join(conflict, 'parity')), ['01-02.log']);
  assert.equal(readFileSync(join(conflict, 'parity', '01-02.log'), 'utf8'), 'existing log');
  const staged = readdirSync(conflict).find(name => name.startsWith('run-01-02-'));
  assert.deepEqual(readFileSync(join(conflict, staged, 'capture.wav')), capturedWav);
});

test('seeded E1 stream sweep binds candidate files to exact copy coverage', t => {
  const root = mkdtempSync(join(tmpdir(), 'e1 stream sweep fixture '));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const game = join(root, 'game');
  const seed = join(root, 'save seed');
  const state = join(root, 'common checkpoint.state');
  const scene = join(root, 'scenes.txt');
  const press = join(root, 'buttons.press');
  const manifest = join(root, 'binding with space.toml');
  const snapshot = join(root, 'snapshot with space.brstm');
  const exe = join(root, 'fixture.exe');
  const fixture = join(root, 'fixture.rs');
  const capture = 'refill fresh --frames 20 --load-state "' + state + '" --press-file "' + press + '"';
  const manifestText = "brstm = 'snapshot with space.brstm'\nseed_field = 4\nseed_cycles = 472\n"
    + 'partition_file_start = 0x8000\nplayer = 0x8000a000\nfile_stream = 0x8000c000\n'
    + 'read_offset = 0x140\nbytes_per_channel = 32\nslot = 1\nbytes_read = 64\n'
    + 'source_vpbs = [0x80012000, 0x80012100]\n';
  const snapshotBytes = 'authored BRSTM bytes';
  const hashBytes = contents => createHash('sha256').update(contents).digest();
  const digest = (text, bytes) => createHash('sha256').update('E1 stream binding v1\0')
    .update(hashBytes(text)).update(hashBytes(bytes)).digest('hex');
  const expected = digest(manifestText, snapshotBytes);
  const env = { ...process.env, SWEEP_FIXTURE_E1_ORIGINAL: expected,
    SWEEP_FIXTURE_E1_MANIFEST: digest(manifestText + '# changed\n', snapshotBytes),
    SWEEP_FIXTURE_E1_SNAPSHOT: digest(manifestText, 'modified snapshot') };
  mkdirSync(game);
  mkdirSync(seed);
  writeFileSync(state, 'map fixture');
  writeFileSync(press, '');
  writeFileSync(scene, capture);
  writeFileSync(manifest, manifestText);
  writeFileSync(snapshot, snapshotBytes);
  writeFileSync(fixture, stub);
  const compile = spawnSync('rustc', ['--edition', '2021', fixture, '-o', exe], { encoding: 'utf8' });
  assert.ifError(compile.error);
  assert.equal(compile.status, 0, compile.stderr);
  function invoke(script, args, behavior = '') {
    const result = spawnSync(shell, [
      '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', script, ...args,
    ], { encoding: 'utf8', env: { ...env, SWEEP_FIXTURE_BEHAVIOR: behavior } });
    assert.ifError(result.error);
    return { status: result.status, output: result.stdout + result.stderr };
  }
  function run(out, options = [], behavior = '') {
    return invoke(sweep, ['-Game', game, '-Seed', seed, '-Exe', exe, '-Out', out,
      '-MapState', state, '-Scenes', scene, '-CaptureParity', '-HashEvery', '17', '-Mode', 'off', ...options], behavior);
  }
  const baseline = join(root, 'reference sweep');
  const candidate = join(root, 'candidate sweep');
  const binding = ['-E1StreamBinding', manifest, '-E1StreamCase', 'refill'];
  function compare(reference = baseline, digestValue = expected) {
    return invoke(comparator, ['-Baseline', join(reference, 'parity'), '-Candidate', join(candidate, 'parity'),
      '-ExpectedE1StreamBinding', 'refill:' + digestValue + ':2:64']);
  }
  const inline = join(root, 'unsealed inline sweep');
  writeFileSync(scene, capture + ' --e1-stream-binding "' + manifest + '"');
  const unsealed = run(inline, [], 'binding-declined');
  assert.notEqual(unsealed.status, 0, unsealed.output);
  assert.match(unsealed.output, /use -E1StreamBinding/);
  writeFileSync(scene, capture);
  const reference = run(baseline);
  assert.equal(reference.status, 0, reference.output);
  const selected = run(candidate, binding);
  assert.equal(selected.status, 0, selected.output);
  const comparison = compare();
  assert.equal(comparison.status, 0, comparison.output);
  assert.match(comparison.output, /refill: PASS: matching replay inputs/);
  assert.match(comparison.output, /refill: PASS: E1 stream binding committed 2 calls and 64 bytes/);
  assert.match(comparison.output, /refill: PASS: PCM 1 stereo frames/);
  const resume = run(candidate, binding, 'exit');
  assert.equal(resume.status, 0, resume.output);
  const wrongIdentity = compare(baseline, env.SWEEP_FIXTURE_E1_SNAPSHOT);
  assert.notEqual(wrongIdentity.status, 0, wrongIdentity.output);
  assert.match(wrongIdentity.output, /binding identity mismatch/);
  for (const [file, replacement, restored] of [
    [manifest, manifestText + '# changed\n', manifestText],
    [snapshot, 'modified snapshot', snapshotBytes],
  ]) {
    writeFileSync(file, replacement);
    const stale = run(candidate, binding);
    assert.notEqual(stale.status, 0, stale.output);
    assert.match(stale.output, /different replay inputs or setup/);
    writeFileSync(file, restored);
  }
  for (const [behavior, error] of [
    ['binding-declined', /binding declined/],
    ['binding-partial', /expected 2 calls and 64 bytes.*got 1 calls and 32 bytes/],
    ['binding-changed-on-load', /binding identity mismatch/],
  ]) {
    const out = join(root, behavior);
    const rejected = run(out, binding, behavior);
    assert.notEqual(rejected.status, 0, rejected.output);
    assert.match(rejected.output, error);
    assert.deepEqual(readdirSync(join(out, 'parity')), []);
  }
  const boundBaseline = join(root, 'bound reference sweep');
  const badReferenceCapture = run(boundBaseline, binding);
  assert.equal(badReferenceCapture.status, 0, badReferenceCapture.output);
  const nativeReference = compare(boundBaseline);
  assert.notEqual(nativeReference.status, 0, nativeReference.output);
  assert.match(nativeReference.output, /refill:.*reference.*E1 stream binding/i);
  const candidateLog = join(candidate, 'parity', 'refill.log');
  const originalLog = readFileSync(candidateLog, 'utf8');
  writeFileSync(candidateLog, originalLog + '\nE1 stream binding: calls=2 bytes=64\n');
  const duplicate = compare();
  assert.notEqual(duplicate.status, 0, duplicate.output);
  assert.match(duplicate.output, /Expected one E1 stream binding completion report/);
  const invalidResume = run(candidate, binding);
  assert.notEqual(invalidResume.status, 0, invalidResume.output);
  assert.match(invalidResume.output, /Expected one E1 stream binding completion report/);
  writeFileSync(candidateLog, originalLog);
  const referenceLog = join(baseline, 'parity', 'refill.log');
  const receipt = readFileSync(referenceLog, 'utf8');
  writeFileSync(referenceLog, receipt.replace(/^replay pcm v1: .*\r?\n?/m, ''));
  const noPcm = compare();
  assert.notEqual(noPcm.status, 0, noPcm.output);
  assert.match(noPcm.output, /Missing PCM receipt/);
});
