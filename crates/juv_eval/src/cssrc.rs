//! Source du worker C# (protocole lignes-JSON) — extraite de
//! `langw_net.rs` (règle ≤150 lignes/fichier).

/// Worker C# : parseur JSON minimal + réflexion + handles `O[]`.
pub(super) const CSSCRIPT: &str = r##"using System;using System.IO;using System.Reflection;
using System.Collections;using System.Collections.Generic;using System.Text;using System.Globalization;
class JW{
static List<object> O=new List<object>();
static void Main(){Console.OutputEncoding=Encoding.UTF8;string l;
 while((l=Console.In.ReadLine())!=null){if(l.Length==0)continue;
  try{Console.Out.WriteLine(Enc(Run(P.O(l))));}
  catch(Exception e){Console.Out.WriteLine("{\"ok\":false,\"e\":"+Esc(e.Message)+"}");}}}
static object Run(Dictionary<string,object> q){
 object h=Q(q,"h"),tgt=null;Type cl;
 if(h!=null){tgt=O[Convert.ToInt32(h)];cl=tgt.GetType();}
 else cl=T((string)q["m"]);
 if(q.ContainsKey("g"))return Prop(tgt,cl,(string)q["g"]);
 string f=(string)q["f"];
 List<object> a=q.ContainsKey("a")?(List<object>)q["a"]:new List<object>();
 if(f=="__getitem__")return Gidx(tgt,a[0]);
 if(f=="__setitem__"){Sidx(tgt,a[0],a[1]);return null;}
 return Call(tgt,cl,f,a);}
static object Q(Dictionary<string,object> q,string k){object v;return q.TryGetValue(k,out v)?v:null;}
static Type T(string n){Type t=Type.GetType(n);if(t!=null)return t;
 foreach(Assembly a in AppDomain.CurrentDomain.GetAssemblies()){t=a.GetType(n);if(t!=null)return t;}
 foreach(string f in Directory.GetFiles(".","*.dll"))
  try{t=Assembly.LoadFrom(Path.GetFullPath(f)).GetType(n);if(t!=null)return t;}catch{}
 throw new Exception("type "+n+" introuvable");}
static object Call(object tgt,Type cl,string f,List<object> a) {
 MethodInfo best=null;int bs=-1;
 foreach(MethodInfo m in cl.GetMethods()){
  if(m.Name!=f||m.GetParameters().Length!=a.Count)continue;
  int s=0;var ps=m.GetParameters();
  for(int i=0;i<ps.Length;i++)s+=Score(a[i],ps[i].ParameterType);
  if(s>bs){bs=s;best=m;}}
 if(best==null)throw new MissingMethodException(cl.Name,f);
 var ps2=best.GetParameters();object[] av=new object[a.Count];
 for(int i=0;i<av.Length;i++)av[i]=Cv(a[i],ps2[i].ParameterType);
 return best.Invoke(tgt,av);}
static int Score(object v,Type t){
 if(v==null)return t.IsValueType?0:1;
 if(v is long||v is double){
  if((t==typeof(long)&&v is long)||(t==typeof(double)&&v is double))return 3;
  if(t.IsPrimitive||t.IsEnum)return 2;return 0;}
 if(v is string&&t==typeof(string))return 3;
 if(v is bool&&t==typeof(bool))return 3;
 if(v is List<object>){if(t.IsArray)return 2;if(t.IsAssignableFrom(typeof(IList)))return 1;}
 if(v is Dictionary<string,object>&&t.IsAssignableFrom(typeof(IDictionary)))return 2;
 return t.IsInstanceOfType(v)?2:(t.IsValueType?0:1);}
static object Cv(object v,Type t){
 if(v==null)return null;
 var h=v as Dictionary<string,object>;
 if(h!=null&&h.ContainsKey("__foid"))return O[Convert.ToInt32(h["__foid"])];
 if(t==typeof(string)&&!(v is string))return v.ToString();
 if((v is long||v is double||v is bool)&&(t.IsPrimitive||t.IsEnum||t==typeof(decimal)))
  try{return Convert.ChangeType(v,t,CultureInfo.InvariantCulture);}catch{return v;}
 List<object> l=v as List<object>;
 if(l!=null&&t.IsArray){Type e=t.GetElementType();
  Array a=Array.CreateInstance(e,l.Count);
  for(int i=0;i<l.Count;i++)a.SetValue(Cv(l[i],e),i);return a;}
 return v;}
static object Prop(object tgt,Type cl,string g) {
 try{var fi=cl.GetField(g);if(fi!=null)return fi.GetValue(tgt);}catch{}
 try{var pi=cl.GetProperty(g);if(pi!=null)return pi.GetValue(tgt,null);}catch{}
 string u=char.ToUpper(g[0])+g.Substring(1);
 foreach(string n in new[]{g,"get"+u,"get_"+g,"Is"+u})
  try{var m=cl.GetMethod(n,Type.EmptyTypes);if(m!=null)return m.Invoke(tgt,null);}catch{}
 throw new MissingFieldException(cl.Name,g);}
static object Gidx(object t,object i){
 IList l=t as IList;if(l!=null)return l[Convert.ToInt32(i)];
 IDictionary d=t as IDictionary;if(d!=null)return d[i];
 Array a=t as Array;if(a!=null)return a.GetValue(Convert.ToInt32(i));
 throw new ArgumentException("getidx");}
static void Sidx(object t,object i,object v){
 IList l=t as IList;if(l!=null){l[Convert.ToInt32(i)]=v;return;}
 IDictionary d=t as IDictionary;if(d!=null){d[i]=v;return;}
 Array a=t as Array;if(a!=null){a.SetValue(v,Convert.ToInt32(i));return;}
 throw new ArgumentException("setidx");}
static string Enc(object v){
 if(v==null||v is bool||v is string||v is char||v is long||v is int||v is short
   ||v is byte||v is uint||v is ulong||v is ushort||v is sbyte||v is double
   ||v is float||v is decimal
   ||v is List<object>||v is Dictionary<string,object>||v.GetType().IsArray)
  return"{\"ok\":true,\"r\":"+Lit(v)+"}";
 O.Add(v);return"{\"ok\":true,\"h\":"+(O.Count-1)+"}";}
static string Lit(object v){
 if(v==null)return"null";
 if(v is bool)return((bool)v)?"true":"false";
 if(v is double||v is float||v is decimal){double d=Convert.ToDouble(v);
  return (!double.IsNaN(d)&&!double.IsInfinity(d))?(d==Math.Floor(d)?d.ToString("0.0",CultureInfo.InvariantCulture):d.ToString("R",CultureInfo.InvariantCulture)):"0";}
 if(v is long||v is int||v is short||v is byte||v is uint||v is ulong)return v.ToString();
 if(v is string||v is char)return Esc(v.ToString());
 var m=v as Dictionary<string,object>;
 if(m!=null){var b=new StringBuilder("{");bool f=true;
  foreach(var e in m){if(!f)b.Append(',');f=false;b.Append(Esc(e.Key));b.Append(':');b.Append(Lit(e.Value));}
  return b.Append('}').ToString();}
 var en=v as IEnumerable;
 if(en!=null){var b=new StringBuilder("[");bool f=true;
  foreach(object x in en){if(!f)b.Append(',');f=false;b.Append(Lit(x));}
  return b.Append(']').ToString();}
 return Esc(v.ToString());}
static string Esc(string s){var b=new StringBuilder("\"");
 foreach(char c in s){switch(c){case '"':b.Append("\\\"");break;case '\\':b.Append("\\\\");break;
  case '\n':b.Append("\\n");break;case '\r':b.Append("\\r");break;case '\t':b.Append("\\t");break;
  default:b.Append(c);break;}}
 return b.Append('"').ToString();}
class P{string s;int i;
 P(string s){this.s=s;}
 public static Dictionary<string,object> O(string s){return(Dictionary<string,object>)new P(s).V();}
 void Sp(){while(i<s.Length&&(s[i]==' '||s[i]=='\t'))i++;}
 object V(){Sp();char c=s[i];
  if(c=='{'){var m=new Dictionary<string,object>();i++;Sp();
   if(s[i]=='}'){i++;return m;}
   while(true){string k=(string)V();Sp();i++;m[k]=V();Sp();
    if(s[i]==','){i++;continue;}i++;break;}return m;}
  if(c=='['){var l=new List<object>();i++;Sp();
   if(s[i]==']'){i++;return l;}
   while(true){l.Add(V());Sp();if(s[i]==','){i++;continue;}i++;break;}return l;}
  if(c=='"')return Str();
  if(c=='t'||c=='f'){bool b=c=='t';i+=b?4:5;return b;}
  if(c=='n'){i+=4;return null;}
  return Num();}
 string Str(){i++;var b=new StringBuilder();
  for(;;){char c=s[i++];if(c=='"')return b.ToString();
   if(c=='\\'){char e=s[i++];switch(e){case 'n':b.Append('\n');break;case 't':b.Append('\t');break;
    case 'r':b.Append('\r');break;case 'b':b.Append('\b');break;case 'f':b.Append('\f');break;
    case 'u':b.Append((char)Convert.ToInt32(s.Substring(i,4),16));i+=4;break;default:b.Append(e);break;}}
   else b.Append(c);}}
 object Num(){int st=i;if(s[i]=='-')i++;
  while(i<s.Length&&char.IsDigit(s[i]))i++;bool d=false;
  if(i<s.Length&&s[i]=='.'){d=true;i++;while(i<s.Length&&char.IsDigit(s[i]))i++;}
  if(i<s.Length&&(s[i]=='e'||s[i]=='E')){d=true;i++;
   if(s[i]=='+'||s[i]=='-')i++;while(i<s.Length&&char.IsDigit(s[i]))i++;}
  string t=s.Substring(st,i-st);
  return d?(object)double.Parse(t,CultureInfo.InvariantCulture):(object)long.Parse(t);}}
}"##;
