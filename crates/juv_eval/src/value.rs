//! Alias de valeur + table des fonctions.
//!
//! La valeur elle-même vit dans `juv_rt::RtValue` (frontière propre :
//! le runtime reste indépendant de l'évaluateur, prêt pour TMAD).

use juv_gsp::NodeId;
use std::sync::Arc;

/// Alias pratique : la valeur runtime.
pub type Value = juv_rt::RtValue;

/// Clé de cache `memoize` — string → `RtKey` (DX.2).
pub fn memo_key(s: &str) -> juv_rt::RtKey {
    juv_rt::RtKey::Str(s.to_string())
}

/// Définition de fonction extraite du GSP (passe de collecte).
#[derive(Debug)]
pub struct FnDef {
    /// Nœud FnDef source — identité stable (le NOM n'est pas unique :
    /// méthodes de classes ou fns de modules peuvent se répéter).
    pub node: NodeId,
    pub name: String,
    pub params: Vec<String>,
    /// Valeurs par défaut : 1:1 avec params (None = param requis).
    pub defaults: Arc<[Option<NodeId>]>,
    /// `def f(*rest)` — collecte les args positionnels excédentaires.
    pub star: Option<String>,
    /// `def f(**kw)` — collecte les kwargs inconnus dans un dict.
    pub kw: Option<String>,
    pub body: Arc<[NodeId]>,
    /// Contient un `yield` → générateur eager (retourne la liste).
    pub gen: bool,
    /// Décorateur `@static` : cristallisation explicite — la fn est
    /// candidate au codegen C même sous le seuil de chaleur `HOT`
    /// (le dev déclare le chemin chaud ; sig monomorphe toujours
    /// requise).
    pub static_: bool,
}
