//! Évaluation des statements et exécution d'un module.
//!
//! Deux passes : (1) collecte des `def` dans la table de fonctions,
//! (2) exécution séquentielle des statements top-level.
//! Seul `seq` impose un ordre explicite ; les expressions internes
//! restent causalement parallélisables.

use crate::env::Env;
use crate::error::{EvalError, Flow};
use crate::eval_expr::{eval_expr, Ctx};
use crate::value::{FnDef, Value};
use juv_gsp::{Graph, NodeId, NodeKind};
use juv_rt::{call_builtin, BUILTINS};
use std::sync::Arc;

/// Exécute un module : collecte les fonctions, puis le top-level.
/// L'évaluation tourne dans un thread à pile large (64 Mo) : un
/// interpréteur récursif a besoin de profondeur — la garde MAX_DEPTH
/// transforme le débordement en erreur propre, pas en crash.
/// Pose les hooks GPU (`set_thook`) une fois par processus —
/// appelé par `run_module_inner` : couvre `run_module` ET
/// `run_module_at` (l'entrée réelle de `juv run`).
pub(crate) fn install_gpu_hooks() {
    static GPU: std::sync::Once = std::sync::Once::new();
    GPU.call_once(|| {
        juv_rt::set_thook((
            juv_cgen::gpu_ew,
            juv_cgen::gpu_probe,
            juv_cgen::gpu_device,
            juv_cgen::gpu_dot,
            juv_cgen::gpu_red,
            juv_cgen::gpu_ewi,
            juv_cgen::gpu_ew32,
            juv_cgen::gpu_red32,
            juv_cgen::gpu_ewa,
            juv_cgen::gpu_await,
        ));
        // DX.2 — les builtins bloquants (sleep/run_cmd) sondent la
        // deadline `timeout` via ce hook (kill réel pour run_cmd).
        juv_rt::set_dhook(crate::deadline::hit);
    });
}

pub fn run_module(g: &Graph, root: NodeId) -> Result<(), EvalError> {
    let g = &*g;
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(128 * 1024 * 1024)
            .spawn_scoped(s, || run_module_inner(g, root, &crate::rt::Rt::new()))
            .expect("spawn évaluateur")
            .join()
            .unwrap_or_else(|_| {
                Err(EvalError::new("panique interne de l'évaluateur", 0))
            })
    })
}

/// `juv run f.juv` — pré-passe d'imports (charge les fichiers dans le
/// graphe AVANT l'éval : fns des libs collectées), puis exécution.
/// `base` = répertoire du fichier principal.
pub fn run_module_at(
    g: &mut Graph,
    root: NodeId,
    base: &std::path::Path,
) -> Result<(), EvalError> {
    let mut rt = crate::rt::Rt::new();
    // Résoudre les imports top-level déjà abaissés dans le graphe
    if let NodeKind::Module(stmts) = g.kind(root).clone() {
        for &s in &stmts {
            let path = match g.kind(s) {
                NodeKind::Import { path, .. }
                | NodeKind::FromImport { path, .. } => path,
                _ => continue,
            };
            let p = path.clone();
            crate::imports::resolve_path(g, base, &p, &mut rt.roots, 0)?;
        }
    }
    let rt = &rt;
    let g = &*g;
    std::thread::scope(|s| {
        // Watcher de re-cristal à chaud (I-7) — fns croisant HOT
        // pendant ce run compilées en tâche de fond (`g` lu seul,
        // registres natifs sous Mutex). Armé seulement si `.gspdb`.
        if crate::traces::proofs_on() && crate::cgen_hot::armed() {
            std::thread::Builder::new()
                .stack_size(64 * 1024 * 1024)
                .spawn_scoped(s, || crate::cgen_hot::watch(g))
                .expect("spawn watcher cristal");
        }
        let r = std::thread::Builder::new()
            .stack_size(128 * 1024 * 1024)
            .spawn_scoped(s, || run_module_inner(g, root, rt))
            .expect("spawn évaluateur")
            .join()
            .unwrap_or_else(|_| {
                Err(EvalError::new("panique interne de l'évaluateur", 0))
            });
        crate::cgen_hot::stop();
        r
    })
}

fn run_module_inner(
    g: &Graph,
    root: NodeId,
    rt: &crate::rt::Rt,
) -> Result<(), EvalError> {
    crate::init_parallelism();
    install_gpu_hooks();
    let fns = collect_fns(g);
    let resolve = build_resolve(g, &fns);
    let ctx = Ctx { g, fns: &fns, resolve: &resolve, rt };
    let env = Env::root();
    register_fn_values(&env, g, &fns);
    run_module_body(&ctx, &env, root)
}

/// Corps du module : hook `on_start` (si défini — émis par le
/// lanceur AVANT le corps ; `on_pause`/`on_resume` viennent des
/// lanceurs mobiles générés) puis exécution (VM si le corps tient
/// dans le sous-ensemble compilable, sinon interpréteur).
/// Partagé par `run_module*` et `appsession` (apps natives M9).
pub(crate) fn run_module_body(
    ctx: &Ctx,
    env: &Env,
    root: NodeId,
) -> Result<(), EvalError> {
    if let Some(f @ (Value::Func(_) | Value::Closure(_))) = env.get("on_start") {
        call_fn(ctx, env, f, Vec::new(), 0)?;
    }
    if let NodeKind::Module(stmts) = ctx.g.kind(root) {
        // VM : le corps du module est compilé en pseudo-fn
        // (variables = globales via StoreG/NextG ; stmts hors
        // sous-ensemble → Interp → interpréteur à la demande).
        let run = if crate::vm::enabled() {
            crate::vmg::compile_module(ctx, env, stmts).map(|c| {
                crate::vm::run_compiled(
                    ctx,
                    env,
                    // Fuite volontaire (1/module — cache `Compiled`
                    // vit autant que le processus, flatten call
                    // exige `&'static`).
                    Box::leak(Box::new(c)),
                    &[],
                    0,
                )
                .map(|v| Flow::Normal(v))
            })
        } else {
            None
        };
        let fl = match run {
            Some(r) => r,
            None => run_block(ctx, env, stmts),
        }
        .map_err(|e| {
            // sentinelle `x?` atteignant le top-level : pas de fonction
            if e.propagate { EvalError::new("? hors fonction", e.line) } else { e }
        })?;
        match fl {
            Flow::Normal(_) => {}
            Flow::Return(_) | Flow::TailCall(_) => {
                return Err(EvalError::new("return hors fonction", 0))
            }
            Flow::Break | Flow::Continue => {
                return Err(EvalError::new("break/continue hors boucle", 0))
            }
        }
    }
    if ctx.rt.yields_len() > 0 {
        return Err(EvalError::new("yield hors fonction", 0));
    }
    Ok(())
}

/// FnDef visibles globalement : celles listées directement dans un
/// nœud Module (pas les méthodes de classe, qui vivent dans l'env de
/// la classe, ni les defs imbriquées, liées à l'exécution).
pub(crate) fn top_level_fns(g: &Graph) -> std::collections::HashSet<NodeId> {
    let mut s = std::collections::HashSet::new();
    for i in 0..g.len() {
        if let NodeKind::Module(stmts) = g.kind(i as NodeId) {
            for &t in stmts {
                if matches!(g.kind(t), NodeKind::FnDef { .. }) {
                    s.insert(t);
                }
            }
        }
    }
    s
}

/// Map nom → valeur pour fonctions top-level et builtins : lookups
/// lock-free pendant l'évaluation parallèle (évite la contention sur
/// le scope global — chaque thread lit la map figée sans verrou).
pub(crate) fn build_resolve(
    g: &Graph,
    fns: &[FnDef],
) -> std::collections::HashMap<String, Value> {
    let top = top_level_fns(g);
    let mut m = std::collections::HashMap::new();
    // Builtins d'abord : un `def` utilisateur masque le builtin
    for b in juv_rt::BUILTINS {
        m.insert(b.to_string(), Value::Builtin(b));
    }
    for (i, f) in fns.iter().enumerate() {
        if top.contains(&f.node) {
            m.insert(f.name.clone(), Value::Func(i as u32));
        }
    }
    m
}

/// Passe 1 : extrait tous les FnDef du graphe dans la table.
fn collect_fns(g: &Graph) -> Vec<FnDef> {
    collect_fns_pub(g)
}

/// Version pub pour `Session` (REPL).
pub(crate) fn collect_fns_pub(g: &Graph) -> Vec<FnDef> {
    let mut fns = Vec::new();
    for i in 0..g.len() {
        if let NodeKind::FnDef { name, params, defaults, star, kw, decorators, body } =
            g.kind(i as NodeId)
        {
            fns.push(FnDef {
                node: i as NodeId,
                name: name.clone(),
                params: params.clone(),
                defaults: Arc::from(defaults.as_slice()),
                star: star.clone(),
                kw: kw.clone(),
                body: Arc::from(body.as_slice()),
                gen: contains_yield(g, body),
                static_: decorators.iter().any(|d| {
                    matches!(g.kind(*d), NodeKind::Ident(n) if n == "static")
                }),
            });
        }
    }
    fns
}

/// Le corps contient-il un `yield` ? DFS sur le DAG (hash-consé →
/// les sous-graphes sont partagés : ensemble de visités requis).
fn contains_yield(g: &Graph, ids: &[NodeId]) -> bool {
    fn visit(g: &Graph, id: NodeId, seen: &mut std::collections::HashSet<NodeId>) -> bool {
        if !seen.insert(id) {
            return false;
        }
        if matches!(g.kind(id), NodeKind::Yield(_)) {
            return true;
        }
        // Frontières de fonction : un yield dans une fn/classe/lambda
        // imbriquée appartient à ELLE, pas à cette fonction.
        if matches!(
            g.kind(id),
            NodeKind::FnDef { .. } | NodeKind::Class { .. } | NodeKind::Lambda { .. }
        ) {
            return false;
        }
        let mut kids = Vec::new();
        // map_children en collecteur d'enfants (identité → rien remappé)
        juv_gsp::children::map_children(g.kind(id), &mut |c| {
            kids.push(c);
            c
        });
        kids.iter().any(|&k| visit(g, k, seen))
    }
    let mut seen = std::collections::HashSet::new();
    ids.iter().any(|&id| visit(g, id, &mut seen))
}

/// Index d'une fn dans ctx.fns PAR NŒUD FnDef — la résolution par nom
/// (resolve map) ne suffit pas : méthodes de classes et fns de modules
/// différents partagent des noms (`init`, `f`).
pub(crate) fn fn_index_of(ctx: &Ctx, node: NodeId) -> Option<u32> {
    ctx.fns.iter().position(|f| f.node == node).map(|i| i as u32)
}

/// Lie fonctions top-level et builtins dans le scope global.
pub(crate) fn register_fn_values(env: &Env, g: &Graph, fns: &[FnDef]) {
    // Builtins d'abord : un `def` utilisateur masque le builtin.
    // Ne pas écraser : un shadow utilisateur (`def find`) doit
    // survivre aux re-évaluations de la session.
    for b in BUILTINS {
        if env.get(b).is_none() {
            env.set(b, Value::Builtin(b));
        }
    }
    let top = top_level_fns(g);
    for (i, f) in fns.iter().enumerate() {
        if top.contains(&f.node) {
            // Ne pas écraser un nom déjà lié : en session, le `def`
            // a pu être exécuté puis décoré/remplacé — la pré-liaison
            // ne sert qu'au hissage (forward refs).
            if env.get(&f.name).is_none() {
                env.set(&f.name, Value::Func(i as u32));
            }
        }
    }
}

