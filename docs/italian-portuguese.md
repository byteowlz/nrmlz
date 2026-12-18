# Italian and Portuguese normalization

nrmlz turns written text into words for Standard Italian (`it-IT`), European Portuguese (`pt-PT`),
and Brazilian Portuguese (`pt-BR`). Choose the locale explicitly and pass the spoken text plus the
same tag to Phony. nrmlz does not apply phoneme rules, translate vocabulary, or change dialect spelling.

| Tag | Decimal / thousands | `1.234,05` | `1.000.000.000` |
| --- | --- | --- | --- |
| `it-IT` | `,` / `.` | `milleduecentotrentaquattro virgola zero cinque` | `un miliardo` |
| `pt-PT` | `,` / `.` | `mil duzentos e trinta e quatro vírgula zero cinco` | `mil milhões` |
| `pt-BR` | `,` / `.` | `mil duzentos e trinta e quatro vírgula zero cinco` | `um bilhão` |

These are explicit accepted **input formats**, not claims that all regional sources use these separators.
Grouping requires triples after the initial one to three digits; nonbreaking and narrow nonbreaking
spaces are also accepted for grouping. Ordinary spaces between digits and malformed or foreign separator
formats are not guessed. Portable interchange can avoid grouping and choose a format before calling nrmlz.
Portuguese policies are distinct even when the grammar is shared: `16` reads `dezasseis` in `pt-PT`
and `dezesseis` in `pt-BR`; `2 km` reads `dois quilómetros` and `dois quilômetros`, respectively.

## Supported forms and limits

- Standalone cardinals below 10¹², leading signs, zero-padded standalone numbers (digit by digit),
  and decimal digits spoken individually. Italian preserves closed-compound stress (`ventitré`,
  but `ventitremila`). Arbitrary following nouns do not trigger context-based gender agreement.
- Valid Gregorian full `D/M/YYYY` and ISO `YYYY-MM-DD`; day one uses `primo` or `primeiro`.
  No two-digit years, dotted dates or US slash order. A full slash date is interpreted as DMY, so
  require ISO from sources where slash order is unknown.
- 24-hour `H:MM`, without zone, seconds or meridiem. Example: `alle 15:30` → `alle quindici e trenta`;
  `às 02:05` → `às duas horas e cinco`. The normalizer does not rewrite surrounding articles.
- Italian: `EUR` or `€` (`euro`, `centesimi`). Portuguese: `EUR` or `€` (`euros`, `cêntimos`)
  and `BRL` or `R$` (`reais`, `centavos`) in either locale. Currency never overrides the separator grammar.
  Symbols/codes can appear before or after; separate uppercase ISO codes from digits by whitespace.
  Accept zero, one or two fractional places, convert exactly and keep greater precision literal.
  Bare `$` is never guessed. No currency conversion.
- `%`, `km/h`, `km`, `m`, `cm`, `mm`, `kg`, `g`, `mg`, `l`/`L`, `ml`/`mL`, `h`, `min`, `s`,
  `°C` and `°F`. Typed integer amounts use singular/plural and applicable gender (`un'ora`, `duas horas`).
  Typed decimal units use a standalone decimal reading and plural unit. Padded money/unit amounts remain literal.
- For a mass range, write two increasing, unsigned, ungrouped amounts separated by a hyphen
  or en dash and one shared unit (`kg`, `g`, `mg`, `µg`, `μg` or `mcg`). The connector is `a`:
  Italian `2–4 mg` → `due a quattro milligrammi`, Portuguese `0,5–1 g` → `zero vírgula cinco a um grama`.

The shared Spanish/Italian/Portuguese recognizer preserves invalid or unsupported **recognized candidates**
whole. This includes ambiguous ranges, partial/invalid dates, incomplete decimals, and common URLs and emails.
Unknown currencies, notation, abbreviations, identifiers, ordinals and markup are not comprehensively classified;
a number beside an unrecognized token can still expand. There is no code switching, address/phone expansion or
Phony punctuation validation. Resolve any unsupported text before sending it to Phony.

## Rust, CLI and WASM

```rust
use nrmlz::{normalize, pt, Lang};
assert_eq!(normalize(Lang::It, "L’acqua costa 1,50 €."), "L’acqua costa un euro e cinquanta centesimi.");
assert_eq!(normalize(Lang::Pt(pt::Locale::Br), "São 16."), "São dezesseis.");
```

```bash
nrmlz it-IT 'L’acqua costa 1,50 €.'
printf '%s\n' '{"text":"São 16 e há 2 km."}' | nrmlz pt-BR --jsonl
```

```js
const it = nrmlz.normalize("it-IT", "L’acqua costa 1,50 €.");
const pt = nrmlz.normalize("pt-PT", "A garrafa d’água custa 1,50 €.");
const itIds = JSON.parse(phony.phonemizeItalian(it, "it-IT")).ids;
const ptIds = JSON.parse(phony.phonemizePortuguese(pt, "pt-PT")).ids;
```

Rust/WASM accept ASCII case and underscore aliases and expose canonical tags through `Lang::tag()` in Rust.
CLI subcommands accept canonical or lowercase hyphenated forms, arguments, line input, `--whole` and `--jsonl`.
Bare `it`, bare `pt`, other regions and extra subtags are errors. Incremental `--stream` and WASM `Stream`
remain German-only. `normalizeWith` and explicit lexicons use the same language rules. `Profile` still controls
lexicon precedence, but Articulino settings and DE/EN speech styles do not alter Italian/Portuguese rules.

Input is composed to NFC before rule/lexicon matching. Ordinary normalization preserves accents, both straight
and curly apostrophes, and surrounding punctuation/whitespace without adding sentence punctuation. Deliberate
`--tts-safe` typography folding is separate; final default-profile lexicon output keeps its original bytes.

## Verification

`tests/gold/it-pt.tsv` defines literal acceptance fixtures with per-row rationale. Both Bun and Node check Node
and web nrmlz bindings. To additionally verify the matching Phony outputs, build the Phony Node WASM
package with its Spanish, Italian and Portuguese exports in a separate directory and run:

```bash
PHONY_NODE_PKG=/path/to/phony-node CARGO_TARGET_DIR="$PWD/target/romance/cargo" \
  just wasm target/romance/node target/romance/web
```

The marked fixtures check the `italian-it-standard-v1`, `portuguese-pt-orthography-v1`, and
`portuguese-br-orthography-v1` routes and nonempty `kokoro-v1` IDs. This is authored text/ABI
verification, not independent linguistic assessment or acoustic voice qualification.
