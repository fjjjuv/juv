//! Ponts runtimes managés génériques (T3) — même protocole
//! lignes-JSON que `pyworker`/`jsworker`, script par langage.
//! v0 : `ruby` (Object.const_get(m).send(f,*a)) et `php`
//! (call_user_func([m,f],...a) — classe ou fonction si m="").
//! Lua = non fait (pas de JSON stdlib — exigerait un parseur maison).

use crate::error::EvalError;
use crate::json::json_str;
use crate::json_parse::Json;
use crate::value::Value;
use crate::worker::{args_json, kw_json, roundtrip, Worker};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

static RB: OnceLock<Mutex<Option<Worker>>> = OnceLock::new();
static PHP: OnceLock<Mutex<Option<Worker>>> = OnceLock::new();

/// Script ruby : `m` = nom de module/classe (`Math`, `JSON`…),
/// `f` pointé traversé puis `.send` — non sérialisable → handle `h`
/// (`h.m`/`h[k]`/`h[k]=`/`h.attr` comme les autres workers).
const RBSCRIPT: &str = r##"require 'json'
O=[]
def enc(v)
  return {'ok'=>true,'r'=>v} if v.nil?||v==true||v==false||v.is_a?(Numeric)||v.is_a?(String)
  return {'ok'=>true,'r'=>v} if v.is_a?(Array)||v.is_a?(Hash)
  O<<v;{'ok'=>true,'h'=>O.size-1}
end
STDOUT.sync=true
STDIN.each_line{|l|
  begin
    r=JSON.parse(l);o=r['h']?O[r['h']]:Object.const_get(r['m'])
    if r.key?('g')
      v=r['g'].split('.').inject(o){|x,p|x.send(p)}
      puts JSON.generate(enc(v));next
    end
    if r['h']&&r['f']=='__getitem__'
      puts JSON.generate(enc(o[r['a'][0]]));next
    end
    if r['h']&&r['f']=='__setitem__'
      o[r['a'][0]]=r['a'][1];puts '{"ok":true,"r":null}';next
    end
    f=r['f'].split('.').inject(o){|x,p|x.send(p)}
    res=r['h']?f.call(*r['a']):f.call(*r['a'])
    puts JSON.generate(enc(res))
  rescue=>e
    puts JSON.generate({'ok'=>false,'e'=>"#{e.class}: #{e.message}"})
  end}"##;

/// Script php : `m` = nom de classe (`Math`→fonction directe si vide)
/// `f` = méthode statique ou fonction ; objets → handle `h`.
const PHPSCRIPT: &str = r#"$O=[];
function enc($v){global $O;
  if(is_null($v)||is_bool($v)||is_numeric($v)||is_string($v))return['ok'=>true,'r'=>$v];
  if(is_array($v))return['ok'=>true,'r'=>$v];
  $O[]=$v;return['ok'=>true,'h'=>count($O)-1];}
while($l=fgets(STDIN)){
  try{$r=json_decode($l,true);$o=isset($r['h'])?$O[$r['h']]:($r['m']?:'');
    if(isset($r['g'])){$v=$o;foreach(explode('.',$r['g'])as$p)$v=$v->$p??$v::$$p;
      echo json_encode(enc($v)),"\n";continue;}
    if(isset($r['h'])&&$r['f']=='__getitem__'){echo json_encode(enc($o[$r['a'][0]])),"\n";continue;}
    if(isset($r['h'])&&$r['f']=='__setitem__'){$o[$r['a'][0]]=$r['a'][1];echo '{"ok":true,"r":null}',"\n";continue;}
    $f=$r['f'];$a=$r['a']??[];
    $res=isset($r['h'])?$o->$f(...$a):($o!==''?call_user_func([$o,$f],...$a):call_user_func($f,...$a));
    echo json_encode(enc($res)),"\n";
  }catch(Throwable $e){echo json_encode(['ok'=>false,'e'=>get_class($e).': '.$e->getMessage()]),"\n";}}"#;

fn exe(names: &[&str]) -> Option<String> {
    for n in names {
        if Command::new(n).arg("--version").output().is_ok()
            || Command::new(n).arg("-v").output().is_ok()
        {
            return Some(n.to_string());
        }
    }
    None
}

fn spawn(lang: &str) -> Result<Worker, EvalError> {
    let (names, arg, script) = match lang {
        "ruby" => (
            vec!["ruby"],
            "-e",
            RBSCRIPT,
        ),
        _ => (vec!["php", "php.exe"], "-r", PHPSCRIPT),
    };
    let x = exe(&names).ok_or_else(|| {
        EvalError::new(format!("foreign {lang} : runtime introuvable"), 0)
    })?;
    Worker::spawn({
        let mut c = Command::new(x);
        c.args([arg, script]);
        c
    })
}

/// `m.f(a, named)` → `Json` brut — `lang` = "ruby" | "php".
pub fn call(
    lang: &str,
    m: &str,
    f: &str,
    a: &[Value],
    named: &[(String, Value)],
    line: u32,
) -> Result<Json, EvalError> {
    let r = format!(
        "{{\"m\":{},\"f\":{},\"a\":{}{}}}",
        json_str(m),
        json_str(f),
        args_json(a, f, line)?,
        kw_json(named, f, line)?
    );
    let w = if lang == "ruby" { &RB } else { &PHP };
    roundtrip(w, || spawn(lang), &r, f, lang, lang, line)
}

/// `O[id].name` — propriété sur objet distant.
pub fn get_prop(
    lang: &str,
    id: i64,
    name: &str,
    line: u32,
) -> Result<Json, EvalError> {
    let r = format!("{{\"h\":{id},\"g\":{}}}", json_str(name));
    let w = if lang == "ruby" { &RB } else { &PHP };
    roundtrip(w, || spawn(lang), &r, name, lang, lang, line)
}

/// `O[id].name(args)` — méthode sur objet distant.
pub fn call_method(
    lang: &str,
    id: i64,
    name: &str,
    a: &[Value],
    named: &[(String, Value)],
    line: u32,
) -> Result<Json, EvalError> {
    let r = format!(
        "{{\"h\":{id},\"f\":{},\"a\":{}{}}}",
        json_str(name),
        args_json(a, name, line)?,
        kw_json(named, name, line)?
    );
    let w = if lang == "ruby" { &RB } else { &PHP };
    roundtrip(w, || spawn(lang), &r, name, lang, lang, line)
}
