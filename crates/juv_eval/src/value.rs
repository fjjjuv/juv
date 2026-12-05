//! Alias de valeur + table des fonctions.
//!
//! La valeur elle-même vit dans `juv_rt::RtValue` (frontière propre :
//! le runtime reste indépendant de l'évaluateur, prêt pour TMAD).

use juv_gsp::NodeId;
use std::sync::Arc;

/// Alias pratique : la valeur runtime.
pub type Value = juv_rt::RtValue;

/// Définition de fonction extraite du GSP (passe de collecte).
#[derive(Debug)]
pub struct FnDef {
    pub name: String,
    pub params: Vec<String>,
    /// Valeurs par défaut : 1:1 avec params (None = param requis).
    pub defaults: Arc<[Option<NodeId>]>,
    pub body: Arc<[NodeId]>,
}
