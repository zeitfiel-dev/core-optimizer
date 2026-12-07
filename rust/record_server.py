"""Headless, isolated HTTP server wrapper for `rust-anything app record --http`.

Binds 127.0.0.1:$PORT with a deterministic session token and an isolated temporary
APPDATA directory so recording never touches the user's real CoreOptimizer settings
or opens a GUI window.
"""
from __future__ import annotations

import atexit
import os
import shutil
import signal
import sys
import tempfile
from http.server import ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

# Isolate APPDATA/TEMP before importing Core Optimizer modules so settings/backups/temp stay sandboxed.
_TEMP_APPDATA = tempfile.mkdtemp(prefix="coreopt_record_appdata_")
_TEMP_DIR = os.path.join(_TEMP_APPDATA, "tmp")
os.makedirs(_TEMP_DIR, exist_ok=True)
os.environ["APPDATA"] = _TEMP_APPDATA
os.environ["LOCALAPPDATA"] = _TEMP_APPDATA
os.environ["TEMP"] = _TEMP_DIR
os.environ["TMP"] = _TEMP_DIR
tempfile.tempdir = _TEMP_DIR


def _cleanup() -> None:
    shutil.rmtree(_TEMP_APPDATA, ignore_errors=True)


atexit.register(_cleanup)

import web_app  # noqa: E402


def main() -> None:
    port = int(os.environ.get("PORT", "18765"))
    token = os.environ.get("CORE_OPTIMIZER_TOKEN", "record-test-token")

    state = web_app.CoreOptimizerState()
    # Wait briefly for background specs load or leave as-is; keep startup fast and deterministic.
    ephemeral = web_app.create_server(state, token)
    handler_cls = ephemeral.RequestHandlerClass
    ephemeral.server_close()

    server = ThreadingHTTPServer(("127.0.0.1", port), handler_cls)

    def _stop(*_args: object) -> None:
        server.shutdown()
        server.server_close()
        _cleanup()
        sys.exit(0)

    signal.signal(signal.SIGINT, _stop)
    if hasattr(signal, "SIGTERM"):
        signal.signal(signal.SIGTERM, _stop)

    try:
        server.serve_forever()
    finally:
        server.server_close()
        _cleanup()


if __name__ == "__main__":
    main()
