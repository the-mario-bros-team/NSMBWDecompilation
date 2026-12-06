import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const gate = fileURLToPath(new URL('../rust-gate.ps1', import.meta.url));
const shell = process.platform === 'win32' ? 'powershell.exe' : 'pwsh';
const ram0 = 'hash at field 0: 1234567890abcdef';
const ram137 = 'hash at field 137: 0123456789abcdef';
const gx0 = 'gx hash at field 0: 1111111111111111';
const gx137 = 'gx hash at field 137: 2222222222222222';
const complete = [ram0, gx0, ram137, gx137];
const renderer = 'efb renderer: Vulkan (Fixture GPU) at 1x';
const efb0 = 'efb hash after field 0: 4444444444444444';
const efb137 = 'efb hash after field 137: 5555555555555555';
const rendered = [renderer, ram0, gx0, efb0, ram137, gx137, efb137];

function compare(t, baseline, candidate, args = [], audio) {
  const dir = mkdtempSync(join(tmpdir(), 'engine replay logs '));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const expected = join(dir, 'baseline.log');
  const actual = join(dir, 'candidate.log');
  writeFileSync(expected, baseline.join('\r\n'));
  writeFileSync(actual, candidate.join('\n'));
  if (audio) {
    const expectedWav = join(dir, 'baseline.wav');
    const actualWav = join(dir, 'candidate.wav');
    writeFileSync(expectedWav, audio[0]);
    writeFileSync(actualWav, audio[1]);
    args = [...args, '-BaselineWav', expectedWav, '-CandidateWav', actualWav];
  }
  const result = spawnSync(shell, [
    '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass',
    '-File', gate, '-BaselineLog', expected, '-CandidateLog', actual, ...args,
  ], { encoding: 'utf8' });
  assert.ifError(result.error);
  return { status: result.status, output: result.stdout + result.stderr };
}

function expect(result, status, ...patterns) {
  assert.equal(result.status, status, result.output);
  for (const pattern of patterns) assert.match(result.output, pattern);
}

test('matches RAM while leaving GX optional', t => {
  const result = compare(t, [ram0, ram137], [gx0, 'unrelated output', ram0, ram137]);
  expect(result, 0, /PASS: RAM hashes 2\/2/);
});

test('matches both RAM and GX', t => {
  expect(compare(t, complete, complete, ['-CompareGx']),
    0, /PASS: RAM hashes 2\/2/, /PASS: GX hashes 2\/2/);
});

test('rejects the same RAM digests at shifted fields', t => {
  expect(compare(t, [ram0, ram137], [ram0, ram137.replace('137', '138')]),
    1, /RAM.*field 137.*missing/i);
});

test('reports a GX mismatch at its logged field with matching RAM', t => {
  const candidate = [ram0, gx0, ram137, gx137.replace(/2{16}$/, '3333333333333333')];
  expect(compare(t, complete, candidate, ['-CompareGx']),
    1, /PASS: RAM hashes 2\/2/, /GX.*field 137.*2222222222222222.*3333333333333333/i);
});

test('rejects incomplete GX coverage even when both copies match', t => {
  const partial = [ram0, gx0, ram137];
  expect(compare(t, partial, partial, ['-CompareGx']), 1, /GX.*field 137.*missing/i);
});

test('equal EFB snapshots pass despite different GX command digests', t => {
  const candidate = rendered.map(line => line === gx137 ? gx137.replace(/2{16}$/, '3333333333333333') : line);
  expect(compare(t, rendered, candidate, ['-CompareEfb']), 0, /PASS: RAM hashes 2\/2/, /PASS: EFB hashes 2\/2/);
  expect(compare(t, rendered, candidate, ['-CompareGx', '-CompareEfb']), 1, /FAIL: GX hashes 1\/2/);
});

