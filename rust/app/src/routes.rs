use std::collections::{HashMap, HashSet};
use std::path::Path;

use axum::Router;
use axum::body::Body;
use axum::extract::{Query, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use rust_embed::Embed;
use serde_json::{Value, json};

use crate::ai_optimizer::{
    analyze_ai_optimizations, apply_ai_optimization, apply_smart_dns_provider, flush_dns_cache,
    get_smart_dns_status, normalize_profile_key, preview_optimization_changes, revert_smart_dns,
    run_smart_dns_benchmark,
};
use crate::backup_manager::{
    clean_disk_items_reversible, create_backup_snapshot, delete_backup_snapshot,
    empty_windows_recycle_bin, get_session_recycle_summary, list_backup_snapshots,
    list_disk_cleanup_backups, log_recycled_files, open_windows_recycle_bin,
    purge_disk_cleanup_backup, query_windows_recycle_bin, restore_backup_snapshot,
    restore_disk_cleanup_backup, update_snapshot_changes,
};
use crate::capsules::{
    CAPSULE_GAMING, compute_capsule_delta, describe_finding_auto_fix, discover_user_apps,
    execute_finding_auto_fix, get_capsule_specs, preview_capsule_changes,
    run_capsule_with_selection, run_quick_health_fix,
};
use crate::i18n::{get_lang, set_lang, tr_en, tr_en_string};
use crate::scanner::{
    DiagnosticFinding, format_bytes, get_available_drives,
    get_live_system_metrics, get_top_ram_processes, get_villain_radar, launch_elevated_sfc_verify,
    resolve_official_driver_source, run_driver_scan, run_windows_integrity_scan,
    scan_c_drive_cleanup_items, scan_dev_disk_inventory, send_to_recycle_bin,
    summarize_integrity_report,
};
use crate::sensors::{apply_windows_cooling_policy, read_thermal_snapshot};
use crate::settings_store::{home_dir, save_setting};
use crate::state::{AppState, fan_curve_points};
use crate::win_helpers::hidden_command;

#[derive(Embed)]
#[folder = "../../web"]
struct WebAssets;

fn write_py_json(val: &Value, out: &mut String) {
    match val {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&n.to_string()),
        Value::String(s) => {
            if let Ok(encoded) = serde_json::to_string(s) {
                out.push_str(&encoded);
            }
        }
        Value::Array(arr) => {
            out.push('[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_py_json(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            for (i, (k, v)) in map.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                if let Ok(ek) = serde_json::to_string(k) {
                    out.push_str(&ek);
                }
                out.push_str(": ");
                write_py_json(v, out);
            }
            out.push('}');
        }
    }
}

fn json_response(status: StatusCode, body: Value) -> Response {
    let mut raw = String::with_capacity(256);
    write_py_json(&body, &mut raw);
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from(raw.into_bytes()))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn html_error_response(status: StatusCode, code: u16, msg: &str, explain: &str) -> Response {
    let body = format!(
        "<!DOCTYPE HTML>\n<html lang=\"en\">\n    <head>\n        <meta charset=\"utf-8\">\n        <style type=\"text/css\">\n            :root {{\n                color-scheme: light dark;\n            }}\n        </style>\n        <title>Error response</title>\n    </head>\n    <body>\n        <h1>Error response</h1>\n        <p>Error code: {code}</p>\n        <p>Message: {msg}.</p>\n        <p>Error code explanation: {code} - {explain}.</p>\n    </body>\n</html>\n"
    );
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/html;charset=utf-8")
        .body(Body::from(body))
        .unwrap_or_else(|_| status.into_response())
}

fn check_token(state: &AppState, headers: &HeaderMap, query: &HashMap<String, String>) -> bool {
    let expected = state.session_token.as_str();
    let hdr = headers
        .get("X-CoreOptimizer-Token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let q = query.get("token").map(String::as_str).unwrap_or("");
    hdr == expected || q == expected
}

fn unauthorized() -> Response {
    json_response(StatusCode::UNAUTHORIZED, json!({ "error": "Unauthorized" }))
}

fn guess_content_type(rel: &str) -> &'static str {
    if rel.ends_with(".html") || rel.ends_with(".htm") {
        "text/html; charset=utf-8"
    } else if rel.ends_with(".js") || rel.ends_with(".mjs") {
        "text/javascript; charset=utf-8"
    } else if rel.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if rel.ends_with(".svg") {
        "image/svg+xml; charset=utf-8"
    } else if rel.ends_with(".json") {
        "application/json; charset=utf-8"
    } else if rel.ends_with(".png") {
        "image/png; charset=utf-8"
    } else if rel.ends_with(".ico") {
        "image/x-icon; charset=utf-8"
    } else {
        "application/octet-stream; charset=utf-8"
    }
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/bootstrap", get(api_bootstrap))
        .route("/api/live", get(api_live))
        .route("/api/scan/result", get(api_scan_result))
        .route("/api/cleanup/scan", get(api_cleanup_scan))
        .route("/api/downloads/lifecycle", get(api_downloads_lifecycle))
        .route("/api/dns/status", get(api_dns_status))
        .route("/api/backups", get(api_backups))
        .route("/api/apps/discover", get(api_apps_discover))
        .route("/api/tools/bloatware", get(api_tools_bloatware))
        .route("/api/tools/optimizer", get(api_tools_optimizer))
        .route("/api/tools/thermal", get(api_tools_thermal))
        .route("/api/tools/integrity", get(api_tools_integrity))
        .route("/api/tools/drivers", get(api_tools_drivers))
        .route("/api/tools/drivers/check-updates", post(api_tools_drivers_check_updates))
        .route("/api/tools/stutter", get(api_tools_stutter))
        .route("/api/tools/stutter/resolve", post(api_tools_stutter_resolve))
        .route("/api/tools/stutter/reopen", post(api_tools_stutter_reopen))
        .route("/api/tools/storage-radar", get(api_tools_storage_radar))
        .route("/api/tools/treemap", get(api_tools_treemap))
        .route("/api/tools/open-path", post(api_tools_open_path))
        .route("/api/tools/storage-action", post(api_tools_storage_action))
        .route("/api/tools/startup", get(api_tools_startup))
        .route("/api/tools/startup/toggle", post(api_tools_startup_toggle))
        .route("/api/tools/uninstaller", get(api_tools_uninstaller))
        .route("/api/tools/uninstaller/icon", get(api_tools_uninstaller_icon))
        .route(
            "/api/tools/uninstaller/uninstall",
            post(api_tools_uninstaller_uninstall),
        )
        .route(
            "/api/tools/uninstaller/leftovers",
            post(api_tools_uninstaller_leftovers),
        )
        .route(
            "/api/tools/uninstaller/purge",
            post(api_tools_uninstaller_purge),
        )
        .route("/api/tools/live-processes", get(api_tools_live_processes))
        .route(
            "/api/tools/diagnostic-report",
            get(api_tools_diagnostic_report),
        )
        .route(
            "/api/tools/diagnostic-report/save",
            post(api_tools_diagnostic_report_save),
        )
        .route("/api/ai/explain", post(api_ai_explain))
        .route("/api/app/lifecycle", get(api_app_lifecycle))
        .route("/api/app/autostart", post(api_app_autostart))
        .route("/api/app/update-check", post(api_app_update_check))
        .route("/api/app/open-release", post(api_app_open_release))
        .route("/api/ecoqos/status", get(api_ecoqos_status))
        .route("/api/ecoqos/config", post(api_ecoqos_config))
        .route("/api/ecoqos/apply", post(api_ecoqos_apply))
        .route("/api/ecoqos/revert", post(api_ecoqos_revert))
        .route("/api/shutdown", post(api_shutdown))
        .route("/api/language", post(api_language))
        .route("/api/theme", post(api_theme))
        .route("/api/scan/start", post(api_scan_start))
        .route("/api/quick-health/run", post(api_quick_health_run))
        .route("/api/capsule/preview", post(api_capsule_preview))
        .route("/api/capsule/run", post(api_capsule_run))
        .route(
            "/api/capsule/restore-original",
            post(api_capsule_restore_original),
        )
        .route("/api/auto-capsule/config", post(api_auto_capsule_config))
        .route(
            "/api/auto-capsule/revert-now",
            post(api_auto_capsule_revert),
        )
        .route("/api/apps/custom", post(api_apps_custom))
        .route("/api/cleanup/clean", post(api_cleanup_clean))
        .route("/api/cleanup/restore", post(api_cleanup_restore))
        .route("/api/cleanup/purge", post(api_cleanup_purge))
        .route("/api/downloads/recycle", post(api_downloads_recycle))
        .route("/api/duplicates/recycle", post(api_duplicates_recycle))
        .route("/api/findings/plan", post(api_findings_plan))
        .route("/api/findings/execute", post(api_findings_execute))
        .route("/api/dns/benchmark", post(api_dns_benchmark))
        .route("/api/dns/apply", post(api_dns_apply))
        .route("/api/dns/revert", post(api_dns_revert))
        .route("/api/dns/flush", post(api_dns_flush))
        .route("/api/network/quality/test", post(api_network_quality_test))
        .route(
            "/api/network/latency/apply",
            post(api_network_latency_apply),
        )
        .route(
            "/api/network/latency/revert",
            post(api_network_latency_revert),
        )
        .route("/api/backups/create", post(api_backups_create))
        .route("/api/backups/restore", post(api_backups_restore))
        .route("/api/backups/delete", post(api_backups_delete))
        .route("/api/backups/open-recycle", post(api_backups_open_recycle))
        .route("/api/backups/recycle-status", get(api_backups_recycle_status))
        .route("/api/backups/empty-recycle", post(api_backups_empty_recycle))
        .route(
            "/api/tools/optimizer/preview",
            post(api_tools_optimizer_preview),
        )
        .route(
            "/api/tools/optimizer/apply",
            post(api_tools_optimizer_apply),
        )
        .route("/api/tools/fan-profile", post(api_tools_fan_profile))
        .route("/api/tools/sfc", post(api_tools_sfc))
        .route("/api/tools/driver-url", post(api_tools_driver_url))
        .route("/api/anomalies/toggle", post(api_anomalies_toggle))
        .route("/api/anomalies/test", post(api_anomalies_test))
        .route("/api/anomalies/dismiss", post(api_anomalies_dismiss))
        .route("/api/anomalies/fix", post(api_anomalies_fix))
        .route("/api/anomalies/snooze", post(api_anomalies_snooze))
        .route("/api/window/minimize", post(api_window_minimize))
        .route("/api/window/minimize-tray", post(api_window_minimize_tray))
        .route("/api/window/confirm-exit", post(api_window_confirm_exit))
        .fallback(handle_fallback)
        .with_state(state)
}

