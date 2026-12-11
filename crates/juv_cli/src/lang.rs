//! i18n du CLI — anglais par défaut (langue internationale),
//! français disponible. `JUV_LANG` > `~/.juv/config` (`lang`)
//! > `LANG`/`LC_*` > défaut EN. `juv lang [en|fr]` persiste.

use std::path::PathBuf;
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

/// `~/.juv/config` — clé=valeur, préservé par les mises à jour.
pub fn config_path() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(|h| PathBuf::from(h).join(".juv").join("config"))
}

/// Lit `key` dans le fichier config (`cle = "valeur"` ou nu).
pub fn config_get(key: &str) -> Option<String> {
    let p = config_path()?;
    let s = std::fs::read_to_string(p).ok()?;
    for line in s.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == key {
                let v = v.trim().trim_matches('"').trim_matches('\'');
                return Some(v.to_string());
            }
        }
    }
    None
}

/// Écrit `key = value` en préservant les autres lignes.
pub fn config_set(key: &str, value: &str) -> Result<PathBuf, String> {
    let p = config_path().ok_or("HOME introuvable")?;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let old = std::fs::read_to_string(&p).unwrap_or_default();
    let mut out = String::new();
    let mut done = false;
    for line in old.lines() {
        let t = line.trim();
        if !t.starts_with('#') && t.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            out.push_str(&format!("{key} = \"{value}\"\n"));
            done = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !done {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format!("{key} = \"{value}\"\n"));
    }
    std::fs::write(&p, out).map_err(|e| e.to_string())?;
    Ok(p)
}

fn detect() -> Lang {
    // 1. Choix explicite par processus.
    if let Ok(v) = std::env::var("JUV_LANG") {
        return lang_of(&v).unwrap_or(Lang::En);
    }
    // 2. Choix persisté par l'utilisateur (`juv lang fr`).
    if let Some(v) = config_get("lang") {
        return lang_of(&v).unwrap_or(Lang::En);
    }
    // 3. Locale du système.
    for k in ["LANG", "LC_ALL", "LC_MESSAGES"] {
        if let Ok(v) = std::env::var(k) {
            if let Some(l) = lang_of(&v) {
                return l;
            }
        }
    }
    Lang::En
}

fn lang_of(v: &str) -> Option<Lang> {
    let v = v.to_lowercase();
    if v.starts_with("en") {
        Some(Lang::En)
    } else if v.starts_with("fr") {
        Some(Lang::Fr)
    } else {
        None
    }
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

/// `juv lang [en|fr]` — affiche ou persiste la langue d'affichage.
pub fn lang_cmd(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        None => {
            let l = if en() { "en" } else { "fr" };
            let cfg = config_path()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "?".into());
            println!("juv lang: {l}  (config: {cfg})");
            0
        }
        Some("en") | Some("fr") => {
            let v = args[0].clone();
            match config_set("lang", &v) {
                Ok(p) => {
                    println!("juv lang → {v}  ({})", p.display());
                    0
                }
                Err(e) => {
                    eprintln!("juv lang: {e}");
                    1
                }
            }
        }
        Some(_) => {
            eprintln!("usage: juv lang [en|fr]");
            2
        }
    }
}
