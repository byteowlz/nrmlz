import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const suites = [
  ["Spanish", "es", ["es-ES", "es-MX", "es-AR"]],
  ["Italian/Portuguese", "it-pt", ["it-IT", "pt-PT", "pt-BR"]],
];
const routes = {
  "es-ES": ["phonemizeSpanish", "spanish-es-yeismo-v1"],
  "es-MX": ["phonemizeSpanish", "spanish-mx-yeismo-v1"],
  "es-AR": ["phonemizeSpanish", "spanish-ar-rioplatense-sheismo-v1"],
  "it-IT": ["phonemizeItalian", "italian-it-standard-v1"],
  "pt-PT": ["phonemizePortuguese", "portuguese-pt-orthography-v1"],
  "pt-BR": ["phonemizePortuguese", "portuguese-br-orthography-v1"],
};

function verifyFixtures(api, label, phony, [name, file, tags]) {
  const rows = readFileSync(new URL(`../../../tests/gold/${file}.tsv`, import.meta.url), "utf8")
    .split(/\r?\n/).filter(line => line && !line.startsWith("#")).map(line => line.split("\t"));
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
        const [fn, profile] = routes[tag];
        const out = JSON.parse(phony[fn](actual, tag));
        assert.equal(out.locale, tag, context);
        assert.equal(out.pronunciation_profile, profile, context);
        assert.equal(out.vocabulary, "kokoro-v1", context);
        assert.ok(out.phonemes.length && out.ids.length && out.ids.every(Number.isInteger), context);
        phonyCount++;
      }
    }
  }
  console.log(`ok   ${label} ${name}: ${nrmlzCount} locale cases; ${phony ? `${phonyCount} Phony handoffs` : "Phony handoff skipped (PHONY_NODE_PKG unset)"}`);
}

export async function checkRomance(api, label) {
  const pkg = process.env.PHONY_NODE_PKG;
  const phony = pkg && await import(join(resolve(pkg), "phony_wasm.js"));
  for (const suite of suites) verifyFixtures(api, label, phony, suite);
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