test('EFB comparison checks the renderer, coverage and sampled output', t => {
  expect(compare(t, rendered, rendered.filter(line => line !== renderer), ['-CompareEfb']),
    1, /missing EFB renderer/i);
  expect(compare(t, rendered, rendered.map(line => line === renderer ? renderer.replace('Vulkan', 'Direct3D 11') : line), ['-CompareEfb']),
    1, /EFB renderer mismatch/i);
  expect(compare(t, rendered, rendered.filter(line => line !== efb137), ['-CompareEfb']),
    1, /EFB checkpoint at field 137 is missing/i);
  expect(compare(t, rendered, rendered.map(line => line === efb137 ? efb137.replace(/5{16}$/, '6666666666666666') : line), ['-CompareEfb']),
    1, /EFB hashes 1\/2.*field 137.*5555555555555555.*6666666666666666/i);
});

test('XFB comparison detects changed or missing display copies with equal EFB', t => {
  const xfb0 = 'xfb hash after field 0: none';
  const xfb137 = 'xfb hash after field 137: 7777777777777777';
  const copies = [...rendered, xfb0, xfb137];
  const args = ['-CompareEfb', '-CompareXfb'];
  expect(compare(t, copies, copies, args),
    0, /PASS: EFB hashes 2\/2/, /PASS: XFB hashes 2\/2/);
  expect(compare(t, copies, [...rendered, xfb0, xfb137.replace(/7{16}$/, '8888888888888888')], args),
    1, /PASS: EFB hashes 2\/2/, /XFB hashes 1\/2.*field 137.*7777777777777777.*8888888888888888/);
  expect(compare(t, copies, [...rendered, xfb0, xfb137.replace(/7{16}$/, 'none')], args),
    1, /XFB hashes 1\/2.*field 137.*got none/);
  expect(compare(t, copies, [...rendered, xfb0], args),
    1, /XFB checkpoint at field 137 is missing/);
});

test('rejects empty RAM, malformed digests, and duplicate fields', t => {
  expect(compare(t, [], []), 1, /no RAM checkpoints/i);
  expect(compare(t, [ram0], ['hash at field 0: invalid']), 1, /malformed RAM checkpoint/i);
  expect(compare(t, [ram0], [ram0, ram0]), 1, /duplicate RAM checkpoint.*field 0/i);
});

test('rejects extra checkpoints', t => {
  expect(compare(t, [ram0], [ram0, ram137]), 1, /RAM.*field 137.*unexpected/i);
});

function wav(samples) {
  const byteCount = samples.length * 2;
  const file = Buffer.alloc(44 + byteCount);
  file.write('RIFF', 0);
  file.writeUInt32LE(36 + byteCount, 4);
  file.write('WAVEfmt ', 8);
  file.writeUInt32LE(16, 16);
  file.writeUInt16LE(1, 20);
  file.writeUInt16LE(2, 22);
  file.writeUInt32LE(32000, 24);
  file.writeUInt32LE(128000, 28);
  file.writeUInt16LE(4, 32);
  file.writeUInt16LE(16, 34);
  file.write('data', 36);
  file.writeUInt32LE(byteCount, 40);
  samples.forEach((sample, i) => file.writeInt16LE(sample, 44 + i * 2));
  return file;
}

test('matches a finalized capture and reports PCM frames and hash', t => {
  const audio = wav([0, -1, 200, -300]);
  expect(compare(t, complete, complete, ['-CompareGx'], [audio, audio]),
    0, /PASS: RAM hashes 2\/2/, /PASS: GX hashes 2\/2/, /PASS: PCM.*2 stereo frames.*[a-f0-9]{64}/i);
});

test('detects altered samples with matching RAM checkpoints', t => {
  expect(compare(t, [ram0], [ram0], [], [wav([0, -1]), wav([0, -2])]),
    1, /PASS: RAM hashes 1\/1/, /FAIL: PCM.*expected.*got/i);
});

