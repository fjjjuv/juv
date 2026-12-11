//! `JUV_GPU` — forçage manuel du backend GPU : `off` coupe tout
//! (calcul CPU correct), whitelist nommée filtre la chaîne
//! (flags debug forcés à false), valeur inconnue → warning + auto.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn run(tag: &str, env: Option<(&str, &str)>, debug: bool) -> (String, String) {
    let d = std::env::temp_dir()
        .join(format!("juv_gpick_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        d.join("g.juv"),
        "print(gpu_probe())\n\
         print(gpu_device())\n\
         print(n_add32([1.0, 2.0], [3.0, 4.0]))\n",
    )
    .unwrap();
    let mut c = Command::new(juv());
    c.args(["run", "g.juv"]).current_dir(&d);
    if debug {
        c.env("JUV_GPUDEBUG", "1");
    }
    if let Some((k, v)) = env {
        c.env(k, v);
    }
    let o = c.output().unwrap();
    std::fs::remove_dir_all(&d).ok();
    assert!(
        o.status.success(),
        "juv run exit {:?} stderr: {}",
        o.status.code(),
        String::from_utf8_lossy(&o.stderr)
    );
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// `off` coupe tout GPU : probe false, device none — et le
/// calcul retombe sur le CPU (résultat toujours correct).
#[test]
fn off_disables_gpu() {
    let (out, err) = run("off", Some(("JUV_GPU", "off")), true);
    assert!(out.starts_with("false\nnone"), "stdout: {out}");
    assert!(out.contains("[4.0, 6.0]"), "stdout: {out}");
    assert!(err.contains("opencl=false"), "stderr: {err}");
}

/// Whitelist `vulkan` : les flags debug des autres backends sont
/// forcés à false — déterministe quel que soit le hardware.
#[test]
fn whitelist_filters_chain() {
    let (_, err) = run("wl", Some(("JUV_GPU", "vulkan")), true);
    assert!(err.contains("cuda=false"), "stderr: {err}");
    assert!(err.contains("metal=false"), "stderr: {err}");
    assert!(err.contains("opencl=false"), "stderr: {err}");
}

/// Whitelist complète = auto ; valeur inconnue → warning stderr
/// + comportement auto inchangé.
#[test]
fn whitelist_all_is_auto() {
    let (auto, _) = run("auto", None, false);
    let (all, _) = run("all", Some(("JUV_GPU", "vulkan,cuda,metal,opencl")), false);
    assert_eq!(
        auto.lines().next().unwrap_or(""),
        all.lines().next().unwrap_or(""),
        "whitelist-all probe: {auto} vs {all}"
    );
    let (bogus, err) = run("bogus", Some(("JUV_GPU", "bogus")), false);
    assert!(err.contains("unknown backend"), "stderr: {err}");
    assert_eq!(
        auto.lines().next().unwrap_or(""),
        bogus.lines().next().unwrap_or(""),
        "bogus probe: {auto} vs {bogus}"
    );
}
