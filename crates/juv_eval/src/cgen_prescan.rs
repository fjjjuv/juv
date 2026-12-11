//! Pre-registers the `foreign "lib": struct Name(f: ty)`
//! layouts of the graph before codegen: crystal runs BEFORE
//! stmt execution — without this scan, `parse_sig("struct:Nom")`
//! and the emit (`p["f"]` → slot) wouldn't know the fields. The stmt
//! re-declares the layout at execution (idempotent).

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
            // Field of unknown type → layout ignored: the decl
            // will fail at execution with its precise message.
            if fs.len() == fields.len() {
                juv_cgen::register_struct(name, fs);
            }
        }
    }
}