test('rejects empty, truncated, or incompatible WAV captures', t => {
  const audio = wav([0, -1]);
  expect(compare(t, [ram0], [ram0], [], [wav([]), wav([])]), 1, /empty PCM/i);
  expect(compare(t, [ram0], [ram0], [], [audio, audio.subarray(0, 46)]), 1, /incomplete WAV/i);
  const wrongRate = Buffer.from(audio);
  wrongRate.writeUInt32LE(44100, 24);
  expect(compare(t, [ram0], [ram0], [], [audio, wrongRate]), 1, /32 kHz stereo/i);
});

function compareSweep(t, expected, actual, args = []) {
  const root = mkdtempSync(join(tmpdir(), 'engine sweep '));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const baseline = join(root, 'reference run');
  const candidate = join(root, 'candidate run');
  for (const [dir, cases] of [[baseline, expected], [candidate, actual]]) {
    mkdirSync(dir);
    for (const [name, capture] of Object.entries(cases)) {
      const lines = [...(capture.log ?? complete)];
      if (capture.proof) lines.push(...capture.proof);
      if (capture.audio !== null) {
        const audio = wav(capture.audio ?? [1, -2]);
        const digest = createHash('sha256').update(audio.subarray(44)).digest('hex');
        lines.push(`replay pcm v1: frames=${(audio.length - 44) / 4} sha256=${digest}`);
        writeFileSync(join(dir, name + '.wav'), audio);
      }
      writeFileSync(join(dir, name + '.log'), lines.join('\n'));
    }
  }
  const script = fileURLToPath(new URL('../compare-engine-sweep.ps1', import.meta.url));
  const result = spawnSync(shell, [
    '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass',
    '-File', script, '-Baseline', baseline, '-Candidate', candidate, ...args,
  ], { encoding: 'utf8' });
  assert.ifError(result.error);
  return { status: result.status, output: result.stdout + result.stderr };
}

test('engine sweep compares every matching course and scene on RAM, GX and PCM', t => {
  const cases = { '01-02': {}, 'menu-scene': { audio: [15, -22, 33, -44] } };
  expect(compareSweep(t, cases, cases), 0,
    /01-02.*PASS: RAM hashes 2\/2/, /menu-scene.*PASS: GX hashes 2\/2/,
    /menu-scene.*PASS: PCM.*2 stereo frames/, /PASS: 2\/2 cases/);
});

test('engine sweep checks the requested case list even when both captures agree', t => {
  const root = mkdtempSync(join(tmpdir(), 'expected replay cases '));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const list = join(root, 'cases.txt');
  writeFileSync(list, '# Required cases\n01-02\nopening # boot scene\n');
  const args = ['-ExpectedCases', list];
  const partial = { '01-02': {} };
  const completeCases = { ...partial, opening: {} };
  expect(compareSweep(t, partial, partial), 0, /PASS: 1\/1 cases/);
  expect(compareSweep(t, completeCases, completeCases, args), 0, /PASS: 2\/2 cases/);
  expect(compareSweep(t, partial, partial, args), 1, /Missing.*opening.*reference.*candidate/i);
  expect(compareSweep(t, completeCases, partial, args), 1, /Missing.*opening.*candidate/i);
  const wrongCases = { ...completeCases, extra: {} };
  expect(compareSweep(t, wrongCases, wrongCases, args), 1, /Unexpected.*extra/i);
});

test('engine sweep verifies replay inputs separately from candidate implementation', t => {
  const proof = (input, setup) => ({ course: {
    proof: [`replay inputs v1: ${input.repeat(64)}`, `replay setup v1: ${setup.repeat(64)}`],
  } });
  const reference = proof('a', '1');
  expect(compareSweep(t, reference, proof('a', '2'), ['-RequireSameInputs']),
    0, /course: PASS: matching replay inputs/, /PASS: 1\/1 cases/);
  expect(compareSweep(t, reference, proof('b', '2')),
    1, /course: FAIL: replay inputs differ/, /FAIL: 0\/1 cases/);
  expect(compareSweep(t, reference, { course: {} }, ['-RequireSameInputs']),
    1, /missing replay input proof/i);
  expect(compareSweep(t, reference, { course: { proof: [
    ...proof('a', '2').course.proof, `replay inputs v1: ${'a'.repeat(64)}`,
  ] } }), 1, /duplicate replay inputs proof/i);
  expect(compareSweep(t, { ...reference, menu: reference.course },
    { ...proof('a', '2'), menu: proof('a', '3').course }, ['-RequireSameInputs']),
    1, /menu: FAIL: candidate capture setup differs across cases/);
});

