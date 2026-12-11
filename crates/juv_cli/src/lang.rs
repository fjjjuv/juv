//! i18n minimal du CLI — détection une fois, traduction par
//! chaîne duale. `JUV_LANG=en` (ou `LANG`/`LC_ALL`/`LC_MESSAGES`
//! en `en*`) → anglais ; sinon français — la langue historique
//! reste le défaut : messages d'erreur et golden tests intacts.

use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
}

pub fn current() -> Lang {
    static L: OnceLock<Lang> = OnceLock::new();
    *L.get_or_init(detect)
}

fn detect() -> Lang {
    for k in ["JUV_LANG", "LANG", "LC_ALL", "LC_MESSAGES"] {
        if let Ok(v) = std::env::var(k) {
            let v = v.to_lowercase();
            if v.starts_with("en") {
                return Lang::En;
            }
            if v.starts_with("fr") {
                return Lang::Fr;
            }
        }
    }
    Lang::Fr
}

/// `t("français", "english")` — choisit selon la langue détectée.
pub fn t<'a>(fr: &'a str, en: &'a str) -> &'a str {
    if current() == Lang::En {
        en
    } else {
        fr
    }
}

pub fn en() -> bool {
    current() == Lang::En
}
