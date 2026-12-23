//! Errors and control flow of the evaluator.

/// Runtime error with source position.
#[derive(Debug, Clone, PartialEq)]
pub struct EvalError {
    pub msg: String,
    pub line: u32,
    /// Column (1-based, 0 = unknown) and source file index
    /// (`Graph::files`) — filled by `at()` at error sites that
    /// have the node in scope.
    pub col: u32,
    pub file: u32,
    /// Optional suggestion ("did you mean `print`?") attached by
    /// error sites that know the candidate names.
    pub hint: Option<String>,
    /// Internal sentinel: `expr?` propagation (early `none`
    /// return) — NOT an error catchable by `except`.
    pub propagate: bool,
    /// Value raised by `raise v` (class object = typed
    /// exception, string = message). `None` for internal errors.
    pub payload: Option<crate::value::Value>,
}

impl EvalError {
    pub fn new(msg: impl Into<String>, line: u32) -> Self {
        Self {
            msg: msg.into(),
            line,
            col: 0,
            file: 0,
            hint: None,
            propagate: false,
            payload: None,
        }
    }

    /// Error positioned at a node's full source location.
    pub fn at(msg: impl Into<String>, loc: juv_gsp::Loc) -> Self {
        Self {
            msg: msg.into(),
            line: loc.line,
            col: loc.col,
            file: loc.file,
            hint: None,
            propagate: false,
            payload: None,
        }
    }

    /// Attaches a "did you mean" suggestion.
    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// `raise v` — the value becomes the payload (filterable by
    /// `except MaClasse:`).
    pub fn raised(v: crate::value::Value, line: u32) -> Self {
        let mut e = Self::new(format!("{v}"), line);
        e.payload = Some(v);
        e
    }

    /// `none` propagation sentinel (`x?` with x = none).
    pub fn propagate_none(line: u32) -> Self {
        let mut e = Self::new("propagation none", line);
        e.propagate = true;
        e
    }
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {}: {}",
            juv_rt::lang::t("line", "ligne"),
            self.line,
            self.msg
        )
    }
}

impl std::error::Error for EvalError {}

/// Fills the error's missing position parts from a node span.
///
/// Runs at every `eval_inner`/`run_stmt` boundary: an error
/// created with `line` alone gains `col`+`file` when the line
/// matches the node's; a `line 0` error takes the full position
/// of the nearest enclosing node (first frame that sees it).
pub(crate) fn patch_loc(e: &mut EvalError, loc: juv_gsp::Loc) {
    if e.line == 0 {
        e.line = loc.line;
        e.col = loc.col;
        e.file = loc.file;
    } else if e.col == 0 && e.line == loc.line {
        e.col = loc.col;
        e.file = loc.file;
    }
}

/// Tail-call target (C6 cont. — mutual TCO): the fn to
/// re-loop in the trampoline — `home`/`skey` as in `call_func`.
pub(crate) struct TC {
    pub i: u32,
    pub home: Option<crate::env::Env>,
    pub skey: u64,
    pub args: Vec<crate::value::Value>,
}

impl std::fmt::Debug for TC {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "TC{{i:{}, skey:{}, args:{}}}",
            self.i,
            self.skey,
            self.args.len()
        )
    }
}

/// Control flow of a block: normal value or propagation.
/// `Normal(v)` — every block produces its last
/// expression's value (implicit return, Juv is expression-oriented).
#[derive(Debug)]
pub(crate) enum Flow {
    Normal(crate::value::Value),
    Return(crate::value::Value),
    /// `return f(args)` where f is a named fn (C6 TCO — mutual
    /// included): propagated as Return up to `call_func`, which
    /// re-loops without pushing (constant stack even for f↔g).
    TailCall(Box<TC>),
    Break,
    Continue,
}


