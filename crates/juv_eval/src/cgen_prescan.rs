//! Pré-enregistre les layouts `foreign "lib": struct Name(f: ty)`
//! du graphe avant le codegen : le cristal tourne AVANT l'exécution
//! des stmts — sans ce scan, `parse_sig("struct:Nom")` et l'emit
//! (`p["f"]` → slot) ne connaîtraient pas les champs. Le stmt
//! re-déclare le layout à l'exécution (idempotent).

use juv_gsp::{Graph, NodeKind};

pub(crate) fn prescan_structs(g: &Graph) {
    for i in 0..g.len() {
        if let NodeKind::ForeignStruct { name, fields, .. } =
            g.kind(i as juv_gsp::NodeId)
        {
            let fs: Vec<(String, juv_cgen::Ty)> = fields
                .iter()
                .filter_map(|(f, t)| {
                    Some((
                        f.clone(),
                        match t.as_str() {
                            "int" => juv_cgen::Ty::Int,
                            "float" => juv_cgen::Ty::Float,
                            "bool" => juv_cgen::Ty::Bool,
                            "str" => juv_cgen::Ty::CStr,
                            _ => return None,
                        },
                    ))
                })
                .collect();
            // Champ de type inconnu → layout ignoré : la décl
            // plantera à l'exécution avec son message précis.
            if fs.len() == fields.len() {
                juv_cgen::register_struct(name, fs);
            }
        }
    }
}
