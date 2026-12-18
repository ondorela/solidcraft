//! A plugin's own translations of the words its manifest shows: ribbon and menu labels, the
//! titles and descriptions of its entries' input schemas, and its panels' titles, buttons, tabs,
//! form fields, table columns and chart series.
//!
//! The manifest carries them under `extensions.translations`, one table per language id (the ids
//! of the app's catalogs: `ja`, `de`, `pt-BR`, ...), each from the English text as the manifest
//! writes it to the text to show:
//!
//! ```json
//! "extensions": { "translations": { "ja": { "CAM Setup": "CAM 段取り", "Machine": "機械" } } }
//! ```
//!
//! `extensions` is inert metadata a host without translations ignores, so a manifest with them
//! still installs there, in English. A text a table lacks stays as written. What the plugin's
//! own code writes (panel data, messages) it translates itself, from the app's language
//! (`craft:host/locale`, with `host@0.1`).
use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::{Entry, Result, UiSlot, invalid, ui};

/// The `extensions` key the translations are under.
pub const KEY: &str = "translations";
pub const MAX_LANGUAGES: usize = 64;
/// The most texts one language translates.
pub const MAX_TEXTS: usize = 4096;
/// The longest text, English or translated, in characters.
pub const MAX_TEXT_CHARS: usize = 1024;

/// One language's table: the English text to the text to show.
pub type Table = BTreeMap<String, String>;

/// Every language's table, by language id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Translations(BTreeMap<String, Table>);

