//! `Rt` — état runtime PAR EXÉCUTION (modules, classes, objets).
//!
//! No global registry: everything lives here and is borrowed by `Ctx` —
//! two parallel sessions/tests never contaminate each other.
//!
//! - `roots`/`built`/`envs` : modules importés (`Value::Module(i)`)
//! - `homes` : fn de module → env de définition (portée lexicale)
//! - `classes`: `Value::Class(i)` → definition (name + methods env)
//! - `objects` : `Value::Object(i)` → instance (classe + champs)

use crate::closures::ClosureDef;
use crate::env::Env;
use juv_gsp::NodeId;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

/// Une classe évaluée : nom + namespace de méthodes/attributs de classe
/// + optional base (single inheritance, lookup walks the chain).
pub struct ClassDef {
    pub name: String,
    pub env: Env,
    pub base: Option<u32>,
}

/// Une instance : classe d'origine + env de champs.
pub struct ObjectInst {
    pub class: u32,
    pub fields: Env,
}

pub struct Rt {
    /// path (literal or canonical) → module root in the graph
    pub roots: HashMap<String, NodeId>,
    /// root → env index (top-level already executed?)
    built: Mutex<HashMap<NodeId, u32>>,
    /// module envs — `Value::Module(i)` indexes here
    envs: Mutex<Vec<Env>>,
    /// fn → definition env (module fns' lexical scope)
    homes: Mutex<HashMap<u32, Env>>,
    /// classes defined during execution
    classes: Mutex<Vec<ClassDef>>,
    /// instances d'objets
    objects: Mutex<Vec<ObjectInst>>,
    /// accumulated `yield` values — drained at a generator
    /// function's boundary (EAGER generators: return list)
    yields: Mutex<Vec<crate::value::Value>>,
    /// `Value::Closure(i)` — lambdas and executed `def`s (BoundFn) with
    /// their captured env. Per-run: no global registry → no
    /// pollution between parallel sessions/tests.
    closures: Mutex<Vec<ClosureDef>>,
    /// M6 `state:` — persistent env per fn INSTANCE: (env,
    /// initialized). Key = fn index for `Func`, or
    /// `fn | (closure_idx+1)<<32` for closures (each executed `def`
    /// carries its own state — per-instance counter).
    states: Mutex<HashMap<u64, (Env, bool)>>,
    /// `fn_index → class_idx` : la classe DÉFINISSANTE d'une
    /// méthode (curseur `super()`, pendant du `__class__` cell).
    pub(crate) fn_class: Mutex<HashMap<u32, u32>>,
    /// `@staticmethod` — le fn ne reçoit pas `self` injecté.
    pub(crate) static_fns: Mutex<HashSet<u32>>,
}

impl Rt {
    pub fn new() -> Self {
        Self {
            roots: HashMap::new(),
            built: Mutex::new(HashMap::new()),
            envs: Mutex::new(Vec::new()),
            homes: Mutex::new(HashMap::new()),
            classes: Mutex::new(Vec::new()),
            objects: Mutex::new(Vec::new()),
            yields: Mutex::new(Vec::new()),
            closures: Mutex::new(Vec::new()),
            states: Mutex::new(HashMap::new()),
            fn_class: Mutex::new(HashMap::new()),
            static_fns: Mutex::new(HashSet::new()),
        }
    }

    /// M6 `state:` — env persistant de l'instance `k` (clé fn ou
    /// fn|closure), enfant de `parent` (env home/appelant). Retourne
    /// (env, to_init): true at first call only — the `state:`
    /// block runs once; later bindings
    /// y persistent via scope→state_env→home (env::assign remonte).
    pub fn state_env(&self, k: u64, parent: &Env) -> (Env, bool) {
        let mut m = self.states.lock().unwrap();
        match m.get(&k) {
            Some((e, inited)) => (e.clone(), !inited),
            None => {
                let e = parent.child_scope();
                m.insert(k, (e.clone(), false));
                (e, true)
            }
        }
    }

    /// Marks instance `k`'s `state:` block as initialized.
    pub fn mark_state_init(&self, k: u64) {
        if let Some((_, inited)) = self.states.lock().unwrap().get_mut(&k) {
            *inited = true;
        }
    }

    /// Registers a closure (lambda or executed `def`) → index.
    pub fn closure_register(&self, def: ClosureDef) -> u32 {
        let mut cs = self.closures.lock().unwrap();
        cs.push(def);
        (cs.len() - 1) as u32
    }