test('engine sweep rejects a missing reference case and an unexpected candidate case', t => {
  expect(compareSweep(t, { '01-02': {}, 'menu-scene': {} }, { '01-02': {}, 'extra-scene': {} }),
    1, /Missing candidate case.*menu-scene/i, /Unexpected candidate case.*extra-scene/i);
});

test('engine sweep rejects unpaired captures and reports per-case differences', t => {
  expect(compareSweep(t, { '01-02': {} }, { '01-02': { audio: null } }),
    1, /01-02.*missing.*WAV/i);
  expect(compareSweep(t, { '01-02': {}, 'menu-scene': {} }, {
    '01-02': { audio: [1, -3] },
    'menu-scene': { log: [ram0, gx0, ram137, gx137.replace(/2{16}$/, '3333333333333333')] },
  }), 1, /01-02.*FAIL: PCM mismatch/, /menu-scene.*FAIL: GX hashes.*field 137/, /FAIL: 0\/2 cases/);
});

const sdkMode = 'sdk hook mode: accounted';
const sdkCopy = 'sdk hook 0x80001234: Libc(Memcpy)';
const sdkScale = 'sdk hook 0x80001238: Vector(ScaleFpr1Ps0)';
const sdkHit = address => `native body ${address}: validated=1 failed=0 inconclusive=0`;

test('switched baseline gate requires actual game-body execution on both sides', t => {
  const profile = 'a'.repeat(64);
  const report = (validated, failed = 0, hash = profile, budget = 32) =>
    `native game bodies v1: mode=accounted profile=${hash} budget=${budget} validated=${validated} failed=${failed}`;
  const make = (side, boot, menu) => Object.fromEntries([
    ['boot', boot],
    ['menu', menu],
  ].map(([name, receipts], index) => [name, {
    log: [...complete, ...receipts, ...(side === 'candidate'
      ? [sdkMode, sdkCopy, ...(index === 0 ? [sdkHit('0x80001234')] : [])]
      : [])],
    proof: [
      `replay inputs v1: ${String(index).repeat(64)}`,
      `replay setup v1: ${(side === 'reference' ? 'b' : 'c').repeat(64)}`,
    ],
  }]));
  const reference = make('reference', [report(1)], [report(0)]);
  const candidate = make('candidate', [report(0)], [report(2)]);
  const isolated = make('candidate', [], []);
  const guestOnly = make('reference', [], []);
  expect(compareSweep(t, guestOnly, isolated, ['-RequireSameInputs', '-RequireSdkCoverage']),
    0, /PASS: SDK hook coverage 1\/1/);
  const strict = ['-RequireSwitchedBaseline', '-RequireSdkCoverage'];
  expect(compareSweep(t, guestOnly, isolated, strict),
    1, /boot:.*reference.*native game-body report/i);
  expect(compareSweep(t, reference, candidate, strict),
    0, /PASS: switched game bodies.*reference.*candidate/i, /PASS: SDK hook coverage 1\/1/);
  expect(compareSweep(t, reference, make('candidate', [report(0)], [report(0)]), strict),
    1, /candidate sweep.*no validated native game-body calls/i);
  expect(compareSweep(t, reference, make('candidate', [report(1, 1)], [report(1)]), strict),
    1, /boot:.*candidate.*game-body.*failed/i);
  for (const changed of [report(1, 0, 'd'.repeat(64)), report(1, 0, profile, 33)]) {
    expect(compareSweep(t, reference, make('candidate', [changed], [changed]), strict),
      1, /boot:.*game-body profile or budget differs/i);
  }
  expect(compareSweep(t, reference, make('candidate', [report(1)], [report(1), report(1)]), strict),
    1, /menu:.*candidate.*native game-body report/i);
  const noInputs = { ...candidate, menu: { log: candidate.menu.log } };
  expect(compareSweep(t, reference, noInputs, strict), 1, /menu: FAIL:.*missing replay input proof/i);
});

