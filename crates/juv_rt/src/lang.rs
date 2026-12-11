//! Runtime i18n — English by default, French available.
//! Same detection as the CLI (`JUV_LANG` > `~/.juv/config` `lang`
//! > `LANG`/`LC_*` > EN) so `juv lang fr` also localizes runtime
//! errors emitted by juv_rt / juv_eval.

use std::sync::OnceLock;

/// Detected display language (cached — env/config read once).
pub fn fr() -> bool {
    static L: OnceLock<bool> = OnceLock::new();
    *L.get_or_init(detect)
}

/// `t("english", "français")` — fixed-word variant.
pub fn t(en: &'static str, frmsg: &'static str) -> &'static str {
    if fr() { frmsg } else { en }
}

fn detect() -> bool {
    if let Ok(v) = std::env::var("JUV_LANG") {
        return is_fr(&v);
    }
    if let Some(v) = config_get("lang") {
        return is_fr(&v);
    }
    for k in ["LANG", "LC_ALL", "LC_MESSAGES"] {
        if let Ok(v) = std::env::var(k) {
            if v.to_lowercase().starts_with("fr") {
                return true;
            }
            if v.to_lowercase().starts_with("en") {
                return false;
            }
        }
    }
    false
}

fn is_fr(v: &str) -> bool {
    v.to_lowercase().starts_with("fr")
}

/// Reads `key` from `~/.juv/config` (`key = "value"` or bare).
fn config_get(key: &str) -> Option<String> {
    let h = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    let p = std::path::PathBuf::from(h).join(".juv").join("config");
    let s = std::fs::read_to_string(p).ok()?;
    for line in s.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == key {
                return Some(v.trim().trim_matches('"').trim_matches('\'').into());
            }
        }
    }
    None
}

/// Format sink for `terr!` — kept out-of-line so call sites in
/// recursive paths don't grow their stack frames (MAX_DEPTH relies
/// on slim frames in debug builds).
#[doc(hidden)]
#[cold]
#[inline(never)]
pub fn fmt_args(a: std::fmt::Arguments<'_>) -> String {
    a.to_string()
}

/// `terr!("english {x}", "français {x}")` — lazily formats the
/// selected branch only; args after the two literals are shared.
#[macro_export]
macro_rules! terr {
    ($en:literal, $fr:literal $(, $($rest:tt)*)?) => {
        if $crate::lang::fr() {
            $crate::lang::fmt_args(format_args!($fr $(, $($rest)*)?))
        } else {
            $crate::lang::fmt_args(format_args!($en $(, $($rest)*)?))
        }
    };
}