async fn handle_fallback(State(state): State<AppState>, req: Request) -> Response {
    state.touch();
    let path = req.uri().path().to_string();
    let raw_query = req.uri().query().unwrap_or("");
    let qs: HashMap<String, String> = url::form_urlencoded::parse(raw_query.as_bytes())
        .into_owned()
        .collect();

    if path.starts_with("/api/") {
        if !check_token(&state, req.headers(), &qs) {
            return unauthorized();
        }
        return json_response(StatusCode::NOT_FOUND, json!({ "error": "Not found" }));
    }

    let rel = if path == "/" || path.is_empty() {
        "index.html"
    } else {
        path.trim_start_matches('/')
    };

    if rel.contains("..") || rel.to_ascii_lowercase().contains("%2e%2e") {
        return html_error_response(
            StatusCode::FORBIDDEN,
            403,
            "Forbidden",
            "Request forbidden -- authorization will not help",
        );
    }

    if let Some(asset) = WebAssets::get(rel) {
        let payload = if rel == "index.html" {
            let scheme = state
                .inner
                .lock()
                .map(|g| g.color_scheme.clone())
                .unwrap_or_else(|_| "dark".to_string());
            let raw = String::from_utf8_lossy(&asset.data);
            raw.replacen(
                r#"<meta name="color-scheme" content="dark">"#,
                &format!(r#"<meta name="color-scheme" content="{scheme}">"#),
                1,
            )
            .into_bytes()
        } else {
            asset.data.into_owned()
        };
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, guess_content_type(rel))
            .header(header::CACHE_CONTROL, "no-store")
            .body(Body::from(payload))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    }

    html_error_response(
        StatusCode::NOT_FOUND,
        404,
        "Not Found",
        "Nothing matches the given URI",
    )
}

async fn api_bootstrap(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let drives = get_available_drives();
    let metrics = get_live_system_metrics(true);
    let (
        lang_pref,
        color_scheme,
        capsule_prefs,
        active_capsule_id,
        last_capsule_summary,
        custom_apps,
        ai_profile,
        fan_profile,
        specs,
        is_scanning,
        scan_pct,
        scan_msg,
        guard_enabled,
        completed_goals,
        applied_finding_ids,
    ) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        (
            g.lang_pref.clone(),
            g.color_scheme.clone(),
            g.capsule_prefs.clone(),
            g.active_capsule_id.clone(),
            g.last_capsule_summary.clone(),
            g.custom_apps.clone(),
            g.ai_profile.clone(),
            g.fan_profile.clone(),
            g.system_specs.clone(),
            g.is_scanning,
            g.scan_pct,
            g.scan_msg.clone(),
            g.guard_enabled,
            g.completed_goal_ids.iter().cloned().collect::<Vec<_>>(),
            g.applied_finding_ids.iter().cloned().collect::<Vec<_>>(),
        )
    };
    let caps = get_capsule_specs(None);
    json_response(
        StatusCode::OK,
        json!({
            "lang": get_lang(),
            "lang_pref": lang_pref,
            "color_scheme": color_scheme,
            "capsule_prefs": capsule_prefs,
            "active_capsule_id": active_capsule_id,
            "last_capsule_summary": last_capsule_summary,
            "custom_apps": custom_apps,
            "ai_profile": ai_profile,
            "fan_profile": fan_profile,
            "drives": drives,
            "capsules": caps,
            "metrics": metrics,
            "specs": specs,
            "scan": state.serialize_scan(),
            "is_scanning": is_scanning,
            "scan_pct": scan_pct,
            "scan_msg": scan_msg,
            "cleanup_items": state.serialize_cleanup_items(),
            "backups": state.serialize_backups(),
            "guard_enabled": guard_enabled,
            "anomalies": state.serialize_anomalies(),
            "completed_goals": completed_goals,
            "applied_finding_ids": applied_finding_ids,
            "auto_capsule": state.serialize_auto_capsule(),
            "ecoqos": crate::ecoqos::get_ecoqos_status(false),
            "original_baseline": crate::backup_manager::get_original_baseline_info(),
        }),
    )
}

async fn api_live(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let metrics = get_live_system_metrics(true);
    let procs: Vec<Value> = get_top_ram_processes(5)
        .into_iter()
        .map(|(n, mb)| json!({ "name": n, "mb": (mb * 10.0).round() / 10.0 }))
        .collect();
    let (
        specs,
        gpu_t,
        gpu_w,
        is_scanning,
        scan_pct,
        scan_msg,
        scan_path,
        scan_status,
        has_scan,
        guard_enabled,
        active_capsule_id,
    ) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        (
            g.system_specs.clone(),
            g.prev_gpu_temp,
            g.prev_gpu_power,
            g.is_scanning,
            g.scan_pct,
            g.scan_msg.clone(),
            g.scan_path.clone(),
            g.scan_status.clone(),
            g.scan_result.is_some(),
            g.guard_enabled,
            g.active_capsule_id.clone(),
        )
    };
    json_response(
        StatusCode::OK,
        json!({
            "metrics": metrics,
            "top_ram": procs,
            "specs": specs,
            "gpu_temp_c": gpu_t,
            "gpu_power_w": gpu_w,
            "is_scanning": is_scanning,
            "scan_pct": scan_pct,
            "scan_msg": scan_msg,
            "scan_path": scan_path,
            "scan_status": scan_status,
            "has_scan": has_scan,
            "guard_enabled": guard_enabled,
            "anomalies": state.serialize_anomalies(),
            "active_capsule_id": active_capsule_id,
            "auto_capsule": state.serialize_auto_capsule(),
            "ecoqos": crate::ecoqos::get_ecoqos_status(false),
            "original_baseline": crate::backup_manager::get_original_baseline_info(),
        }),
    )
}

async fn api_scan_result(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let (is_scanning, scan_pct, scan_msg, completed_goals, applied_finding_ids) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        (
            g.is_scanning,
            g.scan_pct,
            g.scan_msg.clone(),
            g.completed_goal_ids.iter().cloned().collect::<Vec<_>>(),
            g.applied_finding_ids.iter().cloned().collect::<Vec<_>>(),
        )
    };
    json_response(
        StatusCode::OK,
        json!({
            "is_scanning": is_scanning,
            "scan_pct": scan_pct,
            "scan_msg": scan_msg,
            "scan": state.serialize_scan(),
            "cleanup_items": state.serialize_cleanup_items(),
            "completed_goals": completed_goals,
            "applied_finding_ids": applied_finding_ids,
        }),
    )
}

async fn api_cleanup_scan(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let items = tokio::task::spawn_blocking(scan_c_drive_cleanup_items)
        .await
        .unwrap_or_default();
    if let Ok(mut g) = state.inner.lock() {
        g.c_cleanup_items = items;
    }
    json_response(
        StatusCode::OK,
        json!({
            "items": state.serialize_cleanup_items(),
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_downloads_lifecycle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let min_days: i64 = qs
        .get("days")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(30)
        .clamp(0, 3650);
    let items = tokio::task::spawn_blocking(move || {
        crate::scanner::analyze_downloads_lifecycle_days(min_days)
    })
    .await
    .unwrap_or_default();
    let rec_bytes: u64 = items
        .iter()
        .filter(|i| i.default_selected)
        .map(|i| i.size_bytes)
        .sum();
    let total_bytes: u64 = items.iter().map(|i| i.size_bytes).sum();
    let rec_count = items.iter().filter(|i| i.default_selected).count();
    let prot_count = items.iter().filter(|i| i.protected).count();
    json_response(
        StatusCode::OK,
        json!({
            "ok": true,
            "min_days": min_days,
            "items": items,
            "recommended_count": rec_count,
            "recommended_human": format_bytes(rec_bytes),
            "protected_count": prot_count,
            "total_human": format_bytes(total_bytes),
        }),
    )
}

async fn api_dns_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let res = tokio::task::spawn_blocking(get_smart_dns_status)
        .await
        .unwrap_or_else(|_| json!({}));
    json_response(StatusCode::OK, res)
}

async fn api_backups(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    json_response(StatusCode::OK, state.serialize_backups())
}

async fn api_apps_discover(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let apps: Vec<Value> = tokio::task::spawn_blocking(|| discover_user_apps(24))
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|(lbl, exe)| json!({ "label": lbl, "exe": exe }))
        .collect();
    let selected = state
        .inner
        .lock()
        .map(|g| g.custom_apps.clone())
        .unwrap_or_default();
    json_response(
        StatusCode::OK,
        json!({ "apps": apps, "selected": selected }),
    )
}

async fn api_tools_bloatware(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let res = tokio::task::spawn_blocking(|| {
        let (clusters, svc_cnt, defender_ok) = get_villain_radar();
        let dev_items: Vec<Value> = scan_dev_disk_inventory()
            .into_iter()
            .map(|d| {
                let sz = format_bytes(d.total_bytes);
                let mut v = serde_json::to_value(d).unwrap_or_else(|_| json!({}));
                if let Some(m) = v.as_object_mut() {
                    m.insert("size_human".into(), json!(sz));
                }
                v
            })
            .collect();
        json!({
            "villains": clusters,
            "running_services": svc_cnt,
            "defender_enabled": defender_ok,
            "dev_disks": dev_items,
        })
    })
    .await
    .unwrap_or_else(|_| json!({}));
    json_response(StatusCode::OK, res)
}

async fn api_tools_optimizer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let (prof, specs, scan, changed_prof) = {
        let mut g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        let raw = qs
            .get("profile")
            .cloned()
            .unwrap_or_else(|| g.ai_profile.clone());
        let p = normalize_profile_key(&raw);
        let changed = p != g.ai_profile;
        g.ai_profile = p.clone();
        (p, g.system_specs.clone(), g.scan_result.clone(), changed)
    };
    if changed_prof {
        state.persist_fixes_state();
    }
    let snap = tokio::task::spawn_blocking(move || {
        analyze_ai_optimizations(&prof, specs.as_ref(), scan.as_ref())
    })
    .await
    .expect("optimizer task");
    if let Ok(mut g) = state.inner.lock() {
        g.ai_snapshot = Some(snap.clone());
    }
    json_response(
        StatusCode::OK,
        serde_json::to_value(snap).unwrap_or_else(|_| json!({})),
    )
}

async fn api_tools_thermal(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let snap = tokio::task::spawn_blocking(|| read_thermal_snapshot(true))
        .await
        .expect("thermal task");
    let prof = state
        .inner
        .lock()
        .map(|g| g.fan_profile.clone())
        .unwrap_or_else(|_| "Otomatik".into());
    let pts = fan_curve_points(&prof);
    json_response(
        StatusCode::OK,
        json!({ "snapshot": snap, "profile": prof, "curve_points": pts }),
    )
}

