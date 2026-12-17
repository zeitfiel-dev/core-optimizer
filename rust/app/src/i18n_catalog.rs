//! Complete 11-language (TR, EN, FR, RU, ZH, JA, ES, DE, PT, KO, IT) backend translation engine:
//! 1. `translate_static`: exact 0-allocation lookup across all static backend strings.
//! 2. `translate_dynamic`: template translator for all formatted dynamic backend strings.
//! 3. `localize_history_text`: translates previously saved TR/EN backup labels & logs
//!    from `backups.json` into the currently active UI language.

use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;

use crate::i18n::{
    LANG_DE, LANG_EN, LANG_ES, LANG_FR, LANG_IT, LANG_JA, LANG_KO, LANG_PT, LANG_RU, LANG_TR,
    LANG_ZH,
};
use crate::i18n_static_1::lookup_part1;
use crate::i18n_static_2::lookup_part2;

type StaticMap = HashMap<&'static str, &'static str>;

fn load_extra_map(cell: &'static OnceLock<StaticMap>, raw_json: &str) -> &'static StaticMap {
    cell.get_or_init(|| {
        let parsed: HashMap<String, String> = serde_json::from_str(raw_json).unwrap_or_default();
        let mut map = HashMap::with_capacity(parsed.len());
        for (k, v) in parsed {
            let ks: &'static str = Box::leak(k.into_boxed_str());
            let vs: &'static str = Box::leak(v.into_boxed_str());
            map.insert(ks, vs);
        }
        map
    })
}

fn lookup_extra(key: &str, lang: &str) -> Option<&'static str> {
    static MAP_JA: OnceLock<StaticMap> = OnceLock::new();
    static MAP_ES: OnceLock<StaticMap> = OnceLock::new();
    static MAP_DE: OnceLock<StaticMap> = OnceLock::new();
    static MAP_PT: OnceLock<StaticMap> = OnceLock::new();
    static MAP_KO: OnceLock<StaticMap> = OnceLock::new();
    static MAP_IT: OnceLock<StaticMap> = OnceLock::new();

    let map = match lang {
        LANG_JA => load_extra_map(&MAP_JA, include_str!("i18n_extra/ja.json")),
        LANG_ES => load_extra_map(&MAP_ES, include_str!("i18n_extra/es.json")),
        LANG_DE => load_extra_map(&MAP_DE, include_str!("i18n_extra/de.json")),
        LANG_PT => load_extra_map(&MAP_PT, include_str!("i18n_extra/pt.json")),
        LANG_KO => load_extra_map(&MAP_KO, include_str!("i18n_extra/ko.json")),
        LANG_IT => load_extra_map(&MAP_IT, include_str!("i18n_extra/it.json")),
        _ => return None,
    };
    map.get(key).copied()
}

fn fmt_dyn(lang: &str, id: &str, fallback: &str, args: &[&str]) -> String {
    let Some(tpl) = lookup_extra(id, lang) else {
        return fallback.to_string();
    };
    let mut out = String::with_capacity(tpl.len() + 32);
    let bytes = tpl.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{'
            && i + 2 < bytes.len()
            && bytes[i + 1].is_ascii_digit()
            && bytes[i + 2] == b'}'
        {
            let idx = (bytes[i + 1] - b'0') as usize;
            if let Some(val) = args.get(idx) {
                out.push_str(val);
            } else {
                out.push_str(&tpl[i..i + 3]);
            }
            i += 3;
        } else {
            let ch = tpl[i..].chars().next().unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

pub fn translate_static(en: &str, lang: &str) -> Option<&'static str> {
    if lang == LANG_EN {
        return None;
    }
    lookup_part1(en, lang)
        .or_else(|| lookup_part2(en, lang))
        .or_else(|| lookup_extra(en, lang))
}

fn pick<'a>(lang: &str, tr: &'a str, en: &'a str, fr: &'a str, ru: &'a str, zh: &'a str) -> &'a str {
    match lang {
        LANG_TR => tr,
        LANG_EN => en,
        LANG_FR => fr,
        LANG_RU => ru,
        LANG_ZH => zh,
        other => translate_static(en, other).unwrap_or(en),
    }
}

fn rx(cell: &'static OnceLock<Regex>, pat: &'static str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pat).expect("valid i18n regex"))
}

