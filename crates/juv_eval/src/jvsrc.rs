//! Source du worker Java (protocole lignes-JSON) — extraite de
//! `langw_jvm.rs` (règle ≤150 lignes/fichier).

/// Worker Java : parseur JSON minimal (pas de JSON dans java.base)
/// + appel par réflexion + registre de handles `O[]`.
pub(super) const JVSCRIPT: &str = r##"import java.io.*;import java.lang.reflect.*;import java.util.*;
public class JuvWorker{
static List<Object> O=new ArrayList<>();
public static void main(String[] z)throws Exception{
  BufferedReader r=new BufferedReader(new InputStreamReader(System.in,"UTF-8"));
  PrintWriter w=new PrintWriter(new OutputStreamWriter(System.out,"UTF-8"),true);
  String l;
  while((l=r.readLine())!=null){
    if(l.isEmpty())continue;
    try{w.println(enc(run(P.o(l))));}
    catch(Throwable t){w.println("{\"ok\":false,\"e\":"+esc(String.valueOf(t))+"}");}
  }}
static Object run(Map<?,?> q)throws Exception{
  Number h=(Number)q.get("h");
  Object tgt=h==null?null:O.get(h.intValue());
  Class<?> cl;
  if(tgt!=null)cl=tgt.getClass();else{cl=Class.forName((String)q.get("m"));tgt=null;}
  String g=(String)q.get("g");
  if(g!=null)return prop(tgt,cl,g);
  String f=(String)q.get("f");
  List<?> a=(List<?>)q.get("a");
  if(a==null)a=Collections.emptyList();
  if("__getitem__".equals(f))return getidx(tgt,a.get(0));
  if("__setitem__".equals(f)){setidx(tgt,a.get(0),a.get(1));return null;}
  return call(tgt,cl,f,a);}
static Object call(Object tgt,Class<?> cl,String f,List<?> a)throws Exception{
  Method best=null;int bs=-1;
  for(Method m:cl.getMethods()){
    if(!m.getName().equals(f)||m.getParameterCount()!=a.size())continue;
    int s=0;Class<?>[] pt=m.getParameterTypes();
    for(int i=0;i<pt.length;i++)s+=score(a.get(i),pt[i]);
    if(s>bs){bs=s;best=m;}}
  if(best==null)throw new NoSuchMethodException(f+"/"+a.size());
  Object[] av=new Object[a.size()];Class<?>[] pt=best.getParameterTypes();
  for(int i=0;i<av.length;i++)av[i]=coerce(a.get(i),pt[i]);
  return best.invoke(tgt,av);}
static int score(Object v,Class<?> t){
  if(v==null)return t.isPrimitive()?0:1;
  if(v instanceof Number){
    if(t==long.class&&v instanceof Long)return 3;
    if((t==double.class&&v instanceof Double))return 3;
    if(t.isPrimitive()||Number.class.isAssignableFrom(box(t)))return 2;
    return 0;}
  if(v instanceof String&&t==String.class)return 3;
  if(v instanceof Boolean&&t==boolean.class)return 3;
  if(v instanceof List&&t.isAssignableFrom(List.class))return 2;
  if(v instanceof Map&&t.isAssignableFrom(Map.class))return 2;
  return t.isInstance(v)?2:(t.isPrimitive()?0:1);}
static Class<?> box(Class<?> t){
  if(t==int.class)return Integer.class;if(t==long.class)return Long.class;
  if(t==double.class)return Double.class;if(t==float.class)return Float.class;
  if(t==boolean.class)return Boolean.class;if(t==short.class)return Short.class;
  if(t==byte.class)return Byte.class;if(t==char.class)return Character.class;
  return t;}
static Object coerce(Object v,Class<?> t){
  if(v instanceof Map<?,?> m&&m.containsKey("__foid"))
    return O.get(((Number)m.get("__foid")).intValue());
  if(v instanceof Number n){
    if(t==int.class)return n.intValue();if(t==long.class)return n.longValue();
    if(t==double.class)return n.doubleValue();if(t==float.class)return n.floatValue();
    if(t==short.class)return n.shortValue();if(t==byte.class)return n.byteValue();
    if(t==char.class)return(char)n.intValue();}
  if(t==String.class&&v!=null&&!(v instanceof String))return v.toString();
  return v;}
static Object prop(Object tgt,Class<?> cl,String g)throws Exception{
  try{return cl.getField(g).get(tgt);}catch(NoSuchFieldException e){}
  String u=g.substring(0,1).toUpperCase()+g.substring(1);
  for(String n:new String[]{g,"get"+u,"is"+u}){
    try{return cl.getMethod(n).invoke(tgt);}catch(NoSuchMethodException e){}}
  throw new NoSuchFieldException(g);}
static Object getidx(Object t,Object i)throws Exception{
  if(t instanceof List<?>l)return l.get(((Number)i).intValue());
  if(t instanceof Map<?,?>m)return m.get(i);
  if(t!=null&&t.getClass().isArray())return Array.get(t,((Number)i).intValue());
  throw new IllegalArgumentException("getidx");}
static void setidx(Object t,Object i,Object v)throws Exception{
  if(t instanceof List l){l.set(((Number)i).intValue(),v);return;}
  if(t instanceof Map m){m.put(i,v);return;}
  if(t!=null&&t.getClass().isArray()){Array.set(t,((Number)i).intValue(),v);return;}
  throw new IllegalArgumentException("setidx");}
static String enc(Object v){
  if(v==null||v instanceof Boolean||v instanceof Number||v instanceof CharSequence
    ||v instanceof Character||v instanceof List||v instanceof Map
    ||v.getClass().isArray())return"{\"ok\":true,\"r\":"+lit(v)+"}";
  O.add(v);return"{\"ok\":true,\"h\":"+(O.size()-1)+"}";}
static String lit(Object v){
  if(v==null)return"null";
  if(v instanceof Float||v instanceof Double){double d=((Number)v).doubleValue();
    return Double.isFinite(d)?(d==Math.rint(d)?String.format(java.util.Locale.US,"%.1f",d):Double.toString(d)):"0";}
  if(v instanceof Number||v instanceof Boolean)return v.toString();
  if(v instanceof Character||v instanceof CharSequence)return esc(v.toString());
  if(v instanceof Map<?,?>m){StringBuilder b=new StringBuilder("{");boolean f=true;
    for(Map.Entry<?,?>e:m.entrySet()){if(!f)b.append(',');f=false;
      b.append(esc(String.valueOf(e.getKey())));b.append(':');b.append(lit(e.getValue()));}
    return b.append('}').toString();}
  if(v.getClass().isArray()){StringBuilder b=new StringBuilder("[");
    for(int i=0;i<Array.getLength(v);i++){if(i>0)b.append(',');b.append(lit(Array.get(v,i)));}
    return b.append(']').toString();}
  List<?>l=(List<?>)v;StringBuilder b=new StringBuilder("[");
  for(int i=0;i<l.size();i++){if(i>0)b.append(',');b.append(lit(l.get(i)));}
  return b.append(']').toString();}
static String esc(String s){StringBuilder b=new StringBuilder("\"");
  for(char c:s.toCharArray())switch(c){
    case '"'->b.append("\\\"");case '\\'->b.append("\\\\");
    case '\n'->b.append("\\n");case '\r'->b.append("\\r");case '\t'->b.append("\\t");
    default->b.append(c);}
  return b.append('"').toString();}
static class P{String s;int i;
  P(String s){this.s=s;}
  static Map<String,Object> o(String s){P p=new P(s);return(Map<String,Object>)p.v();}
  void sp(){while(i<s.length()&&(s.charAt(i)==' '||s.charAt(i)=='\t'))i++;}
  Object v(){sp();char c=s.charAt(i);
    if(c=='{'){Map<String,Object>m=new LinkedHashMap<>();i++;sp();
      if(s.charAt(i)=='}'){i++;return m;}
      while(true){String k=(String)v();sp();i++;m.put(k,v());sp();
        if(s.charAt(i)==','){i++;continue;}i++;break;}return m;}
    if(c=='['){List<Object>l=new ArrayList<>();i++;sp();
      if(s.charAt(i)==']'){i++;return l;}
      while(true){l.add(v());sp();if(s.charAt(i)==','){i++;continue;}i++;break;}return l;}
    if(c=='"')return str();
    if(c=='t'||c=='f'){boolean b=c=='t';i+=b?4:5;return b;}
    if(c=='n'){i+=4;return null;}
    return num();}
  String str(){i++;StringBuilder b=new StringBuilder();
    for(;;){char c=s.charAt(i++);if(c=='"')return b.toString();
      if(c=='\\'){char e=s.charAt(i++);switch(e){
        case 'n'->b.append('\n');case 't'->b.append('\t');case 'r'->b.append('\r');
        case 'b'->b.append('\b');case 'f'->b.append('\f');
        case 'u'->{b.append((char)Integer.parseInt(s.substring(i,i+4),16));i+=4;}
        default->b.append(e);}}
      else b.append(c);}}
  Object num(){int st=i;if(s.charAt(i)=='-')i++;
    while(i<s.length()&&Character.isDigit(s.charAt(i)))i++;
    boolean d=false;
    if(i<s.length()&&s.charAt(i)=='.'){d=true;i++;
      while(i<s.length()&&Character.isDigit(s.charAt(i)))i++;}
    if(i<s.length()&&(s.charAt(i)=='e'||s.charAt(i)=='E')){d=true;i++;
      if(s.charAt(i)=='+'||s.charAt(i)=='-')i++;
      while(i<s.length()&&Character.isDigit(s.charAt(i)))i++;}
    String t=s.substring(st,i);
    return d?(Object)Double.valueOf(t):Long.valueOf(t);}}
}"##;