async fn api_tools_integrity(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let rep = tokio::task::spawn_blocking(run_windows_integrity_scan)
        .await
        .expect("integrity task");
    let summary = summarize_integrity_report(&rep);
    if let Ok(mut g) = state.inner.lock() {
        g.integrity_report = Some(rep.clone());
    }
    let mut payload = serde_json::to_value(rep).unwrap_or_else(|_| json!({}));
    if let Some(m) = payload.as_object_mut() {
        m.insert(
            "summary".into(),
            serde_json::to_value(summary).unwrap_or(Value::Null),
        );
        m.insert("ok".into(), json!(true));
    }
    json_response(StatusCode::OK, payload)
}

async fn api_tools_drivers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let mobo = state
        .inner
        .lock()
        .ok()
        .and_then(|g| g.system_specs.as_ref().map(|s| s.motherboard.clone()))
        .unwrap_or_default();
    let rep = tokio::task::spawn_blocking(move || run_driver_scan(&mobo))
        .await
        .expect("driver scan task");
    if let Ok(mut g) = state.inner.lock() {
        g.driver_report = Some(rep.clone());
    }
    let mut payload = serde_json::to_value(rep).unwrap_or_else(|_| json!({}));
    if let Some(m) = payload.as_object_mut() {
        m.insert("ok".into(), json!(true));
    }
    json_response(StatusCode::OK, payload)
}

async fn api_tools_drivers_check_updates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let (cached, mobo) = state
        .inner
        .lock()
        .ok()
        .map(|g| {
            (
                g.driver_report.clone(),
                g.system_specs
                    .as_ref()
                    .map(|s| s.motherboard.clone())
                    .unwrap_or_default(),
            )
        })
        .unwrap_or((None, String::new()));
    let (ok, rep) = tokio::task::spawn_blocking(move || {
        let mut r = cached.unwrap_or_else(|| run_driver_scan(&mobo));
        let ok = crate::scanner::check_driver_updates_windows_update(&mut r);
        (ok, r)
    })
    .await
    .expect("driver wu check task");
    if let Ok(mut g) = state.inner.lock() {
        g.driver_report = Some(rep.clone());
    }
    let mut payload = serde_json::to_value(rep).unwrap_or_else(|_| json!({}));
    if let Some(m) = payload.as_object_mut() {
        m.insert("ok".into(), json!(ok));
    }
    json_response(StatusCode::OK, payload)
}

fn canonical_incident_key(raw_key: &str, incident_id: &str) -> String {
    let id = incident_id.trim();
    if !id.is_empty() {
        return id.to_string();
    }
    raw_key
        .split("::")
        .next()
        .unwrap_or(raw_key)
        .trim()
        .to_string()
}

fn load_resolved_incidents_list() -> Vec<Value> {
    let raw = crate::settings_store::load_settings()
        .get("resolved_incidents")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::with_capacity(raw.len());
    for mut item in raw {
        let raw_key = item
            .get("key")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let raw_id = item
            .get("incident_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let canon = canonical_incident_key(&raw_key, &raw_id);
        if canon.is_empty() || !seen.insert(canon.clone()) {
            continue;
        }
        if let Some(obj) = item.as_object_mut() {
            obj.insert("key".into(), json!(canon));
            if raw_id.trim().is_empty() {
                obj.insert("incident_id".into(), json!(canon));
            }
        }
        out.push(item);
    }
    out
}

fn fallback_incident_from_key(key: &str, lang: &str) -> Option<(String, String)> {
    let (en_title, en_cat) = if key == "dcom_gamebar_10010" {
        (
            "Xbox Game Bar Background Timeout (DCOM 10010)".to_string(),
            "Gaming / Game Bar".to_string(),
        )
    } else if key == "vss_8193" {
        (
            "Volume Shadow Copy (VSS) Error (Event 8193)".to_string(),
            "Shadow Copy / VSS".to_string(),
        )
    } else if key.starts_with("net_") && key.ends_with("_1014") {
        (
            "DNS Resolution Timeout (Event 1014)".to_string(),
            "Network & Ping".to_string(),
        )
    } else if let Some(id) = key.strip_prefix("kernel_power_") {
        (
            format!("Unexpected Shutdown / BSOD (Event {id})"),
            "Power / BSOD".to_string(),
        )
    } else if let Some(comp) = key.strip_prefix("dcom_10010_") {
        (
            format!("Background DCOM Component Timed Out ({comp})"),
            "Background Service".to_string(),
        )
    } else if let Some(rest) = key.strip_prefix("scm_") {
        let (svc, id) = rest.rsplit_once('_')?;
        (
            format!("Background Service Failed: {svc} (Event {id})"),
            "Windows Service".to_string(),
        )
    } else {
        return None;
    };
    Some((
        crate::i18n_catalog::localize_incident_text(&en_title, lang),
        crate::i18n_catalog::localize_incident_text(&en_cat, lang),
    ))
}

fn localize_resolved_incidents(
    list: Vec<Value>,
    live_incidents: &[crate::stutter_audit::StutterIncident],
    lang: &str,
) -> Vec<Value> {
    let mut live_by_key: HashMap<String, (&str, &str)> = HashMap::new();
    for inc in live_incidents {
        let k = canonical_incident_key("", &inc.incident_id);
        if !k.is_empty() {
            live_by_key.insert(k, (inc.title.as_str(), inc.category_label.as_str()));
        }
    }
    list.into_iter()
        .map(|mut item| {
            let k = canonical_incident_key(
                item.get("key").and_then(Value::as_str).unwrap_or(""),
                item.get("incident_id").and_then(Value::as_str).unwrap_or(""),
            );
            if let Some(obj) = item.as_object_mut() {
                if let Some(&(lt, lc)) = live_by_key.get(&k) {
                    obj.insert("title".into(), json!(lt));
                    obj.insert("category_label".into(), json!(lc));
                } else {
                    let raw_t = obj.get("title").and_then(Value::as_str).unwrap_or("").to_string();
                    let raw_c = obj
                        .get("category_label")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let recognized = crate::i18n_catalog::localize_incident_text(&raw_t, crate::i18n::LANG_EN) != raw_t
                        || crate::i18n_catalog::localize_incident_text(&raw_t, crate::i18n::LANG_TR) != raw_t;
                    if recognized {
                        obj.insert(
                            "title".into(),
                            json!(crate::i18n_catalog::localize_incident_text(&raw_t, lang)),
                        );
                        obj.insert(
                            "category_label".into(),
                            json!(crate::i18n_catalog::localize_incident_text(&raw_c, lang)),
                        );
                    } else if let Some((ft, fc)) = fallback_incident_from_key(&k, lang) {
                        obj.insert("title".into(), json!(ft));
                        obj.insert("category_label".into(), json!(fc));
                    } else {
                        obj.insert(
                            "title".into(),
                            json!(crate::i18n_catalog::localize_incident_text(&raw_t, lang)),
                        );
                        obj.insert(
                            "category_label".into(),
                            json!(crate::i18n_catalog::localize_incident_text(&raw_c, lang)),
                        );
                    }
                }
            }
            item
        })
        .collect()
}

async fn api_tools_stutter(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let hours = qs
        .get("hours")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(168)
        .clamp(24, 168);
    let mut rep = tokio::task::spawn_blocking(move || crate::stutter_audit::run_stutter_audit(hours))
        .await
        .expect("stutter audit");
    let raw_resolved = load_resolved_incidents_list();
    let resolved_keys: std::collections::HashSet<String> = raw_resolved
        .iter()
        .map(|r| {
            canonical_incident_key(
                r.get("key").and_then(Value::as_str).unwrap_or(""),
                r.get("incident_id").and_then(Value::as_str).unwrap_or(""),
            )
        })
        .filter(|k| !k.is_empty())
        .collect();
    crate::stutter_audit::apply_resolved_filter(&mut rep, &resolved_keys);
    let lang = crate::i18n::get_lang();
    let loc_resolved = localize_resolved_incidents(raw_resolved, &rep.incidents, lang);
    let mut payload = serde_json::to_value(rep).unwrap_or_else(|_| json!({}));
    if let Some(obj) = payload.as_object_mut() {
        obj.insert("resolved_incidents".into(), json!(loc_resolved));
    }
    json_response(StatusCode::OK, payload)
}

async fn api_tools_stutter_resolve(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let raw_key = body.get("key").and_then(Value::as_str).unwrap_or("");
    let raw_id = body
        .get("incident_id")
        .and_then(Value::as_str)
        .unwrap_or("");
    let canon = canonical_incident_key(raw_key, raw_id);
    if canon.is_empty() {
        return json_response(StatusCode::BAD_REQUEST, json!({ "ok": false }));
    }
    let mut list = load_resolved_incidents_list();
    list.retain(|x| {
        let xk = x.get("key").and_then(Value::as_str).unwrap_or("");
        let xi = x.get("incident_id").and_then(Value::as_str).unwrap_or("");
        canonical_incident_key(xk, xi) != canon
    });
    let raw_title = body.get("title").and_then(Value::as_str).unwrap_or("");
    let raw_cat = body.get("category_label").and_then(Value::as_str).unwrap_or("");
    let canon_title = crate::i18n_catalog::localize_incident_text(raw_title, crate::i18n::LANG_EN);
    let canon_cat = crate::i18n_catalog::localize_incident_text(raw_cat, crate::i18n::LANG_EN);
    let action_ids: Vec<String> = body
        .get("action_ids")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    let entry = json!({
        "key": canon,
        "incident_id": canon,
        "title": canon_title,
        "category_label": canon_cat,
        "last_seen": body.get("last_seen").and_then(Value::as_str).unwrap_or(""),
        "actions_summary": body.get("actions_summary").and_then(Value::as_str).unwrap_or(""),
        "action_ids": action_ids,
        "resolved_at": chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
    });
    list.insert(0, entry);
    list.truncate(60);
    save_setting("resolved_incidents", json!(list));
    let loc_list = localize_resolved_incidents(list, &[], crate::i18n::get_lang());
    json_response(
        StatusCode::OK,
        json!({ "ok": true, "resolved_incidents": loc_list }),
    )
}

async fn api_tools_stutter_reopen(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let raw_key = body.get("key").and_then(Value::as_str).unwrap_or("");
    let raw_id = body
        .get("incident_id")
        .and_then(Value::as_str)
        .unwrap_or("");
    let canon = canonical_incident_key(raw_key, raw_id);
    let mut list = load_resolved_incidents_list();
    list.retain(|x| {
        let xk = x.get("key").and_then(Value::as_str).unwrap_or("");
        let xi = x.get("incident_id").and_then(Value::as_str).unwrap_or("");
        canonical_incident_key(xk, xi) != canon
    });
    save_setting("resolved_incidents", json!(list));
    let loc_list = localize_resolved_incidents(list, &[], crate::i18n::get_lang());
    json_response(
        StatusCode::OK,
        json!({ "ok": true, "resolved_incidents": loc_list }),
    )
}

async fn api_tools_storage_radar(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let path = qs
        .get("path")
        .cloned()
        .unwrap_or_else(|| r"C:\".to_string());
    let rep = tokio::task::spawn_blocking(move || crate::storage_radar::run_storage_radar(&path))
        .await
        .expect("storage radar");
    json_response(
        StatusCode::OK,
        serde_json::to_value(rep).unwrap_or_else(|_| json!({})),
    )
}

async fn api_tools_treemap(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let path = qs
        .get("path")
        .cloned()
        .unwrap_or_else(|| r"C:\".to_string());
    let rep = tokio::task::spawn_blocking(move || crate::storage_radar::scan_treemap_path(&path))
        .await
        .expect("treemap scan");
    json_response(
        StatusCode::OK,
        serde_json::to_value(rep).unwrap_or_else(|_| json!({})),
    )
}

async fn api_tools_open_path(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let raw = body
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let p = std::path::Path::new(&raw);
    if raw.is_empty() || !p.exists() {
        return json_response(
            StatusCode::OK,
            json!({
                "ok": false,
                "message": tr_en("Belirtilen klasör bulunamadı.", "Specified folder not found.")
            }),
        );
    }
    let ok = if p.is_file() {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let safe_raw = raw.replace('"', "");
            std::process::Command::new("explorer.exe")
                .raw_arg(format!("/select,\"{safe_raw}\""))
                .spawn()
                .is_ok()
        }
        #[cfg(not(windows))]
        {
            let target_dir = p.parent().unwrap_or(p).to_string_lossy().to_string();
            std::process::Command::new("explorer.exe")
                .arg(&target_dir)
                .spawn()
                .is_ok()
        }
    } else {
        std::process::Command::new("explorer.exe")
            .arg(&raw)
            .spawn()
            .is_ok()
    };
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "path": raw,
            "message": if ok {
                tr_en("Klasör Windows Gezgini'nde açıldı.", "Folder opened in Windows Explorer.")
            } else {
                tr_en("Klasör açılamadı.", "Failed to open folder.")
            }
        }),
    )
}

