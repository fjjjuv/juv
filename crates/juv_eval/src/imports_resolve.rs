//! Import resolution pre-pass (loading + lowering).
//!
//! Each `import "f.juv"` reads the file, parses and lowers it into
//! the SAME graph — hash-consing deduplicates *across files*.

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

/// AST pre-pass (Session): scans top-level `Import`s.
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

/// Node pre-pass (`run_module_at`): resolves ONE lowered path.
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
/// cycle-safe by canonical path).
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
        return Ok(root); // already imported (cycle or dup)
    }
    let src = std::fs::read_to_string(&canon).map_err(|e| {
        EvalError::new(juv_rt::terr!("import '{rel}' unreadable: {e}", "import '{rel}' illisible : {e}"), line)
    })?;
    let module = juv_syntax::parse_source(&src)
        .map_err(|e| EvalError::new(juv_rt::terr!("import '{rel}': {e}", "import '{rel}' : {e}"), line))?;
    // Mark BEFORE recursion → breaks cycles (a ↔ b)
    let placeholder = g.intern(NodeKind::Module(vec![]), line);
    roots.insert(key.clone(), placeholder);
    let lib_base = canon.parent().unwrap_or(base);
    resolve_imports(g, &module, lib_base, roots)?;
    // Register the file BEFORE lowering: every node then carries
    // `Loc{file,line,col}` → errors name the right source file.
    let fidx = g.file_idx(&key);
    let root = juv_gsp::lower_module_at(g, &module, fidx);
    roots.insert(key, root);
    // Literal key (as written) → exact lookup at eval
    roots.insert(rel.to_string(), root);
    Ok(root)
}
