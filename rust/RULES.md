# Port Rules

- Preserve exact JSON field names, HTTP status codes (200/401/403/404/500), and `X-CoreOptimizer-Token` / `?token=` authentication so `web/app.js` works unchanged.
- Preserve exact Turkish (`tr`) and English (`en`) UI messages returned by API endpoints.
- Never mutate real host Windows Registry, `powercfg`, DNS, or user files during automated recording or test runs; always isolate `%APPDATA%` and temp paths.
- Keep legacy `ui_app.py` and `charts.py` out of scope; only active `web_app.py` and its 8 imported backend modules are ported.
