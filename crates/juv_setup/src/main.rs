//! `juv-setup.exe` — Windows install wizard for Juv.
//! Embeds `juv.exe` (release) + LICENSE + docs; installs under
//! `%LOCALAPPDATA%\Programs\Juv`, adds to the user PATH, offers
//! `juv ide` (icon+syntax in detected IDEs).
//! Windows only: named stub elsewhere (compiles everywhere in CI).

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
