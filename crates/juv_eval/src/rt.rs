//! `Rt` — état runtime PAR EXÉCUTION (modules, classes, objets).
//!
//! Aucun registre global : tout vit ici et est emprunté par `Ctx` —
//! deux sessions/tests parallèles ne se contaminent jamais.
//!
//! - `roots`/`built`/`envs` : modules importés (`Value::Module(i)`)
//! - `homes` : fn de module → env de définition (portée lexicale)
//! - `classes` : `Value::Class(i)` → définition (nom + env des méthodes)
//! - `objects` : `Value::Object(i)` → instance (classe + champs)

use crate::closures::ClosureDef;
use crate::env::Env;
use juv_gsp::NodeId;
use std::collections::HashMap;
use std::sync::Mutex;

/// Une classe évaluée : nom + namespace de méthodes/attributs de classe
/// + base optionnelle (héritage simple, lookup remonte la chaîne).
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
    /// chemin (littéral ou canonique) → racine du module dans le graphe
    pub roots: HashMap<String, NodeId>,
    /// racine → index d'env (top-level déjà exécuté ?)
    built: Mutex<HashMap<NodeId, u32>>,
    /// envs des modules — `Value::Module(i)` indexe ici
    envs: Mutex<Vec<Env>>,
    /// fn → env de définition (portée lexicale des fns de module)
    homes: Mutex<HashMap<u32, Env>>,
    /// classes définies pendant l'exécution
    classes: Mutex<Vec<ClassDef>>,
    /// instances d'objets
    objects: Mutex<Vec<ObjectInst>>,
    /// valeurs `yield` accumulées — drainées à la frontière d'une
    /// fonction génératrice (générateurs EAGER : liste de retour)
    yields: Mutex<Vec<crate::value::Value>>,
    /// `Value::Closure(i)` — lambdas et `def` exécutés (BoundFn) avec
    /// leur env capturé. Par-run : pas de registre global → pas de
    /// pollution entre sessions/tests parallèles.
    closures: Mutex<Vec<ClosureDef>>,
    /// Index des fns en cours d'exécution — détection TCO :
    /// `return f(..)` vers la fn du sommet = appel terminal.
    cur_fns: Mutex<Vec<u32>>,
    /// M6 `state:` — env persistant par INSTANCE de fn : (env,
    /// initialisé). Clé = index fn pour `Func`, ou
    /// `fn | (closure_idx+1)<<32` pour les closures (chaque `def`
    /// exécuté porte son propre état — compteur par instance).
    states: Mutex<HashMap<u64, (Env, bool)>>,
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
            cur_fns: Mutex::new(Vec::new()),
            states: Mutex::new(HashMap::new()),
        }
    }

    /// Entrée d'une fn (pile TCO) — pop garanti par `CurFn` (Drop).
    pub fn enter_fn(&self, i: u32) -> CurFn<'_> {
        self.cur_fns.lock().unwrap().push(i);
        CurFn(self)
    }

    /// Index de la fn en cours (sommet de la pile TCO).
    pub fn cur_fn(&self) -> Option<u32> {
        self.cur_fns.lock().unwrap().last().copied()
    }

    /// M6 `state:` — env persistant de l'instance `k` (clé fn ou
    /// fn|closure), enfant de `parent` (env home/appelant). Retourne
    /// (env, à_initialiser) : true au premier appel seulement — le
    /// bloc `state:` ne tourne qu'une fois ; les liaisons suivantes
    /// y persistent via scope→state_env→home (env::assign remonte).
    pub fn state_env(&self, k: u64, parent: &Env) -> (Env, bool) {
        let mut m = self.states.lock().unwrap();
        match m.get(&k) {
            Some((e, inited)) => (e.clone(), !inited),
            None => {
                let e = parent.child();
                m.insert(k, (e.clone(), false));
                (e, true)
            }
        }
    }

    /// Marque le bloc `state:` de l'instance `k` comme initialisé.
    pub fn mark_state_init(&self, k: u64) {
        if let Some((_, inited)) = self.states.lock().unwrap().get_mut(&k) {
            *inited = true;
        }
    }

    /// Enregistre une closure (lambda ou `def` exécuté) → index.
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

    /// `yield v` — empile une valeur produite.
    pub fn push_yield(&self, v: crate::value::Value) {
        self.yields.lock().unwrap().push(v);
    }

    /// Position courante (baseline d'un générateur appelant).
    pub fn yields_len(&self) -> usize {
        self.yields.lock().unwrap().len()
    }

    /// Retire et retourne les valeurs yieldées depuis `from`.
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

    /// Enregistre l'env d'un module (avant exécution du top-level).
    pub fn push_module(&self, env: Env) -> u32 {
        let mut es = self.envs.lock().unwrap();
        es.push(env);
        (es.len() - 1) as u32
    }

    /// Racine de module déjà construite ?
    pub fn built_of(&self, root: NodeId) -> Option<u32> {
        self.built.lock().unwrap().get(&root).copied()
    }

    pub fn mark_built(&self, root: NodeId, idx: u32) {
        self.built.lock().unwrap().insert(root, idx);
    }

    /// Lie une fn à son env de définition (portée lexicale module).
    pub fn set_home(&self, fn_idx: u32, env: &Env) {
        self.homes.lock().unwrap().insert(fn_idx, env.clone());
    }

    pub fn home_of(&self, idx: u32) -> Option<Env> {
        self.homes.lock().unwrap().get(&idx).cloned()
    }

    /// Enregistre une classe → `Value::Class(i)`.
    pub fn push_class(&self, def: ClassDef) -> u32 {
        let mut cs = self.classes.lock().unwrap();
        cs.push(def);
        (cs.len() - 1) as u32
    }

    /// `Value::Class(i)` → env des méthodes.
    pub fn class_env(&self, i: u32) -> Option<Env> {
        self.classes.lock().unwrap().get(i as usize).map(|c| c.env.clone())
    }

    pub fn class_name(&self, i: u32) -> Option<String> {
        self.classes.lock().unwrap().get(i as usize).map(|c| c.name.clone())
    }

    /// Base d'une classe (index classe parente).
    pub fn class_base(&self, i: u32) -> Option<u32> {
        self.classes.lock().unwrap().get(i as usize).and_then(|c| c.base)
    }

    /// `obj est-il instance de la classe i (ou d'une sous-classe) ?`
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

    /// Crée une instance → `Value::Object(i)`.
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

/// Marqueur de frame TCO : pop de `cur_fns` à la sortie du scope,
/// quelle que soit la branche de retour/erreur.
pub struct CurFn<'a>(&'a Rt);

impl Drop for CurFn<'_> {
    fn drop(&mut self) {
        self.0.cur_fns.lock().unwrap().pop();
    }
}
