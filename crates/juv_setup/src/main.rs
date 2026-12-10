//! `juv-setup.exe` — assistant d'installation Windows de Juv.
//! Embarque `juv.exe` (release) + LICENSE + docs ; installe sous
//! `%LOCALAPPDATA%\Programs\Juv`, ajoute au PATH utilisateur,
//! propose `juv ide` (icône+syntaxe dans les IDE détectés).
//! Windows uniquement : stub nommé ailleurs (compile partout en CI).

#[cfg(windows)]
mod spath;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::main();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("juv-setup : installateur Windows — rien à faire ici");
}
