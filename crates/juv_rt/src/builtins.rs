//! Builtin table + dispatch to families
//! (core/str/list/dict/set/num/io/coll/agg/buf — see each file).

use crate::RtValue;

/// Builtin names, bound in the global scope by juv_eval.
pub const BUILTINS: &[&str] = &[
    "print", "len", "range", "str", "int", "float", "type", "push", "append",
    "super", "staticmethod",
    "pop", "abs",
    "jstype", "jnum", "jparse", "jstr", "jint",
    "jpint", "jradix", "jfixed", "jrep1", "jshift", "junshift",
    "jtype", "jseq",
    "jsplice", "jfill", "jlindex", "jmath", "jrest", "jrequire_err",
    "sum", "min", "max", "reverse", "join", "upper", "lower",
    "split", "strip", "lstrip", "rstrip", "replace", "startswith", "endswith",
    "find", "count",
    "sorted", "enumerate", "zip",
    "keys", "values", "has", "get", "del", "items",
    "at", "input",
    "map", "filter", "reduce", "any", "all",
    "list", "isinstance", "getattr", "setattr", "hasattr",
    "jget", "jdel", "jset", "jadd", "jtypeof",
    "jre_new", "jre_test", "jre_exec", "jre_all", "jmatch",
    "jmatchall", "jsearch", "jreplace", "jreplaceall", "jsplit",
    "jgen", "jnext", "jvalues",
    "jsym", "jsym_for", "jsym_key",
    "lget", "lset", "cprintf", "cformat",
    "rprintln", "rprint", "reprintln", "reprint", "rformat", "jfmt",
    "rassert", "rpanic", "rdbg", "runwrap", "rerr", "risok", "riserr",
    "rremove", "rinsert", "rclear", "rparse",
    "read_file", "write_file", "append_file", "read_lines",
    "exists", "env_var", "sys_args", "eprint",
    "basename", "dirname", "extname", "join_path", "cwd",
    "mkdir", "rm", "cp", "mv", "ls", "is_dir", "walk",
    "csv_read", "csv_write",
    "run_cmd", "sh", "date", "fmt_time", "read_stdin", "exit",
    "http_get", "http_post",
    "has_permission", "ask_permission",
    "wired_open", "wired_read", "wired_write", "wired_close",
    "ord", "chr", "hex", "bin", "oct", "round", "floor", "ceil",
    "wadd", "wsub", "wmul",
    "divmod", "sqrt", "sign",
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2",
    "exp", "expm1", "log", "log2", "log10", "log1p",
    "hypot", "cbrt", "pow",
    "band", "bor", "bxor", "bnot", "shl", "shr", "ushr",
    "index", "title", "zfill", "ljust", "rjust", "center",
    "isdigit", "isalpha", "isspace", "isalnum", "swapcase", "capitalize",
    "insert", "remove", "extend", "sort", "setdefault", "update", "dmerge",
    "clear", "copy",
    "now", "clock", "sleep",
    "set", "add", "discard", "union", "inter", "diff",
    "buf_write", "buf_read", "buf_info",
    "refondre", "capable",
    "shm_init", "shm_put", "shm_get", "shm_getlist",
    "shm_close", "shm_refs", "shm_free",
    "shm_put_t", "shm_get_t", "shm_sweep", "shm_tptr", "shm_tinfo",
    "wasm_read", "wasm_write", "wasm_setg", "wasm_imp",
    "big_add", "big_sub", "big_mul", "big_div", "big_rem", "big_cmp",
    "big", "reshape",
    "bigf", "bigf_add", "bigf_sub", "bigf_mul", "bigf_div", "bigf_cmp",
    "n_tensor", "n_shape", "n_get", "n_set", "n_add", "n_mul", "n_dot",
    "n_sum", "n_add32", "n_mul32", "n_sum32", "n_sub", "n_div", "n_pow",
    "n_add_async", "n_mul_async", "n_await",
    "gpu_probe", "gpu_device",
    "pmap", "pfilter", "retry", "timeout", "memoize",
];

/// Executes a builtin. Error = message (caller adds the line).
pub fn call_builtin(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    if crate::agg::AGG_BUILTINS.contains(&name) {
        return crate::agg::call_agg(name, args);
    }
    if crate::strfns::STR_FNS.contains(&name) {
        return crate::strfns::call_strfn(name, args);
    }
    if crate::listfns::LIST_FNS.contains(&name) {
        return crate::listfns::call_listfn(name, args);
    }
    if crate::dictfns::DICT_FNS.contains(&name) {
        return crate::dictfns::call_dictfn(name, args);
    }
    if crate::iofns::IO_FNS.contains(&name) {
        return crate::iofns::call_io(name, args);
    }
    if crate::fsfns::FS_FNS.contains(&name) {
        return crate::fsfns::call_fs(name, args);
    }
    if crate::fscsv::CSV_FNS.contains(&name) {
        return crate::fscsv::call_csv(name, args);
    }
    if crate::sysfns::SYS_FNS.contains(&name) {
        return crate::sysfns::call_sys(name, args);
    }
    if crate::httpfns::HTTP_FNS.contains(&name) {
        return crate::httpfns::call_http(name, args);
    }
    if crate::perm::PERM_FNS.contains(&name) {
        return crate::perm::call_perm(name, args);
    }
    if crate::numfns::NUM_FNS.contains(&name) {
        return crate::numfns::call_num(name, args);
    }
    if crate::numfns2::NUM2_FNS.contains(&name) {
        return crate::numfns2::call_num2(name, args);
    }
    if crate::strfns2::STR2_FNS.contains(&name) {
        return crate::strfns2::call_str2(name, args);
    }
    if crate::collfns::COLL_FNS.contains(&name) {
        return crate::collfns::call_coll(name, args);
    }
    if crate::setfns::SET_FNS.contains(&name) {
        return crate::setfns::call_set(name, args);
    }
    if crate::tenshook::GPU_FNS.contains(&name) {
        return crate::tenshook::call_gpu(name, args);
    }
    if crate::tensns::T_FNS.contains(&name) {
        return crate::tensns::call_t(name, args);
    }
    if crate::bigns::BIG_FNS.contains(&name) {
        return crate::bigns::call_big(name, args);
    }
    if crate::buffns::BUF_FNS.contains(&name) {
        return crate::buffns::call_buf(name, args);
    }
    if crate::corefns::CORE_FNS.contains(&name) {
        return crate::corefns::call_core(name, args);
    }
    Err(crate::terr!("unknown builtin '{name}'", "builtin inconnu '{name}'"))
}
