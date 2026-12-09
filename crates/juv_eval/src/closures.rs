//! Types des closures — `Value::Closure(i)` n'est qu'un index dans
//! `Rt` (registre par-run : pas d'état global → pas de pollution
//! entre sessions/tests parallèles).
//!
//! Deux corps possibles :
//! - `Lambda(node)` : `lambda p: e` — une expression.
//! - `BoundFn(fn_index)` : un `def` exécuté — capture l'env de
//!   définition pour que `def w` imbriqué voie les params du parent
//!   (chaque exécution produit une fermeture distincte).

use crate::env::Env;
use juv_gsp::NodeId;

/// Corps d'une valeur `Closure` — lambda ou fonction liée.
#[derive(Clone, Copy)]
pub enum ClosureBody {
    /// `lambda params: expr` — corps = une expression
    Lambda(NodeId),
    /// `def` exécuté → capture d'env ; la définition vit dans
    /// `ctx.fns[fn_index]` (params/defaults/corps partagés).
    BoundFn(u32),
    /// Enveloppe `memoize(f)` (DX.2) — l'env capturé porte
    /// `__memo_f` (fn interne) et `__memo_c` (dict cache) ; les
    /// args passent bruts, sans liaison de params.
    Memo,
}

/// Définition d'une closure : params + corps + env capturé (les noms
/// libres se résolvent dans cet env, pas le site d'appel — portée
/// lexicale).
pub struct ClosureDef {
    pub params: Vec<String>,
    pub body: ClosureBody,
    pub env: Env,
}