fn valid_language(id: &str) -> bool {
    // `ja`, `zh`, `pt-BR`, `en-GB`, `zh-TW`: a 2..3 letter language, then optional `-` subtags.
    let mut parts = id.split('-');
    let first = parts.next().unwrap_or_default();
    (2..=3).contains(&first.len())
        && first.bytes().all(|b| b.is_ascii_lowercase())
        && parts.all(|p| (2..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
        && id.len() <= 16
}

fn printable(text: &str) -> bool {
    let n = text.chars().count();
    (1..=MAX_TEXT_CHARS).contains(&n) && !text.chars().any(|c| c.is_control() && c != '\n')
}

impl Translations {
    /// The translations in a manifest's `extensions`; none when it has none. A malformed table is
    /// an error, so `plugin check` and the install report it rather than showing English silently.
    pub fn read(extensions: &Map<String, Value>) -> Result<Self> {
        let field = format!("extensions.{KEY}");
        let Some(value) = extensions.get(KEY) else { return Ok(Self::default()) };
        let languages = value.as_object().ok_or_else(|| invalid(field.clone(), "must be an object of languages, such as {\"ja\": {...}}"))?;
        if languages.len() > MAX_LANGUAGES {
            return Err(invalid(field, format!("at most {MAX_LANGUAGES} languages")));
        }
        let mut out = BTreeMap::new();
        for (language, table) in languages {
            if !valid_language(language) {
                return Err(invalid(field, format!("{language:?} is not a language id such as \"ja\" or \"pt-BR\"")));
            }
            let texts = table
                .as_object()
                .ok_or_else(|| invalid(format!("{field}.{language}"), "must be an object from the English text to the translation"))?;
            if texts.len() > MAX_TEXTS {
                return Err(invalid(format!("{field}.{language}"), format!("at most {MAX_TEXTS} texts")));
            }
            let mut parsed = Table::new();
            for (english, shown) in texts {
                let shown = shown.as_str().filter(|s| printable(s) && printable(english)).ok_or_else(|| {
                    invalid(
                        format!("{field}.{language}"),
                        format!("each text and its translation is 1..{MAX_TEXT_CHARS} printable characters; {english:?} is not"),
                    )
                })?;
                parsed.insert(english.clone(), shown.to_owned());
            }
            out.insert(language.clone(), parsed);
        }
        Ok(Self(out))
    }

    /// The table for `language`: its own, else its base language's (`pt` for `pt-BR`), else none.
    pub fn table(&self, language: &str) -> Option<&Table> {
        self.0.get(language).or_else(|| language.split_once('-').and_then(|(base, _)| self.0.get(base))).filter(|t| !t.is_empty())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The languages that have a table.
    pub fn languages(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }
}

/// `text` as `table` shows it: its translation, else `text` itself.
pub fn text<'a>(table: &'a Table, text: &'a str) -> &'a str {
    table.get(text).map_or(text, String::as_str)
}

fn put(table: &Table, text: &mut String) {
    if let Some(shown) = table.get(text.as_str()) {
        text.clone_from(shown);
    }
}

/// Translates the words of an input schema in place: every `title` and `description` string, in
/// the schema itself, its properties, `oneOf` / `anyOf` choices and nested objects and arrays.
/// Names, values, `const`, `enum` and `default` are data and stay as they are.
pub fn localize_schema(schema: &mut Value, table: &Table) {
    match schema {
        Value::Object(object) => {
            for (key, value) in object.iter_mut() {
                match value {
                    Value::String(text) if key == "title" || key == "description" => put(table, text),
                    Value::Object(_) | Value::Array(_) if !matches!(key.as_str(), "const" | "enum" | "default" | "examples") => {
                        localize_schema(value, table)
                    }
                    _ => {}
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| localize_schema(item, table)),
        _ => {}
    }
}

/// Translates an entry's label, its menu and ribbon slots' labels and its input schema's words.
pub fn localize_entry(entry: &mut Entry, table: &Table) {
    put(table, &mut entry.label);
    for slot in &mut entry.slots {
        match slot {
            UiSlot::Menu { label: Some(label), .. } | UiSlot::Ribbon { label: Some(label), .. } => put(table, label),
            _ => {}
        }
    }
    localize_schema(&mut entry.input_schema, table);
}

/// Translates panel titles and the labels of their buttons, tabs, form fields, table columns and
/// chart series, and workspace names. Bindings, ids and entries stay as they are.
pub fn localize_declarations(declarations: &mut ui::Declarations, table: &Table) {
    declarations.panels.iter_mut().for_each(|panel| localize_panel(panel, table));
    for workspace in &mut declarations.workspaces {
        put(table, &mut workspace.name);
    }
}

/// Translates one panel's title and labels, as [`localize_declarations`].
pub fn localize_panel(panel: &mut ui::PanelSpec, table: &Table) {
    use ui::Widget;
    put(table, &mut panel.title);
    for node in &mut panel.layout.nodes {
        match &mut node.widget {
            Widget::Tabs(tabs) => tabs.iter_mut().for_each(|tab| put(table, &mut tab.label)),
            Widget::Toolbar(buttons) => buttons.iter_mut().for_each(|button| put(table, &mut button.label)),
            Widget::Button(button) => put(table, &mut button.label),
            Widget::Form(form) => form.fields.iter_mut().for_each(|field| put(table, &mut field.label)),
            Widget::Table(spec) => spec.columns.iter_mut().for_each(|column| put(table, &mut column.label)),
            Widget::Chart(chart) => chart.series.iter_mut().for_each(|series| put(table, &mut series.label)),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(value: Value) -> Result<Translations> {
        Translations::read(json!({ KEY: value }).as_object().unwrap())
    }

    #[test]
    fn reads_tables_and_falls_back_to_the_base_language() {
        let t = read(json!({"ja": {"Setup": "段取り"}, "pt": {"Setup": "Configuração"}})).unwrap();
        assert_eq!(t.table("ja").unwrap()["Setup"], "段取り");
        assert_eq!(t.table("pt-BR").unwrap()["Setup"], "Configuração");
        assert!(t.table("de").is_none());
        assert!(Translations::read(&Map::new()).unwrap().is_empty());
    }

    #[test]
    fn refuses_malformed_tables() {
        assert!(read(json!(["ja"])).is_err());
        assert!(read(json!({"Japanese": {}})).is_err());
        assert!(read(json!({"ja": {"Setup": 1}})).is_err());
        assert!(read(json!({"ja": {"Setup": ""}})).is_err());
        assert!(read(json!({"ja": {"Setup": "a\u{7}"}})).is_err());
    }

    #[test]
    fn translates_words_and_keeps_data() {
        let table: Table = [("Machine", "機械"), ("Steel", "鋼"), ("steel", "x"), ("Setup", "段取り")]
            .into_iter()
            .map(|(a, b)| (a.to_owned(), b.to_owned()))
            .collect();
        let mut schema = json!({
            "title": "Setup",
            "properties": {
                "machine": {"type": "string", "title": "Machine", "default": "Machine", "enum": ["Machine"]},
                "material": {"oneOf": [{"const": "steel", "title": "Steel"}]},
                "title": {"type": "string", "description": "Machine"}
            }
        });
        localize_schema(&mut schema, &table);
        assert_eq!(schema["title"], "段取り");
        assert_eq!(schema["properties"]["machine"]["title"], "機械");
        assert_eq!(schema["properties"]["machine"]["default"], "Machine");
        assert_eq!(schema["properties"]["machine"]["enum"][0], "Machine");
        assert_eq!(schema["properties"]["material"]["oneOf"][0]["const"], "steel");
        assert_eq!(schema["properties"]["material"]["oneOf"][0]["title"], "鋼");
        assert_eq!(schema["properties"]["title"]["description"], "機械");
        assert_eq!(text(&table, "Unknown"), "Unknown");
    }
}