test('SDK sweep requires every mapped operation to validate across the candidate cases', t => {
  const reference = { course: {}, menu: {} };
  const args = ['-RequireSdkCoverage'];
  const course = [...complete, sdkMode, sdkCopy, sdkScale, sdkHit('0x80001234')];
  const menu = [...complete, sdkMode, sdkScale, sdkCopy, sdkHit('0x80001238')];
  expect(compareSweep(t, reference, { course: { log: course }, menu: { log: menu } }, args),
    0, /PASS: SDK hook coverage 2\/2/, /PASS: 2\/2 cases/);
  expect(compareSweep(t, reference, { course: { log: course }, menu: { log: course } }, args),
    1, /SDK hook.*0x80001238.*never validated/);
});

test('SDK sweep isolates the tested replacements from the reference', t => {
  const capture = (...lines) => ({ course: { log: [...complete, ...lines] } });
  const hit = sdkHit('0x80001234');
  const active = capture(sdkMode, sdkCopy, hit);
  const args = ['-RequireSdkCoverage'];
  expect(compareSweep(t, active, active), 0, /PASS: 1\/1 cases/);
  expect(compareSweep(t, active, active, args), 1, /reference SDK hook 0x80001234 executed/i);
  expect(compareSweep(t, capture(sdkMode, sdkCopy), active, args), 0, /PASS: SDK hook coverage 1\/1/);
  expect(compareSweep(t, capture('sdk hook mode: direct', sdkCopy), active, args),
    1, /reference SDK hook 0x80001234.*direct/i);
  expect(compareSweep(t, capture(sdkMode, sdkCopy, 'native body 0x80001234: validated=0 failed=1 inconclusive=0'),
    active, args), 1, /reference SDK hook 0x80001234 failed/i);
  expect(compareSweep(t, capture('sdk hook mode: lockstep', sdkCopy, hit), active, args),
    0, /PASS: SDK hook coverage 1\/1/);
  expect(compareSweep(t, capture(sdkMode, sdkScale, sdkHit('0x80001238')), active, args),
    0, /PASS: SDK hook coverage 1\/1/);
  const legacy = 'sdk hook 0x802e1ab4: Libc(Strcmp)';
  const activeLegacy = capture(sdkMode, legacy, sdkHit('0x802e1ab4'));
  expect(compareSweep(t, capture(), activeLegacy, args),
    1, /reference.*0x802e1ab4.*legacy strcmp/i);
  expect(compareSweep(t, capture(sdkMode, legacy), activeLegacy, args),
    0, /PASS: SDK hook coverage 1\/1/);
});

test('SDK sweep binds coverage to the expected profile and all its addresses', t => {
  const root = mkdtempSync(join(tmpdir(), 'expected SDK profile '));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const profile = join(root, 'E1 profile.txt');
  const text = '\uFEFF# Fixture\r\ndisc-version E1\r\n0x80001234 memcpy\r\n  0X80001238 vec-scale # E1\r\n';
  writeFileSync(profile, text);
  const digest = createHash('sha256').update(text).digest('hex');
  const args = ['-ExpectedSdkHooks', profile];
  const reference = { course: {} };
  const hits = [sdkCopy, sdkHit('0x80001234'), sdkScale, sdkHit('0x80001238')];
  const capture = (declarations, hashes = [digest]) => ({
    course: { log: [...complete, ...hashes.map(hash => 'sdk profile sha256: ' + hash), sdkMode, ...declarations] },
  });
  const incomplete = capture(hits.slice(0, 2));

  expect(compareSweep(t, reference, incomplete, ['-RequireSdkCoverage']),
    0, /PASS: SDK hook coverage 1\/1/);
  expect(compareSweep(t, reference, capture(hits), args),
    0, /PASS: SDK hook coverage 2\/2/);
  expect(compareSweep(t, reference, incomplete, args),
    1, /expected SDK profile addresses differ.*0x80001238/i);
  expect(compareSweep(t, reference, capture(hits, ['0'.repeat(64)]), args),
    1, /SDK profile SHA-256 differs/i);
  expect(compareSweep(t, reference, capture(hits, []), args),
    1, /expected one SDK profile SHA-256/i);
  expect(compareSweep(t, reference, capture(hits, [digest, digest]), args),
    1, /expected one SDK profile SHA-256/i);
});