/// Translates dynamic English `format!(...)` output from `tr_en_string` into FR, RU, or ZH.
pub fn translate_dynamic(en: &str, lang: &str) -> String {
    if lang == LANG_EN || lang == LANG_TR {
        return en.to_string();
    }
    if let Some(exact) = translate_static(en, lang) {
        return exact.to_string();
    }

    // ---- 1. Stutter Audit / Error Center ----
    static R_STUT_CRIT: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_STUT_CRIT, r"^(\d+) Critical Stutter / Crash Culprit\(s\) Detected$").captures(en) {
        let n = &c[1];
        return match lang {
            LANG_FR => format!("{n} cause(s) critique(s) de saccade / plantage détectée(s)"),
            LANG_RU => format!("Обнаружено критических причин фризов/сбоев: {n}"),
            LANG_ZH => format!("检测到 {n} 个严重卡顿/崩溃诱因"),
            _ => fmt_dyn(lang, "@dyn:R_STUT_CRIT", en, &[n]),
        };
    }

    static R_STUT_WARN: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_STUT_WARN, r"^(\d+) Potential Stutter / Background Warning\(s\) Found$").captures(en) {
        let n = &c[1];
        return match lang {
            LANG_FR => format!("{n} avertissement(s) potentiel(s) de saccade / arrière-plan"),
            LANG_RU => format!("Найдено предупреждений о фризах и фоне: {n}"),
            LANG_ZH => format!("发现 {n} 个潜在卡顿/后台警告"),
            _ => fmt_dyn(lang, "@dyn:R_STUT_WARN", en, &[n]),
        };
    }

    static R_STUT_SUM: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_STUT_SUM, r"^Inspected (\d+) events over the last (\d+)h • Top culprit: (.+) \(×(\d+), last: ([^)]+)\)\.$").captures(en) {
        let (ev, hrs, top, cnt, ts) = (&c[1], &c[2], translate_dynamic(&c[3], lang), &c[4], &c[5]);
        return match lang {
            LANG_FR => format!("{ev} événements analysés sur les {hrs} dernières h • Cause principale : {top} (×{cnt}, dernier : {ts})."),
            LANG_RU => format!("Проверено событий: {ev} за последние {hrs} ч • Главная причина: {top} (×{cnt}, посл.: {ts})."),
            LANG_ZH => format!("已检查过去 {hrs} 小时内的 {ev} 条事件 • 主要原因：{top}（×{cnt}，最近：{ts}）。"),
            _ => fmt_dyn(lang, "@dyn:R_STUT_SUM", en, &[ev, hrs, &top, cnt, ts]),
        };
    }

    static R_STUT_CLEAN: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_STUT_CLEAN, r"^No GPU resets, disk stalls, or critical crashes found across (\d+) Windows logs in the last (\d+)h\.$").captures(en) {
        let (ev, hrs) = (&c[1], &c[2]);
        return match lang {
            LANG_FR => format!("Aucune réinitialisation GPU, blocage disque ou plantage critique parmi {ev} journaux Windows ({hrs} h)."),
            LANG_RU => format!("Сбросов ГП, зависаний диска и критических сбоев среди {ev} событий Windows за {hrs} ч не найдено."),
            LANG_ZH => format!("过去 {hrs} 小时内检查的 {ev} 条 Windows 日志中未发现显卡重置、磁盘卡死或严重崩溃。"),
            _ => fmt_dyn(lang, "@dyn:R_STUT_CLEAN", en, &[ev, hrs]),
        };
    }

    static R_EV_CRASH: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_CRASH, r"^(.+) Crashed Unexpectedly \(Event (\d+)\)$").captures(en) {
        let (app, id) = (&c[1], &c[2]);
        return match lang {
            LANG_FR => format!("{app} a planté de manière inattendue (Événement {id})"),
            LANG_RU => format!("Аварийное завершение {app} (Событие {id})"),
            LANG_ZH => format!("{app} 意外崩溃（事件 {id}）"),
            _ => fmt_dyn(lang, "@dyn:R_EV_CRASH", en, &[app, id]),
        };
    }

    static R_EV_HANG: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_HANG, r"^(.+) Stopped Responding \(Hang • Event 1002\)$").captures(en) {
        let app = &c[1];
        return match lang {
            LANG_FR => format!("{app} ne répond plus (Blocage • Événement 1002)"),
            LANG_RU => format!("{app} перестал отвечать (Зависание • Событие 1002)"),
            LANG_ZH => format!("{app} 停止响应（无响应 • 事件 1002）"),
            _ => fmt_dyn(lang, "@dyn:R_EV_HANG", en, &[app]),
        };
    }

    static R_EV_PROC_WHY: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_PROC_WHY, r"^Process '(.+)' crashed or hung unexpectedly\. Repeated crashes often point to corrupt runtime files, driver conflict, or RAM pressure\.$").captures(en) {
        let app = &c[1];
        return match lang {
            LANG_FR => format!("Le processus « {app} » a planté ou cessé de répondre. Des plantages répétés indiquent souvent des fichiers système endommagés, un conflit de pilote ou une saturation RAM."),
            LANG_RU => format!("Процесс «{app}» аварийно завершился или завис. Повторные сбои часто указывают на повреждённые DLL, конфликт драйверов или нехватку ОЗУ."),
            LANG_ZH => format!("进程“{app}”意外崩溃或无响应。频繁崩溃通常与运行库损坏、驱动冲突或内存压力有关。"),
            _ => fmt_dyn(lang, "@dyn:R_EV_PROC_WHY", en, &[app]),
        };
    }

    static R_EV_SVC: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_SVC, r"^Background Service Failed: (.+) \(Event (\d+)\)$").captures(en) {
        let (svc, id) = (&c[1], &c[2]);
        return match lang {
            LANG_FR => format!("Échec du service d’arrière-plan : {svc} (Événement {id})"),
            LANG_RU => format!("Сбой фоновой службы: {svc} (Событие {id})"),
            LANG_ZH => format!("后台服务失败：{svc}（事件 {id}）"),
            _ => fmt_dyn(lang, "@dyn:R_EV_SVC", en, &[svc, id]),
        };
    }

    static R_EV_SVC_WHY: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_SVC_WHY, r"^Service '(.+)' timed out or terminated unexpectedly, slowing boot time and causing background retry overhead\.$").captures(en) {
        let svc = &c[1];
        return match lang {
            LANG_FR => format!("Le service « {svc} » a expiré ou s’est arrêté brutalement, ralentissant le démarrage et générant des relances en arrière-plan."),
            LANG_RU => format!("Служба «{svc}» превысила время ожидания или завершилась со сбоем, замедляя запуск и создавая фоновую нагрузку."),
            LANG_ZH => format!("服务“{svc}”超时或意外终止，会拖慢开机速度并在后台反复重试造成额外开销。"),
            _ => fmt_dyn(lang, "@dyn:R_EV_SVC_WHY", en, &[svc]),
        };
    }

    static R_EV_DCOM: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_DCOM, r"^Background DCOM Component Timed Out \((.+)\)$").captures(en) {
        let comp = &c[1];
        return match lang {
            LANG_FR => format!("Expiration d’un composant DCOM d’arrière-plan ({comp})"),
            LANG_RU => format!("Тайм-аут фонового компонента DCOM ({comp})"),
            LANG_ZH => format!("后台 DCOM 组件超时（{comp}）"),
            _ => fmt_dyn(lang, "@dyn:R_EV_DCOM", en, &[comp]),
        };
    }

    static R_EV_GPU: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_GPU, r"^GPU Driver Timeout / Reset \((.+) • Event (\d+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Délai dépassé / réinitialisation du pilote GPU ({} • Événement {})", &c[1], &c[2]),
            LANG_RU => format!("Тайм-аут / сброс видеодрайвера ({} • Событие {})", &c[1], &c[2]),
            LANG_ZH => format!("显卡驱动超时/重置（{} • 事件 {}）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_EV_GPU", en, &[&c[1], &c[2]]),
        };
    }

    static R_EV_BSOD: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_BSOD, r"^Unexpected Shutdown / BSOD \(Event (\d+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Arrêt inattendu / BSOD (Événement {})", &c[1]),
            LANG_RU => format!("Внезапное выключение / BSOD (Событие {})", &c[1]),
            LANG_ZH => format!("意外关机 / 蓝屏（事件 {}）", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_EV_BSOD", en, &[&c[1]]),
        };
    }

    static R_EV_DISK: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_DISK, r"^Disk / SSD I/O Stall or Retry \((.+) • Event (\d+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Blocage / nouvelle tentative E/S disque SSD ({} • Événement {})", &c[1], &c[2]),
            LANG_RU => format!("Задержка или повтор ввода-вывода диска/SSD ({} • Событие {})", &c[1], &c[2]),
            LANG_ZH => format!("磁盘/SSD 读写卡顿或重试（{} • 事件 {}）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_EV_DISK", en, &[&c[1], &c[2]]),
        };
    }

    static R_EV_CPU: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_CPU, r"^CPU Hardware / Frequency Throttling \((.+) • Event (\d+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Alerte matérielle / bridage de fréquence CPU ({} • Événement {})", &c[1], &c[2]),
            LANG_RU => format!("Аппаратное предупреждение / троттлинг ЦП ({} • Событие {})", &c[1], &c[2]),
            LANG_ZH => format!("CPU 硬件警告/降频（{} • 事件 {}）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_EV_CPU", en, &[&c[1], &c[2]]),
        };
    }

    static R_EV_NET: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_NET, r"^Network Adapter / TCP Stall \((.+) • Event (\d+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Blocage carte réseau / TCP ({} • Événement {})", &c[1], &c[2]),
            LANG_RU => format!("Задержка сетевого адаптера / TCP ({} • Событие {})", &c[1], &c[2]),
            LANG_ZH => format!("网卡 / TCP 传输停顿（{} • 事件 {}）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_EV_NET", en, &[&c[1], &c[2]]),
        };
    }

    static R_EV_SYS: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_EV_SYS, r"^Critical System Event \((.+) • Event (\d+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Événement système critique ({} • Événement {})", &c[1], &c[2]),
            LANG_RU => format!("Критическое системное событие ({} • Событие {})", &c[1], &c[2]),
            LANG_ZH => format!("严重系统事件（{} • 事件 {}）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_EV_SYS", en, &[&c[1], &c[2]]),
        };
    }

    static R_SSD_FULL: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_SSD_FULL, r"^SSD is (\d+)% full \(([\d.]+) GB free\) — above 85% shrinks SLC cache and can cause write micro-stutters\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Le SSD est plein à {} % ({} Go libres) — au-delà de 85 %, le cache SLC rétrécit et peut causer des micro-saccades.", &c[1], &c[2]),
            LANG_RU => format!("SSD заполнен на {}% (свободно {} ГБ) — выше 85% уменьшается SLC-кэш, что вызывает микрофризы записи.", &c[1], &c[2]),
            LANG_ZH => format!("SSD 已占用 {}%（可用 {} GB）— 超过 85% 会压缩 SLC 缓存并引发写入微卡顿。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_SSD_FULL", en, &[&c[1], &c[2]]),
        };
    }

    static R_SSD_OK: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_SSD_OK, r"^SSD headroom is healthy \(([\d.]+) GB free\)\.$").captures(en) {
        return match lang {
            LANG_FR => format!("La marge SSD est saine ({} Go libres).", &c[1]),
            LANG_RU => format!("Запас места на SSD в норме (свободно {} ГБ).", &c[1]),
            LANG_ZH => format!("SSD 可用空间充足（剩余 {} GB）。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_SSD_OK", en, &[&c[1]]),
        };
    }

    static R_USED_FREE: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_USED_FREE, r"^(\d+)% used \(([\d.]+) GB free\)$").captures(en) {
        return match lang {
            LANG_FR => format!("{} % utilisé ({} Go libres)", &c[1], &c[2]),
            LANG_RU => format!("Занято {}% (свободно {} ГБ)", &c[1], &c[2]),
            LANG_ZH => format!("已用 {}%（可用 {} GB）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_USED_FREE", en, &[&c[1], &c[2]]),
        };
    }

    // ---- 2. Live Metrics & Scanner ----
    static R_CORES: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_CORES, r"^(\d+) Physical / (\d+) Logical • (.+)$").captures(en) {
        let st = translate_static(&c[3], lang).unwrap_or(&c[3]);
        return match lang {
            LANG_FR => format!("{} cœurs physiques / {} logiques • {st}", &c[1], &c[2]),
            LANG_RU => format!("{} физ. / {} лог. ядер • {st}", &c[1], &c[2]),
            LANG_ZH => format!("{} 物理核心 / {} 逻辑线程 • {st}", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_CORES", en, &[&c[1], &c[2], st]),
        };
    }

    static R_RAM_USED: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_RAM_USED, r"^(\d+)% used • (.+)$").captures(en) {
        let tail = &c[2];
        static R_GB_FREE: OnceLock<Regex> = OnceLock::new();
        if let Some(g) = rx(&R_GB_FREE, r"^([\d.]+) GB free$").captures(tail) {
            return match lang {
                LANG_FR => format!("{} % utilisé • {} Go libres", &c[1], &g[1]),
                LANG_RU => format!("Занято {}% • свободно {} ГБ", &c[1], &g[1]),
                LANG_ZH => format!("已用 {}% • 可用 {} GB", &c[1], &g[1]),
                _ => fmt_dyn(lang, "@dyn:R_RAM_USED_GB", en, &[&c[1], &g[1]]),
            };
        }
        let st = translate_static(tail, lang).unwrap_or(tail);
        return match lang {
            LANG_FR => format!("{} % utilisé • {st}", &c[1]),
            LANG_RU => format!("Занято {}% • {st}", &c[1]),
            LANG_ZH => format!("已用 {}% • {st}", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_RAM_USED", en, &[&c[1], st]),
        };
    }

    static R_DISK_SPC: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DISK_SPC, r"^Disk Space \((.+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Espace disque ({})", &c[1]),
            LANG_RU => format!("Место на диске ({})", &c[1]),
            LANG_ZH => format!("磁盘空间 ({})", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_DISK_SPC", en, &[&c[1]]),
        };
    }

    static R_FF_CK: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_FF_CK, r"^Firefox Cookies \((.+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Cookies Firefox ({})", &c[1]),
            LANG_RU => format!("Cookie Firefox ({})", &c[1]),
            LANG_ZH => format!("Firefox Cookies ({})", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_FF_CK", en, &[&c[1]]),
        };
    }
    static R_FF_CA: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_FF_CA, r"^Firefox Cache \((.+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Cache Firefox ({})", &c[1]),
            LANG_RU => format!("Кэш Firefox ({})", &c[1]),
            LANG_ZH => format!("Firefox 缓存 ({})", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_FF_CA", en, &[&c[1]]),
        };
    }

    static R_PROCS_ACT: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_PROCS_ACT, r"^(\d+) processes(?: active)? \((\d+) MB RAM\)$").captures(en) {
        return match lang {
            LANG_FR => format!("{} processus ({} Mo RAM)", &c[1], &c[2]),
            LANG_RU => format!("{} проц. ({} МБ ОЗУ)", &c[1], &c[2]),
            LANG_ZH => format!("{} 个进程（{} MB 内存）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_PROCS_ACT", en, &[&c[1], &c[2]]),
        };
    }

    static R_SVCS_HI: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_SVCS_HI, r"^High Running Services Count \((\d+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Nombre élevé de services actifs ({})", &c[1]),
            LANG_RU => format!("Много запущенных служб ({})", &c[1]),
            LANG_ZH => format!("运行中的服务数量较多 ({})", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_SVCS_HI", en, &[&c[1]]),
        };
    }

    static R_WIN_VER: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_WIN_VER, r"^Current version: (.+) \(Build (\d+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Version actuelle : {} (Build {})", &c[1], &c[2]),
            LANG_RU => format!("Текущая версия: {} (Сборка {})", &c[1], &c[2]),
            LANG_ZH => format!("当前版本：{}（内部版本 {}）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_WIN_VER", en, &[&c[1], &c[2]]),
        };
    }

    // ---- 3. Old Downloads Lifecycle ----
    static R_DL_B1: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_B1, r"^Installed • (\d+)d Unused$").captures(en) {
        return match lang {
            LANG_FR => format!("Installé • Non ouvert {} j", &c[1]),
            LANG_RU => format!("Установлено • {} дн. не открывался", &c[1]),
            LANG_ZH => format!("已安装 • {} 天未打开", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_DL_B1", en, &[&c[1]]),
        };
    }
    static R_DL_B2: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_B2, r"^Forgotten • (\d+)d Unused$").captures(en) {
        return match lang {
            LANG_FR => format!("Oublié • Inutilisé {} j", &c[1]),
            LANG_RU => format!("Забыт • {} дн. без использования", &c[1]),
            LANG_ZH => format!("已遗忘 • {} 天未使用", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_DL_B2", en, &[&c[1]]),
        };
    }
    static R_DL_B3: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_B3, r"^(\d+)d Unopened$").captures(en) {
        return match lang {
            LANG_FR => format!("Non ouvert depuis {} j", &c[1]),
            LANG_RU => format!("Не открывался {} дн.", &c[1]),
            LANG_ZH => format!("{} 天未打开", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_DL_B3", en, &[&c[1]]),
        };
    }
    static R_DL_B4: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_B4, r"^Appears Installed • (\d+)d$").captures(en) {
        return match lang {
            LANG_FR => format!("Semble installé • {} j", &c[1]),
            LANG_RU => format!("Вероятно установлено • {} дн.", &c[1]),
            LANG_ZH => format!("似乎已安装 • {} 天", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_DL_B4", en, &[&c[1]]),
        };
    }
    static R_DL_B5: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_B5, r"^(\d+)d Unused$").captures(en) {
        return match lang {
            LANG_FR => format!("Inutilisé {} j", &c[1]),
            LANG_RU => format!("Не использовался {} дн.", &c[1]),
            LANG_ZH => format!("{} 天未使用", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_DL_B5", en, &[&c[1]]),
        };
    }
    static R_DL_R1: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_R1, r"^Last opened: ([^\s]+) \((\d+)d ago\) — protected as recently used\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Dernière ouverture : {} (il y a {} j) — protégé car utilisé récemment.", &c[1], &c[2]),
            LANG_RU => format!("Последнее открытие: {} ({} дн. назад) — защищён как недавно использованный.", &c[1], &c[2]),
            LANG_ZH => format!("上次打开：{}（{} 天前）— 近期使用过，受保护。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_DL_R1", en, &[&c[1], &c[2]]),
        };
    }
    static R_DL_R2: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_R2, r"^Last opened: ([^\s]+) \((\d+)d untouched\) — looks like a project/backup archive, protected\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Dernière ouverture : {} ({} j intact) — ressemble à une archive de projet/sauvegarde, protégé.", &c[1], &c[2]),
            LANG_RU => format!("Последнее открытие: {} ({} дн. не трогался) — похоже на архив проекта/бэкап, защищено.", &c[1], &c[2]),
            LANG_ZH => format!("上次打开：{}（{} 天未动）— 疑似项目/备份归档，受保护。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_DL_R2", en, &[&c[1], &c[2]]),
        };
    }
    static R_DL_R3: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_R3, r"^'(.+)' appears installed and untouched for (\d+) days \(last: ([^)]+)\) — safe to recycle\.$").captures(en) {
        return match lang {
            LANG_FR => format!("« {} » est déjà installé et inutilisé depuis {} jours (dernier : {}) — peut être mis à la Corbeille.", &c[1], &c[2], &c[3]),
            LANG_RU => format!("«{}» уже установлено и не открывалось {} дн. (посл.: {}) — можно переместить в Корзину.", &c[1], &c[2], &c[3]),
            LANG_ZH => format!("“{}”似乎已安装且 {} 天未打开（上次：{}）— 可安全移至回收站。", &c[1], &c[2], &c[3]),
            _ => fmt_dyn(lang, "@dyn:R_DL_R3", en, &[&c[1], &c[2], &c[3]]),
        };
    }
    static R_DL_R4: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_R4, r"^Last opened: ([^\s]+) \(untouched for (\d+) days\) — forgotten download, safe to recycle\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Dernière ouverture : {} (inutilisé depuis {} jours) — téléchargement oublié, peut être mis à la Corbeille.", &c[1], &c[2]),
            LANG_RU => format!("Последнее открытие: {} (не открывался {} дн.) — забытая загрузка, можно переместить в Корзину.", &c[1], &c[2]),
            LANG_ZH => format!("上次打开：{}（已 {} 天未动）— 遗忘的下载文件，可安全移至回收站。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_DL_R4", en, &[&c[1], &c[2]]),
        };
    }
    static R_DL_R5: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_R5, r"^Last opened: ([^\s]+) \(unopened for (\d+) days\) — unused for 30\+ days, candidate for Recycle Bin\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Dernière ouverture : {} (non ouvert depuis {} jours) — inutilisé depuis 30+ jours, déplaçable vers la Corbeille.", &c[1], &c[2]),
            LANG_RU => format!("Последнее открытие: {} (не открывался {} дн.) — не используется 30+ дн., можно отправить в Корзину.", &c[1], &c[2]),
            LANG_ZH => format!("上次打开：{}（已 {} 天未打开）— 超过 30 天未使用，建议移至回收站。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_DL_R5", en, &[&c[1], &c[2]]),
        };
    }
    static R_DL_R6: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_R6, r"^Matches '(.+)' \(last opened: ([^)]+)\) — optional cleanup\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Correspond à « {} » (dernière ouverture : {}) — nettoyage facultatif.", &c[1], &c[2]),
            LANG_RU => format!("Совпадает с «{}» (посл. открытие: {}) — необязательная очистка.", &c[1], &c[2]),
            LANG_ZH => format!("与“{}”匹配（上次打开：{}）— 可选清理。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_DL_R6", en, &[&c[1], &c[2]]),
        };
    }
    static R_DL_R7: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DL_R7, r"^Last opened: ([^\s]+) \((\d+) days ago\) — review and recycle if unneeded\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Dernière ouverture : {} (il y a {} jours) — vérifiez et mettez à la Corbeille si inutile.", &c[1], &c[2]),
            LANG_RU => format!("Последнее открытие: {} ({} дн. назад) — проверьте и удалите в Корзину, если не нужно.", &c[1], &c[2]),
            LANG_ZH => format!("上次打开：{}（{} 天前）— 如不再需要可移至回收站。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_DL_R7", en, &[&c[1], &c[2]]),
        };
    }

    // ---- 4. Home Scan Findings ----
    static R_F_DRV_CRIT: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_F_DRV_CRIT, r"^System Drive Critically Full \(([\d.]+) GB free\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Disque système presque saturé ({} Go libres)", &c[1]),
            LANG_RU => format!("Системный диск критически заполнен (свободно {} ГБ)", &c[1]),
            LANG_ZH => format!("系统盘空间严重不足（仅剩 {} GB）", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_F_DRV_CRIT", en, &[&c[1]]),
        };
    }
    static R_F_DRV_WARN: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_F_DRV_WARN, r"^System Drive Getting Full \(([\d.]+) GB free\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Espace du disque système en baisse ({} Go libres)", &c[1]),
            LANG_RU => format!("На системном диске мало места (свободно {} ГБ)", &c[1]),
            LANG_ZH => format!("系统盘空间偏紧（剩余 {} GB）", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_F_DRV_WARN", en, &[&c[1]]),
        };
    }
    static R_F_RAM: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_F_RAM, r"^High RAM Usage \((\d+)%\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Utilisation RAM élevée ({} %)", &c[1]),
            LANG_RU => format!("Высокое потребление ОЗУ ({}%)", &c[1]),
            LANG_ZH => format!("内存占用过高 ({}%)", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_F_RAM", en, &[&c[1]]),
        };
    }
    static R_F_JUNK: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_F_JUNK, r"^Cleanable Cache \((.+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Cache nettoyable ({})", &c[1]),
            LANG_RU => format!("Кэш для очистки ({})", &c[1]),
            LANG_ZH => format!("可清理缓存 ({})", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_F_JUNK", en, &[&c[1]]),
        };
    }
    static R_F_JUNK_D: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_F_JUNK_D, r"^([\d.,]+) temp/cache files can be cleaned reversibly\.$").captures(en) {
        return match lang {
            LANG_FR => format!("{} fichiers temporaires/caches nettoyables de façon réversible.", &c[1]),
            LANG_RU => format!("{} временных файлов и кэша можно безопасно очистить.", &c[1]),
            LANG_ZH => format!("{} 个临时/缓存文件可安全清理并支持还原。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_F_JUNK_D", en, &[&c[1]]),
        };
    }
    static R_F_DL: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_F_DL, r"^Downloads Unopened for 30\+ Days \((\d+) files • (.+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Téléchargements non ouverts 30+ j ({} fichiers • {})", &c[1], &c[2]),
            LANG_RU => format!("Загрузки не открывались 30+ дн. ({} файл. • {})", &c[1], &c[2]),
            LANG_ZH => format!("超过 30 天未打开的下载文件（{} 个 • {}）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_F_DL", en, &[&c[1], &c[2]]),
        };
    }
    static R_F_START: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_F_START, r"^Many Startup Applications \((\d+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Nombreuses applications au démarrage ({})", &c[1]),
            LANG_RU => format!("Много программ в автозагрузке ({})", &c[1]),
            LANG_ZH => format!("开机启动应用程序较多 ({})", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_F_START", en, &[&c[1]]),
        };
    }
    static R_F_UP: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_F_UP, r"^Long System Uptime \((\d+) hours\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Longue durée de fonctionnement ({} heures)", &c[1]),
            LANG_RU => format!("Долгое время работы без перезагрузки ({} ч)", &c[1]),
            LANG_ZH => format!("系统连续运行时间较长（{} 小时）", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_F_UP", en, &[&c[1]]),
        };
    }
    static R_F_DEV: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_F_DEV, r"^Developer / AI Disk Usage \((.+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Espace disque développeur / IA ({})", &c[1]),
            LANG_RU => format!("Дисковое пространство разработки / ИИ ({})", &c[1]),
            LANG_ZH => format!("开发者 / AI 磁盘占用 ({})", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_F_DEV", en, &[&c[1]]),
        };
    }

    // ---- 5. System Integrity & Drivers Ages ----
    static R_INT_F: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_INT_F, r"^(\d+)/(\d+) core files healthy$").captures(en) {
        return match lang {
            LANG_FR => format!("{}/{} fichiers système sains", &c[1], &c[2]),
            LANG_RU => format!("{}/{} основных файлов в порядке", &c[1], &c[2]),
            LANG_ZH => format!("{}/{} 项核心文件正常", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_INT_F", en, &[&c[1], &c[2]]),
        };
    }
    static R_INT_M: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_INT_M, r"^(\d+) missing, (\d+) corrupt items\.$").captures(en) {
        return match lang {
            LANG_FR => format!("{} manquant(s), {} endommagé(s).", &c[1], &c[2]),
            LANG_RU => format!("Отсутствует: {}, повреждено: {}.", &c[1], &c[2]),
            LANG_ZH => format!("缺失 {} 项，损坏 {} 项。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_INT_M", en, &[&c[1], &c[2]]),
        };
    }
    static R_INT_S: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_INT_S, r"^(\d+)/(\d+) core services ready$").captures(en) {
        return match lang {
            LANG_FR => format!("{}/{} services système actifs", &c[1], &c[2]),
            LANG_RU => format!("{}/{} основных служб работают", &c[1], &c[2]),
            LANG_ZH => format!("{}/{} 项核心服务就绪", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_INT_S", en, &[&c[1], &c[2]]),
        };
    }
    static R_INT_C: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_INT_C, r"^(\d+) CBS integrity entries found$").captures(en) {
        return match lang {
            LANG_FR => format!("{} entrées d’intégrité CBS trouvées", &c[1]),
            LANG_RU => format!("Найдено записей целостности CBS: {}", &c[1]),
            LANG_ZH => format!("发现 {} 条 CBS 完整性记录", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_INT_C", en, &[&c[1]]),
        };
    }
    static R_AGE_D: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_AGE_D, r"^(\d+)d$").captures(en) {
        return match lang {
            LANG_FR => format!("{} j", &c[1]),
            LANG_RU => format!("{} дн.", &c[1]),
            LANG_ZH => format!("{} 天", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_AGE_D", en, &[&c[1]]),
        };
    }
    static R_AGE_M: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_AGE_M, r"^(\d+) mo$").captures(en) {
        return match lang {
            LANG_FR => format!("{} mois", &c[1]),
            LANG_RU => format!("{} мес.", &c[1]),
            LANG_ZH => format!("{} 个月", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_AGE_M", en, &[&c[1]]),
        };
    }
    static R_AGE_Y: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_AGE_Y, r"^([\d.]+) yr$").captures(en) {
        return match lang {
            LANG_FR => format!("{} an(s)", &c[1]),
            LANG_RU => format!("{} г.", &c[1]),
            LANG_ZH => format!("{} 年", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_AGE_Y", en, &[&c[1]]),
        };
    }

    // ---- 6. Sensors & Network Quality ----
    static R_SENS_LIVE: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_SENS_LIVE, r"^Live Sensor \((.+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Capteur direct ({})", &c[1]),
            LANG_RU => format!("Датчик ({})", &c[1]),
            LANG_ZH => format!("实时传感器 ({})", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_SENS_LIVE", en, &[&c[1]]),
        };
    }
    static R_SENS_EST: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_SENS_EST, r"^Estimated \((\d+)% CPU load\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Estimé (charge CPU {} %)", &c[1]),
            LANG_RU => format!("Оценка (нагрузка ЦП {}%)", &c[1]),
            LANG_ZH => format!("估算值（CPU 负载 {}%）", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_SENS_EST", en, &[&c[1]]),
        };
    }
    static R_COOL_OK: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_COOL_OK, r"^Windows cooling policy applied: '(.+)'\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Stratégie de refroidissement Windows appliquée : « {} ».", &c[1]),
            LANG_RU => format!("Политика охлаждения Windows применена: «{}».", &c[1]),
            LANG_ZH => format!("已应用 Windows 散热策略：“{}”。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_COOL_OK", en, &[&c[1]]),
        };
    }

    static R_NQ_BAD: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_NQ_BAD, r"^Measured ([\d.]+) ms average ping, ([\d.]+) ms jitter, and ([\d.]+)% packet loss\. Competitive gaming may feel unstable\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Ping moyen {} ms, gigue {} ms et perte de paquets {} %. Le jeu compétitif peut sembler instable.", &c[1], &c[2], &c[3]),
            LANG_RU => format!("Средний пинг {} мс, джиттер {} мс, потеря пакетов {}%. В сетевых играх возможны лаги.", &c[1], &c[2], &c[3]),
            LANG_ZH => format!("测得平均延迟 {} ms、抖动 {} ms、丢包率 {}%。竞技游戏可能不够稳定。", &c[1], &c[2], &c[3]),
            _ => fmt_dyn(lang, "@dyn:R_NQ_BAD", en, &[&c[1], &c[2], &c[3]]),
        };
    }
    static R_NQ_MID: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_NQ_MID, r"^Average ([\d.]+) ms ping and ([\d.]+) ms jitter — balanced for daily browsing and most online games\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Ping moyen {} ms et gigue {} ms — adapté à la navigation quotidienne et à la plupart des jeux en ligne.", &c[1], &c[2]),
            LANG_RU => format!("Средний пинг {} мс и джиттер {} мс — подходит для повседневной работы и большинства онлайн-игр.", &c[1], &c[2]),
            LANG_ZH => format!("平均延迟 {} ms、抖动 {} ms — 适合日常浏览和大多数网络游戏。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_NQ_MID", en, &[&c[1], &c[2]]),
        };
    }
    static R_NQ_GOOD: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_NQ_GOOD, r"^Low ([\d.]+) ms ping, rock-solid ([\d.]+) ms jitter, and 0% packet loss — ideal for competitive gaming and streaming\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Faible ping {} ms, gigue ultra-stable {} ms et 0 % de perte — idéal pour le jeu compétitif et le streaming.", &c[1], &c[2]),
            LANG_RU => format!("Низкий пинг {} мс, стабильный джиттер {} мс и 0% потерь — идеально для киберспорта и стримов.", &c[1], &c[2]),
            LANG_ZH => format!("低至 {} ms 延迟、极稳 {} ms 抖动且 0% 丢包 — 非常适合竞技游戏与直播。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_NQ_GOOD", en, &[&c[1], &c[2]]),
        };
    }
    static R_BLOAT_1: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_BLOAT_1, r"^Latency rose by only \+([\d.]+) ms under load\. Your connection stays rock-solid even during heavy transfers\.$").captures(en) {
        return match lang {
            LANG_FR => format!("La latence n’a augmenté que de +{} ms en charge. Votre connexion reste très stable même lors de gros transferts.", &c[1]),
            LANG_RU => format!("Задержка выросла всего на +{} мс под нагрузкой — соединение стабильно даже при загрузках.", &c[1]),
            LANG_ZH => format!("高负载下延迟仅上升 +{} ms，大流量传输时连接依然十分稳定。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_BLOAT_1", en, &[&c[1]]),
        };
    }
    static R_BLOAT_2: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_BLOAT_2, r"^Only \+([\d.]+) ms increase under load — online gaming and voice chat remain smooth\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Seulement +{} ms en charge — jeux en ligne et chat vocal restent fluides.", &c[1]),
            LANG_RU => format!("Всего +{} мс под нагрузкой — онлайн-игры и голосовой чат работают плавно.", &c[1]),
            LANG_ZH => format!("负载下仅增加 +{} ms — 网游与语音通话依然流畅。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_BLOAT_2", en, &[&c[1]]),
        };
    }
    static R_BLOAT_3: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_BLOAT_3, r"^Latency rose by \+([\d.]+) ms under load — good overall, with slight ping rise during heavy downloads\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Hausse de +{} ms en charge — bon dans l’ensemble, avec une légère hausse du ping lors de gros téléchargements.", &c[1]),
            LANG_RU => format!("Рост задержки +{} мс под нагрузкой — в целом хорошо, при загрузках пинг слегка растёт.", &c[1]),
            LANG_ZH => format!("负载下延迟上升 +{} ms — 总体良好，大型下载时延迟略有波动。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_BLOAT_3", en, &[&c[1]]),
        };
    }
    static R_BLOAT_4: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_BLOAT_4, r"^Latency swelled by \+([\d.]+) ms under load\. Pausing background downloads while gaming will notably lower ping\.$").captures(en) {
        return match lang {
            LANG_FR => format!("La latence a bondi de +{} ms en charge. Mettre en pause les téléchargements en jeu réduira nettement le ping.", &c[1]),
            LANG_RU => format!("Задержка выросла на +{} мс под нагрузкой. Пауза фоновых загрузок заметно снизит пинг в играх.", &c[1]),
            LANG_ZH => format!("负载下延迟飙升 +{} ms。游戏时暂停后台下载可显著降低延迟。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_BLOAT_4", en, &[&c[1]]),
        };
    }
    static R_BLOAT_5: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_BLOAT_5, r"^Significant \+([\d.]+) ms latency spike under load\. Enabling router QoS / SQM is recommended\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Pic important de +{} ms en charge. L’activation du QoS / SQM sur votre routeur est recommandée.", &c[1]),
            LANG_RU => format!("Заметный скачок задержки +{} мс под нагрузкой. Рекомендуется включить QoS / SQM на роутере.", &c[1]),
            LANG_ZH => format!("负载下延迟大幅飙升 +{} ms，建议在路由器中开启 QoS / SQM。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_BLOAT_5", en, &[&c[1]]),
        };
    }
    static R_BLOAT_6: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_BLOAT_6, r"^Severe \+([\d.]+) ms queue buildup under load\. Router QoS / SQM and wired Ethernet are strongly advised\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Congestion sévère de +{} ms en charge. QoS / SQM routeur et connexion Ethernet filaire fortement conseillés.", &c[1]),
            LANG_RU => format!("Сильное переполнение буфера (+{} мс). Настоятельно рекомендуются QoS / SQM и кабель Ethernet.", &c[1]),
            LANG_ZH => format!("负载下出现严重的 +{} ms 队列堆积，强烈建议开启路由器 QoS/SQM 并使用有线网络。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_BLOAT_6", en, &[&c[1]]),
        };
    }
    static R_NOT_SET: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_NOT_SET, r"^not set \(default: (.+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("non défini (défaut : {})", &c[1]),
            LANG_RU => format!("не задано (по умолчанию: {})", &c[1]),
            LANG_ZH => format!("未设置（默认：{}）", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_NOT_SET", en, &[&c[1]]),
        };
    }

    // ---- 7. Storage Radar, Uninstaller, Startup, Optimizer, Capsules, Routes, State ----
    static R_OLD_GPU: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_OLD_GPU, r"^Superseded GPU Driver Packages \((\d+) old\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Anciens paquets de pilotes GPU ({} obsolètes)", &c[1]),
            LANG_RU => format!("Устаревшие пакеты видеодрайверов ({} шт.)", &c[1]),
            LANG_ZH => format!("旧版显卡驱动安装包（{} 个旧包）", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_OLD_GPU", en, &[&c[1]]),
        };
    }
    static R_ONLY_ACT: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_ONLY_ACT, r"^Only the active package \((.+)\) is present — no superseded GPU bloat\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Seul le paquet actif ({}) est présent — aucun ancien pilote GPU superflu.", &c[1]),
            LANG_RU => format!("Присутствует только активный пакет ({}) — лишних старых драйверов нет.", &c[1]),
            LANG_ZH => format!("仅存在当前活动驱动包（{}），没有冗余旧版显卡驱动。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_ONLY_ACT", en, &[&c[1]]),
        };
    }
    static R_UNINST_FOUND: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_UNINST_FOUND, r"^Found (\d+) file/folder item\(s\) and (\d+) registry key\(s\)\.$").captures(en) {
        return match lang {
            LANG_FR => format!("{} fichier(s)/dossier(s) et {} clé(s) de registre trouvés.", &c[1], &c[2]),
            LANG_RU => format!("Найдено файлов/папок: {}, ключей реестра: {}.", &c[1], &c[2]),
            LANG_ZH => format!("共发现 {} 个文件/文件夹和 {} 个注册表项。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_UNINST_FOUND", en, &[&c[1], &c[2]]),
        };
    }
    static R_UNINST_DEL: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_UNINST_DEL, r"^Permanently deleted: (\d+) file/folder\(s\), (\d+) registry key\(s\) \((.+)\)\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Supprimé définitivement : {} fichier(s)/dossier(s), {} clé(s) de registre ({}).", &c[1], &c[2], &c[3]),
            LANG_RU => format!("Удалено навсегда: {} файл./папок, {} ключей реестра ({}).", &c[1], &c[2], &c[3]),
            LANG_ZH => format!("已永久删除：{} 个文件/文件夹，{} 个注册表项（{}）。", &c[1], &c[2], &c[3]),
            _ => fmt_dyn(lang, "@dyn:R_UNINST_DEL", en, &[&c[1], &c[2], &c[3]]),
        };
    }
    static R_OPT_SWITCH: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_OPT_SWITCH, r"^Switches Windows CPU frequency scaling and core parking to '(.+)' for '(.+)'\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Règle la fréquence CPU et le parquage des cœurs sur « {} » pour « {} ».", &c[1], &c[2]),
            LANG_RU => format!("Переключает управление частотой и парковкой ядер ЦП на «{}» для профиля «{}».", &c[1], &c[2]),
            LANG_ZH => format!("将 Windows CPU 调频与核心休眠策略切换为“{}”，以匹配“{}”。", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_OPT_SWITCH", en, &[&c[1], &c[2]]),
        };
    }
    static R_OPT_HAGS: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_OPT_HAGS, r"^Hardware-Accelerated GPU Scheduling \((.+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Planification GPU à accélération matérielle ({})", &c[1]),
            LANG_RU => format!("Аппаратное планирование ГП ({})", &c[1]),
            LANG_ZH => format!("硬件加速 GPU 计划 ({})", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_OPT_HAGS", en, &[&c[1]]),
        };
    }
    static R_OPT_RAM_LOW: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_OPT_RAM_LOW, r"^(.+?)?Your RAM is running at (\d+) MHz\. Enabling XMP / D\.O\.C\.P in BIOS unlocks substantial performance gains\.$").captures(en) {
        let mhz = &c[2];
        return match lang {
            LANG_FR => format!("Votre RAM fonctionne à {mhz} MHz. Activer XMP / D.O.C.P dans le BIOS offre un gain de performances notable."),
            LANG_RU => format!("Ваша ОЗУ работает на {mhz} МГц. Включение XMP / D.O.C.P в BIOS заметно повысит производительность."),
            LANG_ZH => format!("当前内存运行频率为 {mhz} MHz。在 BIOS 中开启 XMP / D.O.C.P 可释放显著性能提升。"),
            _ => fmt_dyn(lang, "@dyn:R_OPT_RAM_LOW", en, &[mhz]),
        };
    }
    static R_OPT_JEDEC: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_OPT_JEDEC, r"^(\d+) MHz \(Base JEDEC\)$").captures(en) {
        return match lang {
            LANG_FR => format!("{} MHz (JEDEC de base)", &c[1]),
            LANG_RU => format!("{} МГц (базовый JEDEC)", &c[1]),
            LANG_ZH => format!("{} MHz（基础 JEDEC）", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_OPT_JEDEC", en, &[&c[1]]),
        };
    }
    static R_OPT_FREE: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_OPT_FREE, r"^\+(.+) Free SSD Space$").captures(en) {
        return match lang {
            LANG_FR => format!("+{} d’espace SSD libre", &c[1]),
            LANG_RU => format!("+{} свободного места SSD", &c[1]),
            LANG_ZH => format!("释放 +{} SSD 可用空间", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_OPT_FREE", en, &[&c[1]]),
        };
    }
    static R_OPT_STARTUP_C: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_OPT_STARTUP_C, r"^(\d+) Startup Items$").captures(en) {
        return match lang {
            LANG_FR => format!("{} éléments au démarrage", &c[1]),
            LANG_RU => format!("Элементов автозагрузки: {}", &c[1]),
            LANG_ZH => format!("{} 个启动项", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_OPT_STARTUP_C", en, &[&c[1]]),
        };
    }
    static R_FILES_PAIR: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_FILES_PAIR, r"^(.+) \((\d[\d.,]*) files\)$").captures(en) {
        return match lang {
            LANG_FR => format!("{} ({} fichiers)", &c[1], &c[2]),
            LANG_RU => format!("{} ({} файлов)", &c[1], &c[2]),
            LANG_ZH => format!("{}（{} 个文件）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_FILES_PAIR", en, &[&c[1], &c[2]]),
        };
    }
    static R_CLEANED_TOAST: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_CLEANED_TOAST, r"^Cleaned (.+) \((\d+) files backed up(.*)\)\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Nettoyé : {} ({} fichiers sauvegardés{}).", &c[1], &c[2], &c[3]),
            LANG_RU => format!("Очищено: {} ({} файлов в резервной копии{}).", &c[1], &c[2], &c[3]),
            LANG_ZH => format!("已清理 {}（已备份 {} 个文件{}）。", &c[1], &c[2], &c[3]),
            _ => fmt_dyn(lang, "@dyn:R_CLEANED_TOAST", en, &[&c[1], &c[2], &c[3]]),
        };
    }
    static R_CAP_DONE: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_CAP_DONE, r"^(.+) applied \((\d+) steps • Auto-snapshot saved — 1-click reversible\)(.*)\.$").captures(en) {
        let cap = localize_history_text(&c[1], lang);
        return match lang {
            LANG_FR => format!("{cap} appliqué ({} étapes • instantané sauvegardé — réversible en 1 clic){}.", &c[2], &c[3]),
            LANG_RU => format!("{cap} применён (шагов: {} • автоснимок сохранён — откат в 1 клик){}.", &c[2], &c[3]),
            LANG_ZH => format!("已应用{cap}（{} 项更改 • 已自动保存快照 — 支持一键还原）{}。", &c[2], &c[3]),
            _ => fmt_dyn(lang, "@dyn:R_CAP_DONE", en, &[&cap, &c[2], &c[3]]),
        };
    }
    static R_ANOM_CPU: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_ANOM_CPU, r"^CPU usage spiked to (\d+)%\.(?: Top load: (.+)\.)?$").captures(en) {
        let pct = &c[1];
        return if let Some(top) = c.get(2) {
            let t = top.as_str();
            match lang {
                LANG_FR => format!("Pic CPU à {pct} %. Principaux processus : {t}."),
                LANG_RU => format!("Скачок нагрузки ЦП до {pct}%. Лидеры: {t}."),
                LANG_ZH => format!("CPU 使用率飙升至 {pct}%。主要进程：{t}。"),
                _ => fmt_dyn(lang, "@dyn:R_ANOM_CPU_TOP", en, &[pct, t]),
            }
        } else {
            match lang {
                LANG_FR => format!("La charge CPU a atteint {pct} %."),
                LANG_RU => format!("Загрузка ЦП достигла {pct}%."),
                LANG_ZH => format!("CPU 使用率飙升至 {pct}%。"),
                _ => fmt_dyn(lang, "@dyn:R_ANOM_CPU", en, &[pct]),
            }
        };
    }
    static R_ANOM_RAM: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_ANOM_RAM, r"^RAM usage reached (\d+)%\.(?: Top memory: (.+)\.)?$").captures(en) {
        let pct = &c[1];
        return if let Some(top) = c.get(2) {
            let t = top.as_str();
            match lang {
                LANG_FR => format!("Utilisation RAM à {pct} %. Plus gros consommateurs : {t}."),
                LANG_RU => format!("Загрузка ОЗУ достигла {pct}%. Лидеры по памяти: {t}."),
                LANG_ZH => format!("内存使用率达到 {pct}%。主要占用：{t}。"),
                _ => fmt_dyn(lang, "@dyn:R_ANOM_RAM_TOP", en, &[pct, t]),
            }
        } else {
            match lang {
                LANG_FR => format!("L’utilisation RAM a atteint {pct} %."),
                LANG_RU => format!("Загрузка ОЗУ достигла {pct}%."),
                LANG_ZH => format!("内存使用率达到 {pct}%。"),
                _ => fmt_dyn(lang, "@dyn:R_ANOM_RAM", en, &[pct]),
            }
        };
    }
    static R_UPD_OK: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_UPD_OK, r"^Core Optimizer is up to date \(v([^)]+)\)\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Core Optimizer est à jour (v{}).", &c[1]),
            LANG_RU => format!("Установлена последняя версия Core Optimizer (v{}).", &c[1]),
            LANG_ZH => format!("Core Optimizer 已是最新版本 (v{})。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_UPD_OK", en, &[&c[1]]),
        };
    }
    static R_UPD_NEW: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_UPD_NEW, r"^New version available: v([^\s]+) \(current: v([^)]+)\)$").captures(en) {
        return match lang {
            LANG_FR => format!("Nouvelle version disponible : v{} (actuelle : v{})", &c[1], &c[2]),
            LANG_RU => format!("Доступна новая версия: v{} (текущая: v{})", &c[1], &c[2]),
            LANG_ZH => format!("发现新版本：v{}（当前版本：v{}）", &c[1], &c[2]),
            _ => fmt_dyn(lang, "@dyn:R_UPD_NEW", en, &[&c[1], &c[2]]),
        };
    }
    static R_DNS_APPLIED: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DNS_APPLIED, r"^Applied DNS (.+) to '(.+)' and flushed cache\.$").captures(en) {
        return match lang {
            LANG_FR => format!("DNS {} appliqué sur « {} » et cache vidé.", &c[1], &c[2]),
            LANG_RU => format!("DNS {} применён к «{}», кэш очищен.", &c[1], &c[2]),
            LANG_ZH => format!("已为“{}”应用 DNS {} 并刷新缓存。", &c[2], &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_DNS_APPLIED", en, &[&c[1], &c[2]]),
        };
    }
    static R_DNS_DHCP: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_DNS_DHCP, r"^'(.+)' reset to Automatic \(DHCP\) DNS and cache flushed\.$").captures(en) {
        return match lang {
            LANG_FR => format!("« {} » réinitialisé en DNS automatique (DHCP) et cache vidé.", &c[1]),
            LANG_RU => format!("«{}» сброшен на автоматический DNS (DHCP), кэш очищен.", &c[1]),
            LANG_ZH => format!("已将“{}”重置为自动获取 (DHCP) DNS 并刷新缓存。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_DNS_DHCP", en, &[&c[1]]),
        };
    }
    static R_BK_RESTORED: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_BK_RESTORED, r"^Restored (\d+) files \((.+)\) back to their original C: locations!(.*)$").captures(en) {
        return match lang {
            LANG_FR => format!("{} fichiers ({}) restaurés à leur emplacement d’origine sur C: !{}", &c[1], &c[2], &c[3]),
            LANG_RU => format!("Восстановлено {} файлов ({}) в исходные папки на C:!{}", &c[1], &c[2], &c[3]),
            LANG_ZH => format!("已将 {} 个文件（{}）还原回 C 盘原始位置！{}", &c[1], &c[2], &c[3]),
            _ => fmt_dyn(lang, "@dyn:R_BK_RESTORED", en, &[&c[1], &c[2], &c[3]]),
        };
    }
    static R_REVERT_OK: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_REVERT_OK, r"^Reverted successfully \((.+)\) — (.+)$").captures(en) {
        let lbl = localize_history_text(&c[2], lang);
        return match lang {
            LANG_FR => format!("Restauré avec succès ({}) — {lbl}", &c[1]),
            LANG_RU => format!("Успешно восстановлено ({}) — {lbl}", &c[1]),
            LANG_ZH => format!("已成功还原（{}）— {lbl}", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_REVERT_OK", en, &[&c[1], &lbl]),
        };
    }
    static R_ORIG_OK: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_ORIG_OK, r"^Restored to original system settings \((.+)\)\.$").captures(en) {
        return match lang {
            LANG_FR => format!("Paramètres système d’origine restaurés ({}).", &c[1]),
            LANG_RU => format!("Исходные системные настройки восстановлены ({}).", &c[1]),
            LANG_ZH => format!("已恢复原始系统设置（{}）。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_ORIG_OK", en, &[&c[1]]),
        };
    }
    static R_ST_DIS: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_ST_DIS, r"^(.+) disabled \(auto-snapshot saved — re-enable anytime in 1 click\)\.$").captures(en) {
        return match lang {
            LANG_FR => format!("{} désactivé (instantané sauvegardé — réactivable en 1 clic).", &c[1]),
            LANG_RU => format!("{} отключено (автоснимок сохранён — можно включить в 1 клик).", &c[1]),
            LANG_ZH => format!("已禁用 {}（已自动保存快照 — 随时可一键重新启用）。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_ST_DIS", en, &[&c[1]]),
        };
    }
    static R_ST_EN: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&R_ST_EN, r"^(.+) re-enabled\.$").captures(en) {
        return match lang {
            LANG_FR => format!("{} réactivé.", &c[1]),
            LANG_RU => format!("{} снова включено.", &c[1]),
            LANG_ZH => format!("已重新启用 {}。", &c[1]),
            _ => fmt_dyn(lang, "@dyn:R_ST_EN", en, &[&c[1]]),
        };
    }

    // Fallback to history translator (handles Smart DNS, Adapter, Temp Cache, Auto EcoQoS, C: Disk Cleanup, etc.)
    let h = localize_history_text(en, lang);
    if h != en {
        return h;
    }
    en.to_string()
}

