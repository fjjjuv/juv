//! `juv trace [--text] [--vm] file.juv` — run recording signatures
//! into `.gspdb` (JUVG2 binary, or JUVG1 text with --text).

use super::*;

/// `juv trace [--text] [--vm] file.juv` — exécute en enregistrant
/// signatures, `.gspdb` JUVG2 binary (`--text` = JUVG1 debug,
/// `--vm` = subset fns run in the VM — traces
/// are recorded by `call_func` the same way).
pub fn trace(path: Option<&String>, text: bool, vm: bool) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    juv_eval::set_tracing(true);
    juv_eval::set_vm(vm);
    match load(path) {
        Ok((mut g, root)) => {
            let base = Path::new(path.as_str())
                .parent()
                .unwrap_or(Path::new("."))
                .to_path_buf();
            // I-2: background equivalence exploration —
            // during eval, a worker (fold+grow+saturate+rebuild)
            // seeks the canonical form on a snapshot; at the end
            // the written `.gspdb` embeds that form + costs
            // translated by the composed map (metadata kept).
            let gsnap = g.clone();
            let xw = std::thread::spawn(move || juv_gsp::explore(&gsnap));
            if let Err(e) = run_module_at(&mut g, root, &base) {
                crate::diag::report_eval(&e, &g.files, path.as_str());
                return 1;
            }
            eprintln!("\n--- traces ---\n{}", juv_eval::dump_traces());
            // M4: traces travel INSIDE the persisted graph
            // (`f.gspdb`) — the GSP is the memory of observations.
            let gp = Path::new(path.as_str()).with_extension("gspdb");
            g.traces = juv_eval::snapshot_traces();
            // I-6/M6: proofs + causal errors — accumulated with
            // the existing `.gspdb`'s (they survive runs).
            if gp.exists() {
                if let Ok(buf) = std::fs::read(&gp) {
                    let old = if buf.starts_with(b"JUVG2") {
                        juv_gsp::persist::load_bin(&mut &buf[..]).ok()
                    } else {
                        juv_gsp::persist::load(&mut std::io::BufReader::new(&buf[..])).ok()
                    };
                    if let Some(o) = old {
                        for (k, n) in o.proofs {
                            *g.proofs.entry(k).or_insert(0) += n;
                        }
                        for (k, n) in o.errs {
                            *g.errs.entry(k).or_insert(0) += n;
                        }
                        for (t, n) in o.costs {
                            *g.costs.entry(t).or_insert(0) += n;
                        }
                        for (imp, (ns, n)) in o.capcosts {
                            let e = g.capcosts.entry(imp).or_insert((0, 0));
                            e.0 += ns;
                            e.1 += n;
                        }
                        // Windows: history first — the run
                        // appends after (event order).
                        g.merge_pwin(&o.pwins);
                    }
                }
            }
            let (pf, ef) = juv_eval::snapshot_pf();
            for (k, n) in pf {
                *g.proofs.entry(k).or_insert(0) += n;
            }
            for (k, n) in ef {
                *g.errs.entry(k).or_insert(0) += n;
            }
            // I-2: proof windows — the run builds on the
            // already-kept events (order preserved).
            g.merge_pwin(&juv_eval::snapshot_pwin());
            // I-2: learned cost — evals per kind, accumulated
            // with the existing `.gspdb` (loaded just above).
            for (t, n) in juv_eval::snapshot_costs() {
                *g.costs.entry(t).or_insert(0) += n;
            }
            // I-4: PPS costs measured this run.
            for (imp, (ns, n)) in juv_eval::capcost_snapshot() {
                let e = g.capcosts.entry(imp).or_insert((0, 0));
                e.0 += ns;
                e.1 += n;
            }
            // I-2: equivalence worker done → the graph
            // persisté = forme canonique, métadonnées transplantées,
            // `costs` traduites (id source → id canonique).
            let (mut pg, xmap, ncls) = xw.join().unwrap_or_else(|_| {
                let n = g.len() as u32;
                (g.clone(), (0..n).collect(), 0)
            });
            juv_gsp::merge_explored(&mut g, &mut pg, &xmap);
            eprintln!("{}", crate::lang::t(&format!("[explore : {ncls} classes, {} nœuds]", pg.len()), &format!("[explore: {ncls} classes, {} nodes]", pg.len())));
            match std::fs::File::create(&gp)
                .map(std::io::BufWriter::new)
                .map_err(|e| e.to_string())
                .and_then(|mut w| {
                    if text {
                        juv_gsp::persist::save(&pg, &mut w).map_err(|e| e.to_string())
                    } else {
                        juv_gsp::persist::save_bin(&pg, &mut w)
                            .map_err(|e| e.to_string())
                    }
                }) {
                Ok(()) => eprintln!("{}", crate::lang::t(&format!("[graphe+traces → {}]", gp.display()), &format!("[graph+traces → {}]", gp.display()))),
                Err(e) => eprintln!("{}: {e}", crate::lang::t("gspdb not saved", "gspdb non sauvé")),
            }
            // `.juvtraces` conservé (format texte, lisible/éditable)
            let tp = Path::new(path.as_str()).with_extension("juvtraces");
            if let Err(e) = juv_eval::save_traces(&tp) {
                eprintln!("{}: {e}", crate::lang::t("traces not saved", "traces non sauvées"));
            }
            // Pre-warm: `.juvtraces`/`.gspdb` were just
            // saved — reloading the crystal map + proofs and
            // compiling now (once) makes the next
            // `juv run` hot: no gcc on the first run.
            if let Err(e) = juv_eval::load_crystal(&tp) {
                eprintln!("{}: {e}", crate::lang::t("crystal", "cristal"));
            }
            juv_eval::set_cs_proofs(g.proofs.clone());
            let libp = juv_cgen::lib_path_for(Path::new(path.as_str()));
            let n = juv_eval::crystal_codegen(&g, root, &libp);
            if n > 0 {
                eprintln!("{}", crate::lang::t(&format!("[cristal → {n} fn pré-compilées]"), &format!("[crystal → {n} fns pre-compiled]")));
            }
            0
        }
        Err(code) => code,
    }
}

