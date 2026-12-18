import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const suites = [
  ["Spanish", "es", ["es-ES", "es-MX", "es-AR"]],
  ["Spanish morphology", "es-morphology", ["es-ES", "es-MX", "es-AR"]],
  ["Italian/Portuguese", "it-pt", ["it-IT", "pt-PT", "pt-BR"]],
  ["Regional legal/medical", "romance-legal-medical", ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"]],
  ["Regional clinical values", "romance-clinical-values", ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"]],
  ["Regional instrument identities", "romance-instrument-ids", ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"]],
  ["Regional article suffixes", "romance-article-suffixes", ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"]],
  ["Regional dose rates", "romance-dose-rates", ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"]],
  ["Regional route fields", "romance-route-fields", ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"]],
  ["Regional measured volumes", "romance-measured-volumes", ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"]],
  ["Regional mass ranges", "romance-mass-ranges", ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"]],
  ["Regional concentration limits", "romance-concentration-limits", ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"]],
  ["Regional concentrations", "romance-concentrations", ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"]],
];
const routes = {
  "es-ES": ["phonemizeSpanish", "spanish-es-yeismo-v1"],
  "es-MX": ["phonemizeSpanish", "spanish-mx-yeismo-v1"],
  "es-AR": ["phonemizeSpanish", "spanish-ar-rioplatense-sheismo-v1"],
  "it-IT": ["phonemizeItalian", "italian-it-standard-v1"],
  "pt-PT": ["phonemizePortuguese", "portuguese-pt-orthography-v1"],
  "pt-BR": ["phonemizePortuguese", "portuguese-br-orthography-v1"],
};

function readPlan(phony, tag, text, context) {
  const [fn, profile] = routes[tag];
  let out;
  try {
    out = JSON.parse(phony[fn](text, tag));
  } catch (cause) {
    throw new Error(`reader rejected ${context}`, {cause});
  }
  assert.equal(out.locale, tag, context);
  assert.equal(out.pronunciation_profile, profile, context);
  assert.equal(out.vocabulary, "kokoro-v1", context);
  assert.ok(typeof out.phonemes === "string" && out.phonemes.trim().length, context);
  assert.ok(Array.isArray(out.ids) && out.ids.some(id => id > 0) && out.ids.every(id => Number.isInteger(id) && id >= 0), context);
  return out;
}

export function fixtureRows(file, source) {
  return source.split(/\r?\n/).filter(line => line && !line.startsWith("#")).map(line => {
    const row = line.split("\t");
    assert.ok(row.length === 5 && row.every(field => field.trim().length), `${file}: incomplete fixture`);
    assert.ok(["text", "phony"].includes(row[3]), `${file}: unknown handoff gate ${row[3]}`);
    return row;
  });
}

function verifyFixtures(api, phony, [name, file, tags], options) {
  const {label, collect, log = console.log} = options;
  const rows = fixtureRows(file, readFileSync(new URL(`../../../tests/gold/${file}.tsv`, import.meta.url), "utf8"));
  let nrmlzCount = 0;
  let phonyCount = 0;
  for (const [selector, input, expected, gate] of rows) {
    const locales = tags.filter(tag => selector === "*" || selector === tag || (selector === "pt" && tag.startsWith("pt-")));
    assert.ok(locales.length, `unknown fixture locale: ${selector}`);
    for (const tag of locales) {
      const context = `${label} ${tag}: ${input}`;
      const actual = api.normalize(tag, input);
      assert.equal(actual, expected, context);
      nrmlzCount++;
      if (phony && gate === "phony") {
        const out = readPlan(phony, tag, actual, `${file}: ${context}`);
        collect?.(tag, [file, input, actual, out.pronunciation_profile, out.phonemes, out.ids]);
        phonyCount++;
      }
    }
  }
  log(`ok   ${label} ${name}: ${nrmlzCount} locale cases; ${phony ? `${phonyCount} Phony handoffs` : "Phony handoff skipped (PHONY_NODE_PKG unset)"}`);
}

// Only explicitly marked handoffs count. Literal-only control rows still pass exact text checks.
export function checkRegionalDomainHandoffs(api, phony) {
  assert.ok(phony, "a real regional Phony package is required");
  const evidence = new Map(Object.keys(routes).map(tag => [tag, {selected: [], hash: createHash("sha256")}]));
  for (const suite of suites.filter(([, file]) => file.startsWith("romance-"))) {
    verifyFixtures(api, phony, suite, {label: "domain", log() {}, collect(tag, row) {
      const entry = evidence.get(tag);
      entry.selected.push(JSON.stringify(row.slice(0, 3)));
      entry.hash.update(JSON.stringify(row) + "\n");
    }});
  }
  return Object.fromEntries([...evidence].map(([tag, {selected, hash}]) => {
    assert.ok(selected.length > 0, `no regional handoffs for ${tag}`);
    const selectionSha256 = createHash("sha256").update(selected.sort().join("\n")).digest("hex");
    return [tag, {handoffs: selected.length, selectionSha256, planSha256: hash.digest("hex"), profile: routes[tag][1]}];
  }));
}

export async function checkRomance(api, label) {
  const pkg = process.env.PHONY_NODE_PKG;
  const phony = pkg && await import(join(resolve(pkg), "phony_wasm.js"));
  for (const suite of suites) verifyFixtures(api, phony, suite, {label});
  assert.equal(api.normalize("ES_ar", "¡Lleva\u0301 2 pingu\u0308inos!"), "¡Llevá dos pingüinos!");
  assert.equal(api.normalize("IT_it", "L’acqua e\u0300 qui: 1,50 €."), "L’acqua è qui: un euro e cinquanta centesimi.");
  assert.equal(api.normalize("PT_pt", "São 16."), "São dezasseis.");
  assert.equal(api.normalize("PT_br", "São 16."), "São dezesseis.");
  assert.equal(api.normalizeWith("es-MX", "20.50 USD", "reference", true, true),
    "veinte dólares estadounidenses con cincuenta centavos");
  assert.equal(api.normalizeWith("pt-BR", "R$1,50", "reference", true, true),
    "um real e cinquenta centavos");
  for (const tag of ["es", "es-419", "es-UY", "es-AR-extra", "it", "it-CH", "pt", "pt-AO", "pt-BR-extra"]) {
    assert.throws(() => api.normalize(tag, "5"), /unknown language/);
  }
  const lex = api.Lexicon.fromTsv("pesos\t12 pesos");
  try {
    assert.equal(lex.normalize("es-AR", "Pagá 5 ARS y 10 pesos."),
      "Pagá cinco pesos argentinos y diez 12 pesos.");
  } finally {
    lex.free();
  }
}
