// Smoke test of the WebAssembly build under bun or Node: `bun crates/nrmlz-wasm/js/smoke.mjs`.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join, resolve } from "node:path";
import { checkRomance } from "./romance.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const pkg = resolve(process.env.NRMLZ_NODE_PKG ?? join(here, "..", "pkg"));
const webPkg = resolve(process.env.NRMLZ_WEB_PKG ?? join(here, "..", "pkg-web"));
const { normalize, normalizeWith, warmUp, version, Lexicon, Stream } = await import(join(pkg, "nrmlz_wasm.js"));

let failed = 0;
function eq(got, want, what) {
  if (got !== want) {
    failed++;
    console.error(`FAIL ${what}\n  want ${JSON.stringify(want)}\n  got  ${JSON.stringify(got)}`);
  } else {
    console.log(`ok   ${what}`);
  }
}

// Literal decomposed input: no browser-side Unicode preprocessing masks Rust regressions.
function canonicalChecks(api, target) {
  for (const [nfc, nfd] of [
    ["fünf", "fu\u0308nf"],
    ["Wörter", "Wo\u0308rter"],
    ["Grüße für Schüler.", "Gru\u0308ße fu\u0308r Schu\u0308ler."],
    ["Wertschöpfung [en]five books[/en].", "Wertscho\u0308pfung [en]five books[/en]."],
  ]) {
    eq(api.normalize("de", nfd), api.normalize("de", nfc), `${target} canonical: ${nfc}`);
  }
  eq(api.normalizeWith("de", "fu\u0308nf", "reference"), "fu\u0308enn eff.", `${target} reference uncomposed`);
  const canonicalLex = api.Lexicon.fromJson('{"terms":{"Wörter":"Gru\\u0308ße 7"}}');
  for (const stage of ["before", "after"]) {
    canonicalLex.setStage(stage);
    eq(canonicalLex.normalize("de", "Wo\u0308rter!"), "Gru\u0308ße 7!", `${target} canonical lexicon ${stage}, final bytes`);
  }
  const stream = new api.Stream();
  let out = "";
  for (const ch of "Gru\u0308ße fu\u0308r Schu\u0308ler.") out += stream.push(ch);
  out += stream.flush();
  eq(out, "Grüße für Schüler.", `${target} canonical stream across combining marks`);
}
function phoneGroupChecks(api, target) {
  for (const [input, expected] of [
    ["Ruf unter 642-71826354-02 an.", "Ruf unter sechs vier zwei, sieben eins acht zwei sechs drei fünf vier, null zwei an."],
    ["0642-71826354-002", "null sechs vier zwei, sieben eins acht zwei sechs drei fünf vier, null null zwei."],
    ["642-00-02", "sechs vier zwei, null null, null zwei."],
    ["Kennung 642-07-0002", "Kennung sechs vier zwei, null sieben, null null null zwei."],
    ["7-2-1", "sieben, zwei, eins."],
    ["8-12", "acht bis zwölf."],
    ["2024-06-02", "zweiter Juni zweitausendvierundzwanzig."],
  ]) eq(api.normalize("de", input), expected, `${target} hyphen groups: ${input}`);
  eq(api.normalizeWith("de", "Ruf unter 642-71826354-02 an.", "reference"),
    "Ruf unter sechshundertzweiundvierzig bis einundsiebzig Millionen achthundertsechsundzwanzigtausenddreihundertvierundfünfzig bis null zwei an.",
    `${target} frozen hyphen groups`);
}
canonicalChecks({ normalize, normalizeWith, Lexicon, Stream }, "nodejs");
phoneGroupChecks({ normalize, normalizeWith }, "nodejs");

let t = performance.now();
warmUp();
const warm = performance.now() - t;

// the same six number sentences the browser runtime failed on, against the Python reference outputs
const cases = JSON.parse(readFileSync(join(here, "cases.json"), "utf8"));
for (const c of cases) {
  eq(normalizeWith("de", c.text, "reference"), c.expected, `reference: ${c.text}`);
  eq(normalize("de", c.text), c.expected.replaceAll("Komma,", "Komma"), `nrmlz: ${c.text}`);
}
eq(normalize("en", "It costs $5.50 and weighs 3 kg."), "It costs five dollars and fifty cents and weighs three kilograms.", "English");
eq(normalize("de", "Dichte in kg/m³."), "Dichte in Kilogramm pro Kubikmeter.", "unit without number");
eq(normalizeWith("de", "3,5 kg.", "nrmlz", true), "drei Komma, fünf Kilogramm.", "pause opt-in");
const finalLexicon = Lexicon.fromJson('{"terms":{"OK":"Okay 7"}}');
eq(finalLexicon.normalize("de", "OK!"), "Okay 7!", "lexicon is final");
eq(normalize("de", "Hier [en]5 books[/en]."), "Hier [en]five books[/en].", "code switching");