/// Exécute une suite de statements.
pub(crate) fn run_block(
    ctx: &Ctx,
    env: &Env,
    stmts: &[NodeId],
) -> Result<Flow, EvalError> {
    let mut last = Value::None;
    for &s in stmts {
        match run_stmt(ctx, env, s)? {
            Flow::Normal(v) => last = v,
            f => return Ok(f),
        }
    }
    Ok(Flow::Normal(last))
}

/// Applique `@d1 @d2` à une valeur — le décorateur le plus proche
/// de la déclaration est appliqué en premier (`f = d1(d2(f))`).
fn apply_decorators(
    ctx: &Ctx,
    env: &Env,
    mut v: Value,
    decs: &[NodeId],
    line: u32,
) -> Result<Value, EvalError> {
    for d in decs.iter().rev() {
        // `@static` = marqueur compile-time (cristallisation
        // explicite) — pas une transformation à l'exécution.
        if matches!(ctx.g.kind(*d), NodeKind::Ident(n) if n == "static") {
            continue;
        }
        let f = eval_expr(ctx, env, *d)?;
        v = call_fn(ctx, env, f, vec![v], line)?;
    }
    Ok(v)
}

pub(crate) fn run_stmt(ctx: &Ctx, env: &Env, id: NodeId) -> Result<Flow, EvalError> {
    let node = ctx.g.get(id);
    match &node.kind {
        // Portée : le `def` lie sa fonction dans l'env COURANT — les
        // defs imbriquées/classe-deviennent locales (les top-level
        // sont aussi pré-liées globalement pour le hissage).
        NodeKind::FnDef { name, decorators, .. } => {
            // Sous l'env racine, le `def` ne capture rien : `Func`
            // direct (home figé — les appels sautent `closure_body`).
            // Sous un env fils, fermeture liée : l'env de définition
            // devient le home lexical (defs imbriquées voient les
            // params du parent — `def w` dans `trace` capture `f`).
            let v = fn_index_of(ctx, id)
                .map(|i| {
                    if env.is_root() {
                        ctx.rt.set_home(i, env);
                        Value::Func(i)
                    } else {
                        Value::Closure(ctx.rt.closure_register(
                            crate::closures::ClosureDef {
                                params: Vec::new(),
                                body: crate::closures::ClosureBody::BoundFn(i),
                                env: env.clone(),
                            },
                        ))
                    }
                })
                .unwrap_or(Value::None);
            let v = apply_decorators(ctx, env, v, decorators, node.line)?;
            env.set(name, v);
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::Return(e) => {
            // TCO (C6) : `return f(args)` vers la fn en cours →
            // TailCall → trampoline dans call_func, sans empiler.
            if let NodeKind::Call { func, args } = ctx.g.kind(*e) {
                if let Some(tc) = try_tailcall(ctx, env, *func, args)? {
                    return Ok(tc);
                }
            }
            Ok(Flow::Return(eval_expr(ctx, env, *e)?))
        }
        NodeKind::Assign { name, value, .. } => {
            let v = eval_expr(ctx, env, *value)?;
            env.assign(name, v);
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::ExprStmt(e) => {
            Ok(Flow::Normal(eval_expr(ctx, env, *e)?))
        }
        NodeKind::IndexAssign { target, index, value } => {
            let t = eval_expr(ctx, env, *target)?;
            let v = eval_expr(ctx, env, *value)?;
            let idx = eval_expr(ctx, env, *index)?;
            index_set(t, idx, v, node.line).map(Flow::Normal)
        }
        NodeKind::Seq { body } => run_block(ctx, env, body),
        NodeKind::Match { subject, arms } => {
            run_match(ctx, env, *subject, arms, node.line)
        }
        NodeKind::If { arms, else_ } => run_if(ctx, env, arms, else_),
        NodeKind::Break => Ok(Flow::Break),
        NodeKind::Continue => Ok(Flow::Continue),
        NodeKind::Pass => Ok(Flow::Normal(Value::None)),
        NodeKind::Raise(e) => {
            let v = eval_expr(ctx, env, *e)?;
            let mut err = EvalError::raised(v.clone(), node.line);
            // message plus lisible pour les objets (`<A>` vs `<object>`)
            if matches!(v, Value::Object(_)) {
                err.msg = display_value(ctx, env, &v, node.line)
                    .unwrap_or_else(|_| format!("{v}"));
            }
            Err(err)
        }
        // `yield e` — produit une valeur vers le générateur englobant
        NodeKind::Yield(e) => {
            let v = eval_expr(ctx, env, *e)?;
            ctx.rt.push_yield(v);
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::Try { body, excepts, finally_ } => {
            run_try(ctx, env, body, excepts, finally_, node.line)
        }
        // M6 — ces blocs n'ont de sens qu'en TÊTE d'un def :
        // call_func les extrait avant d'exécuter le corps normal.
        NodeKind::Requires(_) | NodeKind::Ensures(_) | NodeKind::State(_) => {
            Err(EvalError::new(
                "requires/ensures/state : en tête d'un def uniquement",
                node.line,
            ))
        }
        NodeKind::Global(names) => {
            for n in names {
                env.declare_global(n);
            }
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::With { expr, name, body } => {
            run_with(ctx, env, *expr, name, body, node.line)
        }
        NodeKind::Import { path, alias } => {
            crate::imports::eval_import(ctx, env, path, alias, node.line)?;
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::FromImport { path, names } => {
            crate::imports::eval_from_import(ctx, env, path, names, node.line)?;
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::Foreign { lib, name, params, ret } => {
            crate::foreign::run_foreign(env, lib, name, params, ret, node.line)?;
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::ForeignStruct { lib, name, fields } => {
            crate::foreign::run_foreign_struct(
                env, lib, name, fields, node.line,
            )?;
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::Class { name, base, decorators, body } => {
            crate::eval_class::eval_class(ctx, env, name, base, body, node.line)?;
            if !decorators.is_empty() {
                let v = env.get(name).unwrap_or(Value::None);
                let d = apply_decorators(ctx, env, v, decorators, node.line)?;
                env.set(name, d);
            }
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::AttrAssign { obj, name, value } => {
            let o = eval_expr(ctx, env, *obj)?;
            let v = eval_expr(ctx, env, *value)?;
            attr_set(ctx, o, name, v, node.line).map(Flow::Normal)
        }
        NodeKind::While { cond, body, else_ } => {
            run_while(ctx, env, *cond, body, else_)
        }
        NodeKind::For { vars, iter, body, else_ } => {
            run_for(ctx, env, vars, *iter, body, else_)
        }
        NodeKind::Unpack { names, value } => {
            run_unpack(ctx, env, names, *value, node.line)
        }
        // `a = b = v` — valeur évaluée UNE fois, liée à tous les noms
        NodeKind::MultiAssign { names, value, .. } => {
            let v = eval_expr(ctx, env, *value)?;
            for n in names {
                env.assign(n, v.clone());
            }
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::Assert { cond, msg } => {
            if !eval_expr(ctx, env, *cond)?.truthy() {
                let detail = match msg {
                    Some(m) => format!(" : {}", eval_expr(ctx, env, *m)?),
                    None => String::new(),
                };
                return Err(EvalError::new(
                    format!("assertion échouée{detail}"),
                    node.line,
                ));
            }
            Ok(Flow::Normal(Value::None))
        }
        _ => Err(EvalError::new("nœud non exécutable en statement", node.line)),
    }
}

fn run_if(
    ctx: &Ctx,
    env: &Env,
    arms: &[NodeId],
    else_: &[NodeId],
) -> Result<Flow, EvalError> {
    for &arm in arms {
        if let NodeKind::Arm { cond, body } = ctx.g.kind(arm) {
            if eval_expr(ctx, env, *cond)?.truthy() {
                return run_block(ctx, env, body);
            }
        }
    }
    if !else_.is_empty() {
        return run_block(ctx, env, else_);
    }
    Ok(Flow::Normal(Value::None))
}

/// `match subject:` — premier case qui matche gagne (ordre source).
/// Le pattern est un expr : `_` joker, ident = capture, liste =
/// déstructuration récursive, autre = égalité littérale.
fn run_match(
    ctx: &Ctx,
    env: &Env,
    subject: NodeId,
    arms: &[NodeId],
    line: u32,
) -> Result<Flow, EvalError> {
    let v = eval_expr(ctx, env, subject)?;
    for &arm in arms {
        let NodeKind::MatchArm { pat, guard, body } = ctx.g.kind(arm) else {
            continue;
        };
        // Scope de bras : les captures y vivent (visibles par la garde
        // et le corps), jetées ensuite.
        let scope = env.child();
        if !match_pattern(ctx, &scope, *pat, &v, line)? {
            continue;
        }
        if let Some(g) = guard {
            if !eval_expr(ctx, &scope, *g)?.truthy() {
                continue;
            }
        }
        return run_block(ctx, &scope, body);
    }
    Err(EvalError::new(
        format!("match non exhaustif : {v}"),
        line,
    ))
}

/// Tente de faire correspondre `v` au pattern `pat`. Les captures
/// sont liées dans `scope`. `false` si ça ne matche pas.
fn match_pattern(
    ctx: &Ctx,
    scope: &Env,
    pat: NodeId,
    v: &Value,
    line: u32,
) -> Result<bool, EvalError> {
    match ctx.g.kind(pat) {
        // `_` joker ; `x` capture (tout ident lie la valeur)
        NodeKind::Ident(name) => {
            if name != "_" {
                scope.set(name, v.clone());
            }
            Ok(true)
        }
        // `[p, q]` exacte ou `[p, *rest, q]` — un `Spread` dans le
        // pattern liste capture la tranche du milieu (Python `*x`).
        NodeKind::List(pats) => {
            let Value::List(items) = v else {
                return Ok(false);
            };
            let items = items.lock().unwrap().clone();
            let star = pats
                .iter()
                .position(|p| matches!(ctx.g.kind(*p), NodeKind::Spread(_)));
            match star {
                None => {
                    if items.len() != pats.len() {
                        return Ok(false);
                    }
                    for (p, item) in pats.iter().zip(items) {
                        if !match_pattern(ctx, scope, *p, &item, line)? {
                            return Ok(false);
                        }
                    }
                }
                Some(st) => {
                    let tail = pats.len() - st - 1;
                    if items.len() < st + tail {
                        return Ok(false);
                    }
                    for (p, item) in pats[..st].iter().zip(&items[..st]) {
                        if !match_pattern(ctx, scope, *p, item, line)? {
                            return Ok(false);
                        }
                    }
                    for (p, item) in pats[st + 1..]
                        .iter()
                        .zip(&items[items.len() - tail..])
                    {
                        if !match_pattern(ctx, scope, *p, item, line)? {
                            return Ok(false);
                        }
                    }
                    let NodeKind::Spread(sp) = ctx.g.kind(pats[st]) else {
                        unreachable!()
                    };
                    let mid = items[st..items.len() - tail].to_vec();
                    if !match_pattern(ctx, scope, *sp, &Value::list(mid), line)? {
                        return Ok(false);
                    }
                }
            }
            Ok(true)
        }
        // `{k: p, ..}` — dict exact sur les clés présentes : chaque
        // clé évaluée doit exister dans le dict sujet et sa valeur
        // correspondre au sous-pattern (X1 MatchMapping).
        NodeKind::Dict(pairs) => {
            let Value::Dict(m) = v else {
                return Ok(false);
            };
            let m = m.lock().unwrap().clone();
            for (k, pv) in pairs {
                let kv = eval_expr(ctx, scope, *k)?;
                let rk = juv_rt::RtKey::of(&kv)
                    .map_err(|e| EvalError::new(format!("{e}"), line))?;
                let Some(item) = m.get(&rk) else {
                    return Ok(false);
                };
                if !match_pattern(ctx, scope, *pv, item, line)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        // Littéral / expr quelconque : égalité avec la valeur évaluée
        _ => Ok(eval_expr(ctx, scope, pat)? == *v),
    }
}

fn run_while(
    ctx: &Ctx,
    env: &Env,
    cond: NodeId,
    body: &[NodeId],
    else_: &[NodeId],
) -> Result<Flow, EvalError> {
    let mut broke = false;
    while eval_expr(ctx, env, cond)?.truthy() {
        if crate::deadline::hit() {
            return Err(EvalError::new("délai dépassé (timeout)", 0));
        }
        match run_block(ctx, env, body)? {
            Flow::Normal(_) | Flow::Continue => {}
            Flow::Break => {
                broke = true;
                break;
            }
            f => return Ok(f), // Return | TailCall : remonte tel quel
        }
    }
    // `while...else` — exécuté si la boucle s'est terminée sans break
    if !broke && !else_.is_empty() {
        return run_block(ctx, env, else_);
    }
    Ok(Flow::Normal(Value::None))
}

fn run_for(
    ctx: &Ctx,
    env: &Env,
    vars: &[String],
    iter: NodeId,
    body: &[NodeId],
    else_: &[NodeId],
) -> Result<Flow, EvalError> {
    let line = ctx.g.get(iter).line;
    // `for i in range(...)`: itère PARESSEUX — `range` inline ne
    // matérialise pas (2M éléments = 98 Mio mesurés ; ici = 0).
    // `x = range(n)` reste une liste (semantics inchangée ailleurs).
    if let Some((start, stop, step)) = range_call(ctx, env, iter)? {
        if step == 0 {
            return Err(EvalError::new("range: step nul", line));
        }
        let mut broke = false;
        let mut i = start;
        while if step > 0 { i < stop } else { i > stop } {
            if crate::deadline::hit() {
                return Err(EvalError::new("délai dépassé (timeout)", line));
            }
            bind_vars(env, vars, Value::Int(i), line, false)?;
            match run_block(ctx, env, body)? {
                Flow::Normal(_) | Flow::Continue => {}
                Flow::Break => {
                    broke = true;
                    break;
                }
                f => return Ok(f),
            }
            let Some(ni) = i.checked_add(step) else { break };
            i = ni;
        }
        if !broke && !else_.is_empty() {
            return run_block(ctx, env, else_);
        }
        return Ok(Flow::Normal(Value::None));
    }
    let v = eval_expr(ctx, env, iter)?;
    let items = iter_items(&v, line, vars.len() > 1)?;
    let mut broke = false;
    for item in items {
        // Les variables de boucle sont liées dans le scope COURANT :
        // elles persistent après la boucle (sémantique famille Python).
        if crate::deadline::hit() {
            return Err(EvalError::new("délai dépassé (timeout)", line));
        }
        bind_vars(env, vars, item, line, false)?;
        match run_block(ctx, env, body)? {
            Flow::Normal(_) | Flow::Continue => {}
            Flow::Break => {
                broke = true;
                break;
            }
            f => return Ok(f), // Return | TailCall : remonte tel quel
        }
    }
    // `for...else` — exécuté si la boucle s'est terminée sans break
    if !broke && !else_.is_empty() {
        return run_block(ctx, env, else_);
    }
    Ok(Flow::Normal(Value::None))
}

/// `iter` est-il un appel direct `range(a[,b[,s]])` à args int ?
/// Retourne `(start, stop, step)` — l'appel range inline dans un
/// `for` est paresseux (le cas chaud ; ailleurs `range` = liste).
fn range_call(
    ctx: &Ctx,
    env: &Env,
    iter: NodeId,
) -> Result<Option<(i64, i64, i64)>, EvalError> {
    let NodeKind::Call { func, args } = ctx.g.kind(iter) else {
        return Ok(None);
    };
    let NodeKind::Ident(n) = ctx.g.kind(*func) else {
        return Ok(None);
    };
    if n != "range" {
        return Ok(None);
    }
    let mut is = Vec::with_capacity(args.len());
    for a in args {
        match eval_expr(ctx, env, *a)? {
            Value::Int(i) => is.push(i),
            _ => return Ok(None),
        }
    }
    Ok(match is.len() {
        1 => Some((0, is[0], 1)),
        2 => Some((is[0], is[1], 1)),
        3 => Some((is[0], is[1], is[2])),
        _ => None,
    })
}

/// Matérialise un itérable en items (snapshot → itération sûre même
/// si le corps mute la collection). `want_pairs` : `for k, v in d`
/// itère les paires du dict (triées par clé — déterminisme garanti).
pub(crate) fn iter_items(
    v: &Value,
    line: u32,
    want_pairs: bool,
) -> Result<Vec<Value>, EvalError> {
    match v {
        Value::List(l) => Ok(l.lock().unwrap().clone()),
        Value::Str(s) => Ok(s.chars().map(|c| Value::Str(c.to_string())).collect()),
        Value::Dict(d) => {
            let m = d.lock().unwrap();
            if want_pairs {
                Ok(m.iter()
                    .map(|(k, v)| Value::list(vec![k.to_value(), v.clone()]))
                    .collect())
            } else {
                Ok(m.keys().map(|k| k.to_value()).collect())
            }
        }
        Value::Set(s) => {
            if want_pairs {
                return Err(EvalError::new(
                    "dépaquetage sur set (non ordonné par paires)",
                    line,
                ));
            }
            Ok(s.lock().unwrap().iter().map(|k| k.to_value()).collect())
        }
        other => Err(EvalError::new(
            format!("itération sur non-itérable ({})", other.type_name()),
            line,
        )),
    }
}

/// Lie 1 var → valeur, ou n vars → dépaquetage de liste.
/// `set` : lie dans la frame courante (var de `for` — persiste après
/// la boucle). `assign` : remonte au scope propriétaire (`a, b = v`,
/// comme `x = v` — met à jour une var définie plus haut).
pub(crate) fn bind_vars(
    env: &Env,
    vars: &[String],
    item: Value,
    line: u32,
    assign: bool,
) -> Result<(), EvalError> {
    let bind = |env: &Env, n: &str, v: Value| {
        if assign {
            env.assign(n, v);
        } else {
            env.set(n, v);
        }
    };
    if vars.len() == 1 {
        bind(env, &vars[0], item);
        return Ok(());
    }
    match item {
        Value::List(l) => {
            let items = l.lock().unwrap();
            if items.len() != vars.len() {
                return Err(EvalError::new(
                    format!(
                        "dépaquetage : {} vars pour {} éléments",
                        vars.len(),
                        items.len()
                    ),
                    line,
                ));
            }
            for (n, v) in vars.iter().zip(items.iter()) {
                bind(env, n, v.clone());
            }
            Ok(())
        }
        other => Err(EvalError::new(
            format!("dépaquetage sur non-liste ({})", other.type_name()),
            line,
        )),
    }
}

/// `a, b = v` — dépaquetage en statement.
fn run_unpack(
    ctx: &Ctx,
    env: &Env,
    names: &[String],
    value: NodeId,
    line: u32,
) -> Result<Flow, EvalError> {
    let v = eval_expr(ctx, env, value)?;
    bind_vars(env, names, v, line, true)?;
    Ok(Flow::Normal(Value::None))
}

/// Profondeur max d'appels imbriqués par thread.
/// (Le module tourne dans un thread à pile de 128 Mo — voir run_module.
/// En debug les frames d'éval sont grasses : ~5-8 Ko/niveau.)
#[cfg(debug_assertions)]
const MAX_DEPTH: u32 = 5000;
#[cfg(not(debug_assertions))]
const MAX_DEPTH: u32 = 16000;

thread_local! {
    static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// RAII : décrémente le compteur en sortie de scope.
struct DepthGuard;

impl DepthGuard {
    fn enter(line: u32) -> Result<Self, EvalError> {
        DEPTH.with(|d| {
            let v = d.get() + 1;
            d.set(v);
            if v > MAX_DEPTH {
                d.set(v - 1);
                Err(EvalError::new(
                    format!("récursion trop profonde (max {MAX_DEPTH})"),
                    line,
                ))
            } else {
                Ok(DepthGuard)
            }
        })
    }
}

impl Drop for DepthGuard {
    fn drop(&mut self) {
        DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

/// `try:` — capture une EvalError, essaie les clauses `except` dans
/// l'ordre, exécute le premier handler qui matche. `finally:` tourne
/// TOUJOURS (et son flow l'emporte, comme en Python).
fn run_try(
    ctx: &Ctx,
    env: &Env,
    body: &[NodeId],
    excepts: &[NodeId],
    finally_: &[NodeId],
    line: u32,
) -> Result<Flow, EvalError> {
    // `expr?` n'est pas une exception — la sentinelle traverse except
    // mais `finally` s'exécute quand même avant de repartir.
    let mut sent: Option<EvalError> = None;
    // Toute erreur (propagation, non-matchée, ou levée par un handler)
    // est gardée dans `sent` : `finally` s'exécute AVANT la remontée.
    let mut flow = match run_block(ctx, env, body) {
        Ok(f) => f,
        Err(e) if e.propagate => {
            sent = Some(e);
            Flow::Normal(Value::None)
        }
        Err(e) if !excepts.is_empty() => {
            match try_except(ctx, env, &e, excepts, line) {
                Ok(Some(f)) => f,
                Ok(None) => {
                    sent = Some(e); // aucune clause ne matche
                    Flow::Normal(Value::None)
                }
                Err(he) => {
                    sent = Some(he); // le handler lui-même a levé
                    Flow::Normal(Value::None)
                }
            }
        }
        Err(e) => {
            sent = Some(e); // try/finally sans except
            Flow::Normal(Value::None)
        }
    };
    if !finally_.is_empty() {
        let f = run_block(ctx, env, finally_)?;
        if !matches!(f, Flow::Normal(Value::None)) {
            flow = f;
            sent = None; // le finally produit un flux qui remplace
        }
    }
    match sent {
        Some(e) => Err(e),
        None => Ok(flow),
    }
}

/// Essaie les clauses `except` dans l'ordre ; retourne le Flow du
/// premier handler qui matche (`None` = l'erreur remonte).
/// `except T [as e]:` matche si la valeur levée est un objet
/// `isinstance` de T. `except e:` (ident non-classe) = binding
/// catch-all — compat M1, e reçoit la valeur levée ou le message.
fn try_except(
    ctx: &Ctx,
    env: &Env,
    e: &EvalError,
    excepts: &[NodeId],
    line: u32,
) -> Result<Option<Flow>, EvalError> {
    for &x in excepts {
        let NodeKind::Xcp { ty, name, body } = ctx.g.kind(x) else {
            continue;
        };
        // (matche ?, binding implicite éventuel)
        let (hit, bind) = match ty {
            None => (true, None),
            Some(t) => {
                if let NodeKind::Ident(n) = ctx.g.kind(*t) {
                    // Ident seul : classe → filtre ; autre/irresoluble
                    // → binding catch-all (compat `except e:`).
                    let resolved = env
                        .get(n)
                        .or_else(|| ctx.resolve.get(n).cloned());
                    match resolved {
                        Some(Value::Class(c)) => (
                            matches!(
                                e.payload.as_ref(),
                                Some(Value::Object(o))
                                    if ctx.rt.is_instance(*o, c)
                            ),
                            name.clone(),
                        ),
                        _ => (true, Some(n.clone())),
                    }
                } else {
                    match eval_expr(ctx, env, *t)? {
                        Value::Class(c) => (
                            matches!(
                                e.payload.as_ref(),
                                Some(Value::Object(o))
                                    if ctx.rt.is_instance(*o, c)
                            ),
                            name.clone(),
                        ),
                        _ => {
                            return Err(EvalError::new(
                                "except attend une classe (ou un nom de variable)",
                                line,
                            ))
                        }
                    }
                }
            }
        };
        if !hit {
            continue;
        }
        if let Some(n) = bind {
            env.set(&n, e.payload.clone().unwrap_or(Value::Str(e.msg.clone())));
        }
        return Ok(Some(run_block(ctx, &env.child(), body)?));
    }
    Ok(None)
}

/// `with expr [as n]:` — protocole enter()/exit(err) sur les objets :
/// `enter` (optionnel) fournit la valeur liée ; `exit(err)` est
/// TOUJOURS appelé après le corps — truthy = étouffe l'erreur.
fn run_with(
    ctx: &Ctx,
    env: &Env,
    expr: NodeId,
    name: &Option<String>,
    body: &[NodeId],
    line: u32,
) -> Result<Flow, EvalError> {
    let v = eval_expr(ctx, env, expr)?;
    let class_of = |i: u32| ctx.rt.object(i).map(|(c, _)| c);
    let call_dunder = |i: u32, m: &str, extra: Vec<Value>| {
        let class = class_of(i)?;
        let f = crate::eval_class::class_member(ctx, class, m)?;
        let mut args = vec![Value::Object(i)];
        args.extend(extra);
        Some(call_fn_named(ctx, env, f, args, Vec::new(), line))
    };
    // enter() → sa valeur de retour est liée à `name` (objet sinon)
    let bound = match v {
        Value::Object(i) => match call_dunder(i, "enter", Vec::new()) {
            Some(r) => r?,
            None => v.clone(),
        },
        _ => v.clone(),
    };
    if let Some(n) = name {
        env.set(n, bound);
    }
    let res = run_block(ctx, env, body);
    // exit(err) — err = valeur levée ou son message, none si OK.
    // `expr?` (propagate) traverse : exit est appelé mais ne peut
    // pas étouffer la sentinelle.
    if let Value::Object(i) = v {
        let real_err = matches!(&res, Err(e) if !e.propagate);
        let err_val = match &res {
            Err(e) if !e.propagate => e
                .payload
                .clone()
                .unwrap_or_else(|| Value::Str(e.msg.clone())),
            _ => Value::None,
        };
        if let Some(r) = call_dunder(i, "exit", vec![err_val]) {
            if r?.truthy() && real_err {
                return Ok(Flow::Normal(Value::None));
            }
        }
    }
    res
}

/// `o.name = v` sur valeurs — partagé interpréteur/VM (E2).
pub(crate) fn attr_set(
    ctx: &Ctx,
    o: Value,
    name: &str,
    v: Value,
    line: u32,
) -> Result<Value, EvalError> {
    match o {
        Value::Object(i) => {
            crate::eval_class::set_field(ctx, i, name, v, line)?;
            Ok(Value::None)
        }
        // `C.attr = v` — attribut de classe partagé
        Value::Class(i) => {
            let c = ctx
                .rt
                .class_env(i)
                .ok_or_else(|| EvalError::new("classe inconnue", line))?;
            c.set(name, v);
            Ok(Value::None)
        }
        other => Err(EvalError::new(
            format!("{}.x = ... : non-objet", other.type_name()),
            line,
        )),
    }
}

/// `t[idx] = v` sur valeurs — partagé interpréteur/VM (E2).
pub(crate) fn index_set(
    t: Value,
    idx: Value,
    v: Value,
    line: u32,
) -> Result<Value, EvalError> {
    match t {
        // `d[k] = v` — insertion/mise à jour de clé (avant l'index int)
        Value::Dict(d) => {
            if let Some(r) =
                crate::fobj::set_index(&Value::Dict(d.clone()), &idx, &v, line)
            {
                return r; // handle → __setitem__ distant
            }
            let k = juv_rt::RtKey::of(&idx).map_err(|e| EvalError::new(e, line))?;
            d.lock().unwrap().insert(k, v);
            Ok(Value::None)
        }
        Value::List(l) => {
            let i = match idx {
                Value::Int(i) => i,
                other => {
                    return Err(EvalError::new(
                        format!("index doit être int, pas {}", other.type_name()),
                        line,
                    ))
                }
            };
            let mut items = l.lock().unwrap();
            let n = items.len() as i64;
            let j = if i < 0 { i + n } else { i };
            if j < 0 || j >= n {
                return Err(EvalError::new(format!("index {i} hors limites (len {n})"), line));
            }
            items[j as usize] = v;
            Ok(Value::None)
        }
        other => Err(EvalError::new(
            format!("{} non assignable par index", other.type_name()),
            line,
        )),
    }
}

/// Appelle une valeur : builtin ou fonction utilisateur.
pub(crate) fn call_fn(
    ctx: &Ctx,
    env: &Env,
    f: Value,
    args: Vec<Value>,
    line: u32,
) -> Result<Value, EvalError> {
    call_fn_named(ctx, env, f, args, Vec::new(), line)
}

/// Appel avec arguments nommés (`f(x=1)`) — positionnels d'abord,
/// puis nommés liés par le bras Func (erreur sur builtin/lambda).
pub(crate) fn call_fn_named(
    ctx: &Ctx,
    env: &Env,
    f: Value,
    args: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
) -> Result<Value, EvalError> {
    // DX.2 — deadline `timeout(f, ms)` : vérifiée aux points de
    // contrôle (appel + boucle). Un load atomique ~1ns.
    if crate::deadline::hit() {
        return Err(EvalError::new("délai dépassé (timeout)", line));
    }
    // `sorted` accepte `key`/`reverse` en kwargs — routé vers
    // `hofs::sorted_named` (le builtin n'a pas de table de noms).
    if !named.is_empty()
        && matches!(&f, Value::Builtin(n) if *n == "sorted")
    {
        return crate::hofsort::sorted_named(&args, &named, ctx, env, line);
    }
    // Kwargs : Func, BoundFn (Closure) et Class les acceptent ; les
    // bras internes gèrent (lambda → erreur explicite).
    if !named.is_empty()
        && !matches!(
            f,
            Value::Func(_) | Value::Class(_) | Value::Closure(_)
        )
    {
        return Err(EvalError::new(
            format!("kwargs sur {}", f.type_name()),
            line,
        ));
    }
    match f {
        Value::Builtin(name) => {
            // FFI `foreign` : marshalling dynamique → appel natif.
            if let Some(r) = crate::ffcall::call_foreign(name, &args, line, ctx, env) {
                return r;
            }
            // HOF (map/filter/reduce/sorted+key) : ils rappellent du
            // code Juv → besoin du ctx, interceptés ici.
            if let Some(v) = crate::hofs::call_hof(name, &args, ctx, env, line)? {
                return Ok(v);
            }
            // I-4 PPS — `capable("tri", n, [specs])` : lie la 1re
            // impl disponible (c/python/node/wasm/ruby/php).
            if name == "capable" {
                let (Some(Value::Str(cap)), Some(Value::Int(n)), Some(Value::List(sp))) =
                    (args.first(), args.get(1), args.get(2))
                else {
                    return Err(EvalError::new(
                        "capable(cap, arité, [specs]) attendu",
                        line,
                    ));
                };
                let specs = sp.lock().unwrap().clone();
                return crate::caps::capable(env, cap, *n as usize, &specs, line);
            }
            // T1 — mémoire partagée nommée zéro-copie (segments
            // `shm_init/put/get` — visibles entre processus).
            if matches!(name, "shm_init" | "shm_put" | "shm_get"
                | "shm_getlist" | "shm_close" | "shm_refs" | "shm_free"
                | "shm_put_t" | "shm_get_t" | "shm_sweep"
                | "shm_tptr" | "shm_tinfo")
            {
                let Some(Value::Str(n)) = args.first() else {
                    return Err(EvalError::new(
                        format!("{name}(\"nom\", ..) attendu"),
                        line,
                    ));
                };
                let i = match args.get(1) {
                    Some(Value::Int(i)) => *i,
                    _ => 0,
                };
                return match name {
                    "shm_init" => crate::shm::init(n, i, line),
                    "shm_put" => match args.get(2) {
                        Some(Value::Int(v)) => {
                            crate::shmblk::put(n, i, *v, line)
                        }
                        Some(Value::List(xs)) => {
                            let xs = xs.lock().unwrap().clone();
                            crate::shmblk::put_blk(n, i, &xs, line)
                        }
                        _ => Err(EvalError::new(
                            "shm_put(nom, i, int|list<int>) attendu",
                            line,
                        )),
                    },
                    "shm_getlist" => crate::shmblk::get_blk(n, i, line),
                    "shm_put_t" => match args.get(2) {
                        Some(v) => crate::shmt::put_t(n, i, v, line),
                        _ => Err(EvalError::new(
                            "shm_put_t(nom, off, tenseur) attendu",
                            line,
                        )),
                    },
                    "shm_get_t" => crate::shmt2::get_t(n, i, line),
                    "shm_tptr" => crate::shmzt::tptr(n, i, line),
                    "shm_tinfo" => crate::shmzt::tinfo(n, i, line),
                    "shm_sweep" => crate::shmt::sweep(n, line),
                    "shm_close" => crate::shmblk::close(n, line),
                    "shm_refs" => crate::shmblk::refs(n, line),
                    "shm_free" => crate::shmblk::free(n, line),
                    _ => crate::shmblk::get(n, i, line),
                };
            }
            // T2 — mémoire wasm exposée : `wasm_read/write` sur
            // l'instance cachée (mémoire partagée avec les appels).
            if matches!(name, "wasm_read" | "wasm_write"
                | "wasm_setg" | "wasm_imp")
            {
                let Some(Value::Str(p)) = args.first() else {
                    return Err(EvalError::new(
                        format!("{name}(\"f.wasm\", off, ..) attendu"),
                        line,
                    ));
                };
                let off = match args.get(1) {
                    Some(Value::Int(i)) => *i,
                    _ => 0,
                };
                return match (name, args.get(2)) {
                    ("wasm_read", Some(Value::Int(l))) => {
                        crate::wasm::mem_read(p, off, *l, line)
                    }
                    ("wasm_write", Some(Value::Str(s))) => {
                        crate::wasm::mem_write(p, off, s, line)
                    }
                    ("wasm_setg", Some(v)) => {
                        let Some(Value::Str(n)) = args.get(1) else {
                            return Err(EvalError::new(
                                "wasm_setg(\"f.wasm\", \"nom\", v) attendu",
                                line,
                            ));
                        };
                        crate::wasm::set_global(p, n, v, line)
                    }
                    ("wasm_imp", Some(f)) => {
                        let Some(Value::Str(n)) = args.get(1) else {
                            return Err(EvalError::new(
                                "wasm_imp(\"f.wasm\", \"nom\", f) attendu",
                                line,
                            ));
                        };
                        crate::wasm::set_imp(p, n, f, line)
                    }
                    _ => Err(EvalError::new(
                        format!(
                            "{name}(\"f.wasm\", off, len|str) attendu"),
                        line,
                    )),
                };
            }
            // I-6 suite — `refondre("f")` : décristallise `f` —
            // retire la signature du cristal ET délie le natif.
            if name == "refondre" {
                let Some(Value::Str(n)) = args.first() else {
                    return Err(EvalError::new(
                        "refondre(\"nom\") attendu",
                        line,
                    ));
                };
                let was = crate::traces::refondre(n);
                juv_cgen::unregister(n);
                return Ok(Value::Bool(was));
            }
            // `o.k`/`o.k=v` JS (ingest) : dict/objet/liste agnostique,
            // getters/setters `get_k`/`set_k` compris.
            if name == "jget" || name == "jdel" || name == "jset"
                || name == "jadd" || name == "jtypeof" {
                return crate::jsprop::js_prop(ctx, env, name, &args, line);
            }
            // Builtins dépendant de l'état runtime (classes/objets)
            match name {
                "getattr" | "setattr" | "hasattr" => {
                    let (Some(Value::Object(o)), Some(Value::Str(n))) =
                        (args.first(), args.get(1))
                    else {
                        return Err(EvalError::new(
                            format!("{name}(objet, \"nom\", ..) attendu"),
                            line,
                        ));
                    };
                    let (class, fields) = ctx
                        .rt
                        .object(*o)
                        .ok_or_else(|| EvalError::new("objet inconnu", line))?;
                    match name {
                        "hasattr" => {
                            return Ok(Value::Bool(
                                fields.get_local(n).is_some()
                                    || crate::eval_class::class_member(
                                        ctx, class, n,
                                    )
                                    .is_some(),
                            ))
                        }
                        "setattr" => {
                            let v = args.get(2).cloned().ok_or_else(|| {
                                EvalError::new("setattr attend 3 args", line)
                            })?;
                            fields.set(n, v);
                            return Ok(Value::None);
                        }
                        _ => {
                            return crate::eval_class::obj_member(
                                ctx, *o, n, line,
                            );
                        }
                    }
                }
                "isinstance" => {
                    let (v, c) = two_args(name, &args, line)?;
                    return match (v, c) {
                        (Value::Object(o), Value::Class(c)) => {
                            Ok(Value::Bool(ctx.rt.is_instance(o, c)))
                        }
                        (_, Value::Class(_)) => Ok(Value::Bool(false)),
                        _ => Err(EvalError::new(
                            "isinstance(obj, Classe) attendu",
                            line,
                        )),
                    };
                }
                "type" => {
                    let v = one_arg(name, &args, line)?;
                    return Ok(match v {
                        Value::Object(o) => ctx
                            .rt
                            .object(o)
                            .map(|(c, _)| Value::Class(c))
                            .unwrap_or(Value::None),
                        other => Value::Str(other.type_name().into()),
                    });
                }
                // Dunder `str` : `def str(self)` personnalise l'affichage
                "str" | "print" => {
                    let has_obj = args.iter().any(|a| matches!(a, Value::Object(_)));
                    if has_obj {
                        let mut out = Vec::with_capacity(args.len());
                        for a in &args {
                            out.push(display_value(ctx, env, a, line)?);
                        }
                        return Ok(match name {
                            "str" => {
                                if let [v] = out.as_slice() {
                                    Value::Str(v.clone())
                                } else {
                                    return Err(EvalError::new(
                                        "str attend 1 arg",
                                        line,
                                    ));
                                }
                            }
                            _ => {
                                println!("{}", out.join(" "));
                                Value::None
                            }
                        });
                    }
                }
                _ => {}
            }
            call_builtin(name, &args).map_err(|m| EvalError::new(m, line))
        }
        Value::Closure(i) => {
            let _guard = DepthGuard::enter(line)?;
            let Some((params, body, cap)) = ctx.rt.closure_get(i) else {
                return Err(EvalError::new("closure expirée (graphe rechargé)", line));
            };
            match body {
                // `def` exécuté — même chemin qu'une Func, mais avec
                // l'env capturé comme home (portée lexicale réelle).
                crate::closures::ClosureBody::BoundFn(j) => {
                    // `state:` par instance : clé = fn|closure_idx.
                    call_func(
                        ctx,
                        env,
                        j,
                        args,
                        named,
                        line,
                        Some(cap),
                        j as u64 | ((i as u64 + 1) << 32),
                    )
                }
                crate::closures::ClosureBody::Memo => {
                    // `memoize(f)` — cache dict sur la clé
                    // debug-repr des args (voir hofx).
                    let Some(inner) = cap.get("__memo_f") else {
                        return Err(EvalError::new("memoize sans fn", line));
                    };
                    let Some(Value::Dict(cache)) = cap.get("__memo_c") else {
                        return Err(EvalError::new("memoize sans cache", line));
                    };
                    let key = format!("{args:?}");
                    if let Some(v) = cache.lock().unwrap().get(&crate::value::memo_key(&key)) {
                        return Ok(v.clone());
                    }
                    let v = call_fn(ctx, env, inner, args, line)?;
                    cache.lock().unwrap().insert(crate::value::memo_key(&key), v.clone());
                    return Ok(v);
                }
                crate::closures::ClosureBody::Lambda(body) => {
                    if !named.is_empty() {
                        return Err(EvalError::new("kwargs sur lambda", line));
                    }
                    if args.len() != params.len() {
                        return Err(EvalError::new(
                            format!(
                                "lambda attend {} args, reçu {}",
                                params.len(),
                                args.len()
                            ),
                            line,
                        ));
                    }
                    // Portée lexicale : le corps s'évalue dans l'env
                    // CAPTURÉ.
                    let scope = cap.child();
                    for (p, a) in params.iter().zip(args) {
                        scope.set(p, a);
                    }
                    match eval_expr(ctx, &scope, body) {
                        // `expr?` atteint la frontière de la lambda → none
                        Err(e) if e.propagate => Ok(Value::None),
                        r => r,
                    }
                }
            }
        }
        Value::Func(i) => {
            // Même comptage de garde que le bras Closure : deux
            // entrées par niveau (ici + `call_func_in`) — sinon la
            // récursion non-terminale déborde la pile avant 5000.
            let _guard = DepthGuard::enter(line)?;
            call_func(ctx, env, i, args, named, line, None, i as u64)
        }
        Value::Class(i) => {
            // `C(args)` — instanciation (+ init si défini)
            crate::eval_class::instantiate(ctx, env, i, args, named, line)
        }
        // handle d'objet distant → `__call__` sur le worker (M7)
        Value::Dict(d) => match crate::fobj::call_method(
            &Value::Dict(d), "__call__", &args, &named, line,
        ) {
            Some(r) => r,
            None => Err(EvalError::new("dict non appelable", line)),
        },
        other => Err(EvalError::new(
            format!("{} non appelable", other.type_name()),
            line,
        )),
    }
}

/// `return f(args)` où `f` est une fn NOMMÉE (C6 suite — TCO
/// mutuelle) → `TailCall` : `call_func_in` reboucle SUR LA CIBLE
/// au lieu d'empiler — f↔g à pile constante. Cibles : `Func(i)`
/// (fn de module) ou `Closure` BoundFn (env capturé emporté) ;
/// args positionnels uniquement (Spread/Kwarg → éval normale).
fn try_tailcall(
    ctx: &Ctx,
    env: &Env,
    func: NodeId,
    args: &[NodeId],
) -> Result<Option<Flow>, EvalError> {
    let NodeKind::Ident(n) = ctx.g.kind(func) else {
        return Ok(None);
    };
    let mut tc = match env.get(n) {
        Some(Value::Func(i)) => crate::error::TC {
            i,
            home: None,
            skey: i as u64,
            args: Vec::new(),
        },
        Some(Value::Closure(ci)) => match ctx.rt.closure_get(ci) {
            Some((_, crate::closures::ClosureBody::BoundFn(j), cap)) => {
                crate::error::TC {
                    i: j,
                    home: Some(cap),
                    skey: j as u64 | ((ci as u64 + 1) << 32),
                    args: Vec::new(),
                }
            }
            _ => return Ok(None),
        },
        _ => return Ok(None),
    };
    for a in args {
        match ctx.g.kind(*a) {
            NodeKind::Spread(_) | NodeKind::Kwarg { .. } | NodeKind::KwSpread(_) => {
                return Ok(None)
            }
            _ => tc.args.push(eval_expr(ctx, env, *a)?),
        }
    }
    Ok(Some(Flow::TailCall(Box::new(tc))))
}

/// Nom de signature pour la trace : liste homogène → `list<int>` /
/// `list<float>` / `list<bool>` / `list<str>`, sinon `"list"` ;
/// set homogène → `set<int>`/`set<str>` ; dict à clés et valeurs
/// homogènes → `dict<int|str,int|float>` ; sinon `"set"`/`"dict"`.
fn sig_name(v: &Value) -> &'static str {
    if let Value::Set(s) = v {
        let it = s.lock().unwrap();
        let Some(first) = it.iter().next() else { return "set" };
        let k = first.to_value().type_name();
        return match k {
            "int" if it.iter().all(|x| matches!(x, juv_rt::RtKey::Int(_))) => {
                "set<int>"
            }
            "str" if it.iter().all(|x| matches!(x, juv_rt::RtKey::Str(_))) => {
                "set<str>"
            }
            _ => "set",
        };
    }
    if let Value::Dict(d) = v {
        let it = d.lock().unwrap();
        // Dict dont les clés str = un layout `foreign struct`
        // déclaré → signature `struct:Nom` (ABI pointeur).
        if !it.is_empty()
            && it.keys()
                .all(|k| matches!(k, juv_rt::RtKey::Str(_)))
        {
            let keys: std::collections::BTreeSet<&str> = it
                .keys()
                .map(|k| match k {
                    juv_rt::RtKey::Str(s) => s.as_str(),
                    _ => "",
                })
                .collect();
            if let Some((sn, _)) = juv_cgen::struct_for_keys(&keys) {
                return Box::leak(
                    format!("struct:{sn}").into_boxed_str(),
                );
            }
        }
        let Some((k0, v0)) = it.iter().next() else { return "dict" };
        let (kn, vn) = (k0.to_value().type_name(), v0.type_name());
        if !it.iter().all(|(k, x)| {
            k.to_value().type_name() == kn && x.type_name() == vn
        }) {
            return "dict";
        }
        return match (kn, vn) {
            ("int", "int") => "dict<int,int>",
            ("int", "float") => "dict<int,float>",
            ("int", "str") => "dict<int,str>",
            ("int", "bool") => "dict<int,bool>",
            ("str", "int") => "dict<str,int>",
            ("str", "float") => "dict<str,float>",
            ("str", "str") => "dict<str,str>",
            ("str", "bool") => "dict<str,bool>",
            _ => "dict",
        };
    }
    let Value::List(l) = v else {
        return v.type_name();
    };
    let it = l.lock().unwrap();
    if it.is_empty() {
        return "list";
    }
    let first = it[0].type_name();
    if it.iter().all(|x| x.type_name() == first) {
        match first {
            "int" => "list<int>",
            "float" => "list<float>",
            "bool" => "list<bool>",
            "str" => "list<str>",
            _ => "list",
        }
    } else {
        "list"
    }
}

/// Cœur d'appel d'une fonction utilisateur : traces, arité, liaison
/// positionnels/nommés/défauts/*rest, exécution du corps.
/// `home` : env capturé forcé (BoundFn — `def` imbriqué) ; sinon
/// `home_of` (fn de module) puis env appelant.
fn call_func(
    ctx: &Ctx,
    env: &Env,
    i: u32,
    args: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
    home: Option<Env>,
    skey: u64,
) -> Result<Value, EvalError> {
    let fd = &ctx.fns[i as usize];
    // E2 : chemin rapide — fn compilable + appel positionnel + pas
    // d'impl native → la VM exécute sans payer le préambule (sig,
    // contrats, scope). `compile` refuse les fns à contrats/state/
    // générateurs → elles gardent le chemin complet ci-dessous.
    // Signatures/preuves comptées à la demande (ACTIVE/PON).
    if crate::vm::enabled()
        && named.is_empty()
        && juv_cgen::native_sig(&fd.name).is_none()
        && !crate::traces::crystal_known(&fd.name)
    {
        if let Some(c) = crate::vm::compiled(ctx, i, env)
            .filter(|c| args.len() <= c.nslots as usize)
        {
            // Garde de profondeur aussi : la récursion mixte
            // VM↔interpréteur passe par ici à chaque hop.
            let _g = DepthGuard::enter(line)?;
            let fenv = home.as_ref().unwrap_or(&c.home);
            let r = crate::vm::run_compiled(ctx, fenv, c, &args, line);
            if crate::traces::tracing() || crate::traces::proofs_on() {
                let sig =
                    args.iter().map(sig_name).collect::<Vec<_>>().join(",");
                crate::traces::record_call(&fd.name, sig.clone());
                match &r {
                    Ok(_) => crate::traces::record_proof(&fd.name, &sig),
                    Err(e) if !e.propagate => {
                        crate::traces::record_err(&fd.name, &sig, err_kind(e))
                    }
                    _ => {}
                }
            }
            return r;
        }
    }
    // I-6/M6 : à la sortie de l'appel, la signature observée devient
    // une preuve (succès) ou une arête causale d'erreur (échec) —
    // comptés dans `.gspdb` sous `juv trace` uniquement.
    let name = fd.name.clone();
    let sig: String = args
        .iter()
        .map(sig_name)
        .collect::<Vec<_>>()
        .join(",");
    let r = call_func_in(ctx, env, i, args, named, line, home, skey, &sig);
    match &r {
        Ok(_) => crate::traces::record_proof(&name, &sig),
        Err(e) if !e.propagate => {
            crate::traces::record_err(&name, &sig, err_kind(e))
        }
        _ => {}
    }
    r
}

/// Genre d'erreur pour les arêtes causales — `e.msg` (le message
/// métier, sans le préfixe « ligne N : »), premier segment borné.
fn err_kind(e: &EvalError) -> String {
    let k = e.msg.split([':', '—', '\n']).next().unwrap_or("err");
    k.chars().take(32).collect::<String>().replace('|', "/")
}

fn call_func_in(
    ctx: &Ctx,
    env: &Env,
    i: u32,
    args: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
    home: Option<Env>,
    skey: u64,
    sig: &str,
) -> Result<Value, EvalError> {
    // Garde anti stack-overflow : profondeur d'appels bornée.
    // Compteur thread-local → correct aussi en éval parallèle.
    let _guard = DepthGuard::enter(line)?;
    // Trampoline TCO mutuelle : `return f(args)` → `TC` → reboucle
    // ICI sur la cible — pile Rust constante (f↔g compris).
    let mut cur = crate::error::TC { i, home, skey, args };
    let mut cur_named = named;
    let mut isig = sig.to_string();
    loop {
        match frame(ctx, env, &cur, &cur_named, line, &isig)? {
            Step::Done(v) => return Ok(v),
            Step::Hop(t) => {
                isig =
                    t.args.iter().map(sig_name).collect::<Vec<_>>().join(",");
                cur_named = Vec::new();
                cur = *t;
            }
        }
    }
}

/// Une itération du trampoline TCO : exécute l'appel `cur` (trace,
/// déopt, dispatch natif, contrats, corps). `Hop` = la fn s'est
/// terminée par un appel terminal → la cible devient `cur`.
enum Step {
    Done(Value),
    Hop(Box<crate::error::TC>),
}

fn frame(
    ctx: &Ctx,
    env: &Env,
    cur: &crate::error::TC,
    cur_named: &[(String, Value)],
    line: u32,
    sig: &str,
) -> Result<Step, EvalError> {
    let i = cur.i;
    let fd = &ctx.fns[i as usize];
    let args = &cur.args;
    let home = &cur.home;
    let skey = cur.skey;
    // Trace I-6 : signature observée (cristallisation future) —
    // les listes homogènes portent leur élément (`list<int>`…).
    // (`sig` calculé par l'enveloppe `call_func` — preuve/erreur.)
    crate::traces::record_call(&fd.name, sig.to_string());
    // Mode cristal (C9 douce) : fn monomorphe + signature inconnue
    // → déopt : l'appel continue interprété et la trace s'élargit
    // (la fn devient polymorphe — re-cristallisation future).
    if let Some(m) = crate::traces::check_crystal(&fd.name, &sig, line) {
        crate::traces::note_deopt(&fd.name, &sig);
        eprintln!("[déopt] {m}");
    }
    // E2 : fn cristallisée compilée en C — appel natif si les args
    // matchent la signature (Int valeur, Bool 0/1, Float bit-pattern,
    // liste homogène → pointeur sur buffer `[len | data]` préparé
    // ici — ABI int64_t universelle) ; sinon interprété (déopt C9).
    if let Some((kinds, ret)) = juv_cgen::native_sig(&fd.name) {
        if kinds.len() == args.len() {
            // Buffers `[err|len|cap|data]` — `spills` les garde
            // vivants ; `lists` = (arg, spill) pour le write-back ;
            // `grow` = capacité supplémentaire demandée par `err=2`
            // (push au-delà de cap → buffer agrandi, appel rejoué —
            // sûr car les listes Juv ne sont écrites qu'au succès).
            let mut grow = vec![0usize; args.len()];
            let mut attempt = 0usize;
            // Hors de la boucle : le buffer retourné (`r` = ptr) doit
            // rester vivant jusqu'au décodage du retour. `cstrs`
            // garde les `char*` des params str vivants pendant l'appel.
            let mut spills: Vec<Vec<i64>> = Vec::new();
            let mut cstrs: Vec<std::ffi::CString> = Vec::new();
            let r = 'native: loop {
                attempt += 1;
                spills.clear();
                cstrs.clear();
                let mut lists: Vec<(usize, usize)> = Vec::new();
                let mut bits = Vec::with_capacity(args.len());
                let ok = args
                    .iter()
                    .zip(kinds.iter())
                    .enumerate()
                    .all(|(ai, (v, k))| {
                        use juv_cgen::Ty as T;
                        match (v, k) {
                            (Value::Int(i), T::Int) => {
                                bits.push(*i);
                                true
                            }
                            (Value::Bool(b), T::Bool) => {
                                bits.push(*b as i64);
                                true
                            }
                            (Value::Float(f), T::Float) => {
                                bits.push(f.to_bits() as i64);
                                true
                            }
                            (Value::Str(s), T::CStr) => {
                                let Ok(c) =
                                    std::ffi::CString::new(s.as_str())
                                else {
                                    return false; // NUL interne → déopt
                                };
                                cstrs.push(c);
                                bits.push(
                                    cstrs.last().unwrap().as_ptr() as i64,
                                );
                                true
                            }
                            (Value::List(l), T::ListI | T::ListF | T::ListB | T::ListS) => {
                                let want_f = matches!(k, T::ListF);
                                let want_b = matches!(k, T::ListB);
                                let want_s = matches!(k, T::ListS);
                                let it = l.lock().unwrap();
                                let conv = |x: &Value| match x {
                                    Value::Int(i) if !want_f && !want_b && !want_s => {
                                        Some(*i)
                                    }
                                    Value::Float(f) if want_f => {
                                        Some(f.to_bits() as i64)
                                    }
                                    Value::Bool(b) if want_b => {
                                        Some(*b as i64)
                                    }
                                    // `list<str>` : slot = `char*`.
                                    Value::Str(s) if want_s => {
                                        std::ffi::CString::new(s.as_str())
                                            .ok()
                                            .map(|c| {
                                                cstrs.push(c);
                                                cstrs.last().unwrap()
                                                    .as_ptr() as i64
                                            })
                                    }
                                    _ => None,
                                };
                                let Some(data) =
                                    it.iter().map(conv).collect::<Option<Vec<_>>>()
                                else {
                                    return false;
                                };
                                let len = data.len();
                                let cap = len * 2 + 64 + grow[ai];
                                let mut b = Vec::with_capacity(3 + cap);
                                b.push(0);
                                b.push(len as i64);
                                b.push(cap as i64);
                                b.extend(data);
                                lists.push((ai, spills.len()));
                                spills.push(b);
                                bits.push(
                                    spills.last().unwrap().as_ptr() as i64
                                );
                                true
                            }
                            // `set<int>`/`set<str>` — même buffer
                            // `[err|len|cap|data]` (lecture seule :
                            // pas de write-back ni de croissance).
                            (Value::Set(s), T::SetI | T::SetS) => {
                                let want_s = matches!(k, T::SetS);
                                let it = s.lock().unwrap();
                                let Some(data) = it
                                    .iter()
                                    .map(|x| match x {
                                        juv_rt::RtKey::Int(i) if !want_s => {
                                            Some(*i)
                                        }
                                        juv_rt::RtKey::Str(t) if want_s => {
                                            std::ffi::CString::new(t.as_str())
                                                .ok()
                                                .map(|c| {
                                                    cstrs.push(c);
                                                    cstrs.last().unwrap()
                                                        .as_ptr() as i64
                                                })
                                        }
                                        _ => None,
                                    })
                                    .collect::<Option<Vec<_>>>()
                                else {
                                    return false;
                                };
                                let len = data.len();
                                let mut b = Vec::with_capacity(3 + len);
                                b.push(0);
                                b.push(len as i64);
                                b.push(len as i64);
                                b.extend(data);
                                spills.push(b);
                                bits.push(
                                    spills.last().unwrap().as_ptr() as i64
                                );
                                true
                            }
                            // `dict<K,V>` — buffer paires entrelacées
                            // `[err|len|cap | k0,v0,…]` (cap = paires).
                            (Value::Dict(d), t)
                                if juv_cgen::dkv(*t).is_some() =>
                            {
                                let key_s = matches!(
                                    k,
                                    T::DSI | T::DSF | T::DSS | T::DSB
                                );
                                let val_f = matches!(k, T::DIF | T::DSF);
                                let val_s = matches!(k, T::DIS | T::DSS);
                                let val_b = matches!(k, T::DIB | T::DSB);
                                let it = d.lock().unwrap();
                                let Some(data) = it
                                    .iter()
                                    .map(|(kk, vv)| {
                                        let kb = match kk {
                                            juv_rt::RtKey::Int(i) if !key_s => {
                                                Some(*i)
                                            }
                                            juv_rt::RtKey::Str(t) if key_s => {
                                                std::ffi::CString::new(
                                                    t.as_str(),
                                                )
                                                .ok()
                                                .map(|c| {
                                                    cstrs.push(c);
                                                    cstrs.last().unwrap()
                                                        .as_ptr() as i64
                                                })
                                            }
                                            _ => None,
                                        }?;
                                        let vb = match vv {
                                            Value::Int(i)
                                                if !val_f && !val_s && !val_b =>
                                            {
                                                Some(*i)
                                            }
                                            Value::Bool(b) if val_b => {
                                                Some(*b as i64)
                                            }
                                            Value::Float(f) if val_f => {
                                                Some(f.to_bits() as i64)
                                            }
                                            Value::Str(s) if val_s => {
                                                std::ffi::CString::new(
                                                    s.as_str(),
                                                )
                                                .ok()
                                                .map(|c| {
                                                    cstrs.push(c);
                                                    cstrs.last().unwrap()
                                                        .as_ptr() as i64
                                                })
                                            }
                                            _ => None,
                                        }?;
                                        Some([kb, vb])
                                    })
                                    .collect::<Option<Vec<_>>>()
                                else {
                                    return false;
                                };
                                let len = data.len();
                                let cap = len * 2 + 64 + grow[ai];
                                let mut b = Vec::with_capacity(3 + 2 * cap);
                                b.push(0);
                                b.push(len as i64);
                                b.push(cap as i64);
                                for p in data {
                                    b.extend(p);
                                }
                                lists.push((ai, spills.len()));
                                spills.push(b);
                                bits.push(
                                    spills.last().unwrap().as_ptr() as i64
                                );
                                true
                            }
                            // `struct:Nom` — buffer `[err | champs…]`
                            // (ptr passé = base+1 — même convention
                            // d'index que le marshalling foreign).
                            (Value::Dict(d), T::Struct(_)) => {
                                let Ok(fs) = crate::ffstruct::marshal_struct(
                                    &fd.name, d, &mut cstrs, line,
                                ) else {
                                    return false;
                                };
                                let mut b = Vec::with_capacity(1 + fs.len());
                                b.push(0);
                                b.extend(fs);
                                lists.push((ai, spills.len()));
                                spills.push(b);
                                bits.push(unsafe {
                                    spills.last().unwrap().as_ptr().add(1)
                                } as i64);
                                true
                            }
                            _ => false,
                        }
                    });
                if !ok {
                    break 'native None;
                }
                let Some(r) = juv_cgen::native_call(&fd.name, &bits)
                else {
                    break 'native None;
                };
                match lists.iter().find_map(|&(ai, si)| {
                    match spills[si][0] {
                        0 => None,
                        e => Some((ai, e)),
                    }
                }) {
                    Some((ai, 1)) => {
                        let m = if matches!(
                            kinds[ai],
                            juv_cgen::Ty::DII
                                | juv_cgen::Ty::DIF
                                | juv_cgen::Ty::DSI
                                | juv_cgen::Ty::DSF
                        ) {
                            "clé absente (code natif)"
                        } else {
                            "index hors limites (code natif)"
                        };
                        return Err(EvalError::new(m, line));
                    }
                    Some((ai, 2)) if attempt < 3 => {
                        grow[ai] = grow[ai] * 8 + 128;
                        continue 'native;
                    }
                    Some((_, 2)) => {
                        return Err(EvalError::new(
                            "push : capacité du buffer natif dépassée",
                            line,
                        ));
                    }
                    _ => {}
                }
                // Contrats natifs (M6) : le code C a posé `juv_err`
                // (3 = `requires`, 4 = `ensures`) avant de retourner.
                match juv_cgen::last_err() {
                    0 => {}
                    3 => {
                        return Err(EvalError::new(
                            format!(
                                "contrat 'requires' violé dans '{}' (code natif)",
                                fd.name
                            ),
                            line,
                        ));
                    }
                    4 => {
                        return Err(EvalError::new(
                            format!(
                                "contrat 'ensures' violé dans '{}' (code natif)",
                                fd.name
                            ),
                            line,
                        ));
                    }
                    5 => {
                        return Err(EvalError::new(
                            "débordement i64 (neg) (code natif)",
                            line,
                        ));
                    }
                    9 => {
                        return Err(EvalError::new(
                            "récursion trop profonde (max 5000) (code natif)",
                            line,
                        ));
                    }
                    _ => {}
                }
                // Write-back : len/data du buffer → liste Juv. Le C a
                // pu écrire au-delà du `len` Rust (push) → lecture
                // brute dans la capacité du spill, pas `Vec::index`.
                // Dicts : paires entrelacées `[k0,v0,k1,v1,…]` (cap en
                // paires) — reconstruit la `BTreeMap` entière.
                for &(ai, si) in &lists {
                    let b = &spills[si];
                    let cap = b.capacity();
                    let raw = unsafe {
                        std::slice::from_raw_parts(b.as_ptr(), cap)
                    };
                    // `struct:Nom` — buffer `[err | champs…]` :
                    // réécrit chaque champ dans le dict (`char*`
                    // str décodé avant le drop de `cstrs`).
                    if let (Value::Dict(d), juv_cgen::Ty::Struct(sn)) =
                        (&args[ai], kinds[ai])
                    {
                        if let Some(fs) = juv_cgen::struct_fields(sn) {
                            let mut it = d.lock().unwrap();
                            for (j, (f, t)) in fs.iter().enumerate() {
                                let slot = raw[1 + j];
                                let v = match t {
                                    juv_cgen::Ty::Float => Value::Float(
                                        f64::from_bits(slot as u64),
                                    ),
                                    juv_cgen::Ty::Bool => {
                                        Value::Bool(slot != 0)
                                    }
                                    // `char*` écrit par le natif —
                                    // décodé tant que `cstrs` vit.
                                    juv_cgen::Ty::CStr => unsafe {
                                        if slot == 0 {
                                            continue;
                                        }
                                        Value::Str(
                                            std::ffi::CStr::from_ptr(
                                                slot as *const _,
                                            )
                                            .to_string_lossy()
                                            .into_owned(),
                                        )
                                    },
                                    _ => Value::Int(slot),
                                };
                                it.insert(juv_rt::RtKey::Str(f.clone()), v);
                            }
                        }
                        continue;
                    }
                    if let Value::Dict(d) = &args[ai] {
                        let val_f = matches!(
                            kinds[ai],
                            juv_cgen::Ty::DIF | juv_cgen::Ty::DSF
                        );
                        let val_s = matches!(
                            kinds[ai],
                            juv_cgen::Ty::DIS | juv_cgen::Ty::DSS
                        );
                        let val_b = matches!(
                            kinds[ai],
                            juv_cgen::Ty::DIB | juv_cgen::Ty::DSB
                        );
                        let key_s = matches!(
                            kinds[ai],
                            juv_cgen::Ty::DSI
                                | juv_cgen::Ty::DSF
                                | juv_cgen::Ty::DSS
                                | juv_cgen::Ty::DSB
                        );
                        let nl =
                            (raw[1].max(0) as usize).min((cap - 3) / 2);
                        let mut it = d.lock().unwrap();
                        it.clear();
                        for j in 0..nl {
                            let k = raw[3 + 2 * j];
                            let v = raw[4 + 2 * j];
                            let key = if key_s {
                                juv_rt::RtKey::Str(unsafe {
                                    std::ffi::CStr::from_ptr(k as *const _)
                                }
                                .to_string_lossy()
                                .into_owned())
                            } else {
                                juv_rt::RtKey::Int(k)
                            };
                            let val = if val_f {
                                Value::Float(f64::from_bits(v as u64))
                            } else if val_s {
                                Value::Str(unsafe {
                                    std::ffi::CStr::from_ptr(
                                        v as *const _,
                                    )
                                }
                                .to_string_lossy()
                                .into_owned())
                            } else if val_b {
                                Value::Bool(v != 0)
                            } else {
                                Value::Int(v)
                            };
                            it.insert(key, val);
                        }
                        continue;
                    }
                    let Value::List(l) = &args[ai] else {
                        continue;
                    };
                    let nl = (raw[1].max(0) as usize).min(cap - 3);
                    let mut it = l.lock().unwrap();
                    it.clear();
                    it.extend((0..nl).map(|j| match kinds[ai] {
                        juv_cgen::Ty::ListF => {
                            Value::Float(f64::from_bits(raw[3 + j] as u64))
                        }
                        juv_cgen::Ty::ListB => Value::Bool(raw[3 + j] != 0),
                        juv_cgen::Ty::ListS => unsafe {
                            Value::Str(
                                std::ffi::CStr::from_ptr(
                                    raw[3 + j] as *const _,
                                )
                                .to_string_lossy()
                                .into_owned(),
                            )
                        },
                        _ => Value::Int(raw[3 + j]),
                    }));
                }
                break 'native Some(r);
            };
            if let Some(r) = r {
                use juv_cgen::Ty;
                return Ok(Step::Done(match ret {
                    Ty::Int => Value::Int(r),
                    Ty::Bool => Value::Bool(r != 0),
                    Ty::Float => Value::Float(f64::from_bits(r as u64)),
                    // Retour de liste : `r` = ptr buffer `[err|len|cap|data]`.
                    t @ (Ty::ListI | Ty::ListF | Ty::ListB | Ty::ListS) => {
                        let b = r as *const i64;
                        let (err, len, cap) =
                            unsafe { (*b, *b.add(1), *b.add(2)) };
                        if err != 0 {
                            return Err(EvalError::new(
                                "index hors limites (code natif)",
                                line,
                            ));
                        }
                        let len = len.clamp(0, cap.max(0)) as usize;
                        let d = unsafe {
                            std::slice::from_raw_parts(b.add(3), len)
                        };
                        Value::list(
                            d.iter()
                                .map(|&v| match t {
                                    Ty::ListF => {
                                        Value::Float(f64::from_bits(v as u64))
                                    }
                                    Ty::ListB => Value::Bool(v != 0),
                                    Ty::ListS => unsafe {
                                        Value::Str(
                                            std::ffi::CStr::from_ptr(
                                                v as *const _,
                                            )
                                            .to_string_lossy()
                                            .into_owned(),
                                        )
                                    },
                                    _ => Value::Int(v),
                                })
                                .collect(),
                        )
                    }
                    // Retour dict : `r` = ptr `[err|len|cap|k0,v0,…]`
                    // (cap en paires) → `BTreeMap` frais.
                    t if juv_cgen::dkv(t).is_some() => {
                        let b = r as *const i64;
                        let (err, len, cap) =
                            unsafe { (*b, *b.add(1), *b.add(2)) };
                        if err != 0 {
                            return Err(EvalError::new(
                                "clé absente (code natif)",
                                line,
                            ));
                        }
                        let len =
                            (len.clamp(0, cap.max(0)) as usize).min(2048);
                        let (ks, vf, vs, vb) = (
                            matches!(
                                t,
                                Ty::DSI | Ty::DSF | Ty::DSS | Ty::DSB
                            ),
                            matches!(t, Ty::DIF | Ty::DSF),
                            matches!(t, Ty::DIS | Ty::DSS),
                            matches!(t, Ty::DIB | Ty::DSB),
                        );
                        let mut m = std::collections::BTreeMap::new();
                        for j in 0..len {
                            let (k, v) = unsafe {
                                (*b.add(3 + 2 * j), *b.add(4 + 2 * j))
                            };
                            let key = if ks {
                                juv_rt::RtKey::Str(unsafe {
                                    std::ffi::CStr::from_ptr(
                                        k as *const _,
                                    )
                                }
                                .to_string_lossy()
                                .into_owned())
                            } else {
                                juv_rt::RtKey::Int(k)
                            };
                            m.insert(
                                key,
                                if vf {
                                    Value::Float(f64::from_bits(
                                        v as u64,
                                    ))
                                } else if vs {
                                    Value::Str(unsafe {
                                        std::ffi::CStr::from_ptr(
                                            v as *const _,
                                        )
                                    }
                                    .to_string_lossy()
                                    .into_owned())
                                } else if vb {
                                    Value::Bool(v != 0)
                                } else {
                                    Value::Int(v)
                                },
                            );
                        }
                        Value::dict(m)
                    }
                    // Retour set : `r` = ptr `[err|len|cap|data]`.
                    t @ (Ty::SetI | Ty::SetS) => {
                        let b = r as *const i64;
                        let (err, len, cap) =
                            unsafe { (*b, *b.add(1), *b.add(2)) };
                        if err != 0 {
                            return Err(EvalError::new(
                                "index hors limites (code natif)",
                                line,
                            ));
                        }
                        let len =
                            (len.clamp(0, cap.max(0)) as usize).min(4096);
                        let s = unsafe {
                            std::slice::from_raw_parts(b.add(3), len)
                        };
                        Value::set(
                            s.iter()
                                .map(|&v| {
                                    if t == Ty::SetS {
                                        juv_rt::RtKey::Str(unsafe {
                                            std::ffi::CStr::from_ptr(
                                                v as *const _,
                                            )
                                        }
                                        .to_string_lossy()
                                        .into_owned())
                                    } else {
                                        juv_rt::RtKey::Int(v)
                                    }
                                })
                                .collect(),
                        )
                    }
                    // `-> str` : `r` = `char*` → copie en String Juv.
                    Ty::CStr => unsafe {
                        Value::Str(
                            std::ffi::CStr::from_ptr(r as *const _)
                                .to_string_lossy()
                                .into_owned(),
                        )
                    },
                    _ => Value::None,
                }));
            }
        }
    }
    // M6 — partition du corps : `requires:`/`ensures:`/`state:` sont
    // extraits (blocs en tête de def seulement) ; `normal` = corps.
    let mut reqs: Vec<&Vec<NodeId>> = Vec::new();
    let mut enss: Vec<&Vec<NodeId>> = Vec::new();
    let mut stas: Vec<&Vec<NodeId>> = Vec::new();
    let mut normal: Vec<NodeId> = Vec::new();
    for s in fd.body.iter() {
        match ctx.g.kind(*s) {
            NodeKind::Requires(b) => reqs.push(b),
            NodeKind::Ensures(b) => enss.push(b),
            NodeKind::State(b) => stas.push(b),
            _ => normal.push(*s),
        }
    }
    let cur_args = &cur.args;
    // E2 suite : `juv run --vm` + fn compilable + appel simple →
    // machine à pile ; sinon chemin normal (interpréteur/TCO).
    // Les fns arrivent comme `Closure(BoundFn)` (chaque `def` lie
    // son home) — pas de filtre sur skey : la VM compile par index
    // fn et reçoit `home` (= env capturé) pour les globales.
    if crate::vm::enabled() && cur_named.is_empty() && stas.is_empty() {
        if let Some(r) = crate::vm::call_vm(
            ctx,
            i,
            cur_args,
            &home.clone().or_else(|| ctx.rt.home_of(i)).unwrap_or_else(|| env.child()),
            line,
        )
        {
            return r.map(Step::Done);
        }
    }
    let home_env = home.clone().or_else(|| ctx.rt.home_of(i));
        // `state:` → env persistant intercalé entre scope et home :
        // les liaisons survivent aux appels (initialisé une fois).
        let (scope, state_init) = if stas.is_empty() {
            (
                home_env.map(|h| h.child()).unwrap_or_else(|| env.child()),
                None,
            )
        } else {
            let parent = home_env.as_ref().unwrap_or(env);
            let (senv, need) = ctx.rt.state_env(skey, parent);
            (senv.child(), if need { Some(senv) } else { None })
        };
        {
            let mut bound = vec![false; fd.params.len()];
            // Arité : [n_req, n_params] — format de message historique.
            let n_req = fd
                .defaults
                .iter()
                .position(|d| d.is_some())
                .unwrap_or(fd.params.len());
            let arity_err = |got: usize| {
                EvalError::new(
                    format!(
                        "'{}' attend {}..{} args, reçu {}",
                        fd.name,
                        n_req,
                        fd.params.len(),
                        got
                    ),
                    line,
                )
            };
            // 1) Positionnels → params[0..], l'excès → *rest.
            let mut rest: Vec<Value> = Vec::new();
            for (ai, a) in cur_args.iter().enumerate() {
                if ai < fd.params.len() {
                    scope.set(&fd.params[ai], a.clone());
                    bound[ai] = true;
                } else if fd.star.is_some() {
                    rest.push(a.clone());
                } else {
                    return Err(arity_err(cur_args.len()));
                }
            }
            // 2) Nommés → param du même nom non encore lié ; les
            // inconnus → `**kw` (dict) si la fn le déclare.
            let mut kw_extra: Vec<(String, Value)> = Vec::new();
            for (n, v) in cur_named {
                match fd.params.iter().position(|p| p == n) {
                    Some(idx) if bound[idx] => {
                        return Err(EvalError::new(
                            format!("'{n}' déjà passé à '{}'", fd.name),
                            line,
                        ));
                    }
                    Some(idx) => {
                        scope.set(&fd.params[idx], v.clone());
                        bound[idx] = true;
                    }
                    None if fd.kw.is_some() => {
                        kw_extra.push((n.clone(), v.clone()));
                    }
                    None => {
                        return Err(EvalError::new(
                            format!("paramètre '{n}' inconnu de '{}'", fd.name),
                            line,
                        ));
                    }
                }
            }
            // 3) Paramètres omis → défaut évalué dans le scope (peut
            // référencer les params déjà liés : `def f(a, b=a)`).
            for (i, def) in fd.defaults.iter().enumerate() {
                if !bound[i] {
                    match def {
                        Some(d) => {
                            scope.set(&fd.params[i], eval_expr(ctx, &scope, *d)?);
                            bound[i] = true;
                        }
                        None => {
                            return Err(arity_err(bound.iter().filter(|b| **b).count()));
                        }
                    }
                }
            }
            // 4) `*rest` — toujours lié (liste vide si rien en trop).
            if let Some(s) = &fd.star {
                scope.set(s, Value::list(rest));
            }
            // 5) `**kw` — dict des kwargs en trop (vide par défaut).
            if let Some(k) = &fd.kw {
                let mut m = std::collections::BTreeMap::new();
                for (n, v) in kw_extra {
                    m.insert(juv_rt::RtKey::Str(n), v);
                }
                scope.set(k, Value::dict(m));
            }
            // M6 — `state:` : exécuté UNE fois, dans l'env persistant
            // (pas le scope d'appel — il ne verrait pas les params).
            if let Some(senv) = state_init {
                for b in &stas {
                    for s in b.iter() {
                        run_stmt(ctx, &senv, *s)?;
                    }
                }
                ctx.rt.mark_state_init(skey);
            }
            // M6 — `requires:` : re-vérifié à CHAQUE itération (args
            // du trampoline = contrat appliqué aux nouveaux args).
            for b in &reqs {
                for s in b.iter() {
                    match run_stmt(ctx, &scope, *s)? {
                        Flow::Normal(v) if !v.truthy() => {
                            return Err(EvalError::new(
                                format!("contrat 'requires' violé dans '{}'", fd.name),
                                line,
                            ));
                        }
                        Flow::Normal(_) => {}
                        Flow::TailCall(ta) => return Ok(Step::Hop(ta)),
                        Flow::Return(v) => return Ok(Step::Done(v)),
                        _ => {
                            return Err(EvalError::new(
                                "break/continue dans un contrat",
                                line,
                            ))
                        }
                    }
                }
            }
            // Générateur eager : baseline de yields AVANT le corps —
            // les yields internes sont drainés en liste de retour.
            let base = ctx.rt.yields_len();
            match run_block(ctx, &scope, &normal) {
                // `expr?` : none propage → la fonction retourne none
                Err(e) if e.propagate => return Ok(Step::Done(Value::None)),
                // M6 suite — arête causale : l'erreur emporte la
                // chaîne d'appels (`boom ← g ← f`) — les frames
                // traversées s'ajoutent à chaque propagation.
                Err(mut e) => {
                    e.msg = format!("{} ← {}", e.msg, fd.name);
                    return Err(e);
                }
                Ok(flow) => {
                    // TCO : appel terminal vers soi-même → reboucle
                    // avec les nouveaux args (frame constant).
                    if let Flow::TailCall(ta) = flow {
                        return Ok(Step::Hop(ta));
                    }
                    if fd.gen {
                        let vs = ctx.rt.drain_yields(base);
                        return Ok(Step::Done(Value::list(vs)));
                    }
                    return match flow {
                        Flow::Return(v) | Flow::Normal(v) => {
                            // M6 — `ensures:` : `result` lié à la
                            // valeur retournée, contrats évalués.
                            if !enss.is_empty() {
                                scope.set("result", v.clone());
                                for b in &enss {
                                    for s in b.iter() {
                                        match run_stmt(ctx, &scope, *s)? {
                                            Flow::Normal(v2) if !v2.truthy() => {
                                                return Err(EvalError::new(
                                                    format!(
                                                        "contrat 'ensures' violé dans '{}'",
                                                        fd.name
                                                    ),
                                                    line,
                                                ));
                                            }
                                            Flow::Normal(_) => {}
                                            _ => {
                                                return Err(EvalError::new(
                                                    "break/continue dans un contrat",
                                                    line,
                                                ))
                                            }
                                        }
                                    }
                                }
                            }
                            Ok(Step::Done(v))
                        }
                        Flow::Break | Flow::Continue | Flow::TailCall(_) => {
                            Err(EvalError::new(
                                "break/continue hors boucle",
                                line,
                            ))
                        }
                    };
                }
            }
        }
}

/// Affichage d'une valeur — `def str(self)` personnalise les objets
/// (dunder), sinon `<ClassName>`. Partagé avec l'interpolation f-string.
pub(crate) fn display_value(
    ctx: &Ctx,
    env: &Env,
    v: &Value,
    line: u32,
) -> Result<String, EvalError> {
    if let Value::Object(i) = v {
        let (class, _) = ctx
            .rt
            .object(*i)
            .ok_or_else(|| EvalError::new("objet inconnu", line))?;
        if let Some(f) = crate::eval_class::class_member(ctx, class, "str") {
            let r = call_fn(ctx, env, f, vec![v.clone()], line)?;
            return Ok(match r {
                Value::Str(s) => s,
                other => format!("{other}"),
            });
        }
        let n = ctx.rt.class_name(class).unwrap_or_else(|| "object".into());
        return Ok(format!("<{n}>"));
    }
    Ok(format!("{v}"))
}

fn one_arg(name: &str, args: &[Value], line: u32) -> Result<Value, EvalError> {
    match args {
        [v] => Ok(v.clone()),
        _ => Err(EvalError::new(
            format!("{name} attend 1 arg, reçu {}", args.len()),
            line,
        )),
    }
}

fn two_args(
    name: &str,
    args: &[Value],
    line: u32,
) -> Result<(Value, Value), EvalError> {
    match args {
        [a, b] => Ok((a.clone(), b.clone())),
        _ => Err(EvalError::new(
            format!("{name} attend 2 args, reçu {}", args.len()),
            line,
        )),
    }
}