async fn api_tools_storage_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let item_id = body
        .get("item_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let res = tokio::task::spawn_blocking(move || {
        crate::storage_radar::execute_storage_heavy_action(&item_id)
    })
    .await
    .expect("storage action");
    let mut payload = serde_json::to_value(res).unwrap_or_else(|_| json!({}));
    if let Some(m) = payload.as_object_mut() {
        m.insert("backups".into(), state.serialize_backups());
    }
    json_response(StatusCode::OK, payload)
}

async fn api_ecoqos_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let st = tokio::task::spawn_blocking(|| crate::ecoqos::get_ecoqos_status(true))
        .await
        .expect("ecoqos status");
    json_response(
        StatusCode::OK,
        serde_json::to_value(st).unwrap_or_else(|_| json!({})),
    )
}

async fn api_ecoqos_config(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let enabled = body.get("enabled").and_then(Value::as_bool);
    let include_browsers = body.get("include_browsers").and_then(Value::as_bool);
    let st = tokio::task::spawn_blocking(move || {
        crate::ecoqos::update_ecoqos_config(enabled, include_browsers)
    })
    .await
    .expect("ecoqos config");
    json_response(
        StatusCode::OK,
        json!({
            "ok": true,
            "ecoqos": st,
        }),
    )
}

async fn api_ecoqos_apply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let cid = body
        .get("capsule_id")
        .and_then(Value::as_str)
        .unwrap_or("manual")
        .to_string();
    let (recs, summary, st) = tokio::task::spawn_blocking(move || {
        let (recs, summary) = crate::ecoqos::apply_ecoqos_for_capsule(&cid, "");
        let st = crate::ecoqos::get_ecoqos_status(false);
        (recs, summary, st)
    })
    .await
    .expect("ecoqos apply");
    json_response(
        StatusCode::OK,
        json!({
            "ok": true,
            "throttled_count": recs.len(),
            "message": summary,
            "ecoqos": st,
        }),
    )
}

async fn api_ecoqos_revert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let (restored, msg, st) = tokio::task::spawn_blocking(|| {
        let (n, msg) = crate::ecoqos::revert_ecoqos_from_backup(None);
        let st = crate::ecoqos::get_ecoqos_status(false);
        (n, msg, st)
    })
    .await
    .expect("ecoqos revert");
    json_response(
        StatusCode::OK,
        json!({
            "ok": true,
            "restored_count": restored,
            "message": msg,
            "ecoqos": st,
        }),
    )
}

fn parse_body(raw: &[u8]) -> Value {
    serde_json::from_slice::<Value>(raw)
        .ok()
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

async fn api_shutdown(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    if let Ok(mut g) = state.inner.lock() {
        g.shutdown_requested = true;
    }
    json_response(StatusCode::OK, json!({ "ok": true }))
}

async fn api_theme(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let raw = body
        .get("color_scheme")
        .and_then(Value::as_str)
        .unwrap_or("light");
    let scheme = match raw {
        "dark" => "dark",
        "light dark" => "light dark",
        _ => "light",
    }
    .to_string();
    if let Ok(mut g) = state.inner.lock() {
        g.color_scheme = scheme.clone();
    }
    save_setting("color_scheme", json!(scheme));
    if let Ok(guard) = state.window_actions.lock()
        && let Some(cb) = guard.as_ref()
    {
        (cb.set_theme)(scheme.clone());
    }
    json_response(
        StatusCode::OK,
        json!({ "ok": true, "color_scheme": scheme }),
    )
}

async fn api_language(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let raw_lang = body.get("lang").and_then(Value::as_str).unwrap_or("auto");
    let pref = crate::i18n::normalize_lang_pref(raw_lang);
    let lang = if pref == crate::i18n::LANG_AUTO {
        set_lang(crate::i18n::detect_system_lang())
    } else {
        set_lang(pref)
    };
    save_setting("language", json!(pref));
    if let Ok(mut g) = state.inner.lock() {
        g.lang_pref = pref.to_string();
    }
    state.relocalize_after_language_change();
    let (scan_msg, scan_status, is_scanning) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        (g.scan_msg.clone(), g.scan_status.clone(), g.is_scanning)
    };
    json_response(
        StatusCode::OK,
        json!({
            "ok": true,
            "lang": lang,
            "lang_pref": pref,
            "capsules": get_capsule_specs(None),
            "scan": state.serialize_scan(),
            "scan_msg": scan_msg,
            "scan_status": scan_status,
            "is_scanning": is_scanning,
            "cleanup_items": state.serialize_cleanup_items(),
            "backups": state.serialize_backups(),
            "original_baseline": crate::backup_manager::get_original_baseline_info(),
        }),
    )
}

async fn api_scan_start(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let started = state.start_scan();
    json_response(StatusCode::OK, json!({ "ok": true, "started": started }))
}

async fn api_quick_health_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let ids: Vec<String> = body
        .get("selected_ids")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let scan = state.inner.lock().ok().and_then(|g| g.scan_result.clone());
    let ids_clone = ids.clone();
    let (ok, msg, snap) =
        tokio::task::spawn_blocking(move || run_quick_health_fix(&ids_clone, scan.as_ref()))
            .await
            .expect("quick health");
    if let Ok(mut g) = state.inner.lock() {
        for id in ids {
            g.completed_goal_ids.insert(id);
        }
    }
    state.persist_fixes_state();
    let completed: Vec<String> = state
        .inner
        .lock()
        .map(|g| g.completed_goal_ids.iter().cloned().collect())
        .unwrap_or_default();
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "message": msg,
            "snapshot": snap,
            "backups": state.serialize_backups(),
            "completed_goals": completed,
            "scan": state.serialize_scan(),
        }),
    )
}

async fn api_capsule_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let cid = body
        .get("capsule_id")
        .and_then(Value::as_str)
        .unwrap_or(CAPSULE_GAMING)
        .to_string();
    let (scan, state_apps, saved_keys) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        (
            g.scan_result.clone(),
            g.custom_apps.clone(),
            g.capsule_prefs.get(&cid).cloned(),
        )
    };
    let apps: Vec<String> = body
        .get("custom_apps")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or(state_apps);
    let prev = tokio::task::spawn_blocking(move || {
        preview_capsule_changes(&cid, scan.as_ref(), Some(&apps))
    })
    .await
    .expect("capsule preview");
    json_response(
        StatusCode::OK,
        json!({ "ok": true, "preview": prev, "saved_selected_keys": saved_keys }),
    )
}