const lex = Lexicon.fromJson('{"terms": {"Kubernetes": "Kubernetis"}}');
eq(lex.normalize("de", "Kubernetes auf 3 Knoten."), "Kubernetis auf drei Knoten.", "lexicon before");
lex.setStage("after");
eq(lex.normalize("de", "Kubernetes 2"), "Kubernetis zwei.", "lexicon after");

const s = new Stream();
let streamed = "";
for (const ch of "Er kommt am 3. Mai um 9:05 Uhr. Dann z. B. weiter.") streamed += s.push(ch);
streamed += s.flush();
eq(streamed, "Er kommt am dritten Mai um neun Uhr fünf. Dann zum Beispiel weiter.", "stream");

let threw = false;
try { normalize("xx", "a"); } catch { threw = true; }
eq(threw, true, "unknown language throws");

const text = cases.map((c) => c.text).join(" ");
const n = 200;
t = performance.now();
for (let i = 0; i < n; i++) normalize("de", text);
const per = (performance.now() - t) / n / cases.length;
console.log(`nrmlz-wasm ${version()}: warm-up ${warm.toFixed(1)} ms, ${per.toFixed(3)} ms per sentence`);
if (failed) {
  console.error(`${failed} failed`);
  process.exit(1);
}

// The browser build (pkg-web, --target web) loads from bytes too.
const web = await import(join(webPkg, "nrmlz_wasm.js"));
web.initSync({ module: readFileSync(join(webPkg, "nrmlz_wasm_bg.wasm")) });
if (web.normalize("de", "am 3. Mai") !== "am dritten Mai.") {
  console.error("FAIL web build");
  process.exit(1);
}
console.log("ok   web build (initSync)");
canonicalChecks(web, "web");
phoneGroupChecks(web, "web");
const pauseRows = readFileSync(join(here, "../../../tests/prosody/de-pause-audit.jsonl"), "utf8")
  .trimEnd().split(/\r?\n/).map(line => JSON.parse(line));
for (const row of pauseRows) {
  eq(normalize("de", row.text), row.normalized, `nodejs pause audit: ${row.id}`);
  eq(web.normalize("de", row.text), row.normalized, `web pause audit: ${row.id}`);
}
await checkRomance({ normalize, normalizeWith, Lexicon }, "nodejs");
await checkRomance(web, "web");
if (failed) process.exit(1);
// All committed, independently authored gold cases through the web bindings as well.
let gold = 0;
for (const lang of ["de", "en"]) {
  const path = join(here, "../../../tests/gold", `${lang}.tsv`);
  const inputs = [];
  for (const line of readFileSync(path, "utf8").split(/\r?\n/)) {
    if (!line || line.startsWith("#")) continue;
    const [cls, input, expected] = line.split("\t");
    if (cls.startsWith("gap:")) continue;
    const got = web.normalize(lang, input);
    if (got !== expected) { console.error(`FAIL web gold ${lang}/${cls}: ${input}`); process.exit(1); }
    gold++;
    inputs.push(input);
  }
  const begin = performance.now();
  for (let i = 0; i < 10; i++) for (const input of inputs) web.normalize(lang, input);
  console.log(`web ${lang}: ${((performance.now() - begin) / inputs.length / 10).toFixed(3)} ms/text (${inputs.length} gold inputs)`);
}
console.log(`ok   ${gold} web gold cases`);

for (const [label, api] of [["nodejs", { normalize }], ["web", web]]) {
  const sets = ["legal-medical", "scoped-readings", "citation-identities", "clinical-values", "dose-rates", "record-boundaries", "concentrations", "route-fields", "concentration-limits", "measured-volumes"];
  const localeSets = sets.flatMap(domain => ["de", "en"].map(lang => [lang, domain]));
  for (const [lang, domain] of [...localeSets, ["en", "network-boundaries"], ["en", "measurements"], ["en", "state-zip"], ["en", "context-readings"], ["en", "hourly-fields"], ["de", "gazette"], ["de", "code-shapes"], ["en", "reporters"]]) {
    const path = join(here, "../../../tests/gold", `${lang}-${domain}.tsv`);
    let checked = 0;
    let gaps = 0;
    for (const line of readFileSync(path, "utf8").split(/\r?\n/)) {
      if (!line || line.startsWith("#")) continue;
      const [cls, input, expected] = line.split("\t");
      const got = api.normalize(lang, input);
      if (cls.startsWith("gap:")) {
        if (got === expected) {
          console.error(`FAIL ${label} ${lang}: ${input} now matches; remove the gap: marker`);
          failed++;
        }
        gaps++;
      } else {
        eq(got, expected, `${label} ${lang} ${domain}: ${input}`);
        checked++;
      }
    }
    console.log(`${label} ${lang} ${domain}: ${checked} checked, ${gaps} known gaps`);
  }
}
if (failed) process.exit(1);
