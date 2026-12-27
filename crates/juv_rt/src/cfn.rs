//! Builtins front C : `cprintf(fmt, ...)` — printf 계열 포맷을
//! 개행 없이 stdout에 출력. 지원 지시자: `%d %i %u %x %X %o %f`
//! `%e %g %c %s %p %%.Nf` 너비는 무시, `%.Nf`/`%.Ns` 정밀도 지원.

use crate::RtValue;
use std::io::Write;

pub fn call(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "cprintf" => {
            let (Some(RtValue::Str(f)), rest) = (args.first(), &args[1..])
            else {
                return Err(crate::terr!("cprintf expects (format, …)", "cprintf attend (format, …)"));
            };
            let out = format(f, rest)?;
            print!("{out}");
            let _ = std::io::stdout().flush();
            Ok(RtValue::None)
        }
        // `cformat` — même mini-printf, retourne la chaîne
        // (Lua `string.format`, B22).
        "cformat" => {
            let (Some(RtValue::Str(f)), rest) = (args.first(), &args[1..])
            else {
                return Err(crate::terr!("cformat expects (format, …)", "cformat attend (format, …)"));
            };
            Ok(RtValue::Str(format(f, rest)?))
        }
        _ => Err(crate::terr!("unknown c builtin: {name}", "builtin c inconnu : {name}")),
    }
}

/// printf 포맷 축약 구현 — `%[-][0][N][.M]x` 의 폭/플래그는 무시하고
/// 변환 문자와 정밀도만 적용한다.
fn format(f: &str, args: &[RtValue]) -> Result<String, String> {
    let b = f.as_bytes();
    let mut out = String::new();
    let mut ai = 0;
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'%' {
            out.push(b[i] as char);
            i += 1;
            continue;
        }
        i += 1;
        if i >= b.len() {
            return Err("cprintf : format이 `%`로 끝남".into());
        }
        if b[i] == b'%' {
            out.push('%');
            i += 1;
            continue;
        }
        // 플래그/폭/길이 수정자(l, ll, h, z, t) 무시, `.N` 정밀도만 읽는다.
        let mut prec: Option<usize> = None;
        while i < b.len() {
            let c = b[i];
            if c == b'.' {
                i += 1;
                let j = i;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
                prec = Some(f[j..i].parse().unwrap_or(0));
            } else if c.is_ascii_digit() || matches!(c, b'-' | b'+' | b' ' | b'0' | b'#')
                || matches!(c, b'l' | b'h' | b'z' | b't' | b'j')
            {
                i += 1;
            } else {
                break;
            }
        }
        if i >= b.len() {
            return Err("cprintf : 변환 문자 없음".into());
        }
        let conv = b[i] as char;
        i += 1;
        let a = args.get(ai).ok_or("cprintf : 인자 부족")?;
        ai += 1;
        let num = |a: &RtValue| -> Result<f64, String> {
            match a {
                RtValue::Int(v) => Ok(*v as f64),
                RtValue::Float(v) => Ok(*v),
                RtValue::Bool(v) => Ok(if *v { 1.0 } else { 0.0 }),
                _ => Err(format!("cprintf : %{conv}에 숫자가 아닌 인자")),
            }
        };
        out.push_str(&match conv {
            'd' | 'i' | 'u' => format!("{}", num(a)? as i64),
            'x' => format!("{:x}", num(a)? as i64),
            'X' => format!("{:X}", num(a)? as i64),
            'o' => format!("{:o}", num(a)? as i64),
            'f' | 'F' => format!("{:.*}", prec.unwrap_or(6), num(a)?),
            'e' | 'E' | 'g' | 'G' => format!("{}", num(a)?),
            'c' => match a {
                RtValue::Str(s) => s.chars().next().unwrap_or('\0').to_string(),
                _ => ((num(a)? as i64) as u8 as char).to_string(),
            },
            's' => match prec {
                Some(n) => a.to_string().chars().take(n).collect(),
                None => a.to_string(),
            },
            'p' => format!("{a}"),
            'n' => String::new(),
            _ => return Err(format!("cprintf : %{conv} 미지원")),
        });
    }
    Ok(out)
}
