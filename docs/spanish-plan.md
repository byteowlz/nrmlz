# Spanish normalization: explicit regional contract

This is a bounded first slice for TTS, independently authored. It produces Spanish words, not phonemes.
Choose a locale based on the **written input's** conventions. For the supported one-to-one handoff, pass
that tag and the normalized text to Phony's matching Kokoro pronunciation profile. nrmlz does not
translate vocabulary, rewrite dialect forms or implement pronunciation rules. Selecting a locale does
not qualify a voice's accent.

| Locale | Decimal / thousands | `1.023` | Full slash date |
| --- | --- | --- | --- |
| `es-ES` | `,` / `.` | `mil veintitrés` | `4/5/2026` = 4 May |
| `es-MX` | `.` / `,` | `uno punto cero dos tres` | `4/5/2026` = 4 May |
| `es-AR` | `,` / `.` | `mil veintitrés` | `4/5/2026` = 4 May |

These are accepted input grammars, not claims that all writers in a country use only those formats.
Group exactly three digits after the initial one to three digits, or use no grouping. NBSP and
narrow NBSP may group triples in all three locales; ordinary spaces between digits are ambiguous.
There is no automatic locale or separator fallback. For mixed-source data, route or canonicalize it
before calling nrmlz. Require ISO `YYYY-MM-DD` from sources whose slash date order cannot be established.

## Supported first slice

- Standalone cardinals `0` through `999999999999` (long scale), decimal digits spoken individually,
  a leading `+`, `-`, or `−`, and digit readings for leading-zero plain numbers. Standalone
  cardinals do not infer the grammatical gender or role of an arbitrary following noun.
- Valid Gregorian `D/M/YYYY` and ISO `YYYY-MM-DD`, with common spelled month names. Day one is read
  as `uno` in all profiles. Bare years use cardinals. Common already-written date words stay put.
- `H:MM` in 24-hour notation, `00:00` through `23:59`, without seconds, a zone, or a meridiem.
  Examples: `a la 01:05` → `a la una y cinco`, `a las 21:00` → `a las veintiuna en punto`.
  Say `a la`/`a las` in the source if wanted; nrmlz does not inflect surrounding prose.
- `€`, or explicit `EUR`, `MXN`, `ARS`, `USD`, before or after the amount. Separate an ISO code from
  the digits with whitespace. Convert one or two fractional places exactly into céntimos (EUR) or
  centavos; reject extra precision rather than rounding. `MXN 1,234.05` in `es-MX` → `mil doscientos
  treinta y cuatro pesos mexicanos con cinco centavos`. Currency never changes the separator grammar.
  Bare `$` is not disambiguated by region: `20 $` is left as written even in Mexico and Argentina.
- `%`, `km/h`, `km`, `m`, `cm`, `mm`, `kg`, `g`, `mg`, `l`/`L`, `ml`/`mL`, `h`, `min`, `s`,
  `°C`, `°F`. Known units get singular/plural and integer agreement where relevant (`un kilogramo`,
  `veintiuna horas`). Multi-digit zero-padded currency/unit amounts are kept literal.
- For a mass range, write two increasing, unsigned, ungrouped amounts separated by a hyphen
  or en dash and one shared unit (`kg`, `g`, `mg`, `µg`, `μg` or `mcg`). Use the locale's decimal
  mark. The connector is `a`: `1–21 kg` → `uno a veintiún kilogramos`.
- A bare unpadded integer immediately before a recognized noun gets gender agreement, including
  `21 días` → `veintiún días`, `201 plazas` → `doscientas una plazas`, and exact millions with
  `de`: `1000000 personas` → `un millón de personas`. The closed list and its regular plurals are
  `día`, `mes`, `año`, `voto`, `caso`, `puesto`, `capítulo`, `persona`, `mujer`, `plaza`,
  `entrada`, `semana`, `casa`, `caja`, `vez`, `edición`, and `ronda`. Decimals keep their
  existing reading.
