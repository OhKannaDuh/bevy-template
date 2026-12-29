use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use serde_json::{Map, Value};
use walkdir::WalkDir;

const DEFAULT_LANG: &str = "en";
const SCOPES_OUT: &str = "src/app/i18n/scopes.rs";
const SRC_DIR: &str = "locales-src";
const OUT_DIR: &str = "assets/locales";
const PLURAL_KEYS: &[&str] = &["zero", "none", "one", "two", "few", "many", "other"];
const GENDER_KEYS: &[&str] = &["male", "female", "neutral", "other"];

pub fn build() {
    println!("cargo::rerun-if-changed={SRC_DIR}");
    println!("cargo::rerun-if-changed={SCOPES_OUT}");

    let src_root = Path::new(SRC_DIR);
    if !src_root.is_dir() {
        write_scopes_file(&BTreeMap::new());
        return;
    }

    let mut bundles: BTreeMap<(String, String), Vec<(String, PathBuf)>> = BTreeMap::new();

    for entry in WalkDir::new(src_root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        let ext = path.extension().and_then(|s| s.to_str());
        if !matches!(ext, Some("json5" | "json")) {
            continue;
        }

        let rel = path.strip_prefix(src_root).expect("under locales-src");
        let parts: Vec<&str> = rel
            .components()
            .map(|c| c.as_os_str().to_str().expect("valid UTF-8 locale path"))
            .collect();

        if parts.len() < 3 {
            panic!(
                "Expected `{SRC_DIR}/<lang>/<namespace>/<name>.(json5|json)`, got `{}`",
                rel.display()
            );
        }

        let lang = parts[0].to_string();
        let namespace = parts[1].to_string();

        let mut prefix_parts: Vec<String> = parts[2..parts.len() - 1]
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("valid UTF-8 file stem");
        prefix_parts.push(stem.to_string());

        bundles
            .entry((lang, namespace))
            .or_default()
            .push((prefix_parts.join("."), path.to_path_buf()));
    }

    write_scopes_file(&bundles);

    for ((lang, namespace), mut files) in bundles {
        files.sort_by(|a, b| a.0.cmp(&b.0));

        let mut merged = Map::new();
        for (prefix, path) in files {
            let raw = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("Failed to read `{}`: {e}", path.display()));
            let value: Value = match path.extension().and_then(|s| s.to_str()) {
                Some("json") => serde_json::from_str(&raw)
                    .unwrap_or_else(|e| panic!("Failed to parse `{}`: {e}", path.display())),
                _ => json5::from_str(&raw)
                    .unwrap_or_else(|e| panic!("Failed to parse `{}`: {e}", path.display())),
            };

            flatten(&prefix, value, &mut merged, &path);
        }

        let out_path = Path::new(OUT_DIR)
            .join(&lang)
            .join(format!("{namespace}.json"));
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).expect("create assets/locales/<lang>");
        }

        let json = serde_json::to_string_pretty(&Value::Object(merged))
            .expect("serialize merged locale JSON");
        fs::write(&out_path, format!("{json}\n"))
            .unwrap_or_else(|e| panic!("Failed to write `{}`: {e}", out_path.display()));
    }
}

fn is_plural_key(key: &str) -> bool {
    PLURAL_KEYS.contains(&key) || (!key.is_empty() && key.bytes().all(|b| b.is_ascii_digit()))
}

fn is_plural_object(map: &Map<String, Value>) -> bool {
    !map.is_empty() && map.iter().all(|(k, v)| is_plural_key(k) && v.is_string())
}

fn is_gender_object(map: &Map<String, Value>) -> bool {
    !map.is_empty()
        && map.iter().all(|(k, v)| {
            GENDER_KEYS.contains(&k.as_str())
                && match v {
                    Value::String(_) => true,
                    Value::Object(inner) => is_plural_object(inner),
                    _ => false,
                }
        })
}

fn is_leaf_object(map: &Map<String, Value>) -> bool {
    is_plural_object(map) || is_gender_object(map)
}

fn flatten(prefix: &str, value: Value, out: &mut Map<String, Value>, source: &Path) {
    match value {
        Value::Object(map) if !is_leaf_object(&map) => {
            for (k, v) in map {
                let next_key = format!("{prefix}.{k}");
                flatten(&next_key, v, out, source);
            }
        }
        leaf => {
            if out.insert(prefix.to_string(), leaf).is_some() {
                panic!(
                    "Duplicate translation key `{prefix}` while processing `{}`",
                    source.display()
                );
            }
        }
    }
}

fn to_pascal_case(prefix: &str) -> String {
    prefix
        .split(['.', '_', '-'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn write_scopes_file(bundles: &BTreeMap<(String, String), Vec<(String, PathBuf)>>) {
    let mut entries: Vec<(String, String, String)> = Vec::new();

    for ((lang, namespace), files) in bundles {
        if lang != DEFAULT_LANG {
            continue;
        }
        for (prefix, _) in files {
            entries.push((to_pascal_case(prefix), namespace.clone(), prefix.clone()));
        }
    }

    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let scopes_path = Path::new(SCOPES_OUT);
    if let Some(parent) = scopes_path.parent() {
        fs::create_dir_all(parent).expect("create src/app/i18n");
    }

    let mut out = String::from("// @generated by build/i18n.rs — do not edit by hand.\n");

    if !entries.is_empty() {
        out.push_str("\nuse super::{I18nPrefix, ScopedI18nParam};\n");

        let mut seen = BTreeMap::<String, String>::new();
        for (name, namespace, prefix) in entries {
            if let Some(prev_ns) = seen.insert(name.clone(), namespace.clone()) {
                panic!(
                    "Duplicate i18n scope `{name}` across namespaces `{prev_ns}` and `{namespace}`"
                );
            }

            out.push_str(&format!(
                "\npub struct {name}Scope;\n\
                 impl I18nPrefix for {name}Scope {{\n\
                     \tconst NAMESPACE: &'static str = {namespace:?};\n\
                     \tconst PREFIX: &'static str = {prefix:?};\n\
                 }}\n\
                 pub type {name}I18N<'w> = ScopedI18nParam<'w, {name}Scope>;\n"
            ));
        }
    }

    // Only touch the file when contents change so Cargo does not retrigger rebuilds
    if fs::read_to_string(scopes_path).ok().as_deref() != Some(out.as_str()) {
        fs::write(scopes_path, out).expect("write src/app/i18n/scopes.rs");
    }
}