test('SDK sweep rejects rollback, different maps and guest-only runs despite matching replay outputs', t => {
  const args = ['-RequireSdkCoverage'];
  const reference = { course: {}, menu: {} };
  const course = [...complete, sdkMode, sdkCopy, sdkHit('0x80001234')];
  const candidate = (line, changed) => ({
    course: { log: course },
    menu: { log: course.map(value => value === line ? changed : value) },
  });
  expect(compareSweep(t, reference, candidate(sdkHit('0x80001234'),
    'native body 0x80001234: validated=1 failed=1 inconclusive=0'), args),
    1, /menu: SDK hook 0x80001234 failed/);
  expect(compareSweep(t, reference, candidate(sdkCopy, 'sdk hook 0x80001234: Libc(Memmove)'), args),
    1, /menu: SDK hook map differs/);
  expect(compareSweep(t, reference, { course: { log: course }, menu: { log: [...course, sdkCopy] } }, args),
    1, /menu: duplicate SDK hook 0x80001234/);
  expect(compareSweep(t, reference, candidate(sdkMode, 'sdk hook mode: lockstep'), args),
    1, /menu: expected one accounted SDK hook mode/);
  expect(compareSweep(t, reference, reference, args),
    1, /course: expected one accounted SDK hook mode/);
});

test('SDK sweep accepts standalone SDK operation names and rejects incomplete names', t => {
  const args = ['-RequireSdkCoverage'];
  const reference = { course: {} };
  const capture = queue => ({
    course: {
      log: [
        ...complete, sdkMode, 'sdk hook 0x80001230: AlarmCreate', queue,
        sdkHit('0x80001230'), sdkHit('0x80001234'),
      ],
    },
  });
  expect(compareSweep(t, reference, capture('sdk hook 0x80001234: ThreadQueueInit'), args),
    0, /PASS: SDK hook coverage 2\/2/);
  expect(compareSweep(t, reference, capture('sdk hook 0x80001234: ThreadQueueInit('), args),
    1, /malformed SDK hook declaration/);
});

test('SDK sweep accepts nested E1 GX operation names and rejects unbalanced names', t => {
  const args = ['-RequireSdkCoverage'];
  const reference = { course: {} };
  const capture = operation => ({
    course: {
      log: [
        ...complete, sdkMode, `sdk hook 0x801c4a20: ${operation}`,
        sdkHit('0x801c4a20'),
      ],
    },
  });
  const operation = 'GxRegisters(GeneralMode(NumTexGens))';
  expect(compareSweep(t, reference, capture(operation), args),
    0, /PASS: SDK hook coverage 1\/1/);
  for (const malformed of [operation.slice(0, -1), `${operation})`]) {
    expect(compareSweep(t, reference, capture(malformed), args),
      1, /malformed SDK hook declaration/);
  }
});

