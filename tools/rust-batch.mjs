// Windows: build the current working tree once, check a union of changed
// link addresses, then run the standard all-body replay on that same build.
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';

const root = fileURLToPath(new URL('../', import.meta.url));
const usage = "node tools/rust-batch.mjs --game DIR --rels DIR --seed DIR --out DIR --only '0x8020074c,0x80269f00' [--only ...]";

export function runBatch({ game, rels, seed, out, only }, run = execFileSync) {
  if (!game || !rels || !seed || !out || !only?.length) throw new Error(usage);
  const addresses = new Set();
  for (const group of only) {
    for (const token of group.split(',')) {
      const pc = token.trim().toLowerCase();
      if (!/^0x[0-9a-f]{7}[048c]$/.test(pc)) throw new Error('Expected aligned 0x-prefixed link addresses');
      addresses.add(pc);
    }
  }
  const dol = resolve(game, 'sys', 'main.dol');
  const modules = ['d_profileNP', 'd_basesNP', 'd_enemiesNP', 'd_en_bossNP'];
  for (const path of [dol, ...modules.map(name => resolve(rels, name + '.elf')),
    resolve(seed, 'banner.bin'), resolve(seed, 'wiimj2d.sav')]) {
    if (!statSync(path).isFile()) throw new Error('Expected a file at ' + path);
  }

  mkdirSync(out, { recursive: true });
  const dir = mkdtempSync(resolve(out, 'batch-'));
  const filter = join(dir, 'addresses.txt');
  const report = join(dir, 'diff.tsv');
  writeFileSync(filter, [...addresses].join('\n') + '\n');
  console.log('Batch results in ' + dir);

  // rust-gate.ps1 reads target/quick. Keep stale bisection settings and
  // coverage skip lists out of its process without editing the caller's env.
  const env = Object.fromEntries(Object.entries(process.env).filter(([key]) =>
    !/^NSMBW_RUST_(BODIES|LOCKSTEP_REPLAY)(_|$)/i.test(key)));
  const options = { cwd: root, env, stdio: 'inherit' };
  run('cargo', ['build', '--locked', '--profile', 'quick', '--target-dir', 'target',
    '-p', 'frontend', '-p', 'diff-test'], options);
  run(join(root, 'target', 'quick', 'diff-test.exe'), ['--dol', dol, '--rels', resolve(rels),
    '--filter-file', filter, '--out', report, '--seeds', '40'], options);

  // The tester can exit successfully even when a row failed or a requested
  // address was absent from the registration table.
  const [header, ...rows] = readFileSync(report, 'utf8').trimEnd().split(/\r?\n/);
  if (!header.startsWith('address\tstatus\tpassed\tfailed\t')) throw new Error('Invalid diff-test header');
  const missing = new Set(addresses);
  const problems = [];
  for (const row of rows) {
    const [pc, status, passed, failed] = row.split('\t');
    if (!missing.delete(pc)) throw new Error('Unexpected or duplicate diff-test row for ' + pc);
    if (status !== 'pass' || !/^[1-9]\d*$/.test(passed) || failed !== '0') problems.push(pc + ' ' + status);
  }
  if (missing.size) throw new Error('Missing diff-test rows for ' + [...missing].join(', '));

  run('powershell.exe', ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'RemoteSigned',
    '-File', join(root, 'scripts', 'rust-gate.ps1'),
    '-Game', resolve(game), '-Seed', resolve(seed), '-Out', dir, '-Budget', '16', '-NoBuild'], options);
  if (problems.length) throw new Error('Unresolved diff-test rows: ' + problems.join(', '));
  console.log('Batch passed for ' + addresses.size + ' differential rows and the standard replay.');
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { values } = parseArgs({ options: {
    game: { type: 'string' }, rels: { type: 'string' }, seed: { type: 'string' },
    out: { type: 'string' }, only: { type: 'string', multiple: true }, help: { type: 'boolean' },
  } });
  if (values.help) console.log(usage);
  else runBatch(values);
}
