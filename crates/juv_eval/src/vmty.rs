//! Types de la VM : jeu d'instructions `Instr` et fn compilée
//! `Compiled` (déclarations — la boucle vit dans `vm.rs`).

use crate::env::Env;
use crate::value::Value;
use juv_syntax::BinOp;
use std::sync::atomic::AtomicU64;

#[derive(Debug)]
pub enum Instr {
    Push(Value), Load(u16), Store(u16), LoadG(u16), Bin(BinOp),
    SBinK(u16, i64, BinOp), SBin2(u16, u16, BinOp), // peephole vmc
    CmpJ(u16, u16, BinOp, u32), CmpJK(u16, i64, BinOp, u32),
    SBin2St(u16, u16, BinOp, u16), SBinKSt(u16, i64, BinOp, u16),
    TCall(u8), // `return f(args)` → réutilise CETTE frame
    Neg, Not, ToBool, Dup,
    Jmp(u32), JmpIfF(u32),
    Call(u8), MCall(u16, u8), Idx, IdxSet, List(u16), Dict(u16),
    SetLit(u16), ToItems(u8), AttrGet(u16), AttrSet(u16),
    AssertChk(bool), RaiseOp, YieldOp, Prop, FStrN(u16),
    // Module top : vars = globales (env) ; Interp = stmt → interp.
    StoreG(u16), NextG(u16, u32), Interp(u32), Walrus(u16),
    Ret, Pop, Iter, IterP, IterRange(u8), Next(u16, u32), PopIter, Nop,
}

/// Registre typé d'un slot local : `t` 0 = valeur canonique dans
/// `v[base+s]`, 1 = `i64` brut dans `i`, 2 = `f64` brut dans `f`.
/// Les chemins numériques lisent/écrivent le brut — `Value`
/// n'est matérialisé qu'aux frontières (Load, appels, conteneurs).
#[derive(Clone, Copy)]
pub struct TSlot {
    pub i: i64,
    pub f: f64,
    pub t: u8,
}
impl TSlot {
    pub const Z: TSlot = TSlot { i: 0, f: 0.0, t: 0 };
}

pub struct Compiled {
    pub ops: Vec<Instr>,
    pub nslots: u16,
    pub names: Vec<String>,
    /// Env de définition (`home_of` résolu à la compile) — env des
    /// globales pour les frames chaînées quand rien n'est capturé.
    pub home: Env,
    /// Inline cache `LoadG` (par index de `names`) : `ic_val` =
    /// `kind<<32|idx` (1=Func, 2=Closure) ; `ic_gen` = génération
    /// `VGEN` au remplissage — invalide dès qu'une variable est
    /// réécrite, et non armé hors `home` (caps différents).
    pub ic_gen: Vec<AtomicU64>,
    pub ic_val: Vec<AtomicU64>,
}
