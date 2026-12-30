import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { test } from 'node:test';
import { runBatch } from '../../tools/rust-batch.mjs';

function fixture(t) {
  const dir = mkdtempSync(join(tmpdir(), 'rust batch '));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  mkdirSync(join(dir, 'sys'));
  for (const name of ['sys/main.dol', 'd_profileNP.elf', 'd_basesNP.elf', 'd_enemiesNP.elf',
    'd_en_bossNP.elf', 'banner.bin', 'wiimj2d.sav']) writeFileSync(join(dir, name), '');
  return { game: dir, seed: dir, rels: dir, out: dir, only: ['0x801D82E0,0x80613680', '0x801d82e0'] };
}

const pass = '0x801d82e0\tpass\t3\t0\t1';
const second = '0x80613680\tpass\t2\t0\t0';
function fakeRunner(calls, rows, stop) {
  return (file, args, options) => {
    const name = basename(file);
    calls.push(name);
    if (name === stop) throw new Error('failed ' + name);
    const arg = key => args[args.indexOf(key) + 1];
    if (name === 'cargo') {
      assert.deepEqual(args.slice(-4), ['-p', 'frontend', '-p', 'diff-test']);
      assert.equal(arg('--target-dir'), 'target');
    } else if (name === 'diff-test.exe') {
      assert.equal(readFileSync(arg('--filter-file'), 'utf8'), '0x801d82e0\n0x80613680\n');
      writeFileSync(arg('--out'), ['address\tstatus\tpassed\tfailed\tinvalid', ...rows].join('\r\n'));
    } else {
      assert.equal(basename(arg('-File')), 'rust-gate.ps1');
      assert.ok(args.includes('-NoBuild'));
      assert.ok(!args.includes('-Set'));
      assert.equal(options.env.NSMBW_RUST_BODIES_SKIP_FILE, undefined);
    }
  };
}

test('builds once, combines overlapping groups and runs one unfiltered gate', t => {
  const calls = [];
  const previous = process.env.NSMBW_RUST_BODIES_SKIP_FILE;
  t.after(() => {
    if (previous === undefined) delete process.env.NSMBW_RUST_BODIES_SKIP_FILE;
    else process.env.NSMBW_RUST_BODIES_SKIP_FILE = previous;
  });
  process.env.NSMBW_RUST_BODIES_SKIP_FILE = 'old-list.txt';
  runBatch(fixture(t), fakeRunner(calls, [second, pass]));
  assert.deepEqual(calls, ['cargo', 'diff-test.exe', 'powershell.exe']);
  assert.equal(process.env.NSMBW_RUST_BODIES_SKIP_FILE, 'old-list.txt');
});

test('rejects absent, duplicate or unrelated rows even when the tester exits zero', t => {
  const inputs = fixture(t);
  for (const rows of [[pass], [pass, pass], [pass, '0x80000000\tpass\t1\t0\t0']]) {
    const calls = [];
    assert.throws(() => runBatch(inputs, fakeRunner(calls, rows)), /Missing|Unexpected/);
    assert.deepEqual(calls, ['cargo', 'diff-test.exe']);
  }
});

test('a clean replay cannot erase an unresolved differential result', t => {
  const inputs = fixture(t);
  for (const result of ['FAIL\t0\t1', 'untested\t0\t0', 'suspect\t1\t0', 'pass\t0\t0', 'pass\t3\t1']) {
    const rows = [pass, '0x80613680\t' + result + '\t0'];
    assert.throws(() => runBatch(inputs, fakeRunner([], rows)), /Unresolved/);
  }
});

test('propagates build, tester and replay errors', t => {
  const inputs = fixture(t);
  for (const step of ['cargo', 'diff-test.exe', 'powershell.exe']) {
    const calls = [];
    assert.throws(() => runBatch(inputs, fakeRunner(calls, [pass, second], step)), /failed/);
    assert.equal(calls.at(-1), step);
  }
});

test('rejects invalid selections before starting a build', t => {
  const inputs = fixture(t);
  for (const only of [[], ['0x801d82e1'], ['0x801d82e0,'], ['--jobs'], ['-2145549600']]) {
    assert.throws(() => runBatch({ ...inputs, only }, () => assert.fail()), /aligned|--only/);
  }
});
