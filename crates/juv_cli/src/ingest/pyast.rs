//! Script `python -c` de `juv ingest` : `ast.parse` → arbre de dicts
//! `{"t":…}`-tagged → `json.dumps`. The Rust mapping is in
//! `../ingest.rs` + `pyexpr.rs`. X1 v0 subset — the rest
//! falls to `{"t":"?","k":<class>}` → error on the Rust side.

pub const PYAST: &str = r#"import ast,json,sys
def cv(n):
    t=type(n).__name__
    if t=='Module':return{"t":"Module","body":[cv(x) for x in n.body]}
    if t in('FunctionDef','AsyncFunctionDef'):return{"t":"Fn","name":n.name,"args":[a.arg for a in n.args.args],"defs":[cv(d) for d in n.args.defaults],"star":n.args.vararg.arg if n.args.vararg else None,"kw":n.args.kwarg.arg if n.args.kwarg else None,"body":[cv(x) for x in n.body],"decs":[cv(d) for d in n.decorator_list]}
    if t=='Return':return{"t":"Return","v":cv(n.value) if n.value else None}
    if t=='Assign':return{"t":"Assign","tg":[cv(x) for x in n.targets],"v":cv(n.value)}
    if t=='AugAssign':return{"t":"Aug","tg":cv(n.target),"op":type(n.op).__name__,"v":cv(n.value)}
    if t=='AnnAssign':return{"t":"Assign","tg":[cv(n.target)],"v":cv(n.value) if n.value else{"t":"None"}}
    if t=='Expr':return{"t":"ExprStmt","v":cv(n.value)}
    if t=='If':return{"t":"If","test":cv(n.test),"body":[cv(x) for x in n.body],"ore":[cv(x) for x in n.orelse]}
    if t=='While':return{"t":"While","test":cv(n.test),"body":[cv(x) for x in n.body],"ore":[cv(x) for x in n.orelse]}
    if t=='For':return{"t":"For","tg":cv(n.target),"it":cv(n.iter),"body":[cv(x) for x in n.body],"ore":[cv(x) for x in n.orelse]}
    if t in('Break','Continue','Pass'):return{"t":t}
    if t=='Raise':return{"t":"Raise","v":cv(n.exc) if n.exc else None}
    if t=='Assert':return{"t":"Assert","test":cv(n.test)}
    if t in('Import','ImportFrom'):return{"t":"Import","mods":[x.name for x in n.names]if t=='Import'else[n.module or''],"from":t=='ImportFrom'}
    if t=='Constant':return{"t":"Const","v":n.value}
    if t=='Name':return{"t":"Name","id":n.id}
    if t=='BinOp':return{"t":"BinOp","op":type(n.op).__name__,"l":cv(n.left),"r":cv(n.right)}
    if t=='BoolOp':return{"t":"BoolOp","op":type(n.op).__name__,"vals":[cv(x) for x in n.values]}
    if t=='UnaryOp':return{"t":"UnOp","op":type(n.op).__name__,"v":cv(n.operand)}
    if t=='Compare':return{"t":"Compare","l":cv(n.left),"ops":[type(o).__name__ for o in n.ops],"cs":[cv(c) for c in n.comparators]}
    if t=='Call':return{"t":"Call","f":cv(n.func),"a":[cv(x) for x in n.args],"k":[[k.arg,cv(k.value)] for k in n.keywords]}
    if t=='Attribute':return{"t":"Attr","v":cv(n.value),"a":n.attr}
    if t in('List','Tuple'):return{"t":"List","elts":[cv(x) for x in n.elts]}
    if t=='Dict':return{"t":"Dict","ks":[cv(k) if k else None for k in n.keys],"vs":[cv(v) for v in n.values]}
    if t=='Subscript':return{"t":"Sub","v":cv(n.value),"s":cv(n.slice)}
    if t=='Slice':return{"t":"Slice","lo":cv(n.lower) if n.lower else None,"hi":cv(n.upper) if n.upper else None,"st":cv(n.step) if n.step else None}
    if t=='IfExp':return{"t":"IfExp","test":cv(n.test),"b":cv(n.body),"o":cv(n.orelse)}
    if t=='JoinedStr':return{"t":"FStr","vals":[cv(x) for x in n.values]}
    if t=='FormattedValue':return{"t":"FV","v":cv(n.value)}
    if t in('ListComp','SetComp','GeneratorExp'):
        return{"t":"Comp","set":t!='ListComp',"e":cv(n.elt),"gs":[[cv(g.target),cv(g.iter),[cv(i) for i in g.ifs]] for g in n.generators]}
    if t=='DictComp':
        return{"t":"DComp","k":cv(n.key),"v":cv(n.value),"gs":[[cv(g.target),cv(g.iter),[cv(i) for i in g.ifs]] for g in n.generators]}
    if t=='Lambda':return{"t":"Lambda","args":[a.arg for a in n.args.args],"v":cv(n.body)}
    if t=='Try':
        return{"t":"Try","body":[cv(x) for x in n.body],"hs":[[cv(h.type) if h.type else None,h.name,[cv(s) for s in h.body]] for h in n.handlers],"ore":[cv(x) for x in n.orelse],"fin":[cv(x) for x in n.finalbody]}
    if t=='ClassDef':return{"t":"Class","name":n.name,"bases":[cv(b) for b in n.bases],"body":[cv(x) for x in n.body],"decs":[cv(d) for d in n.decorator_list]}
    if t in('Global','Nonlocal'):return{"t":"Global","names":n.names}
    if t=='Delete':return{"t":"Del","tg":[cv(x) for x in n.targets]}
    if t=='Starred':return{"t":"Star","v":cv(n.value)}
    if t=='Set':return{"t":"SetLit","elts":[cv(x) for x in n.elts]}
    if t=='With':return{"t":"With","items":[[cv(i.context_expr),cv(i.optional_vars) if i.optional_vars else None] for i in n.items],"body":[cv(x) for x in n.body]}
    if t=='Await':return cv(n.value)
    if t=='NamedExpr':return{"t":"Walrus","n":n.target.id,"v":cv(n.value)}
    if t=='Yield':return{"t":"Yield","v":cv(n.value) if n.value else{"t":"None"}}
    if t=='YieldFrom':return{"t":"YieldFrom","v":cv(n.value)}
    if t=='Match':return{"t":"Match","subj":cv(n.subject),"cs":[[pv(c.pattern),cv(c.guard) if c.guard else None,[cv(s) for s in c.body]] for c in n.cases]}
    return{"t":"?","k":t}
def pv(p):
    t=type(p).__name__
    if t=='MatchValue':return{"t":"PV","e":cv(p.value)}
    if t=='MatchAs':return{"t":"PA","n":p.name if p.name else "_"}
    if t=='MatchSingleton':return{"t":"PV","e":{"t":"Const","v":p.value}}
    if t=='MatchSequence':return{"t":"PS","ps":[pv(x) for x in p.patterns]}
    if t=='MatchOr':return{"t":"PO","ps":[pv(x) for x in p.patterns]}
    if t=='MatchStar':return{"t":"PStar","n":p.name if p.name else "_"}
    if t=='MatchMapping':return{"t":"PM","ks":[cv(k) for k in p.keys],"ps":[pv(x) for x in p.patterns]}
    if t=='MatchClass':return{"t":"PC","c":cv(p.cls),"ps":[pv(x) for x in p.patterns],"ka":list(p.kwd_attrs),"kp":[pv(x) for x in p.kwd_patterns]}
    return{"t":"?","k":t}
print(json.dumps(cv(ast.parse(open(sys.argv[1],encoding='utf-8').read()))))"#;
