//! WASM transport for the separate Dizione compatibility mode. Model calls stay in Phony.
use js_sys::Function;
use nrmlz::en::dizione::Compatibility as Engine;
use std::{cell::RefCell, collections::HashMap};
use wasm_bindgen::prelude::*;

fn error(value: impl ToString) -> JsValue {
    JsError::new(&value.to_string()).into()
}

#[wasm_bindgen]
pub struct DizioneCompatibility(Engine);

#[wasm_bindgen]
impl DizioneCompatibility {
    #[wasm_bindgen(constructor)]
    pub fn new(tables_json: &str) -> Result<DizioneCompatibility, JsValue> {
        let tables: HashMap<String, String> = serde_json::from_str(tables_json).map_err(error)?;
        Ok(Self(Engine::new(&tables).map_err(error)?))
    }

    /// `isWord(word)` returns boolean; `decodeInline(text)` returns JSON phones or `null`.
    /// Both callbacks use the same packed English assets/phone inventory as the reader.
    pub fn prepare(
        &self,
        text: &str,
        is_word: &Function,
        decode_inline: &Function,
    ) -> Result<String, JsValue> {
        let failed = RefCell::new(None);
        let record = |err: JsValue| {
            failed.borrow_mut().get_or_insert(err);
        };
        let call = |fn_: &Function, text: &str| fn_.call1(&JsValue::NULL, &text.into());
        let is_word = |word: &str| match call(is_word, word).and_then(|v| {
            v.as_bool()
                .ok_or_else(|| error("isWord must return boolean"))
        }) {
            Ok(known) => known,
            Err(e) => {
                record(e);
                false
            }
        };
        let decode = |s: &str| match call(decode_inline, s).and_then(|v| {
            let json = v
                .as_string()
                .ok_or_else(|| error("decodeInline must return JSON text"))?;
            serde_json::from_str(&json).map_err(error)
        }) {
            Ok(phones) => phones,
            Err(e) => {
                record(e);
                None
            }
        };
        let prepared = self.0.prepare(text, is_word, decode);
        if let Some(e) = failed.into_inner() {
            return Err(e);
        }
        serde_json::to_string(&prepared.map_err(error)?).map_err(error)
    }
}
