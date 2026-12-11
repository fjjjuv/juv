//! Commandes du CLI : run / graph / lex.
//! (test et repl sont dans `testcmd.rs` et `repl.rs`.)

use juv_eval::{run_module_at, set_par_budget};
use juv_gsp::{lower_module, Graph, NodeId};
use juv_syntax::{lex as lex_src, parse};
use std::path::Path;

/// Charge un fichier, le parse et le descend dans le GSP.
/// Retourne (graphe, racine) ou code d'erreur.
pub(crate) fn load(path: &str) -> Result<(Graph, NodeId), i32> {
    let src = std::fs::read_to_string(Path::new(path)).map_err(|e| {
        eprintln!("{} '{path}': {e}", crate::lang::t("impossible de lire", "cannot read"));
        2
    })?;
    let module = match juv_syntax::parse_source(&src) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{path}:{e}");
            return Err(1);
        }
    };
    let mut g = Graph::new();
    let root = lower_module(&mut g, &module);
    Ok((g, root))
}

/// Flags de `juv run` : `--seq`, `--par[=N]`, `--time`, `--opt`,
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
        vm: true, // E2 : la VM est le moteur par défaut (`--no-vm`)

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
            "--par" => f.par = Some(usize::MAX - 1), // auto → 2×cœurs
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
        eprintln!("{}", crate::lang::t("fichier .juv manquant", ".juv file missing"));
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
    // E2 : la VM est le moteur par défaut pour les fns compilables
    // (cristal natif > VM > interpréteur — fallback à chaque étage).
    juv_eval::set_vm(f.vm);
    // C8 : cristallisation automatique — un `.gspdb` présent déclenche
    // le mode cristal sans flag (`--no-crystal` pour le désactiver).
    let gp = Path::new(&f.file).with_extension("gspdb");
    let tp = Path::new(&f.file).with_extension("juvtraces");
    let crystal = f.crystal || (!f.no_crystal && gp.exists());
    // I-6 : le comptage des preuves ne sert que persisté — activé
    // uniquement si un `.gspdb` existe déjà (atome `PON`, ~0 sinon).
    juv_eval::set_proofs(gp.exists());
    if crystal {
        // Garanties graduées : traces du GSP persisté (`.gspdb`) en
        // priorité — c'est le graphe qui transporte la mémoire (M4) ;
        // repli sur `.juvtraces` (format texte historique).
        let mut loaded = false;
        if gp.exists() {
            // Le magic en tête distingue JUVG2 (binaire) et JUVG1 (texte
            // hérité/debug — `juv trace --text` l'écrit encore).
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
                    // I-4 : coûts PPS mesurés — la sélection
                    // `capable` repart informée entre runs.
                    juv_eval::capcost_load(&g.capcosts);
                    loaded = true;
                }
                Err(e) => eprintln!("gspdb: {e}"),
            }
        }
        if !loaded && tp.exists() {
            if let Err(e) = juv_eval::load_crystal(&tp) {
                eprintln!("{}: {e}", crate::lang::t("cristal", "crystal"));
            }
        }
    }
    let t = std::time::Instant::now();
    let t0 = t;
    let lr = load(&f.file);
    crate::metrics::ph("load", t0.elapsed()); // bench par phase
    let code = match lr.and_then(|(mut g, mut root)| {
        if crystal {
            // E2 : fns monomorphes du cristal → C natif chargé ;
            // les autres restent interprétées (déopt C9).
            let libp = juv_cgen::lib_path_for(Path::new(&f.file));
            let tc = std::time::Instant::now();
            let n = juv_eval::crystal_codegen(&g, root, &libp);
            crate::metrics::ph("cgen", tc.elapsed());
            if n > 0 {
                if crate::lang::en() {
                    eprintln!("[crystal → {n} fns compiled to C]");
                } else {
                    eprintln!("[cristal → {n} fn compilées en C]");
                }
            }
            // I-7 : watcher de re-cristal à chaud — une fn croisant
            // HOT pendant ce run est compilée en tâche de fond.
            juv_eval::cgen_hot::arm(libp);
        }
        if f.opt {
            // Réécriture du GSP : pliage constant + code mort (M3-v0)
            // + extraction guidée par le coût appris si `.gspdb` (I-2)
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
        // `juv_main` natif : module entier compilé → tout le
        // top-level s'exécute en C, zéro interprétation.
        let r = if juv_cgen::native_sig("__main").is_some() {
            juv_cgen::native_call("__main", &[]);
            match juv_cgen::last_err() {
                0 => Ok(()),
                e => {
                    let m = match e {
                        3 => "contrat 'requires' violé",
                        4 => "contrat 'ensures' violé",
                        5 => "débordement i64 (neg)",
                        6 => "tenseurs de formes différentes",
                        9 => "récursion trop profonde (max 5000)",
                        _ => "erreur native",
                    };
                    eprintln!("{}: {m} {}", crate::lang::t("erreur", "error"), crate::lang::t("(code natif)", "(native code)"));
                    Err(1)
                }
            }
        } else {
            run_module_at(&mut g, root, &base).map_err(|e| {
                eprintln!("{}: {e}", crate::lang::t("erreur", "error"));
                1
            })
        };
        crate::metrics::ph("eval", te.elapsed());
        r
    }) {
        Ok(()) => 0,
        Err(code) => code,
    };
    // I-6 suite : les preuves/erreurs comptées pendant le run (PON
    // activé ci-dessus car un `.gspdb` existe) se mergent dedans —
    // jamais créé par `run` : la cristallisation reste opt-in via
    // `juv trace`, mais chaque run renforce ensuite.
    if gp.exists() {
        merge_pf_run(&gp);
    }
    if f.show_time {
        if crate::lang::en() { eprintln!("[juv: {} in {:?}]", f.file, t.elapsed()) } else { eprintln!("[juv: {} en {:?}]", f.file, t.elapsed()) };
    }
    code
}

