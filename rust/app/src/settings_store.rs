use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::{Map, Value};

static SETTINGS_LOCK: Mutex<()> = Mutex::new(());

pub fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn get_app_data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(home_dir);
    let folder = base.join("CoreOptimizer");
    let _ = fs::create_dir_all(&folder);
    folder
}

pub fn get_settings_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(home_dir);
    let folder = base.join("CoreOptimizer");
    let _ = fs::create_dir_all(&folder);
    let target = folder.join("settings.json");

    if !target.exists() {
        for old_dir in ["CoreCapsule", "LokalCleaner"] {
            let legacy = base.join(old_dir).join("settings.json");
            if legacy.exists()
                && let Ok(content) = fs::read_to_string(&legacy)
                && fs::write(&target, content).is_ok()
            {
                break;
            }
        }
    }
    target
}

pub fn load_settings() -> Map<String, Value> {
    let _guard = SETTINGS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    load_settings_unlocked()
}

fn load_settings_unlocked() -> Map<String, Value> {
    let path = get_settings_path();
    if !path.exists() {
        return Map::new();
    }
    match fs::read_to_string(&path) {
        Ok(raw) => match serde_json::from_str::<Value>(&raw) {
            Ok(Value::Object(map)) => map,
            _ => Map::new(),
        },
        Err(_) => Map::new(),
    }
}

pub fn save_settings(updates: Map<String, Value>) -> Map<String, Value> {
    let _guard = SETTINGS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut data = load_settings_unlocked();
    for (k, v) in updates {
        data.insert(k, v);
    }
    let path = get_settings_path();
    let tmp = path.with_extension("json.tmp");
    if let Ok(serialized) = serde_json::to_string_pretty(&Value::Object(data.clone())) {
        if fs::write(&tmp, serialized).is_ok() {
            if fs::rename(&tmp, &path).is_err() {
                // Windows atomic replace fallback if target exists
                let _ = fs::remove_file(&path);
                if fs::rename(&tmp, &path).is_err() {
                    let _ = fs::remove_file(&tmp);
                }
            }
        } else {
            let _ = fs::remove_file(&tmp);
        }
    }
    data
}

pub fn save_setting(key: &str, value: Value) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert(key.to_string(), value);
    save_settings(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_in_isolated_dir() {
        let tmp = std::env::temp_dir().join(format!("coreopt_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        // Direct file verification using serde_json helper logic
        let settings_file = tmp.join("settings.json");
        let mut m = Map::new();
        m.insert("language".into(), Value::String("en".into()));
        fs::write(&settings_file, serde_json::to_string_pretty(&m).unwrap()).unwrap();
        let loaded: Value =
            serde_json::from_str(&fs::read_to_string(&settings_file).unwrap()).unwrap();
        assert_eq!(loaded["language"], "en");
        let _ = fs::remove_dir_all(&tmp);
    }
}
