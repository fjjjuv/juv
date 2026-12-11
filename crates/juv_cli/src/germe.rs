//! `juv germe <file.juv>` — I-7 v0: writes `<file>.juvgerm` = file
//! *germ*: `JUVGERM1` manifest (date, nodes, fns, crystal sigs)
//! + the `.gspdb` blob (graph + traces, produced by `juv trace`).
//! Hatching/per-CPU optimization at install = next step.

use juv_gsp::NodeKind;
use std::path::Path;

pub fn germe(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", juv_rt::terr!(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    let (g, _) = match crate::cmd::load(path) {
        Ok(t) => t,
        Err(code) => return code,
    };
    // The germ embeds the `.gspdb` (GSP + traces) if it exists.
    let db = Path::new(path).with_extension("gspdb");
    let blob = std::fs::read(&db).unwrap_or_default();
    let fns = (0..g.len())
        .filter(|&i| matches!(g.kind(i as u32), NodeKind::FnDef { .. }))
        .count();
    let cpu = format!(
        "{}-{}",
        std::env::consts::ARCH,
        std::env::consts::OS
    );
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut out = format!(
        "JUVGERM1\n\
         |meta|ts={ts}|cpu={cpu}|nodes={}|fns={fns}|gspdb={}\n",
        g.len(),
        blob.len()
    );
    if blob.is_empty() {
        eprintln!(
            "note : pas de .gspdb — `juv trace` d'abord pour embarquer \
             graphe+traces (germe = source seule aujourd'hui)"
        );
        // minimal germ: textual graph dump as the seed
        out += "|gspdb|0\n";
    } else {
        out += &format!("|gspdb|{}\n", blob.len());
    }
    let dst = Path::new(path).with_extension("juvgerm");
    let mut bytes = out.into_bytes();
    bytes.extend_from_slice(&blob);
    match std::fs::write(&dst, &bytes) {
        Ok(()) => {
            println!("{}", juv_rt::terr!(
                "germ → {} ({} nodes, {fns} fns, {} o gspdb)", "germe → {} ({} nœuds, {fns} fns, {} o gspdb)",
                dst.display(),
                g.len(),
                blob.len()
            ));
            0
        }
        Err(e) => {
            eprintln!("{}", juv_rt::terr!("write failed {}: {e}", "échec écriture {}: {e}", dst.display()));
            1
        }
    }
}
