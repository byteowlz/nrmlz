import {expect, test} from 'bun:test';
import {createHash} from 'node:crypto';
import {selectRows, verifyKale, verifyRegionalSelection} from './verify.mjs';

import {fixtureRows} from '../../crates/nrmlz-wasm/js/romance.mjs';

test('mistyped handoff gate and missing rationale fail even with no reader installed', () => {
  const row = 'es-MX\t2\tdos\tphony\twhy';
  expect(fixtureRows('demo', row)).toHaveLength(1);
  expect(() => fixtureRows('demo', row.replace('phony', 'phnoy'))).toThrow('unknown handoff gate');
  expect(() => fixtureRows('demo', row.replace('why', ''))).toThrow('incomplete fixture');
});

const sha = value => createHash('sha256').update(JSON.stringify(value)).digest('hex');
const spec = {suite: 'en-demo', select: [1, 3], sha256: sha([['one', 'a'], ['three', 'c']])};
const source = '# header\nlegal\tone\ta\twhy\nlegal\ttwo\tb\twhy\nmedical\tthree\tc\twhy\n';
const selected = selectRows(spec, source);
const vocab = new Set([0, 7]);
const chunk = () => ({symbols: ['<bos>', 'a', '<eos>'], stress: [0, 1, 0], ids: [0, 7, 0]});
const plans = () => selected.map(({id, text, expected}) => ({id, text, normalized: expected, chunks: [chunk()]}));

test('selection pins inputs and expected text; ignores comments and unselected rows', () => {
  expect(selectRows(spec, source.replace('two', 'else'))).toEqual(selected);
  for (const bad of [source.replace('one', 'four'), source.replace('\ta\t', '\tx\t'), source.replace('legal', 'gap:legal')]) {
    expect(() => selectRows(spec, bad)).toThrow();
  }
});
test('reject empty, duplicate, reordered, unsafe or out-of-range selectors', () => {
  for (const select of [[], [1,1], [3,1], [0], [4], [1.5]]) expect(() => selectRows({...spec, select}, source)).toThrow();
  expect(() => selectRows({...spec, suite: '../private'}, source)).toThrow();
});
test('regional selection rejects dropped and substituted targets independently of plan hashes', () => {
  const pin = {'es-MX': {handoffs: 2, selectionSha256: sha(['a','b'])}};
  expect(() => verifyRegionalSelection({'es-MX': {...pin['es-MX'], planSha256: 'new reader'}}, pin)).not.toThrow();
  for (const bad of [{}, {'es-MX': {handoffs: 1, selectionSha256: sha(['a'])}},
    {'es-MX': {handoffs: 2, selectionSha256: sha(['a','c'])}}]) {
    expect(() => verifyRegionalSelection(bad, pin)).toThrow();
  }
});
test('valid plans yield a stable content hash and exact row count', () => {
  const result = verifyKale(selected, plans(), vocab);
  expect(result.handoffs).toBe(2);
  expect(result.planSha256).toMatch(/^[a-f0-9]{64}$/);
  expect(verifyKale(selected, plans(), vocab)).toEqual(result);
});
test('missing, duplicate, reordered, mistranscribed or misnormalized rows fail', () => {
  const p = plans();
  for (const bad of [p.slice(1), [p[0],p[0]], p.toReversed(), [{...p[0], text:'wrong'},p[1]], [{...p[0], normalized:'wrong'},p[1]]]) {
    expect(() => verifyKale(selected, bad, vocab)).toThrow();
  }
});
test('a chunk without real speech, aligned stress, or vocabulary IDs is not handoff evidence', () => {
  for (const chunks of [[], [{...chunk(), symbols:['<bos>','<eos>'], stress:[0,0]}],
    [{...chunk(), stress:[1]}], [{...chunk(), stress:[0,NaN,0]}], [{...chunk(), ids:[]}],
    [{...chunk(), ids:[0,0]}], [{...chunk(), ids:[99]}]]) {
    const p = plans(); p[0].chunks=chunks;
    expect(() => verifyKale(selected, p, vocab)).toThrow();
  }
});
