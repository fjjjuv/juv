//! `juv run` flags — `--seq`/`--par=N`/`--time`/`--opt`/`--crystal`.

use super::*;

/// `juv run` flags: `--seq`, `--par[=N]`, `--time`, `--opt`,
/// `--crystal`, `--no-crystal`.
pub(super) struct RunFlags {
    pub(super) file: String,
    pub(super) par: Option<usize>,
    pub(super) show_time: bool,
    pub(super) opt: bool,
    pub(super) vm: bool,
    pub(super) crystal: bool,
    pub(super) no_crystal: bool,
    pub(super) script_args: Vec<String>,
}

pub(super) fn file_and_par(args: &[String]) -> Result<RunFlags, i32> {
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
            "--help" | "-h" => {
                eprintln!("{}", crate::lang::t(
                    "usage: juv run [--seq|--par=N|--time|--opt|--vm|--no-vm|--crystal|--no-crystal] <file.juv> [-- args…]",
                    "usage : juv run [--seq|--par=N|--time|--opt|--vm|--no-vm|--crystal|--no-crystal] <fichier.juv> [-- args…]"));
                return Err(0);
            }
            s if s.starts_with('-') => {
                eprintln!("{}", juv_rt::terr!(
                    "unknown option `{s}` — `juv run --help`",
                    "option inconnue `{s}` — `juv run --help`"));
                return Err(2);
            }
            _ => {
                if have_file {
                    eprintln!("{}", juv_rt::terr!(
                        "extra argument `{a}` — script args go after `--`: juv run file.juv -- arg1 …",
                        "argument `{a}` en trop — les args du script vont après `--` : juv run fichier.juv -- arg1 …"));
                    return Err(2);
                }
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

/// Merges `snapshot_pf` into the `.gspdb` `gp` (re-read, accumulated,
/// rewritten in its original format — JUVG1 text or JUVG2 binary).
pub(super) fn merge_pf_run(gp: &Path) {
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
pub(super) fn load_costs(file: &str, g: &mut Graph) {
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

