//! Pré-passe de résolution des imports (chargement + lowering).
//!
//! Chaque `import "f.juv"` lit le fichier, le parse et l'abaisse dans
//! le MÊME graphe — le hash-consing déduplique *entre fichiers*.

use crate::error::EvalError;
use juv_gsp::{Graph, NodeId, NodeKind};
use std::collections::HashMap;
use std::path::Path;

/// Nom lié : `import "a/b/lib.juv"` → `lib` ; `as nom` → nom.
pub fn bind_name(path: &str, alias: &Option<String>) -> String {
    if let Some(a) = alias {
        return a.clone();
    }
    Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

/// Pré-passe AST (Session) : scanne les `Import` top-level.
pub fn resolve_imports(
    g: &mut Graph,
    m: &juv_syntax::Module,
    base: &Path,
    roots: &mut HashMap<String, NodeId>,
) -> Result<(), EvalError> {
    for s in &m.stmts {
        let path = match &s.kind {
            juv_syntax::StmtKind::Import { path, .. }
            | juv_syntax::StmtKind::FromImport { path, .. } => path,
            _ => continue,
        };
        resolve_file(g, base, path, roots, s.span.line)?;
    }
    Ok(())
}

/// Pré-passe nœud (`run_module_at`) : résout UN chemin abaissé.
pub fn resolve_path(
    g: &mut Graph,
    base: &Path,
    path: &str,
    roots: &mut HashMap<String, NodeId>,
    line: u32,
) -> Result<(), EvalError> {
    resolve_file(g, base, path, roots, line)?;
    Ok(())
}

/// Charge + abaisse un fichier et ses propres imports (récursif,
/// cycle-safe par chemin canonique).
fn resolve_file(
    g: &mut Graph,
    base: &Path,
    rel: &str,
    roots: &mut HashMap<String, NodeId>,
    line: u32,
) -> Result<NodeId, EvalError> {
    let full = base.join(rel);
    let canon = full.canonicalize().unwrap_or(full);
    let key = canon.to_string_lossy().into_owned();
    if let Some(&root) = roots.get(&key) {
        return Ok(root); // déjà importé (cycle ou doublon)
    }
    let src = std::fs::read_to_string(&canon).map_err(|e| {
        EvalError::new(format!("import '{rel}' illisible : {e}"), line)
    })?;
    let module = juv_syntax::parse_source(&src)
        .map_err(|e| EvalError::new(format!("import '{rel}' : {e}"), line))?;
    // Marquer AVANT la récursion → casse les cycles (a ↔ b)
    let placeholder = g.intern(NodeKind::Module(vec![]), line);
    roots.insert(key.clone(), placeholder);
    let lib_base = canon.parent().unwrap_or(base);
    resolve_imports(g, &module, lib_base, roots)?;
    let root = juv_gsp::lower_module(g, &module);
    roots.insert(key, root);
    // Clé littérale (telle qu'écrite) → lookup exact à l'éval
    roots.insert(rel.to_string(), root);
    Ok(root)
}
