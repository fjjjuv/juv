//! `juv run [--seq|--par=N|--time|--opt|--crystal] file.juv`.

use super::*;
use super::runflags::{file_and_par, load_costs, merge_pf_run};

/// `juv run [--seq|--par=N|--time|--opt|--crystal] file.juv`
pub fn run(args: &[String]) -> i32 {
    let f = match file_and_par(args) {
        Ok(v) => v,
        Err(c) => return c,
    };
    if let Some(b) = f.par {
        if b != usize::MAX - 1 {
            set_par_budget(b);
        }
    }
    juv_eval::set_script_args(f.script_args);
    // E2: the VM is the default engine for compilable fns
    // (native crystal > VM > interpreter — fallback at each tier).
    juv_eval::set_vm(f.vm);
    // C8: automatic crystallization — a present `.gspdb` triggers
    // crystal mode without a flag (`--no-crystal` to disable).
    let gp = Path::new(&f.file).with_extension("gspdb");
    let tp = Path::new(&f.file).with_extension("juvtraces");
    let crystal = f.crystal || (!f.no_crystal && gp.exists());
    // I-6 + auto-crystal : preuves actives si `.gspdb` OU
    // mode auto (sauf `--no-crystal` / `JUV_CRYSTAL_AUTO=0`).
    let auto = !f.no_crystal && juv_eval::cgen_hot::auto_enabled();
    juv_eval::set_proofs(gp.exists() || auto);
    if auto && !crystal {
        // Watcher armé sans `.gspdb` : les sigs apprises à
        // chaud cristallisent les fns HOT en tâche de fond.
        juv_eval::cgen_hot::arm(juv_cgen::lib_path_for(Path::new(&f.file)));
    }
    if crystal {
        // Garanties graduées : traces du GSP persisté (`.gspdb`) en
        // priority — the graph is what carries memory (M4);
        // fall back to `.juvtraces` (historic text format).
        let mut loaded = false;
        if gp.exists() {
            // The header magic distinguishes JUVG2 (binary) and JUVG1
            // (legacy/debug text — `juv trace --text` still writes it).
            let r = std::fs::read(&gp)
                .map_err(|e| e.to_string())
                .and_then(|buf| {
                    if buf.starts_with(b"JUVG2") {
                        juv_gsp::persist::load_bin(&mut &buf[..])
                            .map_err(|e| e.to_string())
                    } else {
                        juv_gsp::persist::load(&mut std::io::BufReader::new(&buf[..]))
                            .map_err(|e| e.to_string())
                    }
                });
            match r {
                Ok(g) => {
                    juv_eval::set_crystal(g.traces);
                    juv_eval::set_cs_proofs(g.proofs);
                    // I-4: measured PPS costs — `capable`
                    // selection restarts informed between runs.
                    juv_eval::capcost_load(&g.capcosts);
                    loaded = true;
                }
                Err(e) => eprintln!("{}", juv_rt::terr!("gspdb: {e}", "gspdb : {e}")),
            }
        }
        if !loaded && tp.exists() {
            if let Err(e) = juv_eval::load_crystal(&tp) {
                eprintln!("{}: {e}", crate::lang::t("crystal", "cristal"));
            }
        }
    }
    let t = std::time::Instant::now();
    let t0 = t;
    let lr = load(&f.file);
    crate::metrics::ph("load", t0.elapsed()); // per-phase bench
    let code = match lr.and_then(|(mut g, mut root)| {
        if crystal {
            // E2: monomorphic crystal fns → loaded native C;
            // the rest stay interpreted (C9 deopt).
            let libp = juv_cgen::lib_path_for(Path::new(&f.file));
            let tc = std::time::Instant::now();
            let n = juv_eval::crystal_codegen(&g, root, &libp);
            crate::metrics::ph("cgen", tc.elapsed());
            if n > 0 {
                eprintln!("{}", juv_rt::terr!("[crystal → {n} fns compiled to C]", "[cristal → {n} fn compilées en C]"));
            }
            // I-7: hot re-crystal watcher — a fn crossing
            // HOT during this run is compiled in the background.
            juv_eval::cgen_hot::arm(libp);
        }
        if f.opt {
            // GSP rewriting: constant folding + dead code (M3-v0)
            // + extraction guided by learned cost if `.gspdb` (I-2)
            load_costs(&f.file, &mut g);
            g = juv_gsp::optimize(&g);
            root = g.root.unwrap_or(root);
        }
        // Base = répertoire du fichier → `import "lib.juv"` relatif.
        let base = Path::new(&f.file)
            .parent()
            .unwrap_or(Path::new("."))
            .to_path_buf();
        let te = std::time::Instant::now();
        // native `juv_main`: whole module compiled → all the
        // top-level s'exécute en C, zéro interprétation.
        let r = if juv_cgen::native_sig("__main").is_some() {
            juv_cgen::native_call("__main", &[]);
            match juv_cgen::last_err() {
                0 => Ok(()),
                e => {
                    let m = match e {
                        3 => juv_rt::terr!("'requires' contract violated", "contrat 'requires' violé"),
                        4 => juv_rt::terr!("'ensures' contract violated", "contrat 'ensures' violé"),
                        5 => juv_rt::terr!("i64 overflow (neg)", "débordement i64 (neg)"),
                        6 => juv_rt::terr!("tensors of different shapes", "tenseurs de formes différentes"),
                        7 => juv_rt::terr!("out of memory", "mémoire insuffisante"),
                        9 => juv_rt::terr!("recursion too deep (max 5000)", "récursion trop profonde (max 5000)"),
                        _ => juv_rt::terr!("native error", "erreur native"),
                    };
                    eprintln!("{}: {m} {}", crate::lang::t("error", "erreur"), crate::lang::t("(native code)", "(code natif)"));
                    Err(1)
                }
            }
        } else {
            run_module_at(&mut g, root, &base).map_err(|e| {
                crate::diag::report_eval(&e, &g.files, &f.file);
                1
            })
        };
        crate::metrics::ph("eval", te.elapsed());
        r
    }) {
        Ok(()) => 0,
        Err(code) => code,
    };
    // I-6 cont.: proofs/errors counted during the run (PON
    // activé ci-dessus car un `.gspdb` existe) se mergent dedans —
    // never created by `run`: crystallization stays opt-in via
    // `juv trace`, but each run then strengthens it.
    if gp.exists() {
        merge_pf_run(&gp);
    }
    if f.show_time {
        if crate::lang::en() { eprintln!("[juv: {} in {:?}]", f.file, t.elapsed()) } else { eprintln!("[juv: {} en {:?}]", f.file, t.elapsed()) };
    }
    code
}

