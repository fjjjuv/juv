//! Commandes du CLI : run / graph / lex.
//! (test and repl are in `testcmd.rs` and `repl.rs`.)

use juv_eval::{run_module_at, set_par_budget};
use juv_gsp::{lower_module_at, Graph, NodeId};
use juv_syntax::{lex as lex_src, parse};
use std::path::Path;

/// Loads a file, parses and lowers it into the GSP.
/// Returns (graph, root) or an error code.
pub(crate) fn load(path: &str) -> Result<(Graph, NodeId), i32> {
    let src = std::fs::read_to_string(Path::new(path)).map_err(|e| {
        eprintln!("{} '{path}': {e}", crate::lang::t("cannot read", "impossible de lire"));
        2
    })?;
    let module = match juv_syntax::parse_source(&src) {
        Ok(m) => m,
        Err(e) => {
            crate::diag::report(path, e.span.line, e.span.col, &e.msg, None);
            return Err(1);
        }
    };
    let mut g = Graph::new();
    // Register the file first: node spans point back to `path`.
    let fi = g.file_idx(path);
    let root = lower_module_at(&mut g, &module, fi);
    Ok((g, root))
}

/// `juv run` flags: `--seq`, `--par[=N]`, `--time`, `--opt`,
/// `--crystal`, `--no-crystal`.
struct RunFlags {
    file: String,
    par: Option<usize>,
    show_time: bool,
    opt: bool,
    vm: bool,
    crystal: bool,
    no_crystal: bool,
    script_args: Vec<String>,
}

fn file_and_par(args: &[String]) -> Result<RunFlags, i32> {
    let mut f = RunFlags {
        file: String::new(),
        par: None,
        show_time: false,
        opt: false,
        vm: true, // E2: the VM is the default engine (`--no-vm`)

        crystal: false,
        no_crystal: false,
        script_args: Vec::new(),
    };
    let mut have_file = false;
    let mut it = args.iter().peekable();
    while let Some(a) = it.next() {
        if a == "--" {
            // `juv run f.juv -- a b` — args exposés via sys_args()
            f.script_args = it.cloned().collect();
            break;
        }
        match a.as_str() {
            "--seq" => f.par = Some(0),
            "--par" => f.par = Some(usize::MAX - 1), // auto → 2×cores
            "--time" => f.show_time = true,
            "--opt" => f.opt = true,
            "--vm" => f.vm = true,
            "--no-vm" => f.vm = false,
            "--crystal" => f.crystal = true,
            "--no-crystal" => f.no_crystal = true,
            s if s.starts_with("--par=") => {
                let n = s[6..].parse::<usize>().unwrap_or(0);
                f.par = Some(if n == usize::MAX { usize::MAX - 1 } else { n });
            }
            _ => {
                f.file = a.clone();
                have_file = true;
            }
        }
    }
    if !have_file {
        eprintln!("{}", crate::lang::t(".juv file missing", "fichier .juv manquant"));
        return Err(2);
    }
    Ok(f)
}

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
    // I-6: proof counting only matters persisted — enabled
    // only if a `.gspdb` already exists (`PON` atomic, ~0 else).
    juv_eval::set_proofs(gp.exists());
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
                Err(e) => eprintln!("gspdb: {e}"),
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

/// Merges `snapshot_pf` into the `.gspdb` `gp` (re-read, accumulated,
/// rewritten in its original format — JUVG1 text or JUVG2 binary).
fn merge_pf_run(gp: &Path) {
    let Ok(buf) = std::fs::read(gp) else { return };
    let g2 = buf.starts_with(b"JUVG2");
    let og = if g2 {
        juv_gsp::persist::load_bin(&mut &buf[..]).ok()
    } else {
        juv_gsp::persist::load(&mut std::io::BufReader::new(&buf[..])).ok()
    };
    let Some(mut og) = og else { return };
    let (pf, ef) = juv_eval::snapshot_pf();
    let cc = juv_eval::capcost_snapshot();
    let pw = juv_eval::snapshot_pwin();
    if pf.is_empty() && ef.is_empty() && cc.is_empty() && pw.is_empty() {
        return;
    }
    for (k, n) in pf {
        *og.proofs.entry(k).or_insert(0) += n;
    }
    for (k, n) in ef {
        *og.errs.entry(k).or_insert(0) += n;
    }
    // Windows: the run's events come AFTER the kept ones.
    og.merge_pwin(&pw);
    for (imp, (ns, n)) in cc {
        let e = og.capcosts.entry(imp).or_insert((0, 0));
        e.0 += ns;
        e.1 += n;
    }
    if let Ok(mut w) = std::fs::File::create(gp).map(std::io::BufWriter::new) {
        let _ = if g2 {
            juv_gsp::persist::save_bin(&og, &mut w)
        } else {
            juv_gsp::persist::save(&og, &mut w)
        };
    }
}

/// Loads the companion `.gspdb`'s `costs` into `g` (I-2:
/// e-class extraction uses the learned cost when present).
fn load_costs(file: &str, g: &mut Graph) {
    let gp = Path::new(file).with_extension("gspdb");
    let Ok(buf) = std::fs::read(&gp) else {
        return;
    };
    let og = if buf.starts_with(b"JUVG2") {
        juv_gsp::persist::load_bin(&mut &buf[..]).ok()
    } else {
        juv_gsp::persist::load(&mut std::io::BufReader::new(&buf[..])).ok()
    };
    if let Some(o) = og {
        g.costs = o.costs;
        g.proofs = o.proofs;
        g.errs = o.errs;
        g.pwins = o.pwins;
    }
}

/// `juv graph file.juv` — dump du GSP.
pub fn graph(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    match load(path) {
        Ok((g, _)) => {
            println!("{}", juv_rt::terr!("{} nodes\n{}", "{} nœuds\n{}", g.len(), g.dump()));
            0
        }
        Err(code) => code,
    }
}

/// `juv poly file.juv` — IR polyédrique (M8) : nids de boucles
/// `range` affines, refs `A[i]`, vecteurs de distance (T4).
pub fn poly(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    match load(path) {
        Ok((g, root)) => {
            let (nests, deps) = juv_gsp::poly_analyze(&g, root);
            print!("{}", juv_gsp::poly_report(&nests, &deps));
            0
        }
        Err(code) => code,
    }
}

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

/// `juv opt file.juv` — dump of the optimized graph (constant
/// folding, dead code) — visualizes the M3 rewrite.
pub fn opt(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    match load(path) {
        Ok((mut g, _)) => {
            load_costs(path, &mut g); // I-2: learned cost if .gspdb
            let o = juv_gsp::optimize(&g);
            println!("{}", juv_rt::terr!("{} → {} nodes\n{}", "{} → {} nœuds\n{}", g.len(), o.len(), o.dump()));
            0
        }
        Err(code) => code,
    }
}

/// `juv lex file.juv` — debug lexer.
pub fn lex(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    let Ok(src) = std::fs::read_to_string(path) else {
        eprintln!("{}", juv_rt::terr!("cannot read '{path}'", "impossible de lire '{path}'"));
        return 2;
    };
    match lex_src(&src).and_then(|t| parse(&t).map(|_| t)) {
        Ok(toks) => {
            for t in &toks {
                println!("{}:{} {:?}", t.span.line, t.span.col, t.kind);
            }
            0
        }
        Err(e) => {
            crate::diag::report(path, e.span.line, e.span.col, &e.msg, None);
            1
        }
    }
}