/// Localizes historical snapshot / backup / change-log strings that may have been saved
/// on disk earlier in Turkish or English, rendering them cleanly in ANY active language.
pub fn localize_history_text(raw: &str, lang: &str) -> String {
    let s = raw.trim();
    if s.is_empty() {
        return String::new();
    }

    // 1. Exact known labels & change lines (both TR and EN saved variants)
    match s {
        "Dengeli Mod" | "Balanced Mode" | "🌿 Dengeli / Günlük Kullanım Kapsülü" | "🌿 Balanced / Daily Capsule" => {
            return pick(lang, "Dengeli Mod", "Balanced Mode", "Mode Équilibré", "Сбалансированный режим", "平衡模式").to_string();
        }
        "Oyun Modu" | "Gaming Mode" | "🎮 Oyun Kapsülü" | "🎮 Gaming Capsule" => {
            return pick(lang, "Oyun Modu", "Gaming Mode", "Mode Jeu", "Игровой режим", "游戏模式").to_string();
        }
        "İş & Üretim Modu" | "Work & Creator Mode" | "🎬 Kurgu & Render Kapsülü" | "🎬 Editing & Workstation Capsule" => {
            return pick(lang, "İş & Üretim Modu", "Work & Creator Mode", "Mode Travail et Création", "Режим работы и творчества", "工作与创作模式").to_string();
        }
        "Özel Uygulamalar Modu" | "Özel Uygulama Modu" | "Custom Apps Mode" => {
            return pick(lang, "Özel Uygulama Modu", "Custom Apps Mode", "Mode Applications personnalisées", "Режим своих приложений", "自定义应用模式").to_string();
        }
        "💾 Manuel Sistem Yedeği" | "💾 Manual System Snapshot" => {
            return pick(lang, "💾 Manuel Sistem Yedeği", "💾 Manual System Snapshot", "💾 Instantané système manuel", "💾 Ручной снимок системы", "💾 手动系统快照").to_string();
        }
        "Kullanıcı tarafından oluşturulan güvenli geri dönüş noktası" | "User-created safe restore point" => {
            return pick(lang, "Kullanıcı tarafından oluşturulan güvenli geri dönüş noktası", "User-created safe restore point", "Point de restauration sûr créé par l’utilisateur", "Безопасная точка восстановления пользователя", "用户创建的安全还原点").to_string();
        }
        "DNS Önbelleği → Temizlendi (ipconfig /flushdns)" | "DNS Önbelleği → Yenilendi (ipconfig /flushdns)" | "DNS Cache → Flushed (ipconfig /flushdns)" => {
            return pick(lang, "DNS Önbelleği → Temizlendi (ipconfig /flushdns)", "DNS Cache → Flushed (ipconfig /flushdns)", "Cache DNS → Vidé (ipconfig /flushdns)", "Кэш DNS → Очищен (ipconfig /flushdns)", "DNS 缓存 → 已刷新 (ipconfig /flushdns)").to_string();
        }
        "DNS Önbelleği → Temizlendi" | "DNS Önbelleği → Yenilendi" | "DNS Cache → Flushed" => {
            return pick(lang, "DNS Önbelleği → Temizlendi", "DNS Cache → Flushed", "Cache DNS → Vidé", "Кэш DNS → Очищен", "DNS 缓存 → 已刷新").to_string();
        }
        "Güç Planı → Yüksek Performans" | "Power Plan → High Performance" => {
            return pick(lang, "Güç Planı → Yüksek Performans", "Power Plan → High Performance", "Plan d’alimentation → Hautes performances", "Схема питания → Высокая производительность", "电源计划 → 高性能").to_string();
        }
        "Güç Planı → Dengeli" | "Power Plan → Balanced" => {
            return pick(lang, "Güç Planı → Dengeli", "Power Plan → Balanced", "Plan d’alimentation → Équilibré", "Схема питания → Сбалансированная", "电源计划 → 平衡").to_string();
        }
        "Windows Oyun Modu → Açık" | "Windows Game Mode → On" => {
            return pick(lang, "Windows Oyun Modu → Açık", "Windows Game Mode → On", "Mode Jeu Windows → Activé", "Игровой режим Windows → Вкл.", "Windows 游戏模式 → 开启").to_string();
        }
        "Xbox Game DVR → Kapalı" | "Xbox Game DVR → Off" => {
            return pick(lang, "Xbox Game DVR → Kapalı", "Xbox Game DVR → Off", "Xbox Game DVR → Désactivé", "Xbox Game DVR → Выкл.", "Xbox Game DVR → 关闭").to_string();
        }
        "Görsel Efektler → Düşük Gecikme" | "Visual Effects → Low Latency" => {
            return pick(lang, "Görsel Efektler → Düşük Gecikme", "Visual Effects → Low Latency", "Effets visuels → Faible latence", "Визуальные эффекты → Низкая задержка", "视觉效果 → 低延迟").to_string();
        }
        "Görsel Efektler → Standart" | "Visual Effects → Standard" => {
            return pick(lang, "Görsel Efektler → Standart", "Visual Effects → Standard", "Effets visuels → Standard", "Визуальные эффекты → Стандарт", "视觉效果 → 标准").to_string();
        }
        "Görsel Efektler → Net Standart" | "Visual Effects → Crisp Standard" => {
            return pick(lang, "Görsel Efektler → Net Standart", "Visual Effects → Crisp Standard", "Effets visuels → Standard net", "Визуальные эффекты → Чёткий стандарт", "视觉效果 → 清晰标准").to_string();
        }
        "Otomatik EcoQoS → Kısıtlanacak arka plan yardımcı süreci bulunamadı"
        | "Otomatik EcoQoS → Frenlenecek arka plan süreci bulunmadı (sistem zaten sakin)"
        | "Auto EcoQoS → No background helper processes needed throttling" => {
            return pick(lang, "Otomatik EcoQoS → Kısıtlanacak arka plan yardımcı süreci bulunamadı", "Auto EcoQoS → No background helper processes needed throttling", "EcoQoS auto → Aucun processus d’arrière-plan à limiter", "Авто EcoQoS → Фоновые процессы не требуют ограничения", "自动 EcoQoS → 暂无需要限流的后台辅助进程").to_string();
        }
        "Kalıntı Dosya Temizliği" | "Residual File Cleanup" => {
            return pick(lang, "Kalıntı Dosya Temizliği", "Residual File Cleanup", "Nettoyage des fichiers résiduels", "Очистка остаточных файлов", "残留文件清理").to_string();
        }
        "Bulgu Temizliği" | "AI Bulgu Temizliği" | "Finding Cleanup" | "AI Finding Cleanup" => {
            return pick(lang, "Bulgu Temizliği", "Finding Cleanup", "Nettoyage des résultats", "Очистка находок", "扫描项清理").to_string();
        }
        "🌿 Balanced / Daily Use Capsule Cache Cleanup"
        | "🌿 Balanced / Daily Capsule Cache Cleanup"
        | "🌿 Balanced Mode Cache Cleanup"
        | "🌿 Dengeli / Günlük Kullanım Kapsülü Önbellek Temizliği"
        | "🌿 Dengeli Mod Önbellek Temizliği" => {
            return pick(lang, "🌿 Dengeli Mod Önbellek Temizliği", "🌿 Balanced Mode Cache Cleanup", "🌿 Nettoyage du cache — Mode Équilibré", "🌿 Очистка кэша — Сбалансированный режим", "🌿 平衡模式缓存清理").to_string();
        }
        "🎮 Gaming Capsule Cache Cleanup"
        | "🎮 Gaming Mode Cache Cleanup"
        | "🎮 Oyun Kapsülü Önbellek Temizliği"
        | "🎮 Oyun Modu Önbellek Temizliği" => {
            return pick(lang, "🎮 Oyun Modu Önbellek Temizliği", "🎮 Gaming Mode Cache Cleanup", "🎮 Nettoyage du cache — Mode Jeu", "🎮 Очистка кэша — Игровой режим", "🎮 游戏模式缓存清理").to_string();
        }
        "🎬 Editing & Workstation Capsule Cache Cleanup"
        | "🎬 Work & Creator Mode Cache Cleanup"
        | "🎬 İş & Üretim Modu Önbellek Temizliği" => {
            return pick(lang, "🎬 İş & Üretim Modu Önbellek Temizliği", "🎬 Work & Creator Mode Cache Cleanup", "🎬 Nettoyage du cache — Mode Travail et Création", "🎬 Очистка кэша — Режим работы и творчества", "🎬 工作与创作模式缓存清理").to_string();
        }
        "Xbox Game DVR Arka Plan Video Kaydı: Xbox Game DVR arka plan kaydı kapatıldı (geri alınabilir)."
        | "Xbox Game DVR Background Recording: Xbox Game DVR background capture disabled (reversible)." => {
            return pick(lang, "Xbox Game DVR Arka Plan Video Kaydı: Xbox Game DVR arka plan kaydı kapatıldı (geri alınabilir).", "Xbox Game DVR Background Recording: Xbox Game DVR background capture disabled (reversible).", "Enregistrement en arrière-plan Xbox Game DVR : désactivé (réversible).", "Фоновая запись Xbox Game DVR: отключена (обратимо).", "Xbox Game DVR 后台录制：已关闭（可恢复）。").to_string();
        }
        "Eski İndirilenler Temizliği" | "Downloads Lifecycle Cleanup" => {
            return pick(lang, "Eski İndirilenler Temizliği", "Downloads Lifecycle Cleanup", "Nettoyage des anciens téléchargements", "Очистка старых загрузок", "旧下载文件清理").to_string();
        }
        "Önleyici RAM & Önbellek Rahatlatma" | "Preventive RAM & Cache Refresh" => {
            return pick(lang, "Önleyici RAM & Önbellek Rahatlatma", "Preventive RAM & Cache Refresh", "Actualisation préventive RAM et cache", "Профилактическое обновление ОЗУ и кэша", "预防性内存与缓存刷新").to_string();
        }
        _ => {}
    }

    // 2. Pattern-based saved labels & changes (supports both TR and EN origins!)
    static H_DNS_LBL: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_DNS_LBL, r"^(?:🌐\s*)?(?:Akıllı DNS|Smart DNS):\s*(.+?)\s*\((.+)\)$").captures(s) {
        let (prov, ad) = (&c[1], &c[2]);
        return match lang {
            LANG_TR => format!("🌐 Akıllı DNS: {prov} ({ad})"),
            LANG_EN => format!("🌐 Smart DNS: {prov} ({ad})"),
            LANG_FR => format!("🌐 DNS intelligent : {prov} ({ad})"),
            LANG_RU => format!("🌐 Умный DNS: {prov} ({ad})"),
            LANG_ZH => format!("🌐 智能 DNS：{prov} ({ad})"),
            _ => fmt_dyn(lang, "@dyn:H_DNS_LBL", &format!("🌐 Smart DNS: {prov} ({ad})"), &[prov, ad]),
        };
    }

    static H_ADAPTER: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_ADAPTER, r"^(?:Adaptör|Bağdaştırıcı|Adapter)\s*\(([^)]+)\):\s*(.+)$").captures(s) {
        let (ad, raw_rest) = (&c[1], &c[2]);
        let dhcp_loc = pick(lang, "Otomatik (DHCP)", "Automatic (DHCP)", "Automatique (DHCP)", "Авто (DHCP)", "自动 (DHCP)");
        let custom_loc = pick(lang, "Özel", "Custom", "Personnalisé", "Вручную", "自定义");
        let rest = raw_rest
            .replace("Otomatik (DHCP)", dhcp_loc)
            .replace("Automatic (DHCP)", dhcp_loc);
        let rest = if let Some(after) = rest.strip_prefix("Özel → ") {
            format!("{custom_loc} → {after}")
        } else if let Some(after) = rest.strip_prefix("Custom → ") {
            format!("{custom_loc} → {after}")
        } else {
            rest
        };
        return match lang {
            LANG_TR => format!("Bağdaştırıcı ({ad}): {rest}"),
            LANG_EN => format!("Adapter ({ad}): {rest}"),
            LANG_FR => format!("Carte ({ad}) : {rest}"),
            LANG_RU => format!("Адаптер ({ad}): {rest}"),
            LANG_ZH => format!("网卡 ({ad})：{rest}"),
            _ => fmt_dyn(lang, "@dyn:H_ADAPTER", &format!("Adapter ({ad}): {rest}"), &[ad, &rest]),
        };
    }

    static H_DISK_CLEAN: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_DISK_CLEAN, r"^C:\s*(?:Disk Temizliği|Disk Cleanup)\s*\((\d+)\s*(?:kategori|categories)\)$").captures(s) {
        let n = &c[1];
        return match lang {
            LANG_TR => format!("C: Disk Temizliği ({n} kategori)"),
            LANG_EN => format!("C: Disk Cleanup ({n} categories)"),
            LANG_FR => format!("Nettoyage disque C: ({n} catégories)"),
            LANG_RU => format!("Очистка диска C: ({n} катег.)"),
            LANG_ZH => format!("C 盘磁盘清理（{n} 项分类）"),
            _ => fmt_dyn(lang, "@dyn:H_DISK_CLEAN", &format!("C: Disk Cleanup ({n} categories)"), &[n]),
        };
    }

    static H_TEMP_CACHE: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_TEMP_CACHE, r"^(?:Geçici Önbellek|Temp Cache)\s*→\s*([^\(]+?)\s*\(([\d.,]+)\s*(?:dosya|files)\)\s*(?:yedeklenerek temizlendi|backed up and cleaned)$").captures(s) {
        let (sz, nf) = (c[1].trim(), &c[2]);
        return match lang {
            LANG_TR => format!("Geçici Önbellek → {sz} ({nf} dosya) yedeklenerek temizlendi"),
            LANG_EN => format!("Temp Cache → {sz} ({nf} files) backed up and cleaned"),
            LANG_FR => format!("Cache temporaire → {sz} ({nf} fichiers) sauvegardés et nettoyés"),
            LANG_RU => format!("Временный кэш → {sz} ({nf} файлов) сохранено и очищено"),
            LANG_ZH => format!("临时缓存 → 已备份并清理 {sz}（{nf} 个文件）"),
            _ => fmt_dyn(lang, "@dyn:H_TEMP_CACHE", &format!("Temp Cache → {sz} ({nf} files) backed up and cleaned"), &[sz, nf]),
        };
    }

    static H_ECOQOS: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_ECOQOS, r"^(?:Otomatik EcoQoS|Auto EcoQoS)\s*→\s*(?:Placed\s*)?(\d+)\s*(?:arka plan süreci Verimlilik Moduna alındı|background process\(es\) in Efficiency Mode)\s*\((.+)\)$").captures(s) {
        let (n, detail) = (&c[1], &c[2]);
        let prot_loc = pick(lang, "oyun/ses korumalı", "games/audio protected", "jeux/audio protégés", "игры/звук защищены", "游戏/音频受保护");
        let clean_detail = detail
            .replace("oyun/ses korumalı", prot_loc)
            .replace("oyun/ses korundu", prot_loc)
            .replace("games/audio protected", prot_loc);
        return match lang {
            LANG_TR => format!("Otomatik EcoQoS → {n} arka plan süreci Verimlilik Moduna alındı ({clean_detail})"),
            LANG_EN => format!("Auto EcoQoS → Placed {n} background process(es) in Efficiency Mode ({clean_detail})"),
            LANG_FR => format!("EcoQoS auto → {n} processus d’arrière-plan placés en mode Efficacité ({clean_detail})"),
            LANG_RU => format!("Авто EcoQoS → {n} фоновых процессов переведено в режим эффективности ({clean_detail})"),
            LANG_ZH => format!("自动 EcoQoS → 已将 {n} 个后台进程设为效率模式（{clean_detail}）"),
            _ => fmt_dyn(lang, "@dyn:H_ECOQOS", &format!("Auto EcoQoS → Placed {n} background process(es) in Efficiency Mode ({clean_detail})"), &[n, &clean_detail]),
        };
    }

    static H_ECOQOS_REST: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_ECOQOS_REST, r"^EcoQoS\s*→\s*(?:Restored\s*)?(\d+)\s*(?:işlem normal önceliğe döndürüldü|process\(es\) to normal priority)$").captures(s) {
        let n = &c[1];
        return match lang {
            LANG_TR => format!("EcoQoS → {n} işlem normal önceliğe döndürüldü"),
            LANG_EN => format!("EcoQoS → Restored {n} process(es) to normal priority"),
            LANG_FR => format!("EcoQoS → {n} processus rétablis en priorité normale"),
            LANG_RU => format!("EcoQoS → {n} процессов возвращено к обычному приоритету"),
            LANG_ZH => format!("EcoQoS → 已将 {n} 个进程恢复正常优先级"),
            _ => fmt_dyn(lang, "@dyn:H_ECOQOS_REST", &format!("EcoQoS → Restored {n} process(es) to normal priority"), &[n]),
        };
    }

    static H_STARTUP_DIS: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_STARTUP_DIS, r"^🚀\s*(?:Başlangıç Kapatıldı|Startup Disabled):\s*(.+)$").captures(s) {
        let name = &c[1];
        return match lang {
            LANG_TR => format!("🚀 Başlangıç Kapatıldı: {name}"),
            LANG_EN => format!("🚀 Startup Disabled: {name}"),
            LANG_FR => format!("🚀 Démarrage désactivé : {name}"),
            LANG_RU => format!("🚀 Автозагрузка отключена: {name}"),
            LANG_ZH => format!("🚀 已禁用启动项：{name}"),
            _ => fmt_dyn(lang, "@dyn:H_STARTUP_DIS", &format!("🚀 Startup Disabled: {name}"), &[name]),
        };
    }

    static H_TCP_MODE: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_TCP_MODE, r"^⚡\s*(?:TCP/IP Düşük Gecikme Modu|TCP/IP Low-Latency Mode)\s*\((.+)\)$").captures(s) {
        let ad = &c[1];
        return match lang {
            LANG_TR => format!("⚡ TCP/IP Düşük Gecikme Modu ({ad})"),
            LANG_EN => format!("⚡ TCP/IP Low-Latency Mode ({ad})"),
            LANG_FR => format!("⚡ Mode faible latence TCP/IP ({ad})"),
            LANG_RU => format!("⚡ Режим низкой задержки TCP/IP ({ad})"),
            LANG_ZH => format!("⚡ TCP/IP 低延迟模式 ({ad})"),
            _ => fmt_dyn(lang, "@dyn:H_TCP_MODE", &format!("⚡ TCP/IP Low-Latency Mode ({ad})"), &[ad]),
        };
    }

    static H_HIBER: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_HIBER, r"^💾\s*(?:Hazırda Beklet Kapatıldı|Hibernation Disabled)\s*\(\+([^)]+)\)$").captures(s) {
        let sz = &c[1];
        return match lang {
            LANG_TR => format!("💾 Hazırda Beklet Kapatıldı (+{sz})"),
            LANG_EN => format!("💾 Hibernation Disabled (+{sz})"),
            LANG_FR => format!("💾 Veille prolongée désactivée (+{sz})"),
            LANG_RU => format!("💾 Гибернация отключена (+{sz})"),
            LANG_ZH => format!("💾 已关闭休眠（+{sz}）"),
            _ => fmt_dyn(lang, "@dyn:H_HIBER", &format!("💾 Hibernation Disabled (+{sz})"), &[sz]),
        };
    }

    static H_FINE_TUNE: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_FINE_TUNE, r"^(?:İnce Ayar(?:lar)?|Fine Tuning)\s*\((\d+)\s*(?:ayar|tweaks?)\)$").captures(s) {
        let n = &c[1];
        return match lang {
            LANG_TR => format!("İnce Ayar ({n} ayar)"),
            LANG_EN => if n == "1" {
                "Fine Tuning (1 tweak)".to_string()
            } else {
                format!("Fine Tuning ({n} tweaks)")
            },
            LANG_FR => if n == "1" {
                "Réglages avancés (1 réglage)".to_string()
            } else {
                format!("Réglages avancés ({n} réglages)")
            },
            LANG_RU => format!("Тонкая настройка ({n} твиков)"),
            LANG_ZH => format!("系统微调（{n} 项设置）"),
            _ => fmt_dyn(lang, "@dyn:H_FINE_TUNE", &format!("Fine Tuning ({n} tweaks)"), &[n]),
        };
    }

    static H_AUTO_MODE: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_AUTO_MODE, r"^(?:Oto|Auto):\s*(.+?)\s*\(([^)]+)\)$").captures(s) {
        let mode_loc = localize_history_text(c[1].trim(), lang);
        let app = c[2].trim();
        return match lang {
            LANG_TR => format!("Oto: {mode_loc} ({app})"),
            LANG_EN => format!("Auto: {mode_loc} ({app})"),
            LANG_FR => format!("Auto : {mode_loc} ({app})"),
            LANG_RU => format!("Авто: {mode_loc} ({app})"),
            LANG_ZH => format!("自动：{mode_loc}（{app}）"),
            _ => fmt_dyn(lang, "@dyn:H_AUTO_MODE", &format!("Auto: {mode_loc} ({app})"), &[&mode_loc, app]),
        };
    }

    static H_RAM_TRIM: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_RAM_TRIM, r"^(?:Arka Plan RAM|Background RAM)\s*→\s*(\d+)\s*(?:yardımcı süreç rahatlatıldı|idle helpers? trimmed)\s*\(~?([\d.,]+)\s*MB\)$").captures(s) {
        let (n, mb) = (&c[1], &c[2]);
        let is_zero = mb == "0" || mb == "0.0" || mb == "0,0";
        if is_zero {
            return match lang {
                LANG_TR => format!("Arka Plan RAM → {n} yardımcı süreç kontrol edildi (zaten hafif)"),
                LANG_EN => format!("Background RAM → {n} idle helpers checked (already lean)"),
                LANG_FR => format!("RAM d’arrière-plan → {n} processus vérifiés (déjà légers)"),
                LANG_RU => format!("Фоновая ОЗУ → проверено {n} процессов (уже оптимально)"),
                LANG_ZH => format!("后台内存 → 已检查 {n} 个辅助进程（已较轻量化）"),
                _ => fmt_dyn(lang, "@dyn:H_RAM_LEAN", &format!("Background RAM → {n} idle helpers checked (already lean)"), &[n]),
            };
        }
        return match lang {
            LANG_TR => format!("Arka Plan RAM → {n} yardımcı süreç rahatlatıldı (~{mb} MB)"),
            LANG_EN => format!("Background RAM → {n} idle helpers trimmed (~{mb} MB)"),
            LANG_FR => format!("RAM d’arrière-plan → {n} processus allégés (~{mb} Mo)"),
            LANG_RU => format!("Фоновая ОЗУ → облегчено {n} процессов (~{mb} МБ)"),
            LANG_ZH => format!("后台内存 → 已释放 {n} 个闲置辅助进程（约 {mb} MB）"),
            _ => fmt_dyn(lang, "@dyn:H_RAM_TRIM", &format!("Background RAM → {n} idle helpers trimmed (~{mb} MB)"), &[n, mb]),
        };
    }

    static H_RAM_LEAN: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_RAM_LEAN, r"^(?:Arka Plan RAM|Background RAM)\s*→\s*(\d+)\s*(?:yardımcı süreç kontrol edildi \(zaten hafif\)|idle helpers? checked \(already lean\))$").captures(s) {
        let n = &c[1];
        return match lang {
            LANG_TR => format!("Arka Plan RAM → {n} yardımcı süreç kontrol edildi (zaten hafif)"),
            LANG_EN => format!("Background RAM → {n} idle helpers checked (already lean)"),
            LANG_FR => format!("RAM d’arrière-plan → {n} processus vérifiés (déjà légers)"),
            LANG_RU => format!("Фоновая ОЗУ → проверено {n} процессов (уже оптимально)"),
            LANG_ZH => format!("后台内存 → 已检查 {n} 个辅助进程（已较轻量化）"),
            _ => fmt_dyn(lang, "@dyn:H_RAM_LEAN", &format!("Background RAM → {n} idle helpers checked (already lean)"), &[n]),
        };
    }

    static H_CUSTOM_PRIO: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_CUSTOM_PRIO, r"^(?:Özel Uygulama Önceliği|Custom App Priority)\s*→\s*(\d+)\s*(?:çalışan süreç hızlandırıldı|running process(?:es)? boosted)$").captures(s) {
        let n = &c[1];
        return match lang {
            LANG_TR => format!("Özel Uygulama Önceliği → {n} çalışan süreç hızlandırıldı"),
            LANG_EN => format!("Custom App Priority → {n} running processes boosted"),
            LANG_FR => format!("Priorité personnalisée → {n} processus accélérés"),
            LANG_RU => format!("Приоритет приложений → ускорено процессов: {n}"),
            LANG_ZH => format!("自定义应用优先级 → 已加速 {n} 个运行中进程"),
            _ => fmt_dyn(lang, "@dyn:H_CUSTOM_PRIO", &format!("Custom App Priority → {n} running processes boosted"), &[n]),
        };
    }

    static H_FOCUS_PRIO: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_FOCUS_PRIO, r"^(?:Öncelik Odaklama|Focus Priority)\s*→\s*(.+?)\s*\((?:Normalin Üstü|Above Normal)\)$").captures(s) {
        let app = c[1].trim();
        return match lang {
            LANG_TR => format!("Öncelik Odaklama → {app} (Normalin Üstü)"),
            LANG_EN => format!("Focus Priority → {app} (Above Normal)"),
            LANG_FR => format!("Priorité cible → {app} (Supérieure à la normale)"),
            LANG_RU => format!("Приоритет фокуса → {app} (Выше среднего)"),
            LANG_ZH => format!("焦点优先级 → {app}（高于正常）"),
            _ => fmt_dyn(lang, "@dyn:H_FOCUS_PRIO", &format!("Focus Priority → {app} (Above Normal)"), &[app]),
        };
    }

    static H_STARTUP_ITEM: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_STARTUP_ITEM, r"^(.+?)\s*\(([^)]+)\)\s*(?:devre dışı bırakıldı • tek tıkla geri açılabilir|disabled • 1-click reversible)$").captures(s) {
        let name = c[1].trim();
        let src_raw = c[2].trim();
        let src = match src_raw {
            "Zamanlanmış Görev" | "Scheduled Task" => pick(lang, "Zamanlanmış Görev", "Scheduled Task", "Tâche planifiée", "Задача планировщика", "计划任务"),
            "Kayıt Defteri" | "Registry" => pick(lang, "Kayıt Defteri", "Registry", "Registre", "Реестр", "注册表"),
            "Başlangıç Klasörü" | "Startup Folder" => pick(lang, "Başlangıç Klasörü", "Startup Folder", "Dossier de démarrage", "Папка автозагрузки", "启动文件夹"),
            "Başlangıç Öğesi" | "Startup Entry" => pick(lang, "Başlangıç Öğesi", "Startup Entry", "Entrée de démarrage", "Элемент автозагрузки", "启动项"),
            other => translate_static(other, lang).unwrap_or(other),
        };
        return match lang {
            LANG_TR => format!("{name} ({src}) devre dışı bırakıldı • tek tıkla geri açılabilir"),
            LANG_EN => format!("{name} ({src}) disabled • 1-click reversible"),
            LANG_FR => format!("{name} ({src}) désactivé • réversible en 1 clic"),
            LANG_RU => format!("{name} ({src}) отключено • обратимо в 1 клик"),
            LANG_ZH => format!("{name}（{src}）已禁用 • 支持一键恢复"),
            _ => fmt_dyn(lang, "@dyn:H_STARTUP_ITEM", &format!("{name} ({src}) disabled • 1-click reversible"), &[name, src]),
        };
    }

    static H_WARN: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&H_WARN, r"^⚠\s*(?:Uyarı|Warning):\s*(.+)$").captures(s) {
        let msg = &c[1];
        return match lang {
            LANG_TR => format!("⚠ Uyarı: {msg}"),
            LANG_EN => format!("⚠ Warning: {msg}"),
            LANG_FR => format!("⚠ Avertissement : {msg}"),
            LANG_RU => format!("⚠ Предупреждение: {msg}"),
            LANG_ZH => format!("⚠ 警告：{msg}"),
            _ => fmt_dyn(lang, "@dyn:H_WARN", &format!("⚠ Warning: {msg}"), &[msg]),
        };
    }

    s.to_string()
}

