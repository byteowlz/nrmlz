// Real headless Chrome with pinned local reader assets; no server or audio render.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {parseArgs} from 'node:util';

const options = ['nrmlz-web', 'assets', 'kale-config', 'playwright'];
const {values} = parseArgs({options: {...Object.fromEntries(options.map(k => [k, {type: 'string'}])), 'native-plans': {type: 'string'}, help: {type: 'boolean'}}});
if (values.help) {
  console.log(`Usage: just pause-audit ${options.map(key => `--${key} PATH`).join(' ')} [--native-plans JSONL]\n--playwright: installed Playwright's index.mjs. Uses installed Google Chrome.`);
  process.exit(0);
}
for (const key of options) assert.ok(values[key], `missing --${key}; see --help`);
const {chromium} = await import(pathToFileURL(resolve(values.playwright)).href);
const rows = readFileSync(new URL('../../tests/prosody/de-pause-audit.jsonl', import.meta.url), 'utf8')
  .trimEnd().split(/\r?\n/).map(line => JSON.parse(line));
const assetPaths = new Map([
  ...['nrmlz_wasm.js', 'nrmlz_wasm_bg.wasm'].map(file => [file, join(values['nrmlz-web'], file)]),
  ...['phony_wasm.js', 'phony_wasm_bg.wasm', 'frontend.json', 'german.lex', 'models.safetensors'].map(file => [file, join(values.assets, file)]),
  ['config.json', values['kale-config']],
]);
const digest = value => createHash('sha256').update(value).digest('hex');
const allowed = new Map([...assetPaths].map(([key, path]) => [key, readFileSync(path)]));
const browser = await chromium.launch({channel: 'chrome', headless: true});
try {
  const page = await browser.newPage({serviceWorkers: 'block'});
  await page.route('**/*', route => {
    const url = new URL(route.request().url());
    if (url.origin !== 'http://pause-audit.test') return route.abort();
    if (url.pathname === '/') return route.fulfill({contentType: 'text/html', body: '<!doctype html><title>Local pause audit</title>'});
    const key = url.pathname.slice(1);
    const body = allowed.get(key);
    if (!body) return route.abort();
    const contentType = key.endsWith('.js') ? 'text/javascript' : 'application/octet-stream';
    return route.fulfill({body, contentType});
  });
  await page.goto('http://pause-audit.test/');
  const plans = await page.evaluate(async rows => {
    const nrmlz = await import('/nrmlz_wasm.js');
    const phony = await import('/phony_wasm.js');
    const fetchFile = async name => {
      const response = await fetch('/' + name);
      if (!response.ok) throw Error(`local fixture asset ${name}: ${response.status}`);
      return response;
    };
    const bytes = async name => new Uint8Array(await (await fetchFile(name)).arrayBuffer());
    await nrmlz.default({module_or_path: await bytes('nrmlz_wasm_bg.wasm')});
    await phony.default({module_or_path: await bytes('phony_wasm_bg.wasm')});
    const reader = phony.Phony.fromPacked(await (await fetchFile('frontend.json')).text(), await bytes('german.lex'));
    reader.loadModels(await bytes('models.safetensors'));
    const {vocabulary} = await (await fetchFile('config.json')).json();
    return rows.map(({id, text}) => {
      const normalized = nrmlz.normalize('de', text);
      const plan = reader.phonemize(normalized, 'de', '[]');
      const chunks = JSON.parse(phony.sentencePlan(plan, 128)).map(part => ({
        symbols: part.symbols, stress: part.stress, ids: Array.from(phony.toKale(JSON.stringify(part), JSON.stringify(vocabulary))),
      }));
      return {id, normalized, chunks};
    });
  }, rows);
  const vocab = JSON.parse(allowed.get('config.json')).vocabulary.vocab;
  const validIds = new Set(Object.values(vocab));
  assert.equal(plans.length, rows.length);
  for (const [i, plan] of plans.entries()) {
    const row = rows[i];
    assert.equal(plan.id, row.id);
    assert.equal(plan.normalized, row.normalized, row.id);
    const cues = plan.chunks.map(chunk => chunk.symbols.filter(s => /^[;:,.()!?/—-]$/u.test(s)));
    assert.deepEqual(cues, row.cues, row.id);
    for (const [n, chunk] of plan.chunks.entries()) {
      assert.equal(chunk.symbols.length, chunk.stress.length, row.id);
      assert.ok(chunk.ids.some(id => id > 0) && chunk.ids.every(id => validIds.has(id)), row.id);
      assert.ok(cues[n].every(cue => chunk.ids.includes(vocab[cue])), `${row.id}: cue did not reach Kale IDs`);
    }
  }
  const native = values['native-plans'] && readFileSync(values['native-plans'], 'utf8');
  if (native) {
    const rows = native.trimEnd().split(/\r?\n/).map(line => JSON.parse(line));
    assert.deepEqual(plans, rows, 'native and browser text or plans differ');
  }
  console.log(JSON.stringify({browser: browser.version(), nativePlanSha256: native ? digest(native) : null,
    assets: Object.fromEntries([...allowed].map(([key, value]) => [key, digest(value)])), plans}, null, 2));
} finally {
  await browser.close();
}
