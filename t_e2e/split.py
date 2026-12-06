import io
p = 'crates/juv_eval/src/vmh.rs'
s = open(p, encoding='utf8').read()
i = s.find('    /// `for vars in iter')
impl = s[i:]
impl = impl[: impl.rindex('}')]  # retire le `}` fermant l'impl
s = s[:i] + '}\n'
open(p, 'w', encoding='utf8', newline='\n').write(s)
h = ('//! Compile `for vars in iter: body [else: else_]` — machine\n'
     "//! d'itération scindée de `vmh.rs` (règle des 150 lignes).\n"
     '\n'
     'use crate::env::Env;\n'
     'use crate::value::Value;\n'
     'use crate::vm::Instr;\n'
     'use juv_gsp::{Graph, NodeId, NodeKind};\n'
     '\n'
     'impl crate::vmc::C {\n'
     + impl
     + '}\n')
open('crates/juv_eval/src/vmfor.rs', 'w', encoding='utf8', newline='\n').write(h)
print('vmh:', len(s.splitlines()), 'vmfor:', len(h.splitlines()))
