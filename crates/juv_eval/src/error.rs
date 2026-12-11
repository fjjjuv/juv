//! Errors and control flow of the evaluator.

/// Runtime error with source line.
#[derive(Debug, Clone, PartialEq)]
pub struct EvalError {
    pub msg: String,
    pub line: u32,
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
            propagate: false,
            payload: None,
        }
    }

    /// `raise v` — the value becomes the payload (filterable by
    /// `except MaClasse:`).
    pub fn raised(v: crate::value::Value, line: u32) -> Self {
        Self {
            msg: format!("{v}"),
            line,
            propagate: false,
            payload: Some(v),
        }
    }

    /// `none` propagation sentinel (`x?` with x = none).
    pub fn propagate_none(line: u32) -> Self {
        Self {
            msg: "propagation none".into(),
            line,
            propagate: true,
            payload: None,
        }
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


