import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const script = fileURLToPath(new URL('../cache-game.sh', import.meta.url));
const linux = { skip: process.platform !== 'linux' };

function fixture(t) {
  const cwd = mkdtempSync(join(tmpdir(), 'game cache '));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  const source = join(cwd, 'mounted disc');
  const cache = join(cwd, 'cache/local-game');
  mkdirSync(join(source, 'sys'), { recursive: true });
  for (const file of ['boot.bin', 'apploader.img', 'main.dol', 'fst.bin', 'bi2.bin']) {
    writeFileSync(join(source, 'sys', file), file);
  }
  mkdirSync(join(source, 'files'));
  writeFileSync(join(source, 'files/a b'), 'first');
  symlinkSync(source, join(cwd, 'game'));
  const run = (arg, enabled = '1') => spawnSync('bash', [script, arg], {
    cwd, encoding: 'utf8', env: { ...process.env, NSMBW_GAME_CACHE: enabled },
  });
  return { source, cache, run };
}

test('refresh copies the mounted folder, replaces stale files and works offline', linux, t => {
  const { source, cache, run } = fixture(t);
  assert.equal(run('--path').stdout.trim(), 'game');
  assert.equal(run('--refresh').status, 0);
  rmSync(join(source, 'files/a b'));
  writeFileSync(join(source, 'files/new'), 'second');
  assert.equal(readFileSync(join(cache, 'data/files/a b'), 'utf8'), 'first');
  assert.equal(run('--refresh').status, 0);
  assert.deepEqual(readdirSync(join(cache, 'data/files')), ['new']);
  rmSync(source, { recursive: true });
  assert.notEqual(run('--refresh').status, 0);
  assert.equal(run('--path').stdout.trim(), 'cache/local-game/data');
  assert.equal(run('--path', '0').stdout.trim(), 'game');
  assert.equal(readFileSync(join(cache, 'data/files/new'), 'utf8'), 'second');
  rmSync(join(cache, '.complete'));
  assert.equal(run('--path').stdout.trim(), 'game');
});

test('a linked file or incomplete source leaves the last good copy intact', linux, t => {
  const { source, cache, run } = fixture(t);
  assert.equal(run('--refresh').status, 0);
  symlinkSync('../sys/main.dol', join(source, 'files/link'));
  assert.notEqual(run('--refresh').status, 0);
  rmSync(join(source, 'files/link'));
  rmSync(join(source, 'sys/fst.bin'));
  assert.notEqual(run('--refresh').status, 0);
  assert.equal(run('--path').stdout.trim(), 'cache/local-game/data');
  assert.deepEqual(readdirSync(join(cache, '..')), ['local-game']);
  assert.equal(readFileSync(join(cache, 'data/sys/fst.bin'), 'utf8'), 'fst.bin');
});

test('never replaces an unrelated cache folder', linux, t => {
  const { cache, run } = fixture(t);
  mkdirSync(cache, { recursive: true });
  writeFileSync(join(cache, 'keep'), 'original');
  assert.notEqual(run('--refresh').status, 0);
  assert.equal(readFileSync(join(cache, 'keep'), 'utf8'), 'original');
});

test('a running game holds the active copy until it exits', linux, t => {
  const { source, cache, run } = fixture(t);
  assert.equal(run('--refresh').status, 0);
  writeFileSync(join(source, 'files/a b'), 'update');
  const locked = spawnSync('flock', ['-s', 'cache', 'bash', script, '--refresh'], {
    cwd: join(source, '..'), encoding: 'utf8', timeout: 3000,
  });
  assert.equal(locked.status, 1);
  assert.match(locked.stderr, /Close the game/);
  assert.equal(readFileSync(join(cache, 'data/files/a b'), 'utf8'), 'first');
  assert.equal(run('--refresh').status, 0);
  assert.equal(readFileSync(join(cache, 'data/files/a b'), 'utf8'), 'update');
});