test('native AX sweep requires a valid report and at least one exercised case', t => {
  const reference = { course: {}, menu: {} };
  const args = ['-RequireNativeAxCoverage'];
  const blocks = value => 'native AX PCM16: blocks=' + value;
  const course = (...lines) => ({ log: [...complete, ...lines] });
  const menu = course(blocks(0));
  expect(compareSweep(t, reference, { course: course(blocks(3)), menu }, args),
    0, /native AX PCM16 exercised in 1\/2 cases/);
  expect(compareSweep(t, reference, { course: menu, menu }, args),
    1, /No candidate case exercised native AX PCM16/);
  expect(compareSweep(t, reference, { course: course(), menu }, args),
    1, /Expected one native AX PCM16 block count/);
  expect(compareSweep(t, reference, { course: course(blocks(3), blocks(3)), menu }, args),
    1, /Expected one native AX PCM16 block count/);
});

test('native AX sweep isolates the requested route from the reference', t => {
  const candidate = { course: { log: [...complete, 'native AX PCM16: blocks=3'] } };
  const reference = (...lines) => ({ course: { log: [...complete, ...lines] } });
  const args = ['-RequireNativeAxCoverage'];
  expect(compareSweep(t, reference('native AX PCM16: blocks=3'), candidate, args),
    1, /course:.*reference.*native AX PCM16.*unexercised/i);
  expect(compareSweep(t, reference('native AX PCM16: blocks=invalid'), candidate, args),
    1, /course:.*reference.*native AX PCM16 block count/i);
  expect(compareSweep(t, reference('native AX PCM16 blocks=0'), candidate, args),
    1, /course:.*reference.*native AX PCM16 block count/i);
  expect(compareSweep(t, reference('native AX PCM16: blocks=0', 'native AX PCM16: blocks=0'), candidate, args),
    1, /course:.*reference.*native AX PCM16 block count/i);
  expect(compareSweep(t, reference('native AX PCM16: blocks=0', 'native AX ADPCM: blocks=9'), candidate, args),
    0, /native AX PCM16 exercised in 1\/1 cases/);
});

test('native AX sweep can require ADPCM independently of PCM16', t => {
  const reference = { course: {} };
  const args = ['-RequireNativeAxAdpcmCoverage'];
  const capture = (...lines) => ({ course: { log: [...complete, ...lines] } });
  expect(compareSweep(t, reference, capture('native AX ADPCM: blocks=2'), args),
    0, /native AX ADPCM exercised in 1\/1 cases/);
  expect(compareSweep(t, reference, capture('native AX PCM16: blocks=2'), args),
    1, /Expected one native AX ADPCM block count/);
  expect(compareSweep(t, reference, capture('native AX ADPCM: blocks=0', 'native AX PCM16: blocks=2'), args),
    1, /No candidate case exercised native AX ADPCM/);
});

test('native AX sweep requires a PCM8 hit when PCM8 coverage is requested', t => {
  const reference = { course: {} };
  const args = ['-RequireNativeAxPcm8Coverage'];
  const capture = (...lines) => ({ course: { log: [...complete, ...lines] } });
  expect(compareSweep(t, reference, capture('native AX PCM8: blocks=1'), args),
    0, /native AX PCM8 exercised in 1\/1 cases/);
  expect(compareSweep(t, reference, capture('native AX ADPCM: blocks=2'), args),
    1, /Expected one native AX PCM8 block count/);
  expect(compareSweep(t, reference, capture('native AX PCM8: blocks=0', 'native AX PCM16: blocks=2'), args),
    1, /No candidate case exercised native AX PCM8/);
});

test('native AX sweep requires explicit cubic source coverage', t => {
  const reference = { course: {} };
  const args = ['-RequireNativeAxCubicSrcCoverage'];
  const capture = (...lines) => ({ course: { log: [...complete, ...lines] } });
  expect(compareSweep(t, reference, capture('native AX cubic SRC: blocks=1'), args),
    0, /native AX cubic SRC exercised in 1\/1 cases/);
  expect(compareSweep(t, reference, capture('native AX PCM16: blocks=2'), args),
    1, /Expected one native AX cubic SRC block count/);
  expect(compareSweep(t, reference, capture('native AX cubic SRC: blocks=0'), args),
    1, /No candidate case exercised native AX cubic SRC/);
});