async fn api_capsule_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let cid = body
        .get("capsule_id")
        .and_then(Value::as_str)
        .unwrap_or(CAPSULE_GAMING)
        .to_string();
    if let Some(arr) = body.get("custom_apps").and_then(Value::as_array) {
        let apps: Vec<String> = arr
            .iter()
            .filter_map(Value::as_str)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if let Ok(mut g) = state.inner.lock() {
            g.custom_apps = apps.clone();
        }
        save_setting("custom_capsule_apps", json!(apps));
    }
    let selected_keys_vec: Option<Vec<String>> = body
        .get("selected_keys")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        });
    let remembered_keys_vec: Option<Vec<String>> = body
        .get("remembered_keys")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        });
    let selected_keys: Option<std::collections::HashSet<String>> = selected_keys_vec
        .as_ref()
        .map(|v| v.iter().cloned().collect());
    let (scan, apps) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        (g.scan_result.clone(), g.custom_apps.clone())
    };
    let cid_clone = cid.clone();
    let res = tokio::task::spawn_blocking(move || {
        run_capsule_with_selection(
            &cid_clone,
            scan.as_ref(),
            Some(&apps),
            "",
            false,
            selected_keys.as_ref(),
        )
    })
    .await
    .expect("capsule run");
    if let Ok(mut g) = state.inner.lock() {
        g.active_capsule_id = cid.clone();
        g.last_capsule_summary = res.summary.clone();
        if let Some(ref rk) = remembered_keys_vec {
            g.capsule_prefs.insert(cid.clone(), rk.clone());
        } else if let Some(ref kv) = selected_keys_vec {
            let entry = g.capsule_prefs.entry(cid.clone()).or_default();
            for k in kv {
                if !entry.contains(k) {
                    entry.push(k.clone());
                }
            }
        }
    }
    state.auto_capsule.notify_manual_override();
    state.persist_fixes_state();
    let delta = compute_capsule_delta(&res);
    json_response(
        StatusCode::OK,
        json!({
            "ok": res.ok,
            "summary": res.summary,
            "actions_taken": res.changes,
            "ram_delta_mb": delta.ram_delta_mb,
            "disk_delta_mb": delta.disk_delta_mb,
            "delta": delta,
            "snapshot_id": res.snapshot.snapshot_id,
            "active_capsule_id": cid,
            "auto_capsule": state.serialize_auto_capsule(),
            "ecoqos": crate::ecoqos::get_ecoqos_status(false),
            "original_baseline": crate::backup_manager::get_original_baseline_info(),
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_capsule_restore_original(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let (ok, message) =
        tokio::task::spawn_blocking(crate::backup_manager::restore_original_baseline)
            .await
            .expect("restore original baseline");
    if ok {
        if let Ok(mut g) = state.inner.lock() {
            g.active_capsule_id.clear();
            g.last_capsule_summary.clear();
        }
        state.persist_fixes_state();
    }
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "message": message,
            "active_capsule_id": "",
            "original_baseline": crate::backup_manager::get_original_baseline_info(),
            "ecoqos": crate::ecoqos::get_ecoqos_status(false),
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_auto_capsule_config(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let updated = state.auto_capsule.update_config(
        body.get("enabled").and_then(Value::as_bool),
        body.get("mode").and_then(Value::as_str),
        body.get("revert_enabled").and_then(Value::as_bool),
        body.get("cooldown_sec").and_then(Value::as_i64),
        body.get("revert_delay_sec").and_then(Value::as_i64),
    );
    json_response(
        StatusCode::OK,
        json!({ "ok": true, "auto_capsule": updated }),
    )
}

async fn api_auto_capsule_revert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let ac = state.auto_capsule.clone();
    let (ok, msg) = tokio::task::spawn_blocking(move || ac.revert_active_now())
        .await
        .unwrap_or((false, String::new()));
    if ok && let Ok(mut g) = state.inner.lock() {
        g.active_capsule_id.clear();
    }
    let active_cid = state
        .inner
        .lock()
        .map(|g| g.active_capsule_id.clone())
        .unwrap_or_default();
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "message": msg,
            "active_capsule_id": active_cid,
            "auto_capsule": state.serialize_auto_capsule(),
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_apps_custom(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let apps: Vec<String> = body
        .get("apps")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if let Ok(mut g) = state.inner.lock() {
        g.custom_apps = apps.clone();
    }
    save_setting("custom_capsule_apps", json!(apps));
    json_response(StatusCode::OK, json!({ "ok": true, "selected": apps }))
}

async fn api_cleanup_clean(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let ids: HashSet<String> = body
        .get("item_ids")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let label = body
        .get("label")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let targets: Vec<_> = state
        .inner
        .lock()
        .map(|g| {
            g.c_cleanup_items
                .iter()
                .filter(|i| ids.contains(&i.item_id))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let (bk, moved, freed, skipped, fresh) = tokio::task::spawn_blocking(move || {
        let (bk, moved, freed, skipped) = clean_disk_items_reversible(&targets, &label);
        let fresh = scan_c_drive_cleanup_items();
        (bk, moved, freed, skipped, fresh)
    })
    .await
    .expect("cleanup clean");
    if let Ok(mut g) = state.inner.lock() {
        g.c_cleanup_items = fresh;
    }
    let freed_human = format_bytes(freed);
    let message = if moved > 0 {
        let skip_note = if skipped > 0 {
            tr_en_string(
                format!(" • {skipped} kilitli dosya atlandı"),
                format!(" • {skipped} locked file(s) skipped"),
            )
        } else {
            String::new()
        };
        tr_en_string(
            format!("{freed_human} temizlendi ({moved} dosya yedekli taşındı{skip_note})."),
            format!("Cleaned {freed_human} ({moved} files backed up{skip_note})."),
        )
    } else if skipped > 0 {
        tr_en_string(
            format!(
                "Seçili {skipped} dosya şu an açık uygulamalar (tarayıcı veya Windows) tarafından kullanıldığı için temizlenemedi. İlgili uygulamaları kapatıp tekrar deneyin."
            ),
            format!(
                "All {skipped} selected file(s) are currently in use by open apps (browser or Windows). Close those apps and try again."
            ),
        )
    } else {
        tr_en(
            "Seçili öğelerde temizlenecek dosya kalmadı (zaten temiz).",
            "No files left to clean in the selected items (already clean).",
        )
        .to_string()
    };
    json_response(
        StatusCode::OK,
        json!({
            "ok": moved > 0,
            "moved": moved,
            "freed_bytes": freed,
            "freed_human": freed_human,
            "skipped_locked": skipped,
            "message": message,
            "backup": bk,
            "items": state.serialize_cleanup_items(),
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_cleanup_restore(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let mut bid = body
        .get("batch_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if bid.is_empty() {
        bid = list_disk_cleanup_backups()
            .into_iter()
            .find(|b| !b.reverted && !b.purged)
            .map(|b| b.batch_id)
            .unwrap_or_default();
    }
    let (ok, msg, restored, fresh) = tokio::task::spawn_blocking(move || {
        let (ok, msg, restored, _) = if bid.is_empty() {
            (
                false,
                tr_en("Aktif temizlik yedeği yok.", "No active cleanup backup.").into(),
                0,
                0,
            )
        } else {
            restore_disk_cleanup_backup(&bid)
        };
        let fresh = scan_c_drive_cleanup_items();
        (ok, msg, restored, fresh)
    })
    .await
    .expect("cleanup restore");
    if let Ok(mut g) = state.inner.lock() {
        g.c_cleanup_items = fresh;
    }
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "message": msg,
            "restored": restored,
            "items": state.serialize_cleanup_items(),
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_cleanup_purge(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let bid = body
        .get("batch_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let (ok, msg) = tokio::task::spawn_blocking(move || purge_disk_cleanup_backup(&bid))
        .await
        .expect("cleanup purge");
    json_response(
        StatusCode::OK,
        json!({ "ok": ok, "message": msg, "backups": state.serialize_backups() }),
    )
}

async fn api_downloads_recycle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let raw_paths: Vec<String> = body
        .get("paths")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let item_ids: Vec<String> = body
        .get("item_ids")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();

    let dl_root = home_dir()
        .join("Downloads")
        .to_string_lossy()
        .to_ascii_lowercase();
    let valid_paths: Vec<String> = raw_paths
        .iter()
        .filter(|p| {
            let low = p.to_ascii_lowercase();
            low.starts_with(&format!("{dl_root}\\")) && Path::new(p).is_file()
        })
        .cloned()
        .collect();
    if valid_paths.is_empty() {
        return json_response(
            StatusCode::OK,
            json!({ "ok": false, "moved": 0, "freed_human": "0 B", "failed": raw_paths.len() }),
        );
    }
    let min_days: i64 = body
        .get("min_days")
        .and_then(Value::as_i64)
        .unwrap_or(30)
        .clamp(0, 3650);
    let vp_clone = valid_paths.clone();
    let (moved, freed, failed, fresh_dl) = tokio::task::spawn_blocking(move || {
        let (moved, freed, failed) = send_to_recycle_bin(&vp_clone);
        let failed_set: HashSet<&str> = failed.iter().map(String::as_str).collect();
        let moved_paths: Vec<String> = vp_clone
            .iter()
            .filter(|p| !failed_set.contains(p.as_str()))
            .cloned()
            .collect();
        if !moved_paths.is_empty() {
            log_recycled_files(
                &moved_paths,
                freed,
                tr_en(
                    "İndirilenler Yaşam Döngüsü Temizliği",
                    "Downloads Lifecycle Cleanup",
                ),
            );
        }
        let fresh = crate::scanner::analyze_downloads_lifecycle_days(min_days);
        (moved, freed, failed, fresh)
    })
    .await
    .expect("dl recycle");
    let failed_set: HashSet<&str> = failed.iter().map(String::as_str).collect();
    if let Ok(mut g) = state.inner.lock() {
        for (idx, p) in raw_paths.iter().enumerate() {
            if !failed_set.contains(p.as_str()) && idx < item_ids.len() {
                g.recycled_download_ids.insert(item_ids[idx].clone());
            }
        }
    }
    json_response(
        StatusCode::OK,
        json!({
            "ok": moved > 0,
            "moved": moved,
            "freed_human": format_bytes(freed),
            "failed": failed.len(),
            "items": fresh_dl,
            "scan": state.serialize_scan(),
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_duplicates_recycle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let paths: Vec<String> = body
        .get("paths")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let item_ids: Vec<String> = body
        .get("item_ids")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let p_clone = paths.clone();
    let (moved, freed, failed) = tokio::task::spawn_blocking(move || {
        let (moved, freed, failed) = send_to_recycle_bin(&p_clone);
        let fset: HashSet<&str> = failed.iter().map(String::as_str).collect();
        let moved_paths: Vec<String> = p_clone
            .iter()
            .filter(|p| !fset.contains(p.as_str()))
            .cloned()
            .collect();
        if !moved_paths.is_empty() {
            log_recycled_files(&moved_paths, freed, "");
        }
        (moved, freed, failed)
    })
    .await
    .expect("dup recycle");
    let fset: HashSet<&str> = failed.iter().map(String::as_str).collect();
    if let Ok(mut g) = state.inner.lock() {
        for (idx, p) in paths.iter().enumerate() {
            if !fset.contains(p.as_str()) && idx < item_ids.len() {
                g.dismissed_dup_ids.insert(item_ids[idx].clone());
            }
        }
    }
    json_response(
        StatusCode::OK,
        json!({
            "ok": moved > 0,
            "moved": moved,
            "freed_human": format_bytes(freed),
            "failed": failed.len(),
            "scan": state.serialize_scan(),
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_findings_plan(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let wanted: Option<HashSet<String>> =
        body.get("rec_ids").and_then(Value::as_array).and_then(|a| {
            if a.is_empty() {
                None
            } else {
                Some(
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect(),
                )
            }
        });
    let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
    let mut plans = Vec::new();
    if let Some(ref scan) = g.scan_result {
        let targets: Vec<&DiagnosticFinding> = match &wanted {
            Some(w) => scan
                .findings
                .iter()
                .filter(|f| w.contains(&f.rec_id))
                .collect(),
            None => scan
                .findings
                .iter()
                .filter(|f| f.action_type != "none" && !g.applied_finding_ids.contains(&f.rec_id))
                .collect(),
        };
        for f in targets {
            let p = describe_finding_auto_fix(f, Some(scan));
            plans.push(json!({
                "rec_id": f.rec_id,
                "category": f.category,
                "impact": f.impact,
                "finding_title": f.title,
                "action_title": p.action_title,
                "steps": p.steps,
                "safety_note": p.safety_note,
            }));
        }
    }
    json_response(
        StatusCode::OK,
        json!({
            "health_score": g.scan_result.as_ref().map(|s| s.health_score),
            "has_scan": g.scan_result.is_some(),
            "plans": plans,
        }),
    )
}

async fn api_findings_execute(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let rec_id = body
        .get("rec_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let (scan, target) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        let found = g
            .scan_result
            .as_ref()
            .and_then(|s| s.findings.iter().find(|f| f.rec_id == rec_id).cloned())
            .unwrap_or_else(|| DiagnosticFinding {
                rec_id: if rec_id.is_empty() {
                    "find_ram_high".into()
                } else {
                    rec_id.clone()
                },
                category: "Durum".into(),
                title: tr_en(
                    "Koruyucu RAM & Önbellek Tazeleme",
                    "Preventive RAM & Cache Refresh",
                )
                .into(),
                impact: "İyi".into(),
                description: String::new(),
                action_type: "open_taskmgr".into(),
                target_path: None,
            });
        (g.scan_result.clone(), found)
    };
    let rid_final = target.rec_id.clone();
    let (ok, msg) =
        tokio::task::spawn_blocking(move || execute_finding_auto_fix(&target, scan.as_ref()))
            .await
            .expect("finding exec");
    if ok && !rid_final.is_empty() {
        if let Ok(mut g) = state.inner.lock() {
            g.applied_finding_ids.insert(rid_final.clone());
        }
        state.persist_fixes_state();
    }
    let applied: Vec<String> = state
        .inner
        .lock()
        .map(|g| g.applied_finding_ids.iter().cloned().collect())
        .unwrap_or_default();
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "rec_id": rid_final,
            "message": msg,
            "scan": state.serialize_scan(),
            "applied_finding_ids": applied,
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_dns_benchmark(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let res = tokio::task::spawn_blocking(run_smart_dns_benchmark)
        .await
        .unwrap_or_else(|_| json!({ "ok": false }));
    json_response(StatusCode::OK, res)
}

async fn api_dns_apply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let pid = body
        .get("provider_id")
        .and_then(Value::as_str)
        .map(str::to_string);
    let primary = body
        .get("primary")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let secondary = body
        .get("secondary")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let label = body
        .get("label")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let (ok, msg, sid, status) = tokio::task::spawn_blocking(move || {
        apply_smart_dns_provider(pid.as_deref(), &primary, &secondary, &label)
    })
    .await
    .expect("dns apply");
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "message": msg,
            "snapshot_id": sid,
            "status": status,
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_dns_revert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let sid = body
        .get("snapshot_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let to_auto = body
        .get("to_auto")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let (ok, msg, status) = tokio::task::spawn_blocking(move || revert_smart_dns(&sid, to_auto))
        .await
        .expect("dns revert");
    json_response(
        StatusCode::OK,
        json!({ "ok": ok, "message": msg, "status": status, "backups": state.serialize_backups() }),
    )
}

async fn api_dns_flush(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let (ok, msg) = tokio::task::spawn_blocking(flush_dns_cache)
        .await
        .expect("dns flush");
    json_response(StatusCode::OK, json!({ "ok": ok, "message": msg }))
}

async fn api_network_quality_test(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let scan_all = body
        .get("scan_all")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let run_bufferbloat = body
        .get("run_bufferbloat")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let diag = tokio::task::spawn_blocking(move || {
        crate::network_quality::run_connection_quality_test(scan_all, run_bufferbloat)
    })
    .await
    .expect("network quality test");
    json_response(StatusCode::OK, diag)
}

async fn api_network_latency_apply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let (ok, msg, status) =
        tokio::task::spawn_blocking(crate::network_quality::apply_network_latency_mode)
            .await
            .expect("network latency apply");
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "message": msg,
            "status": status,
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_network_latency_revert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let sid = body
        .get("snapshot_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let to_defaults = body
        .get("to_defaults")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let (ok, msg, status) = tokio::task::spawn_blocking(move || {
        crate::network_quality::revert_network_latency_mode(&sid, to_defaults)
    })
    .await
    .expect("network latency revert");
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "message": msg,
            "status": status,
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_backups_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let snap = tokio::task::spawn_blocking(|| {
        create_backup_snapshot(
            tr_en("💾 Manuel Sistem Yedeği", "💾 Manual System Snapshot"),
            "manual",
            None,
            vec![
                tr_en(
                    "Kullanıcı tarafından kaydedilen güvenli geri dönüş noktası",
                    "User-created safe restore point",
                )
                .into(),
            ],
        )
    })
    .await
    .expect("backup create");
    json_response(
        StatusCode::OK,
        json!({ "ok": true, "snapshot": snap, "backups": state.serialize_backups() }),
    )
}

async fn api_backups_restore(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let mut sid = body
        .get("snapshot_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let snaps = list_backup_snapshots();
    if sid.is_empty()
        && let Some(first) = snaps.first()
    {
        sid = first.snapshot_id.clone();
    }
    let target_capsule = snaps
        .iter()
        .find(|s| s.snapshot_id == sid)
        .map(|s| s.capsule_id.clone());
    let sid_clone = sid.clone();
    let (ok, msg) = tokio::task::spawn_blocking(move || {
        if sid_clone.is_empty() {
            (
                false,
                tr_en("Yedek bulunamadı.", "No snapshot found.").into(),
            )
        } else {
            restore_backup_snapshot(&sid_clone)
        }
    })
    .await
    .expect("backup restore");

    if ok && let Some(cap) = target_capsule {
        if let Ok(mut g) = state.inner.lock() {
            if cap == "quick_check" {
                g.completed_goal_ids.clear();
            } else if cap == g.active_capsule_id {
                g.active_capsule_id.clear();
            } else if cap == "fine_tuning"
                || cap == "finding_auto_fix"
                || cap.starts_with("finding")
            {
                g.applied_finding_ids.clear();
                g.applied_opt_ids.clear();
            }
        }
        state.persist_fixes_state();
        state.auto_capsule.notify_manual_revert(&sid);
    }

    let (active_cid, completed) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        (
            g.active_capsule_id.clone(),
            g.completed_goal_ids.iter().cloned().collect::<Vec<_>>(),
        )
    };
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "message": msg,
            "active_capsule_id": active_cid,
            "completed_goals": completed,
            "auto_capsule": state.serialize_auto_capsule(),
            "ecoqos": crate::ecoqos::get_ecoqos_status(false),
            "scan": state.serialize_scan(),
            "backups": state.serialize_backups(),
        }),
    )
}

async fn api_backups_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let sid = body
        .get("snapshot_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    delete_backup_snapshot(&sid);
    json_response(
        StatusCode::OK,
        json!({ "ok": true, "backups": state.serialize_backups() }),
    )
}

async fn api_backups_open_recycle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let _ = open_windows_recycle_bin();
    json_response(StatusCode::OK, json!({ "ok": true }))
}

async fn api_backups_recycle_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let sess = get_session_recycle_summary();
    let (bin_count, bin_bytes) = tokio::task::spawn_blocking(query_windows_recycle_bin)
        .await
        .unwrap_or((0, 0));
    json_response(
        StatusCode::OK,
        json!({
            "session_count": sess.file_count,
            "session_bytes": sess.total_bytes,
            "session_human": format_bytes(sess.total_bytes),
            "sample_files": sess.sample_files,
            "bin_count": bin_count,
            "bin_bytes": bin_bytes,
            "bin_human": format_bytes(bin_bytes),
        }),
    )
}

async fn api_backups_empty_recycle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let ok = tokio::task::spawn_blocking(empty_windows_recycle_bin)
        .await
        .unwrap_or(false);
    json_response(StatusCode::OK, json!({ "ok": ok }))
}

async fn api_tools_optimizer_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let opt_id = body
        .get("opt_id")
        .and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let (prof, specs, scan) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        let p = body
            .get("profile")
            .and_then(Value::as_str)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| g.ai_profile.clone());
        (p, g.system_specs.clone(), g.scan_result.clone())
    };
    let prev = tokio::task::spawn_blocking(move || {
        preview_optimization_changes(opt_id.as_deref(), &prof, specs.as_ref(), scan.as_ref())
    })
    .await
    .expect("opt preview");
    json_response(StatusCode::OK, json!({ "ok": true, "preview": prev }))
}

async fn api_tools_optimizer_apply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let opt_id = body
        .get("opt_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let (prof, specs, scan, cached_snap) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        (
            g.ai_profile.clone(),
            g.system_specs.clone(),
            g.scan_result.clone(),
            g.ai_snapshot.clone(),
        )
    };
    let st = state.clone();
    let res = tokio::task::spawn_blocking(move || {
        let snap = cached_snap.unwrap_or_else(|| analyze_ai_optimizations(&prof, specs.as_ref(), scan.as_ref()));
        let targets: Vec<_> = if !opt_id.is_empty() {
            snap.items.into_iter().filter(|i| i.opt_id == opt_id).collect()
        } else {
            snap.items.into_iter().filter(|i| !i.already_optimal && i.can_auto_apply).collect()
        };
        if targets.is_empty() {
            return json!({ "ok": true, "message": tr_en("Tüm otomatik ayarlar zaten optimize!", "All automatic tweaks already optimal!") });
        }
        let n = targets.len();
        let b_snap = create_backup_snapshot(
            &if n == 1 {
                "Fine Tuning (1 tweak)".to_string()
            } else {
                format!("Fine Tuning ({n} tweaks)")
            },
            "fine_tuning",
            None,
            Vec::new(),
        );
        let mut msgs = Vec::new();
        for it in &targets {
            let (ok, msg) = apply_ai_optimization(it, scan.as_ref());
            if ok {
                msgs.push(format!("{}: {msg}", it.title));
                if let Ok(mut g) = st.inner.lock() {
                    g.applied_opt_ids.insert(it.opt_id.clone());
                }
            }
        }
        if !msgs.is_empty() {
            update_snapshot_changes(&b_snap.snapshot_id, msgs.clone(), None);
            st.persist_fixes_state();
        }
        let fresh = analyze_ai_optimizations(&prof, specs.as_ref(), scan.as_ref());
        if let Ok(mut g) = st.inner.lock() {
            g.ai_snapshot = Some(fresh.clone());
        }
        let last_msg = msgs.last().cloned().unwrap_or_else(|| tr_en("Ayarlar uygulandı.", "Settings applied.").into());
        json!({
            "ok": true,
            "message": last_msg,
            "snapshot": fresh,
            "backups": st.serialize_backups(),
        })
    })
    .await
    .expect("opt apply");
    json_response(StatusCode::OK, res)
}

async fn api_tools_fan_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let prof = body
        .get("profile")
        .and_then(Value::as_str)
        .unwrap_or("Otomatik")
        .to_string();
    if let Ok(mut g) = state.inner.lock() {
        g.fan_profile = prof.clone();
    }
    state.persist_fixes_state();
    let active = prof != "Sessiz";
    let (ok, msg) = tokio::task::spawn_blocking(move || apply_windows_cooling_policy(active))
        .await
        .expect("cooling policy");
    let pts = fan_curve_points(&prof);
    json_response(
        StatusCode::OK,
        json!({ "ok": ok, "message": msg, "profile": prof, "curve_points": pts }),
    )
}

async fn api_tools_sfc(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let launched = launch_elevated_sfc_verify();
    let msg = if launched {
        tr_en(
            "Yönetici onaylı salt-okunur 'sfc /verifyonly' penceresi başlatıldı.",
            "Elevated read-only 'sfc /verifyonly' console launched.",
        )
    } else {
        tr_en(
            "SFC doğrulaması başlatılamadı (UAC onayı iptal edilmiş olabilir).",
            "Could not launch SFC verification (UAC prompt may have been declined).",
        )
    };
    json_response(StatusCode::OK, json!({ "ok": launched, "message": msg }))
}

async fn api_tools_driver_url(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let provider = body.get("provider").and_then(Value::as_str).unwrap_or("");
    let device = body
        .get("device_name")
        .and_then(Value::as_str)
        .unwrap_or("");
    let category = body.get("category").and_then(Value::as_str).unwrap_or("");
    let req_url = body
        .get("official_url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let req_label = body
        .get("official_label")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let mobo = state
        .inner
        .lock()
        .ok()
        .and_then(|g| g.system_specs.as_ref().map(|s| s.motherboard.clone()))
        .unwrap_or_default();
    let (mut url, mut label, hint) =
        resolve_official_driver_source(provider, device, category, &mobo);
    if req_url.starts_with("https://") || req_url.starts_with("http://") {
        url = req_url.to_string();
    }
    if !req_label.is_empty() {
        label = req_label.to_string();
    }
    let opened = hidden_command("cmd")
        .args(["/C", "start", "", &url])
        .spawn()
        .is_ok();
    if opened {
        json_response(
            StatusCode::OK,
            json!({
                "ok": true,
                "url": url,
                "label": label,
                "hint": hint,
                "message": tr_en_string(format!("Resmi sayfa açıldı: {label} ({url})"), format!("Opened official page: {label} ({url})")),
            }),
        )
    } else {
        json_response(
            StatusCode::OK,
            json!({ "ok": false, "url": url, "label": label, "error": "Could not open browser" }),
        )
    }
}

async fn api_anomalies_toggle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let enabled = {
        let mut g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(en) = body.get("enabled").and_then(Value::as_bool) {
            g.guard_enabled = en;
        } else {
            g.guard_enabled = !g.guard_enabled;
        }
        g.guard_enabled
    };
    state.persist_fixes_state();
    json_response(
        StatusCode::OK,
        json!({ "ok": true, "guard_enabled": enabled }),
    )
}

async fn api_anomalies_test(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let (top_cpu, _) = tokio::task::spawn_blocking(|| crate::state::sample_live_top_processes(6))
        .await
        .unwrap_or_default();
    let prim = top_cpu
        .first()
        .and_then(|p| p.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let alert = state.push_anomaly_rich(
        "cpu_spike",
        "warn",
        tr_en("Canlı Anomali Koruması Aktif (Test)", "Live Anomaly Guard Active (Test)"),
        tr_en(
            "Sağ alt canlı uyarı sistemi aktif! İncele ve Çöz'e tıklayarak aktif işlemleri analiz edip tek tıkla kısıtlayabilirsin.",
            "Bottom-right live alert system is active! Click Inspect & Fix to diagnose active processes and apply 1-click fixes.",
        ),
        "TEST",
        "inspect_anomaly",
        top_cpu,
        Some(json!({ "primary_culprit": prim, "in_game": false, "is_test": true })),
    );
    json_response(
        StatusCode::OK,
        json!({ "ok": true, "alert": alert, "anomalies": state.serialize_anomalies() }),
    )
}

async fn api_anomalies_fix(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let action = body
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let proc_name = body
        .get("process_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let exclude_app = body
        .get("exclude_app")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();

    let (ok, count, protected, freed_mb, msg, ecoqos_st) = tokio::task::spawn_blocking(move || {
        match action.as_str() {
            "throttle_proc" => {
                let (cnt, prot, m) = crate::ecoqos::apply_ecoqos_to_process_name(&proc_name);
                let st = crate::ecoqos::get_ecoqos_status(false);
                (cnt > 0, cnt, prot, 0.0_f64, m, Some(st))
            }
            "throttle_all_bg" => {
                let (recs, m) =
                    crate::ecoqos::apply_ecoqos_for_capsule("cpu_spike_guard", &exclude_app);
                let st = crate::ecoqos::get_ecoqos_status(false);
                (!recs.is_empty(), recs.len(), false, 0.0_f64, m, Some(st))
            }
            "trim_ram" => {
                let (cnt, mb) = crate::capsules::trim_idle_background_ram(&exclude_app);
                let mb_r = (mb * 10.0).round() / 10.0;
                let m = if cnt > 0 {
                    tr_en_string(
                        format!("{cnt} arka plan süreci sıkıştırıldı (~{mb_r:.0} MB RAM serbest bırakıldı)."),
                        format!("Trimmed {cnt} background process(es) (~{mb_r:.0} MB RAM released)."),
                    )
                } else {
                    tr_en(
                        "Sıkıştırılacak uygun arka plan süreci bulunmadı.",
                        "No idle background processes needed memory trimming.",
                    )
                    .to_string()
                };
                (cnt > 0, cnt, false, mb_r, m, None)
            }
            "revert_ecoqos" => {
                let (cnt, m) = crate::ecoqos::revert_ecoqos_from_backup(None);
                let st = crate::ecoqos::get_ecoqos_status(false);
                (true, cnt, false, 0.0_f64, m, Some(st))
            }
            _ => (
                false,
                0,
                false,
                0.0_f64,
                tr_en("Bilinmeyen işlem.", "Unknown action.").to_string(),
                None,
            ),
        }
    })
    .await
    .expect("anomaly fix");

    if ok {
        let culprit_key = body
            .get("process_name")
            .and_then(Value::as_str)
            .unwrap_or("");
        if !culprit_key.is_empty() {
            state.snooze_anomaly("cpu_spike", culprit_key, 1200);
        }
    }

    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "count": count,
            "protected": protected,
            "freed_mb": freed_mb,
            "message": msg,
            "ecoqos": ecoqos_st,
        }),
    )
}

async fn api_anomalies_snooze(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let kind = body.get("kind").and_then(Value::as_str).unwrap_or("cpu_spike");
    let culprit = body.get("culprit").and_then(Value::as_str).unwrap_or("");
    let minutes = body.get("minutes").and_then(Value::as_u64).unwrap_or(60).clamp(5, 720);
    let alert_id = body.get("alert_id").and_then(Value::as_str).unwrap_or("");
    state.snooze_anomaly(kind, culprit, minutes * 60);
    if !alert_id.is_empty() {
        state.dismiss_anomaly(alert_id);
    }
    json_response(
        StatusCode::OK,
        json!({
            "ok": true,
            "minutes": minutes,
            "anomalies": state.serialize_anomalies(),
        }),
    )
}

async fn api_anomalies_dismiss(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let aid = body.get("alert_id").and_then(Value::as_str).unwrap_or("");
    state.dismiss_anomaly(aid);
    json_response(
        StatusCode::OK,
        json!({ "ok": true, "anomalies": state.serialize_anomalies() }),
    )
}

async fn api_window_minimize(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    if let Ok(guard) = state.window_actions.lock()
        && let Some(cb) = guard.as_ref()
    {
        (cb.minimize)();
        return json_response(StatusCode::OK, json!({ "ok": true }));
    }
    json_response(StatusCode::OK, json!({ "ok": false }))
}

async fn api_window_minimize_tray(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    if let Ok(guard) = state.window_actions.lock()
        && let Some(cb) = guard.as_ref()
    {
        (cb.hide_to_tray)();
        return json_response(StatusCode::OK, json!({ "ok": true }));
    }
    json_response(StatusCode::OK, json!({ "ok": false }))
}

async fn api_window_confirm_exit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    if let Ok(mut g) = state.inner.lock() {
        g.shutdown_requested = true;
    }
    if let Ok(guard) = state.window_actions.lock()
        && let Some(cb) = guard.as_ref()
    {
        (cb.confirm_exit)();
    }
    json_response(StatusCode::OK, json!({ "ok": true }))
}

async fn api_tools_live_processes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let (top_cpu, top_ram) =
        tokio::task::spawn_blocking(|| crate::state::sample_live_top_processes(8))
            .await
            .unwrap_or_default();
    json_response(
        StatusCode::OK,
        json!({
            "ok": true,
            "top_cpu": top_cpu,
            "top_ram": top_ram,
        }),
    )
}

async fn api_tools_startup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let rep = tokio::task::spawn_blocking(crate::startup_manager::scan_startup_manager)
        .await
        .expect("startup manager scan");
    json_response(
        StatusCode::OK,
        serde_json::to_value(rep).unwrap_or(json!({ "ok": false })),
    )
}

async fn api_tools_startup_toggle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let item_id = body
        .get("item_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let enable = body.get("enable").and_then(Value::as_bool).unwrap_or(true);
    let state_bg = state.clone();
    let (res, report, backups) = tokio::task::spawn_blocking(move || {
        let r = crate::startup_manager::toggle_startup_entry(&item_id, enable);
        let rep = crate::startup_manager::scan_startup_manager();
        let bks = state_bg.serialize_backups();
        (r, rep, bks)
    })
    .await
    .expect("startup toggle");

    json_response(
        StatusCode::OK,
        json!({
            "ok": res.ok,
            "item_id": res.item_id,
            "enabled": res.enabled,
            "message": res.message,
            "snapshot_id": res.snapshot_id,
            "report": report,
            "backups": backups,
        }),
    )
}

async fn api_tools_uninstaller(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let source = qs
        .get("source")
        .cloned()
        .unwrap_or_else(|| "desktop".to_string());
    let rep = tokio::task::spawn_blocking(move || {
        crate::app_uninstaller::list_installed_apps(&source)
    })
    .await
    .expect("list installed apps");
    json_response(
        StatusCode::OK,
        serde_json::to_value(rep).unwrap_or(json!({ "ok": false })),
    )
}

async fn api_tools_uninstaller_icon(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let app_id = qs.get("id").cloned().unwrap_or_default();
    let png = tokio::task::spawn_blocking(move || crate::app_uninstaller::get_app_icon_png(&app_id))
        .await
        .ok()
        .flatten();
    match png {
        Some(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/png")
            .header(header::CACHE_CONTROL, "private, max-age=3600")
            .body(Body::from(bytes))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn api_tools_uninstaller_uninstall(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let app_id = body
        .get("app_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let res = tokio::task::spawn_blocking(move || {
        crate::app_uninstaller::run_standard_uninstall(&app_id)
    })
    .await
    .expect("run standard uninstall");
    json_response(
        StatusCode::OK,
        serde_json::to_value(res).unwrap_or(json!({ "ok": false })),
    )
}

async fn api_tools_uninstaller_leftovers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let app_id = body
        .get("app_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let mode = body
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or("force_remove")
        .to_string();
    let app_name = body
        .get("app_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let publisher = body
        .get("publisher")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let install_location = body
        .get("install_location")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let source = body
        .get("source")
        .and_then(Value::as_str)
        .unwrap_or("desktop")
        .to_string();
    let rep = tokio::task::spawn_blocking(move || {
        crate::app_uninstaller::scan_leftovers_with_fallback(
            &app_id,
            &app_name,
            &publisher,
            &install_location,
            &source,
            &mode,
        )
    })
    .await
    .expect("scan app leftovers");
    json_response(
        StatusCode::OK,
        serde_json::to_value(rep).unwrap_or(json!({ "ok": false })),
    )
}

async fn api_tools_uninstaller_purge(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let fs_paths: Vec<String> = body
        .get("fs_paths")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let reg_paths: Vec<String> = body
        .get("reg_paths")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let kill_dir = body
        .get("kill_install_dir")
        .and_then(Value::as_str)
        .map(str::to_string);
    let res = tokio::task::spawn_blocking(move || {
        crate::app_uninstaller::purge_leftovers_permanent(
            &fs_paths,
            &reg_paths,
            kill_dir.as_deref(),
        )
    })
    .await
    .expect("purge app leftovers");
    json_response(
        StatusCode::OK,
        serde_json::to_value(res).unwrap_or(json!({ "ok": false })),
    )
}

async fn api_app_lifecycle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let st = tokio::task::spawn_blocking(crate::app_lifecycle::get_app_lifecycle_status)
        .await
        .expect("app lifecycle status");
    json_response(
        StatusCode::OK,
        serde_json::to_value(st).unwrap_or(json!({ "ok": false })),
    )
}

async fn api_app_autostart(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let enable = body.get("enable").and_then(Value::as_bool).unwrap_or(false);
    let (ok, message, autostart) =
        tokio::task::spawn_blocking(move || crate::app_lifecycle::set_autostart(enable))
            .await
            .expect("set autostart");
    json_response(
        StatusCode::OK,
        json!({
            "ok": ok,
            "message": message,
            "autostart": autostart,
        }),
    )
}

async fn api_app_update_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let override_repo = body
        .get("repo")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let res = tokio::task::spawn_blocking(move || {
        crate::app_lifecycle::check_for_updates(override_repo.as_deref())
    })
    .await
    .expect("update check");
    json_response(
        StatusCode::OK,
        serde_json::to_value(res).unwrap_or(json!({ "ok": false })),
    )
}

async fn api_app_open_release(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let url = body
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let (ok, message) =
        tokio::task::spawn_blocking(move || crate::app_lifecycle::open_github_release_url(&url))
            .await
            .expect("open release url");
    json_response(StatusCode::OK, json!({ "ok": ok, "message": message }))
}

async fn api_tools_diagnostic_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let (cached_specs, active_cap) = state
        .inner
        .lock()
        .map(|g| (g.system_specs.clone(), g.active_capsule_id.clone()))
        .unwrap_or((None, String::new()));

    let rep = tokio::task::spawn_blocking(move || {
        crate::diag_report::generate_diagnostic_report(cached_specs, &active_cap)
    })
    .await
    .expect("diagnostic report");
    json_response(
        StatusCode::OK,
        serde_json::to_value(rep).unwrap_or(json!({ "ok": false })),
    )
}

async fn api_tools_diagnostic_report_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let md = body
        .get("markdown")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if md.trim().is_empty() {
        return json_response(
            StatusCode::OK,
            json!({
                "ok": false,
                "path": "",
                "message": tr_en("Kaydedilecek rapor içeriği boş.", "Report content is empty."),
            }),
        );
    }
    let (ok, path, message) =
        tokio::task::spawn_blocking(move || crate::diag_report::save_diagnostic_report_file(&md))
            .await
            .expect("save diagnostic report");
    json_response(
        StatusCode::OK,
        json!({ "ok": ok, "path": path, "message": message }),
    )
}

async fn api_ai_explain(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(qs): Query<HashMap<String, String>>,
    body_bytes: axum::body::Bytes,
) -> Response {
    state.touch();
    if !check_token(&state, &headers, &qs) {
        return unauthorized();
    }
    let body = parse_body(&body_bytes);
    let topic = body
        .get("topic")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let kind = body
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let command = body
        .get("command")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let protected = body.get("protected").and_then(Value::as_bool);
    let hint = body
        .get("hint")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let card = crate::ai_knowledge::explain_item(&topic, &name, &kind, &command, protected, &hint);
    json_response(
        StatusCode::OK,
        serde_json::to_value(card).unwrap_or(json!({ "ok": false })),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};

    fn raw_http(
        port: u16,
        method: &str,
        path: &str,
        token: Option<&str>,
        body: Option<&str>,
    ) -> (u16, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect smoke server");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(10)))
            .ok();
        let body_str = body.unwrap_or("");
        let mut req =
            format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n");
        if let Some(tok) = token {
            req.push_str(&format!("X-CoreOptimizer-Token: {tok}\r\n"));
        }
        if !body_str.is_empty() {
            req.push_str("Content-Type: application/json\r\n");
            req.push_str(&format!("Content-Length: {}\r\n", body_str.len()));
        }
        req.push_str("\r\n");
        req.push_str(body_str);
        stream.write_all(req.as_bytes()).expect("write request");
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        let raw = String::from_utf8_lossy(&buf).to_string();
        let status = raw
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|c| c.parse::<u16>().ok())
            .unwrap_or(0);
        let body_out = raw
            .split_once("\r\n\r\n")
            .map(|(_, b)| b.to_string())
            .unwrap_or_default();
        (status, body_out)
    }

    #[tokio::test]
    async fn http_contract_smoke_tests() {
        let token = "smoke-test-token-123".to_string();
        let app_state = AppState::new(token.clone(), false);
        let app = build_router(app_state);

        let listener = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
            .await
            .expect("bind ephemeral port");
        let port = listener.local_addr().expect("addr").port();
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let tok = token.clone();
        tokio::task::spawn_blocking(move || {
            // 1. Embedded index.html & static assets
            let (st_idx, html) = raw_http(port, "GET", "/", None, None);
            assert_eq!(st_idx, 200);
            assert!(html.contains("Core Optimizer"));
            assert!(html.contains("cleanTabStorage"));
            assert!(html.contains("valueSummaryCard"));
            assert!(html.contains("diagReportModal"));
            assert!(html.contains("appLifecycleModal"));

            let (st_js, js) = raw_http(port, "GET", "/app.js", None, None);
            assert_eq!(st_js, 200);
            assert!(js.contains("openDiagnosticReportModal"));

            let (st_css, css) = raw_http(port, "GET", "/styles.css", None, None);
            assert_eq!(st_css, 200);
            assert!(css.contains(".value-ledger-card"));

            // 2. Path traversal blocked
            let (st_trav, _) = raw_http(port, "GET", "/..%2Fweb_app.py", None, None);
            assert!(st_trav == 403 || st_trav == 404);

            // 3. Auth required on API endpoints
            let (st_unauth, _) = raw_http(port, "GET", "/api/backups", None, None);
            assert_eq!(st_unauth, 401);

            // 4. Backups + ValueSummary contract
            let (st_bk, bk_body) = raw_http(port, "GET", "/api/backups", Some(&tok), None);
            assert_eq!(st_bk, 200);
            let bk_json: Value = serde_json::from_str(&bk_body).expect("backups json");
            assert!(bk_json.get("snapshots").is_some());
            assert!(bk_json.get("value_summary").is_some());
            assert!(bk_json["value_summary"].get("total_freed_human").is_some());

            // 5. App Lifecycle status contract
            let (st_lc, lc_body) = raw_http(port, "GET", "/api/app/lifecycle", Some(&tok), None);
            assert_eq!(st_lc, 200);
            let lc_json: Value = serde_json::from_str(&lc_body).expect("lifecycle json");
            assert_eq!(lc_json["ok"], json!(true));
            assert!(lc_json.get("autostart").is_some());

            // 6. Safety guards reject invalid targets cleanly (zero host side effects)
            let (st_sa, sa_body) = raw_http(
                port,
                "POST",
                "/api/tools/storage-action",
                Some(&tok),
                Some(r#"{"item_id":"invalid_smoke_id"}"#),
            );
            assert_eq!(st_sa, 200);
            let sa_json: Value = serde_json::from_str(&sa_body).expect("storage action json");
            assert_eq!(sa_json["ok"], json!(false));

            let (st_su, su_body) = raw_http(
                port,
                "POST",
                "/api/tools/startup/toggle",
                Some(&tok),
                Some(r#"{"item_id":"invalid_smoke_id","enable":false}"#),
            );
            assert_eq!(st_su, 200);
            let su_json: Value = serde_json::from_str(&su_body).expect("startup toggle json");
            assert_eq!(su_json["ok"], json!(false));

            let (st_rel, rel_body) = raw_http(
                port,
                "POST",
                "/api/app/open-release",
                Some(&tok),
                Some(r#"{"url":"http://evil.example/bad.exe"}"#),
            );
            assert_eq!(st_rel, 200);
            let rel_json: Value = serde_json::from_str(&rel_body).expect("open release json");
            assert_eq!(rel_json["ok"], json!(false));

            // 7. Item Info Pop-Up & Opt-In Power Plan Preview contract
            let (st_exp, exp_body) = raw_http(
                port,
                "POST",
                "/api/ai/explain",
                Some(&tok),
                Some(r#"{"topic":"ecoqos"}"#),
            );
            assert_eq!(st_exp, 200);
            let exp_json: Value = serde_json::from_str(&exp_body).expect("explain json");
            assert_eq!(exp_json["ok"], json!(true));
            assert!(exp_json["title"].as_str().unwrap_or("").contains("EcoQoS"));

            // 8. Capsule Preview verifies Power Plan is NEVER touched and safe RAM Relief is present
            let (st_pv, pv_body) = raw_http(
                port,
                "POST",
                "/api/capsule/preview",
                Some(&tok),
                Some(r#"{"capsule_id":"gaming"}"#),
            );
            assert_eq!(st_pv, 200);
            let pv_json: Value = serde_json::from_str(&pv_body).expect("preview json");
            assert_eq!(pv_json["ok"], json!(true));
            let items = pv_json["preview"]["items"]
                .as_array()
                .expect("preview items");
            assert!(
                !items.iter().any(|x| x["key"] == "power_plan"),
                "capsules must never touch power_plan"
            );
            let ram = items
                .iter()
                .find(|x| x["key"] == "ram_trim")
                .expect("ram_trim preview row");
            assert_eq!(ram["default_selected"], json!(true));
        })
        .await
        .expect("smoke task");

        server.abort();
    }
}
