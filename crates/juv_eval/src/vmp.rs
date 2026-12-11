//! VM peephole (`vmc.rs`) — `fuse` + patterns: `Load/Push/Bin`
//! → `SBinK`, `Load/Load/Bin` → `SBin2`, `SBin*+JmpIfF` → `CmpJ*`,
//! `SBin*+Store` → `SBin*St`. Fusion goes to the LAST position
//! du motif (`Nop` comble).
//!
//! Golden rule: no jump target may land mid-window —
//! jumping into a pattern would run the fused instr
//! au lieu du suffixe original (corruption silencieuse).

use crate::value::Value;
use crate::vm::Instr;
use crate::vmc::C;

/// Fuses `w`-instr patterns. `tgts` = jump targets: a window is
/// refused if a target lands in `k+1..k+w` (start `k` stays
/// allowed — sliding via `Nop` = running the whole pattern).
fn fuse(
    ops: &mut [Instr],
    w: usize,
    tgts: &std::collections::HashSet<usize>,
    f: impl Fn(&[Instr]) -> Option<Instr>,
) {
    let mut k = 0usize;
    while k + w <= ops.len() {
        let hit = (k + 1..k + w).any(|p| tgts.contains(&p));
        match if hit { None } else { f(&ops[k..k + w]) } {
            Some(i) => {
                for j in k..k + w - 1 {
                    ops[j] = Instr::Nop;
                }
                ops[k + w - 1] = i;
                k += w;
            }
            None => k += 1,
        }
    }
}

impl C {
    /// Peephole, 2 passes de `fuse`.
    pub(crate) fn peephole(ops: &mut [Instr]) {
        // Targets of all jumps (Jmp*/Next*): forbidden mid-window —
        // a targeted instr can't be absorbed.
        let mut tgts = std::collections::HashSet::new();
        for op in ops.iter() {
            match op {
                Instr::Jmp(t) | Instr::JmpIfF(t)
                | Instr::Next(_, t) | Instr::NextG(_, t) => {
                    tgts.insert(*t as usize);
                }
                _ => {}
            }
        }
        // `Load/Push/Bin` → SBinK ; `Load/Load/Bin` → SBin2.
        fuse(ops, 3, &tgts, |w| match w {
            [Instr::Load(s), Instr::Push(Value::Int(v)), Instr::Bin(op)] => Some(Instr::SBinK(*s, *v, *op)),
            [Instr::Load(a), Instr::Load(b), Instr::Bin(op)] => Some(Instr::SBin2(*a, *b, *op)),
            _ => None,
        });
        // `SBin*+JmpIfF` → CmpJ* (cond de boucle en 1 dispatch) ;
        // `SBin*+Store` → SBin*St (`s += i`, `i += 1`).
        use Instr as I;
        fuse(ops, 2, &tgts, |w| match w {
            [I::SBin2(a, b, o), I::JmpIfF(t)] => Some(I::CmpJ(*a, *b, *o, *t)),
            [I::SBinK(a, v, o), I::JmpIfF(t)] => Some(I::CmpJK(*a, *v, *o, *t)),
            [I::SBin2(a, b, o), I::Store(d)] => Some(I::SBin2St(*a, *b, *o, *d)),
            [I::SBinK(a, v, o), I::Store(d)] => Some(I::SBinKSt(*a, *v, *o, *d)),
            _ => None,
        });
    }
}