- Explicit `1.º`–`10.º`, `1.ª`–`10.ª`, `1.er` and `3.er` immediately before one of those
  singular nouns get the matching ordinal. Before a masculine noun, first and third use `primer`
  and `tercer` (`1.º capítulo`, `3.er día`). Reject gender mismatches, zero padding, attached codes,
  and complete candidates outside this range; no ordinary number is inferred to be an ordinal.

Invalid or unsupported **recognized numeric candidates** stay literal as a unit, including
ambiguous slash dates, ranges/phone-like chains, times with seconds or explicit meridiems, known
unsupported currencies, incomplete decimals, and mixed separators. Common HTTP(S)/`www` URLs and email addresses are
kept literal, not read out. Other notations (including arbitrary identifiers, fractions, ordinals,
math, unrecognized unit/currency codes and markup) are not comprehensively classified; a standalone
number beside an unknown token may still expand. There is no code-switch parsing or language detection.
The normalizer is not a Phony input validator: callers must resolve any remaining unsupported symbols,
digits, or punctuation rather than assuming every output can be phonemized.

## Interfaces

```rust
let lang: nrmlz::Lang = "es-AR".parse().unwrap(); // Lang::Es(nrmlz::es::Locale::Ar)
assert_eq!(lang.tag(), "es-AR");
assert_eq!(nrmlz::normalize(lang, "¡Pagá 21,50 ARS!"),
           "¡Pagá veintiún pesos argentinos con cincuenta centavos!");
```

```bash
nrmlz es-MX 'La cita es el 4/5/2026 a las 15:30.'
printf '%s\n' '{"text":"¡Pagá 21,50 ARS!"}' | nrmlz es-AR --jsonl
```

```js
const words = nrmlz.normalize("es-ES", "El papá llegó a la cena con 16 llaves.");
const kokoro = JSON.parse(phony.phonemizeSpanish(words, "es-ES"));
```

Rust/WASM string parsers accept case and underscore aliases such as `ES_ar`; the CLI accepts the
canonical tags and their lowercase hyphenated forms. `es`, `es-419`, `es-UY` and other variants
are errors, not aliases. CLI supports arguments, stdin by line, `--whole` and `--jsonl`; incremental
`--stream` and the WASM `Stream` remain German-only. `normalizeWith` and explicit lexicons use the
same Spanish rules. The shared `Profile` controls lexicon precedence; German compatibility fixes,
respellings, decimal pause, and the tuned German/English speech styles do not select Spanish rules.

Spanish text is composed to NFC before matching; written stress, ñ, ü, apostrophes, ¡/¿ and existing
regional forms such as `pagá` and `llevá` are retained. Ordinary normalization does not fold typography
or add sentence punctuation. An explicit `--tts-safe` is a separate typography pass. Lexicon keys
should use NFC; final default-profile lexicon replacements remain byte-for-byte user text.

## Verification and next gate

`tests/gold/es.tsv` and `tests/gold/es-morphology.tsv` hold independent synthetic fixtures with per-row
rationale and a subset meant for Phony. The written morphology follows the RAE's cardinal and
ordinal guidance (https://www.rae.es/dpd/cardinales and https://www.rae.es/dpd/ordinales).
The native tests and Bun/Node smoke tests check these against literal expected text. For a local
end-to-end check, build the Phony Node WASM package with its Spanish, Italian and Portuguese exports
in a separate output path, and run:

```bash
PHONY_NODE_PKG=/path/to/phony-node CARGO_TARGET_DIR="$PWD/target/spanish/cargo" \
  just wasm target/spanish/node target/spanish/web
```

This verifies the actual bytecode path, locale/profile metadata and nonempty Kokoro output for the
marked rows; it is not independent linguistic or acoustic validation. Future work: held-out Spanish
human review, local-only PolyNorm es-MX evaluation under the repository data rules, and real voice
listening for each regional profile. Open-ended noun agreement, standalone and higher ordinals,
richer identifiers, additional abbreviations, and spans are separate expansion work.