/// Merge `snapshot_pf` dans le `.gspdb` `gp` (relu, accumulé, réécrit
/// dans son format d'origine — JUVG1 texte ou JUVG2 binaire).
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
    // Fenêtres : les événements du run viennent APRÈS ceux gardés.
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

/// Charge les `costs` du `.gspdb` compagnon dans `g` (I-2 :
/// l'extraction e-classes utilise le coût appris si présent).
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
        eprintln!("{}", crate::lang::t("fichier .juv manquant", ".juv file missing"));
        return 2;
    };
    match load(path) {
        Ok((g, _)) => {
            println!("{} nœuds\n{}", g.len(), g.dump());
            0
        }
        Err(code) => code,
    }
}

/// `juv poly file.juv` — IR polyédrique (M8) : nids de boucles
/// `range` affines, refs `A[i]`, vecteurs de distance (T4).
pub fn poly(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t("fichier .juv manquant", ".juv file missing"));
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
/// les signatures, `.gspdb` JUVG2 binaire (`--text` = JUVG1 debug,
/// `--vm` = les fn du sous-ensemble tournent dans la VM — les
/// traces sont enregistrées par `call_func` de la même façon).
pub fn trace(path: Option<&String>, text: bool, vm: bool) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t("fichier .juv manquant", ".juv file missing"));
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
            // I-2 : exploration d'équivalences en tâche de fond —
            // pendant l'eval, un worker (fold+grow+saturate+rebuild)
            // cherche la forme canonique sur un snapshot ; à la fin
            // le `.gspdb` écrit embarque cette forme + les coûts
            // traduits par la map composée (métadonnées conservées).
            let gsnap = g.clone();
            let xw = std::thread::spawn(move || juv_gsp::explore(&gsnap));
            if let Err(e) = run_module_at(&mut g, root, &base) {
                eprintln!("{}: {e}", crate::lang::t("erreur", "error"));
                return 1;
            }
            eprintln!("\n--- traces ---\n{}", juv_eval::dump_traces());
            // M4 : les traces voyagent DANS le graphe persisté
            // (`f.gspdb`) — le GSP est la mémoire des observations.
            let gp = Path::new(path.as_str()).with_extension("gspdb");
            g.traces = juv_eval::snapshot_traces();
            // I-6/M6 : preuves + erreurs causales — accumulées avec
            // celles du `.gspdb` existant (elles survivent aux runs).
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
                        // Fenêtres : l'historique d'abord — le run
                        // s'append après (ordre des événements).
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
            // I-2 : fenêtres de preuves — le run s'appuie sur les
            // événements déjà gardés (ordre préservé).
            g.merge_pwin(&juv_eval::snapshot_pwin());
            // I-2 : coût appris — évaluations par kind, cumulées
            // avec le `.gspdb` existant (chargé juste au-dessus).
            for (t, n) in juv_eval::snapshot_costs() {
                *g.costs.entry(t).or_insert(0) += n;
            }
            // I-4 : coûts PPS mesurés ce run.
            for (imp, (ns, n)) in juv_eval::capcost_snapshot() {
                let e = g.capcosts.entry(imp).or_insert((0, 0));
                e.0 += ns;
                e.1 += n;
            }
            // I-2 : le worker d'équivalences fini → le graphe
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
                Err(e) => eprintln!("{}: {e}", crate::lang::t("gspdb non sauvé", "gspdb not saved")),
            }
            // `.juvtraces` conservé (format texte, lisible/éditable)
            let tp = Path::new(path.as_str()).with_extension("juvtraces");
            if let Err(e) = juv_eval::save_traces(&tp) {
                eprintln!("{}: {e}", crate::lang::t("traces non sauvées", "traces not saved"));
            }
            // Pré-chauffe : `.juvtraces`/`.gspdb` viennent d'être
            // sauvés — recharger la carte cristal + les preuves et
            // compiler maintenant (une fois) rend le prochain
            // `juv run` chaud : plus de gcc au premier run.
            if let Err(e) = juv_eval::load_crystal(&tp) {
                eprintln!("{}: {e}", crate::lang::t("cristal", "crystal"));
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

/// `juv opt file.juv` — dump du graphe optimisé (pliage constant,
/// code mort) — visualise la réécriture M3.
pub fn opt(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t("fichier .juv manquant", ".juv file missing"));
        return 2;
    };
    match load(path) {
        Ok((mut g, _)) => {
            load_costs(path, &mut g); // I-2 : coût appris si .gspdb
            let o = juv_gsp::optimize(&g);
            println!("{} → {} nœuds\n{}", g.len(), o.len(), o.dump());
            0
        }
        Err(code) => code,
    }
}

/// `juv lex file.juv` — debug lexer.
pub fn lex(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t("fichier .juv manquant", ".juv file missing"));
        return 2;
    };
    let Ok(src) = std::fs::read_to_string(path) else {
        eprintln!("impossible de lire '{path}'");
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
            eprintln!("{path}:{e}");
            1
        }
    }
}
