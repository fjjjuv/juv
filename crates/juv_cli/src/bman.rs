//! `app.juv` manifest (M9.1) — the `app { k = v }` block is read
//! by `blex` (literals only: no code execution —
//! sandboxed by construction).

use crate::blex::{fields, V};

/// Une entrée de permission : nom seul ou `{ "perm" = "msg iOS" }`.
#[derive(Debug, Clone)]
pub struct Perm {
    pub name: String,
    pub msg: Option<String>,
}

#[derive(Debug, Default, Clone)]
pub struct Manifest {
    pub name: String,
    pub id: String,
    pub version: String,
    pub main: String,
    pub icon: String,
    pub ui: String,
    pub perms: Vec<Perm>,
    pub wired: Vec<String>,
    pub lifecycle: Vec<String>,
}

fn strs<'a>(v: Option<&'a V>) -> Vec<String> {
    match v {
        Some(V::L(l)) => l
            .iter()
            .filter_map(|it| match it {
                V::S(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Cherche `app { ... }` équilibré → corps du bloc.
fn block(src: &str) -> Result<&str, String> {
    let start = src
        .find("app")
        .and_then(|i| src[i..].find('{').map(|j| i + j))
        .ok_or(juv_rt::terr!("app.juv: block `app {{ ... }}` not found", "app.juv: bloc `app {{ ... }}` introuvable"))?;
    let mut depth = 0i32;
    for (k, c) in src[start..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(&src[start + 1..start + k]);
                }
            }
            _ => {}
        }
    }
    Err(juv_rt::terr!("app.juv: missing closing '}}'", "app.juv: '}}' de fermeture manquant"))
}

/// `app.juv` → manifest. Named errors, never a panic.
pub fn parse(src: &str) -> Result<Manifest, String> {
    let mut m = Manifest::default();
    for (k, v) in fields(block(src)?)? {
        match k.as_str() {
            "name" | "id" | "version" | "main" | "icon" | "ui" => match &v {
                V::S(s) => match k.as_str() {
                    "name" => m.name = s.clone(),
                    "id" => m.id = s.clone(),
                    "version" => m.version = s.clone(),
                    "main" => m.main = s.clone(),
                    "icon" => m.icon = s.clone(),
                    _ => m.ui = s.clone(),
                },
                _ => return Err(juv_rt::terr!("manifest: '{k}' expects a string", "manifeste: '{k}' attend une chaîne")),
            },
            "perms" => {
                if let V::L(l) = &v {
                    for it in l {
                        match it {
                            V::S(s) => m.perms.push(Perm { name: s.clone(), msg: None }),
                            V::D(d) => {
                                for (p, msg) in d {
                                    m.perms.push(Perm {
                                        name: p.clone(),
                                        msg: Some(msg.clone()),
                                    });
                                }
                            }
                            _ => return Err(juv_rt::terr!("manifest: perms expects strings/dicts", "manifeste: perms attend chaînes/dicts")),
                        }
                    }
                }
            }
            "wired" => m.wired = strs(Some(&v)),
            "lifecycle" => m.lifecycle = strs(Some(&v)),
            _ => eprintln!("{}", juv_rt::terr!("app.juv: key '{k}' unknown (ignored)", "app.juv: clé '{k}' inconnue (ignorée)")),
        }
    }
    if m.name.is_empty() {
        return Err("app.juv: `name` requis".into());
    }
    Ok(m)
}