    /// `Value::Closure(i)` → (params, corps, env capturé).
    pub fn closure_get(
        &self,
        i: u32,
    ) -> Option<(Vec<String>, crate::closures::ClosureBody, Env)> {
        self.closures
            .lock()
            .unwrap()
            .get(i as usize)
            .map(|d| (d.params.clone(), d.body, d.env.clone()))
    }

    /// Rebinds a registered closure's captured env — class bodies
    /// store methods in the class env but their home must be the
    /// ENCLOSING scope (bare names resolve globals/builtins, not
    /// sibling members — `def len` may call builtin `len`).
    pub fn closure_set_env(&self, i: u32, env: &Env) {
        if let Some(d) = self.closures.lock().unwrap().get_mut(i as usize) {
            d.env = env.clone();
        }
    }

    /// `Value::Closure(i)` → (body, captured env) — light: no
    /// params clone (VM hot path).
    pub fn closure_body(&self, i: u32) -> Option<(crate::closures::ClosureBody, Env)> {
        self.closures
            .lock()
            .unwrap()
            .get(i as usize)
            .map(|d| (d.body, d.env.clone()))
    }

    /// `yield v` — pushes a produced value.
    pub fn push_yield(&self, v: crate::value::Value) {
        self.yields.lock().unwrap().push(v);
    }

    /// Position courante (baseline d'un générateur appelant).
    pub fn yields_len(&self) -> usize {
        self.yields.lock().unwrap().len()
    }

    /// Removes and returns values yielded since `from`.
    pub fn drain_yields(&self, from: usize) -> Vec<crate::value::Value> {
        let mut ys = self.yields.lock().unwrap();
        if ys.len() <= from {
            return Vec::new();
        }
        ys.split_off(from)
    }

    /// `Value::Module(i)` → env du module.
    pub fn env_of(&self, i: u32) -> Option<Env> {
        self.envs.lock().unwrap().get(i as usize).cloned()
    }

    /// Registers a module's env (before top-level execution).
    pub fn push_module(&self, env: Env) -> u32 {
        let mut es = self.envs.lock().unwrap();
        es.push(env);
        (es.len() - 1) as u32
    }

    /// Module root already built?
    pub fn built_of(&self, root: NodeId) -> Option<u32> {
        self.built.lock().unwrap().get(&root).copied()
    }

    pub fn mark_built(&self, root: NodeId, idx: u32) {
        self.built.lock().unwrap().insert(root, idx);
    }

    /// Binds a fn to its definition env (module lexical scope).
    pub fn set_home(&self, fn_idx: u32, env: &Env) {
        self.homes.lock().unwrap().insert(fn_idx, env.clone());
    }

    pub fn home_of(&self, idx: u32) -> Option<Env> {
        self.homes.lock().unwrap().get(&idx).cloned()
    }

    /// Registers a class → `Value::Class(i)`.
    pub fn push_class(&self, def: ClassDef) -> u32 {
        let mut cs = self.classes.lock().unwrap();
        cs.push(def);
        (cs.len() - 1) as u32
    }

    /// `Value::Class(i)` → methods env.
    pub fn class_env(&self, i: u32) -> Option<Env> {
        self.classes.lock().unwrap().get(i as usize).map(|c| c.env.clone())
    }

    pub fn class_name(&self, i: u32) -> Option<String> {
        self.classes.lock().unwrap().get(i as usize).map(|c| c.name.clone())
    }

    /// Base of a class (parent class index).
    pub fn class_base(&self, i: u32) -> Option<u32> {
        self.classes.lock().unwrap().get(i as usize).and_then(|c| c.base)
    }

    /// is `obj` an instance of class i (or a subclass)?
    pub fn is_instance(&self, obj_idx: u32, class_idx: u32) -> bool {
        let Some((mut c, _)) = self.object(obj_idx) else {
            return false;
        };
        loop {
            if c == class_idx {
                return true;
            }
            match self.class_base(c) {
                Some(b) => c = b,
                None => return false,
            }
        }
    }

    /// Creates an instance → `Value::Object(i)`.
    pub fn push_object(&self, inst: ObjectInst) -> u32 {
        let mut os = self.objects.lock().unwrap();
        os.push(inst);
        (os.len() - 1) as u32
    }

    /// `Value::Object(i)` → (classe, champs).
    pub fn object(&self, i: u32) -> Option<(u32, Env)> {
        self.objects
            .lock()
            .unwrap()
            .get(i as usize)
            .map(|o| (o.class, o.fields.clone()))
    }
}
