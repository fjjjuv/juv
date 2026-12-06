//! Scripts des workers ruby/php — extraits de `langworker.rs`
//! (règle ≤150 lignes/fichier). Voir `langworker::spawn` pour
//! le lancement (`ruby -e` / `php -r`).

/// Script ruby : `m` = nom de module/classe (`Math`, `JSON`…),
/// `f` pointé traversé puis `.send` — non sérialisable → handle `h`
/// (`h.m`/`h[k]`/`h[k]=`/`h.attr` comme les autres workers).
pub(super) const RBSCRIPT: &str = r##"require 'json'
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
pub(super) const PHPSCRIPT: &str = r#"$O=[];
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
