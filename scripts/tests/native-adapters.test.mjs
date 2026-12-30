import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const readRust = path => readFileSync(new URL('../../' + path, import.meta.url), 'utf8').replace(/\/\/[^\n]*/g, '');
const generated = readRust('crates/native-hooks/src/generated.rs');
const bodies = generated.match(/\bconst\s+BODIES\s*:[^=]+=\s*&\[([^\]]*)\]/)?.[1];
const row = /\(\s*0x([\da-fA-F_]+)\s*,\s*(\w+)\s*,\s*Kind\s*::\s*(\w+)\s*,?\s*\)/g;
const rows = Array.from(bodies?.matchAll(row) ?? [], ([, hex, adapter, kind]) => ({
  address: hex.replaceAll('_', '').toLowerCase(), adapter, kind,
}));

for (const [address, module, name] of [
  ['8020074c', 'runtime/bt', 'btm_switch_role'],
  ['802653d0', 'resource/archive', 'nw4r_snd_detail_axfx_impl_alloc'],
  ['80269f00', 'resource/archive', 'nw4r_snd_detail_frame_heap_dtor'],
  ['801bba30', 'runtime/os', 'on_shutdown_801bba30'],
]) {
  const adapter = 'n_' + address;

  test(adapter + ' returns the body result in r3', () => {
    const source = readRust('src/' + module + '.rs');
    const signature = source.match(new RegExp(String.raw`\bfn\s+${name}\s*\(([^)]*)\)\s*->\s*u32\s*\{`));
    assert.ok(signature, name + ' must return u32');

    // These signatures take only integer arguments, starting at r3.
    const params = signature[1].split(',').map(p => p.trim()).filter(Boolean);
    const args = params.map((p, i) => `gprs[${i + 3}]as${p.split(':')[1].trim()}`).join(',');
    const call = `nsmbw::${module.replaceAll('/', '::')}::${name}(${args})`;

    // Check both tail expressions. A discarded call followed by 0 also compiles.
    const fn = generated.match(new RegExp(String.raw`\bfn\s+${adapter}\s*\([^{}]*\)\s*->\s*u32\s*\{([^{}]*\{[^{}]*\}[^{}]*)\}`));
    assert.ok(fn, 'missing generated adapter ' + adapter);
    const body = fn[1].replace(/\s+/g, '').replace(/,\)/g, ')')
      .replace(/^let_=\(gprs,fprs\);/, '').replace(/asu32\}/, '}');
    assert.equal(body, `nsmbw::platform::with_guest_runtime(runtime,||{${call}})`);
  });

  test(adapter + ' is registered as a word return', () => {
    assert.ok(bodies, 'missing BODIES table');
    const matches = rows.filter(entry => entry.address === address);
    assert.deepEqual(matches, [{ address, adapter, kind: 'Word' }]);
  });
}
