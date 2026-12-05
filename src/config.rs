//! Загрузка и сохранение фраз. По умолчанию используется база из оригинального
//! проекта (встроена в бинарник через include_str!), поверх неё накладывается
//! phrases.json рядом с исполняемым файлом.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::data::{DATA_VERSION, FACTIONS};

pub type Row = [String; 3];

#[derive(Clone, Debug)]
pub struct PhraseData {
    pub sections: BTreeMap<String, Vec<Row>>,
    pub profiles: HashMap<String, [String; 2]>,
    pub megaphones: HashMap<String, String>,
    pub version: u32,
}

fn parse_rows(value: &Value) -> Option<Vec<Row>> {
    let arr = value.as_array()?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let row = item.as_array()?;
        if row.len() < 3 { return None; }
        let mut cells = row.iter().take(3).map(|v| v.as_str().map(str::to_owned).unwrap_or_default());
        out.push([cells.next()?, cells.next()?, cells.next()?]);
    }
    Some(out)
}

fn parse_all(json_text: &str) -> Option<PhraseData> {
    let root: Value = serde_json::from_str(json_text).ok()?;
    let obj = root.as_object()?;
    let mut sections = BTreeMap::new();
    let mut profiles = HashMap::new();
    let mut megaphones = HashMap::new();

    for (key, value) in obj {
        if key == "_profiles" {
            if let Some(map) = value.as_object() {
                for (fid, pair) in map {
                    if let Some(a) = pair.as_array() {
                        if a.len() >= 2 {
                            profiles.insert(fid.clone(), [
                                a[0].as_str().unwrap_or_default().to_owned(),
                                a[1].as_str().unwrap_or_default().to_owned(),
                            ]);
                        }
                    }
                }
            }
        } else if key == "_version" {
            // версия читается ниже
        } else if key.starts_with("megaphone_") {
            if let Some(s) = value.as_str() {
                megaphones.insert(key.clone(), s.to_owned());
            }
        } else if let Some(rows) = parse_rows(value) {
            sections.insert(key.clone(), rows);
        }
    }

    let version = obj.get("_version").and_then(Value::as_u64).unwrap_or(0) as u32;
    Some(PhraseData { sections, profiles, megaphones, version })
}

pub fn defaults() -> PhraseData {
    parse_all(include_str!("../phrases.json")).expect("встроенная база фраз повреждена")
}

/// Файл конфигурации лежит рядом с exe (как и в оригинале).
pub fn config_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("phrases.json")
}

pub fn load(path: &Path) -> PhraseData {
    let mut data = defaults();
    if let Ok(text) = std::fs::read_to_string(path) {
        if let Some(saved) = parse_all(&text) {
            // Сохраняем пользовательские правки, но подтягиваем новые фразы.
            for (key, rows) in saved.sections {
                let entry = data.sections.entry(key).or_default();
                let mut have: std::collections::HashSet<String> = entry.iter().map(|r| r[1].clone()).collect();
                for row in rows {
                    if have.insert(row[1].clone()) {
                        entry.push(row);
                    }
                }
            }
            for (fid, pair) in saved.profiles { data.profiles.insert(fid, pair); }
            for (key, text) in saved.megaphones { data.megaphones.insert(key, text); }
            data.version = saved.version;
        }
    }
    fix_profiles(&mut data);
    if data.version < DATA_VERSION {
        data.version = DATA_VERSION;
        let _ = save(&data, path);
    }
    data
}

fn fix_profiles(data: &mut PhraseData) {
    for f in FACTIONS {
        data.profiles.entry(f.id.to_owned()).or_insert_with(|| {
            [f.rank_default.to_owned(), f.name_default.to_owned()]
        });
    }
}

pub fn save(data: &PhraseData, path: &Path) -> std::io::Result<()> {
    let mut root: Map<String, Value> = Map::new();
    for (key, rows) in &data.sections {
        root.insert(key.clone(), Value::Array(rows.iter().map(|r|
            json!([r[0], r[1], r[2]])
        ).collect()));
    }
    for (key, text) in &data.megaphones {
        root.insert(key.clone(), Value::String(text.clone()));
    }
    root.insert("_version".into(), json!(data.version));
    root.insert("_profiles".into(), json!(data.profiles));
    let text = serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(path, text)
}
