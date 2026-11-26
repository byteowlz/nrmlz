# Opt-in English Dizione compatibility

Use the ordinary `nrmlz` English API for standalone text normalization. The opt-in Dizione layer is
for callers that pair it with a compatible English phonemic reader, such as Phony. It normalizes the
text, applies Dizione's ordered compatibility rewrites, then produces typed tokens for that reader.
The default English API does not run this extra layer. The `reference` profile remains the frozen
German Articulino frontend; it does not select Dizione.

- **Rust:** `nrmlz::en::dizione::Compatibility::new(&tables)`, then
  `prepare(text, is_word, decode_inline)`.
- **WASM:** `new DizioneCompatibility(JSON.stringify(tables))`, then
  `prepare(text, isWord, decodeInline)`. The result is JSON; `isWord` returns a boolean,
  and `decodeInline` returns JSON text representing phones or `"null"`.

Use the matching reader's English `tables` from `frontend.json`. The callbacks must use the same
lexical data and phone inventory as the reader. Both APIs expose the `normalized` and `rewritten`
text and the final `tokens`. Pass the tokens directly; joining them as text loses spelling,
attachment, and explicit pronunciation metadata. nrmlz does not ship the reader's word data or
model weights.

The compatibility code is a modified Apache-2.0 port of parts of [Dizione](https://github.com/n4ze3m/dizione)
by Muhammed Nazeem, via [tiny-voca](https://github.com/n4ze3m/tiny-voca). See [NOTICE](../NOTICE) for source attribution.
