// Local synthetic legal/medical handoff gate. No benchmark inputs, service, downloads or model calls.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {parseArgs} from 'node:util';
import {checkRegionalDomainHandoffs} from '../../crates/nrmlz-wasm/js/romance.mjs';

const sha = value => createHash('sha256').update(value).digest('hex');
const jsonl = text => text.trim().split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line));
const options = ['nrmlz-web', 'regional-phony', 'reader-dir', 'assets', 'kale-config'];
const usage = `Usage: just domain-handoff ${options.map(key => `--${key} PATH`).join(' ')}\nRun trusted local English/German plan readers and six regional Phony profiles on synthetic domain fixtures. Prints a JSON evidence report; never generates audio.`;

export function selectRows(spec, source) {
  assert.match(spec.suite, /^(de|en)-[a-z]+(?:-[a-z]+)*$/);
  assert.ok(Array.isArray(spec.select) && spec.select.length > 0, `${spec.suite}: empty selection`);
  const lines = source.split(/\r?\n/).filter(line => line && !line.startsWith('#'));
  const rows = spec.select.map((n, i) => {
    assert.ok(Number.isInteger(n) && n > (i ? spec.select[i - 1] : 0) && n <= lines.length, `${spec.suite}: invalid selection ${n}`);
    const [cls, text, expected, why] = lines[n - 1].split('\t');
    assert.ok(!cls.startsWith('gap:') && text && expected && why, `${spec.suite}:${n}: not a checked target`);
    return {id: `${spec.suite}:${n}`, text, expected};
  });
  assert.equal(sha(JSON.stringify(rows.map(r => [r.text, r.expected]))), spec.sha256, `${spec.suite}: selected targets changed`);
  return rows;
}

export function verifyKale(selected, result, vocabulary) {
  assert.ok(selected.length > 0 && result.length === selected.length, 'incomplete plan output');
  for (const [i, row] of result.entries()) {
    const target = selected[i];
    assert.equal(row.id, target.id, 'missing, reordered or duplicate plan');
    assert.equal(row.text, target.text, row.id);
    assert.equal(row.normalized, target.expected, row.id);
    assert.ok(Array.isArray(row.chunks) && row.chunks.length > 0, `${row.id}: no chunks`);
    for (const c of row.chunks) {
      assert.ok(Array.isArray(c.symbols) && c.symbols.length && c.symbols.every(s => typeof s === 'string' && s.length), `${row.id}: missing symbols`);
      assert.ok(c.symbols.some(s => !s.startsWith('<') && /\p{L}/u.test(s)), `${row.id}: no speech symbols`);
      assert.ok(Array.isArray(c.stress) && c.stress.length === c.symbols.length && c.stress.every(Number.isInteger), `${row.id}: invalid stress`);
      assert.ok(Array.isArray(c.ids) && c.ids.some(id => id > 0) && c.ids.every(id => Number.isInteger(id) && vocabulary.has(id)), `${row.id}: invalid vocabulary IDs`);
    }
  }
  return {handoffs: selected.length, planSha256: sha(JSON.stringify(result.map(r => [r.id, r.chunks])))};
}

function checkReader(tag, cfg, selected, vocabulary) {
  const name = tag === 'de' ? 'german' : 'english';
  const reader = join(cfg['reader-dir'], `${name}-plans.mjs`);
  // Array arguments, no shell. The reader receives only selected synthetic written text, not the oracle.
  const input = selected.map(({id, text}) => JSON.stringify({id, text})).join('\n') + '\n';
  const stdout = execFileSync(process.execPath, [reader, '--assets', cfg.assets, '--phony', cfg.assets,
    '--kale', cfg['kale-config'], '--nrmlz', cfg['nrmlz-web']], {input, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024, timeout: 120000});
  return {...verifyKale(selected, jsonl(stdout), vocabulary), readerSha256: sha(readFileSync(reader))};
}

export function verifyRegionalSelection(locales, expected) {
  const targets = Object.fromEntries(Object.entries(locales).map(([tag, {handoffs, selectionSha256}]) =>
    [tag, {handoffs, selectionSha256}]));
  assert.deepEqual(targets, expected, 'regional handoff selection changed; review added, removed or downgraded targets');
}

function fileHashes(dir, files) {
  return Object.fromEntries(files.map(f => [f, sha(readFileSync(join(dir, f)))]));
}

async function run(cfg) {
  const list = readFileSync(new URL('./selection.jsonl', import.meta.url), 'utf8');
  const suites = jsonl(list);
  const names = new Set();
  const selected = {de: [], en: []};
  for (const spec of suites) {
    assert.match(spec.suite, /^(de|en)-[a-z]+(?:-[a-z]+)*$/);
    assert.ok(!names.has(spec.suite), `duplicate suite: ${spec.suite}`);
    names.add(spec.suite);
    const source = readFileSync(new URL(`../../tests/gold/${spec.suite}.tsv`, import.meta.url), 'utf8');
    selected[spec.suite.slice(0, 2)].push(...selectRows(spec, source));
  }
  const config = readFileSync(cfg['kale-config']);
  const vocabulary = new Set(Object.values(JSON.parse(config).vocabulary.vocab));
  const locales = Object.fromEntries(Object.entries(selected).map(([tag, rows]) => [tag, checkReader(tag, cfg, rows, vocabulary)]));
  const api = await import(pathToFileURL(join(cfg['nrmlz-web'], 'nrmlz_wasm.js')).href);
  api.initSync({module: readFileSync(join(cfg['nrmlz-web'], 'nrmlz_wasm_bg.wasm'))});
  const phony = await import(pathToFileURL(join(cfg['regional-phony'], 'phony_wasm.js')).href);
  const regional = checkRegionalDomainHandoffs(api, phony);
  verifyRegionalSelection(regional, JSON.parse(readFileSync(new URL('./regional-selection.json', import.meta.url), 'utf8')));
  Object.assign(locales, regional);
  assert.equal(Object.keys(locales).length, 8, 'incomplete locale coverage');
  return {schema: 'nrmlz.domain-handoff.v1', locales, selectionSha256: sha(list), assets: {
    nrmlz: fileHashes(cfg['nrmlz-web'], ['nrmlz_wasm.js', 'nrmlz_wasm_bg.wasm']),
    regional: fileHashes(cfg['regional-phony'], ['phony_wasm.js', 'phony_wasm_bg.wasm']),
    browser: fileHashes(cfg.assets, ['phony_wasm.js', 'phony_wasm_bg.wasm', 'frontend.json', 'english.lex', 'german.lex', 'models.safetensors']),
    kaleConfigSha256: sha(config),
  }};
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const {values} = parseArgs({options: {...Object.fromEntries(options.map(k => [k, {type: 'string'}])), help: {type: 'boolean'}}});
  if (values.help) console.log(usage);
  else {
    for (const key of options) { assert.ok(values[key], `missing --${key}\n${usage}`); values[key] = resolve(values[key]); }
    console.log(JSON.stringify(await run(values), null, 2));
  }
}
