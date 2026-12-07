from __future__ import annotations

import json
import os
import threading
from pathlib import Path
from typing import Any, Dict

_SETTINGS_LOCK = threading.RLock()


def get_settings_path() -> Path:
    appdata = os.environ.get("APPDATA")
    base = Path(appdata) if appdata else Path.home()
    folder = base / "CoreOptimizer"
    folder.mkdir(parents=True, exist_ok=True)
    target = folder / "settings.json"
    # Eski sürüm ayarları varsa ilk açılışta sorunsuz taşı
    if not target.exists():
        for old_dir in ("CoreCapsule", "LokalCleaner"):
            legacy = base / old_dir / "settings.json"
            if legacy.exists():
                try:
                    target.write_text(legacy.read_text(encoding="utf-8"), encoding="utf-8")
                    break
                except Exception:
                    pass
    return target


def load_settings() -> Dict[str, Any]:
    with _SETTINGS_LOCK:
        path = get_settings_path()
        if not path.exists():
            return {}
        try:
            with path.open("r", encoding="utf-8") as f:
                data = json.load(f)
                return data if isinstance(data, dict) else {}
        except Exception:
            return {}


def save_settings(updates: Dict[str, Any]) -> Dict[str, Any]:
    with _SETTINGS_LOCK:
        data = load_settings()
        data.update(updates)
        path = get_settings_path()
        tmp = path.with_suffix(".json.tmp")
        try:
            with tmp.open("w", encoding="utf-8") as f:
                json.dump(data, f, ensure_ascii=False, indent=2)
            os.replace(str(tmp), str(path))
        except Exception:
            try:
                if tmp.exists():
                    tmp.unlink()
            except Exception:
                pass
        return data