/// Localizes persisted Error Center incident titles and categories (saved earlier in TR or EN)
/// into any of the 11 supported UI languages, reusing `translate_static` / `translate_dynamic`.
pub fn localize_incident_text(raw: &str, lang: &str) -> String {
    let s = raw.trim();
    if s.is_empty() {
        return String::new();
    }

    // 1. Static category labels & titles (TR <-> EN <-> 9 extra langs)
    let static_pair: Option<(&str, &str)> = match s {
        "GPU / Sürücü" | "GPU / Driver" => Some(("GPU / Sürücü", "GPU / Driver")),
        "Güç / Çökme" | "Power / BSOD" => Some(("Güç / Çökme", "Power / BSOD")),
        "Disk / SSD I/O" => Some(("Disk / SSD I/O", "Disk / SSD I/O")),
        "CPU / Termal" | "CPU / Thermal" => Some(("CPU / Termal", "CPU / Thermal")),
        "Uygulama Çökmesi" | "App Crash" => Some(("Uygulama Çökmesi", "App Crash")),
        "Ağ & Ping" | "Network & Ping" => Some(("Ağ & Ping", "Network & Ping")),
        "Oyun / Game Bar" | "Gaming / Game Bar" => Some(("Oyun / Game Bar", "Gaming / Game Bar")),
        "Arka Plan Servisi" | "Background Service" => Some(("Arka Plan Servisi", "Background Service")),
        "Windows Servisi" | "Windows Service" => Some(("Windows Servisi", "Windows Service")),
        "Gölge Kopya / Yedek" | "Shadow Copy / VSS" => Some(("Gölge Kopya / Yedek", "Shadow Copy / VSS")),
        "Kritik Sistem" | "Critical System" => Some(("Kritik Sistem", "Critical System")),
        "DNS İsim Çözümleme Zaman Aşımı (Event 1014)" | "DNS Resolution Timeout (Event 1014)" => {
            Some(("DNS İsim Çözümleme Zaman Aşımı (Event 1014)", "DNS Resolution Timeout (Event 1014)"))
        }
        "Xbox Game Bar Arka Plan Zaman Aşımı (DCOM 10010)" | "Xbox Game Bar Background Timeout (DCOM 10010)" => {
            Some(("Xbox Game Bar Arka Plan Zaman Aşımı (DCOM 10010)", "Xbox Game Bar Background Timeout (DCOM 10010)"))
        }
        "Birim Gölge Kopyası (VSS) Hatası (Event 8193)" | "Volume Shadow Copy (VSS) Error (Event 8193)" => {
            Some(("Birim Gölge Kopyası (VSS) Hatası (Event 8193)", "Volume Shadow Copy (VSS) Error (Event 8193)"))
        }
        _ => None,
    };
    if let Some((tr, en)) = static_pair {
        return match lang {
            LANG_TR => tr.to_string(),
            LANG_EN => en.to_string(),
            _ => translate_static(en, lang).unwrap_or(en).to_string(),
        };
    }

    // 2. Dynamic incident titles (TR <-> EN -> translate_dynamic for FR/RU/ZH/JA/ES/DE/PT/KO/IT)
    static I_SVC: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&I_SVC, r"^(?:Arka Plan Servisi Hata Verdi|Background Service Failed):\s*(.+)\s*\(Event (\d+)\)$").captures(s) {
        let (svc, id) = (c[1].trim(), &c[2]);
        let en = format!("Background Service Failed: {svc} (Event {id})");
        return match lang {
            LANG_TR => format!("Arka Plan Servisi Hata Verdi: {svc} (Event {id})"),
            LANG_EN => en,
            _ => translate_dynamic(&en, lang),
        };
    }
    static I_DCOM: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&I_DCOM, r"^(?:Arka Plan DCOM Bileşeni Yanıt Vermedi|Background DCOM Component Timed Out)\s*\((.+)\)$").captures(s) {
        let comp = c[1].trim();
        let en = format!("Background DCOM Component Timed Out ({comp})");
        return match lang {
            LANG_TR => format!("Arka Plan DCOM Bileşeni Yanıt Vermedi ({comp})"),
            LANG_EN => en,
            _ => translate_dynamic(&en, lang),
        };
    }
    static I_CRASH: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&I_CRASH, r"^(.+?)\s*(?:Uygulaması Çöktü|Crashed Unexpectedly)\s*\(Event (\d+)\)$").captures(s) {
        let (app, id) = (c[1].trim(), &c[2]);
        let en = format!("{app} Crashed Unexpectedly (Event {id})");
        return match lang {
            LANG_TR => format!("{app} Uygulaması Çöktü (Event {id})"),
            LANG_EN => en,
            _ => translate_dynamic(&en, lang),
        };
    }
    static I_HANG: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&I_HANG, r"^(.+?)\s*(?:Yanıt Vermeyi Kesti \(Donma • Event 1002\)|Stopped Responding \(Hang • Event 1002\))$").captures(s) {
        let app = c[1].trim();
        let en = format!("{app} Stopped Responding (Hang • Event 1002)");
        return match lang {
            LANG_TR => format!("{app} Yanıt Vermeyi Kesti (Donma • Event 1002)"),
            LANG_EN => en,
            _ => translate_dynamic(&en, lang),
        };
    }
    static I_GPU: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&I_GPU, r"^(?:Ekran Kartı Sürücüsü Sıfırlandı|GPU Driver Timeout / Reset)\s*\((.+) • Event (\d+)\)$").captures(s) {
        let (p, id) = (c[1].trim(), &c[2]);
        let en = format!("GPU Driver Timeout / Reset ({p} • Event {id})");
        return match lang {
            LANG_TR => format!("Ekran Kartı Sürücüsü Sıfırlandı ({p} • Event {id})"),
            LANG_EN => en,
            _ => translate_dynamic(&en, lang),
        };
    }
    static I_BSOD: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&I_BSOD, r"^(?:Ani Yeniden Başlama / Mavi Ekran|Unexpected Shutdown / BSOD)\s*\(Event (\d+)\)$").captures(s) {
        let id = &c[1];
        let en = format!("Unexpected Shutdown / BSOD (Event {id})");
        return match lang {
            LANG_TR => format!("Ani Yeniden Başlama / Mavi Ekran (Event {id})"),
            LANG_EN => en,
            _ => translate_dynamic(&en, lang),
        };
    }
    static I_DISK: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&I_DISK, r"^(?:Disk / SSD I/O Gecikmesi veya Yeniden Deneme|Disk / SSD I/O Stall or Retry)\s*\((.+) • Event (\d+)\)$").captures(s) {
        let (p, id) = (c[1].trim(), &c[2]);
        let en = format!("Disk / SSD I/O Stall or Retry ({p} • Event {id})");
        return match lang {
            LANG_TR => format!("Disk / SSD I/O Gecikmesi veya Yeniden Deneme ({p} • Event {id})"),
            LANG_EN => en,
            _ => translate_dynamic(&en, lang),
        };
    }
    static I_CPU: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&I_CPU, r"^(?:İşlemci Donanım / Frekans Kısıtlaması|CPU Hardware / Frequency Throttling)\s*\((.+) • Event (\d+)\)$").captures(s) {
        let (p, id) = (c[1].trim(), &c[2]);
        let en = format!("CPU Hardware / Frequency Throttling ({p} • Event {id})");
        return match lang {
            LANG_TR => format!("İşlemci Donanım / Frekans Kısıtlaması ({p} • Event {id})"),
            LANG_EN => en,
            _ => translate_dynamic(&en, lang),
        };
    }
    static I_NET: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&I_NET, r"^(?:Ağ Bağdaştırıcısı / TCP Kesintisi|Network Adapter / TCP Stall)\s*\((.+) • Event (\d+)\)$").captures(s) {
        let (p, id) = (c[1].trim(), &c[2]);
        let en = format!("Network Adapter / TCP Stall ({p} • Event {id})");
        return match lang {
            LANG_TR => format!("Ağ Bağdaştırıcısı / TCP Kesintisi ({p} • Event {id})"),
            LANG_EN => en,
            _ => translate_dynamic(&en, lang),
        };
    }
    static I_SYS: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = rx(&I_SYS, r"^(?:Kritik Sistem Olayı|Critical System Event)\s*\((.+) • Event (\d+)\)$").captures(s) {
        let (p, id) = (c[1].trim(), &c[2]);
        let en = format!("Critical System Event ({p} • Event {id})");
        return match lang {
            LANG_TR => format!("Kritik Sistem Olayı ({p} • Event {id})"),
            LANG_EN => en,
            _ => translate_dynamic(&en, lang),
        };
    }

    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_and_dynamic_translations_work_for_all_langs() {
        for lang in [
            LANG_FR, LANG_RU, LANG_ZH, LANG_JA, LANG_ES, LANG_DE, LANG_PT, LANG_KO, LANG_IT,
        ] {
            assert!(translate_static("User Temp Files (%TEMP%)", lang).is_some());
            assert!(translate_static("Windows Thumbnail Cache", lang).is_some());
            assert!(translate_static("NVIDIA DXCache", lang).is_some());
            assert!(translate_static("DirectX Shader Cache", lang).is_some());
            assert!(translate_static("App Crash", lang).is_some());

            let st = translate_dynamic("2 Critical Stutter / Crash Culprit(s) Detected", lang);
            assert_ne!(st, "2 Critical Stutter / Crash Culprit(s) Detected");

            let ev = translate_dynamic("CoreOptimizer.exe Crashed Unexpectedly (Event 1000)", lang);
            assert!(ev.contains("CoreOptimizer.exe"));
            assert!(!ev.contains("Crashed Unexpectedly"));
        }
    }

    #[test]
    fn historical_backups_localize_from_tr_and_en() {
        for lang in [
            LANG_TR, LANG_EN, LANG_FR, LANG_RU, LANG_ZH, LANG_JA, LANG_ES, LANG_DE, LANG_PT,
            LANG_KO, LANG_IT,
        ] {
            let a = localize_history_text("Dengeli Mod", lang);
            let b = localize_history_text("Balanced Mode", lang);
            assert_eq!(a, b);

            let c = localize_history_text("C: Disk Temizliği (7 kategori)", lang);
            let d = localize_history_text("C: Disk Cleanup (7 categories)", lang);
            assert_eq!(c, d);

            let e = localize_history_text("Smart DNS: Google Public DNS (Ethernet)", lang);
            assert!(e.contains("Google Public DNS"));
        }
        assert_eq!(localize_history_text("Dengeli Mod", LANG_ZH), "平衡模式");
        assert_eq!(localize_history_text("Oyun Modu", LANG_ZH), "游戏模式");
        assert_eq!(localize_history_text("Dengeli Mod", LANG_FR), "Mode Équilibré");
        assert_eq!(localize_history_text("Oyun Modu", LANG_RU), "Игровой режим");

        // Regression checks for real backups.json & resolved_incidents entries
        assert_eq!(localize_history_text("Oto: Oyun Modu (cs2.exe)", LANG_EN), "Auto: Gaming Mode (cs2.exe)");
        assert_eq!(localize_history_text("İnce Ayar (1 ayar)", LANG_EN), "Fine Tuning (1 tweak)");
        assert_eq!(
            localize_history_text("Bağdaştırıcı (Ethernet): Otomatik (DHCP) → Google Public DNS (8.8.8.8, 8.8.4.4)", LANG_EN),
            "Adapter (Ethernet): Automatic (DHCP) → Google Public DNS (8.8.8.8, 8.8.4.4)"
        );
        assert_eq!(localize_history_text("DNS Önbelleği → Yenilendi", LANG_EN), "DNS Cache → Flushed");
        assert_eq!(
            localize_history_text("DNS Önbelleği → Yenilendi (ipconfig /flushdns)", LANG_EN),
            "DNS Cache → Flushed (ipconfig /flushdns)"
        );
        assert_eq!(
            localize_history_text("Arka Plan RAM → 41 yardımcı süreç rahatlatıldı (~0 MB)", LANG_EN),
            "Background RAM → 41 idle helpers checked (already lean)"
        );
        assert_eq!(
            localize_history_text("Arka Plan RAM → 45 yardımcı süreç rahatlatıldı (~851 MB)", LANG_EN),
            "Background RAM → 45 idle helpers trimmed (~851 MB)"
        );
        assert_eq!(
            localize_history_text("Otomatik EcoQoS → 26 arka plan süreci Verimlilik Moduna alındı (chrome.exe • oyun/ses korundu)", LANG_EN),
            "Auto EcoQoS → Placed 26 background process(es) in Efficiency Mode (chrome.exe • games/audio protected)"
        );
        assert_eq!(
            localize_history_text("Otomatik EcoQoS → Frenlenecek arka plan süreci bulunmadı (sistem zaten sakin)", LANG_EN),
            "Auto EcoQoS → No background helper processes needed throttling"
        );
        assert_eq!(
            localize_history_text("Opera Autoupdate (Zamanlanmış Görev) devre dışı bırakıldı • tek tıkla geri açılabilir", LANG_EN),
            "Opera Autoupdate (Scheduled Task) disabled • 1-click reversible"
        );
        assert_eq!(localize_history_text("AI Bulgu Temizliği", LANG_EN), "Finding Cleanup");
        assert_eq!(
            localize_history_text("🌿 Balanced / Daily Use Capsule Cache Cleanup", LANG_TR),
            "🌿 Dengeli Mod Önbellek Temizliği"
        );
        assert_eq!(
            localize_history_text("🎮 Gaming Capsule Cache Cleanup", LANG_TR),
            "🎮 Oyun Modu Önbellek Temizliği"
        );
        assert_eq!(
            localize_incident_text("Birim Gölge Kopyası (VSS) Hatası (Event 8193)", LANG_EN),
            "Volume Shadow Copy (VSS) Error (Event 8193)"
        );
        assert_eq!(
            localize_incident_text("Gölge Kopya / Yedek", LANG_EN),
            "Shadow Copy / VSS"
        );
        assert_eq!(
            localize_incident_text("Arka Plan Servisi Hata Verdi: gupdate (Event 7009)", LANG_EN),
            "Background Service Failed: gupdate (Event 7009)"
        );
        assert_eq!(
            localize_incident_text("Arka Plan DCOM Bileşeni Yanıt Vermedi (DistributedCOM)", LANG_EN),
            "Background DCOM Component Timed Out (DistributedCOM)"
        );
    }
}
