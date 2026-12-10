//! `juv update` — vérifie la dernière version via un **gist public**
//! (le dépôt reste privé : l'API releases exige un token, le raw du
//! gist est mis en cache CDN des heures — seule `api.github.com/gists`
//! renvoie le contenu frais, sans auth, 60 req/h/IP). `--apply`
//! télécharge `juv.exe` et remplace le binaire de façon atomique
//! (rename `.old` → écriture ; Windows accepte de renommer un exe
//! en cours d'exécution).

use std::process::Command;

/// Canal de version : gist public dédié (bannière uniquement).
const GIST: &str = "https://api.github.com/gists/c4f857b160531867ff54364cb45ce685";

/// `curl.exe` (Windows 10+, macOS, Linux) — GET → body.
pub(crate) fn curl(url: &str, timeout_s: u8, auth: Option<&str>) -> Result<Vec<u8>, String> {
    let mut c = Command::new("curl");
    c.args(["-sfL", "--max-time", &timeout_s.to_string()]);
    if let Some(t) = auth {
        c.arg("-H").arg(format!("Authorization: Bearer {t}"));
    }
    let o = c.arg(url).output().map_err(|e| format!("curl : {e}"))?;
    if o.status.success() {
        Ok(o.stdout)
    } else {
        Err(format!("curl → code {}", o.status.code().unwrap_or(-1)))
    }
}

fn fetch(url: &str, timeout_s: u8) -> Result<String, String> {
    String::from_utf8(curl(url, timeout_s, None)?).map_err(|e| e.to_string())
}

/// Extrait `"clé": "valeur"` — gère les `\"` dans les valeurs
/// (le `content` du gist est du JSON échappé dans du JSON).
fn jfield(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let i = json.find(&pat)? + pat.len();
    let j = json[i..].find('"')? + i + 1;
    let b = json.as_bytes();
    let (mut k, mut bs) = (j, 0usize);
    while k < b.len() {
        if b[k] == b'\\' {
            bs += 1;
        } else if b[k] == b'"' && bs % 2 == 0 {
            break;
        } else {
            bs = 0;
        }
        k += 1;
    }
    (k < b.len()).then(|| unescape(&json[j..k]))
}

/// `\"`→`"`, `\n`→LF, `\\`→`\` — minimal pour `latest.json`.
fn unescape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('"') => o.push('"'),
                Some('n') => o.push('\n'),
                Some('t') => o.push('\t'),
                Some(x) => o.push(x),
                None => o.push('\\'),
            }
        } else {
            o.push(c);
        }
    }
    o
}

/// `(version, url_exe, url_setup)` du `latest.json` du gist —
/// pub(crate) pour la notif passive (`updp`).
pub(crate) fn latest() -> Result<(String, String, String), String> {
    let body = fetch(GIST, 8)?;
    let doc = jfield(&body, "content").ok_or("gist : latest.json absent")?;
    let v = jfield(&doc, "version").ok_or("latest.json : version absente")?;
    Ok((
        v,
        jfield(&doc, "exe").unwrap_or_default(),
        jfield(&doc, "setup").unwrap_or_default(),
    ))
}

/// `a > b` en semver laxiste ("1.2.3" vs "1.10.0").
pub(crate) fn newer(a: &str, b: &str) -> bool {
    let pa: Vec<u64> = a
        .trim_start_matches('v')
        .split('.')
        .filter_map(|s| s.parse().ok())
        .collect();
    let pb: Vec<u64> = b
        .trim_start_matches('v')
        .split('.')
        .filter_map(|s| s.parse().ok())
        .collect();
    pa > pb
}

/// `juv update [--apply]` — check explicite + remplacement atomique.
pub fn update(args: &[String]) -> i32 {
    let cur = env!("CARGO_PKG_VERSION");
    match latest() {
        Err(e) => {
            eprintln!("update: vérification impossible : {e}");
            1
        }
        Ok((v, _exe, _)) if !newer(&v, cur) => {
            println!("juv {cur} est à jour (dernière : {v})");
            0
        }
        Ok((v, exe, setup)) => {
            println!("nouvelle version : juv {v} (actuel {cur})");
            if !args.iter().any(|a| a == "--apply") {
                println!("  → `juv update --apply` pour mettre à jour ({exe})");
                if !setup.is_empty() {
                    println!("  ou l'installateur complet : {setup}");
                }
                return 0;
            }
            match crate::upda::apply(&exe) {
                Ok(()) => {
                    println!("juv {v} installé — relancez le terminal");
                    0
                }
                Err(e) => {
                    eprintln!("update --apply : {e}");
                    1
                }
            }
        }
    }
}
