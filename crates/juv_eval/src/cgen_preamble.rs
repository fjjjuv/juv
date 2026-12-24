//! C preamble injected before each crystallized library:
//! helpers bit-patterns (ABI i64), floor-div sémantique Python,
//! return buffers (`juv_rb`/`juv_sb`), str concat, dict/set
//! lookup and the contract error channel (`juv_err`).

pub(crate) const PREAMBLE: &str = concat!(
    "#include <stdint.h>\n#include <string.h>\n#include <math.h>\n#include <stdio.h>\n#include <stdlib.h>\n",
    // Windows : stdout en mode texte traduit `\n`→`\r\n` — l'éval
    // Juv écrit `\n` brut. Mode binaire = sortie identique.
    "#ifdef _WIN32\n#include <io.h>\n#include <fcntl.h>\n",
    "static void juv_bin(void){static int d=0;",
    "if(!d){d=1;_setmode(_fileno(stdout),_O_BINARY);}}\n#else\n",
    "static void juv_bin(void){}\n#endif\n",
    "static void juv_pint(int64_t v){juv_bin();",
    "printf(\"%lld\\n\",(long long)v);}\n",
    // Juv float Display: integral -> `%.1f`, else shortest
    // round-trip WITHOUT exponent (Rust never produces one).
    "static void juv_pflt(double d){juv_bin();",
    "if(isnan(d)){puts(\"NaN\");return;}",
    "if(isinf(d)){puts(d<0?\"-inf\":\"inf\");return;}",
    "if(d==floor(d)){printf(\"%.1f\\n\",d);return;}",
    "char b[40];int p;",
    "for(p=1;p<=17;p++){snprintf(b,40,\"%.*g\",p,d);",
    "if(strtod(b,0)==d)break;}",
    "char*e=strchr(b,'e');if(!e){puts(b);return;}",
    "char dg[40];int nd=0,neg=(b[0]=='-');",
    "for(char*s=b+neg;s<e;s++)if(*s!='.')dg[nd++]=*s;",
    "dg[nd]=0;int ip=0;",
    "for(int i=neg;b[i]&&b[i]!='e'&&b[i]!='.';i++)ip++;",
    "int np=ip+atoi(e+1);if(neg)putchar('-');",
    "if(np<=0){printf(\"0.\");for(int i=0;i<-np;i++)putchar('0');puts(dg);}",
    "else if(np>=nd){fputs(dg,stdout);",
    "for(int i=0;i<np-nd;i++)putchar('0');putchar('\\n');}",
    "else{printf(\"%.*s.%s\\n\",np,dg,dg+np);}}\n",
    "static void juv_pstr(const char*s){juv_bin();puts(s?s:\"\");}\n",
    "static void juv_pbool(int64_t b){juv_bin();puts(b?\"true\":\"false\");}\n",
    "static double juv_i2d(int64_t b){double d;memcpy(&d,&b,8);return d;}\n",
    "static int64_t juv_d2i(double d){int64_t b;memcpy(&b,&d,8);return b;}\n",
    "static int64_t juv_fdiv(int64_t a,int64_t b){",
    "int64_t q=a/b,r=a%b;return (r!=0&&((r<0)!=(b<0)))?q-1:q;}\n",
    "static int64_t juv_rb[4100];\n",
    "static int64_t juv_ulen(const char*s){int64_t n=0;",
    "while(*s){if((*s&0xC0)!=0x80)n++;s++;}return n;}\n",
    // Arena bump 32Mio (buffers n_* ET strings) — jamais libérée
    // (référençable partout) ; au-delà → malloc fallback.
    "static char juv_arena[33554432];static size_t juv_arenap=0;\n",
    // Byte-granularity alloc (strings) — 8-aligned pour garder
    // les buffers i64 de juv_nalloc alignés.
    "static void*juv_salloc(int64_t n){n=(n+7)&~7LL;",
    "void*r=juv_arenap+(size_t)n<=sizeof(juv_arena)?",
    "juv_arena+juv_arenap:0;",
    "if(r)juv_arenap+=(size_t)n;else r=malloc(n);return r;}\n",
    // `str(int)` — Display Juv d'un int = %lld.
    "static int64_t juv_i2s(int64_t v){",
    "char*b=juv_salloc(24);snprintf(b,24,\"%lld\",(long long)v);",
    "return(int64_t)b;}\n",
    // `str(bool)` — littéraux Juv.
    "#define juv_b2s(v) ((v)?\"true\":\"false\")\n",
    // scat : résultat PERSISTANT dans l'arena (une variable str
    // survit aux concaténations suivantes — avant : buffer unique
    // écrasé par la concat d'après).
    "static int64_t juv_scat(int64_t a,int64_t b){",
    "const char*p=(const char*)a,*q=(const char*)b;",
    "size_t n=strlen(p)+strlen(q)+1;",
    "char*r=juv_salloc(n);size_t i=0;",
    "while(*p)r[i++]=*p++;while(*q)r[i++]=*q++;",
    "r[i]=0;return(int64_t)r;}\n",
    "static int64_t juv_dfind(int64_t*b,int64_t k){",
    "int64_t n=b[1];for(int64_t i=0;i<n;i++)",
    "if(b[3+2*i]==k)return i;return -1;}\n",
    "static int64_t juv_dfindS(int64_t*b,int64_t k){",
    "int64_t n=b[1];for(int64_t i=0;i<n;i++)",
    "if(!strcmp((char*)b[3+2*i],(char*)k))return i;return -1;}\n",
    "static int64_t juv_dget(int64_t*b,int64_t k){",
    "int64_t i=juv_dfind(b,k);if(i<0){b[0]=1;return 0;}",
    "return b[4+2*i];}\n",
    "static int64_t juv_dgetS(int64_t*b,int64_t k){",
    "int64_t i=juv_dfindS(b,k);if(i<0){b[0]=1;return 0;}",
    "return b[4+2*i];}\n",
    "static int64_t juv_sin(int64_t*b,int64_t x){",
    "int64_t n=b[1];for(int64_t i=0;i<n;i++)",
    "if(b[3+i]==x)return 1;return 0;}\n",
    "static int64_t juv_sinS(int64_t*b,int64_t x){",
    "int64_t n=b[1];for(int64_t i=0;i<n;i++)",
    "if(!strcmp((char*)b[3+i],(char*)x))return 1;return 0;}\n",
    // Dict write : remplace la paire si clé présente, sinon
    // insertion triée (bubble-shift) — cap dépassée → err=2.
    "static void juv_dput(int64_t*b,int64_t k,int64_t v){",
    "int64_t i=juv_dfind(b,k);if(i>=0){b[4+2*i]=v;return;}",
    "int64_t n=b[1];if(n>=b[2]){b[0]=2;return;}i=n-1;",
    "while(i>=0&&b[3+2*i]>k){b[5+2*i]=b[3+2*i];",
    "b[6+2*i]=b[4+2*i];i--;}",
    "b[5+2*i]=k;b[6+2*i]=v;b[1]=n+1;}\n",
    "static void juv_dputS(int64_t*b,int64_t k,int64_t v){",
    "int64_t i=juv_dfindS(b,k);if(i>=0){b[4+2*i]=v;return;}",
    "int64_t n=b[1];if(n>=b[2]){b[0]=2;return;}i=n-1;",
    "while(i>=0&&strcmp((char*)b[3+2*i],(char*)k)>0){",
    "b[5+2*i]=b[3+2*i];b[6+2*i]=b[4+2*i];i--;}",
    "b[5+2*i]=k;b[6+2*i]=v;b[1]=n+1;}\n",
    "static int64_t juv_err;\n",
    // Native call depth (per thread — pmap-safe):
    // self-recursive fns go through a counting wrapper; overflow
    // → `juv_err=9`, same ceiling as the interpreter (5000).
    "static _Thread_local int juv_d;\n",
    // juv_d decrement via `cleanup`: runs when the
    // __gd var goes out of scope on EVERY `return` of `juvimpl_*`.
    "static void juv_ddec(int64_t*p){(void)p;--juv_d;}\n",
    // n_* 1-D float : buffers `[err|len|cap|data…]` de doubles —
    // never freed (referenceable anywhere) → arena ci-dessus.
    "static void*juv_nalloc(int64_t n){size_t b=(size_t)(n+3)*8;",
    "void*r=juv_arenap+b<=sizeof(juv_arena)?juv_arena+juv_arenap:0;",
    "if(r)juv_arenap+=b;else r=malloc(b);return r;}\n",
    "static int64_t juv_nt1(int64_t n,double f){if(n<0)n=0;",
    "int64_t*b=juv_nalloc(n);b[0]=0;b[1]=n;b[2]=n;",
    "double*d=(double*)(b+3);for(int64_t i=0;i<n;i++)d[i]=f;",
    "return(int64_t)b;}\n",
    "static int64_t juv_nmul(int64_t a,int64_t b){",
    "int64_t*A=(int64_t*)a,*B=(int64_t*)b;int64_t n=A[1];",
    "if(B[1]!=n){juv_err=6;return 0;}",
    "int64_t*r=juv_nalloc(n);r[0]=0;r[1]=n;r[2]=n;",
    "double*x=(double*)(A+3),*y=(double*)(B+3),*z=(double*)(r+3);",
    "for(int64_t i=0;i<n;i++)z[i]=x[i]*y[i];return(int64_t)r;}\n",
    "static int64_t juv_nadd(int64_t a,int64_t b){",
    "int64_t*A=(int64_t*)a,*B=(int64_t*)b;int64_t n=A[1];",
    "if(B[1]!=n){juv_err=6;return 0;}",
    "int64_t*r=juv_nalloc(n);r[0]=0;r[1]=n;r[2]=n;",
    "double*x=(double*)(A+3),*y=(double*)(B+3),*z=(double*)(r+3);",
    "for(int64_t i=0;i<n;i++)z[i]=x[i]+y[i];return(int64_t)r;}\n",
    "static int64_t juv_nmuls(int64_t a,double s,int64_t m){",
    "int64_t*A=(int64_t*)a;int64_t n=A[1];",
    "int64_t*r=juv_nalloc(n);r[0]=0;r[1]=n;r[2]=n;",
    "double*x=(double*)(A+3),*z=(double*)(r+3);",
    "for(int64_t i=0;i<n;i++)z[i]=m?x[i]*s:x[i]+s;return(int64_t)r;}\n",
    "static double juv_nsum(int64_t a){int64_t*A=(int64_t*)a;",
    "int64_t n=A[1];double*x=(double*)(A+3),s=0;",
    "for(int64_t i=0;i<n;i++)s+=x[i];return s;}\n",
    "int64_t juv_get_err(){int64_t e=juv_err;juv_err=0;return e;}\n",
    "static int64_t j_neg(int64_t x){",
    "if(x==INT64_MIN){juv_err=5;return 0;}return -x;}\n",
);
