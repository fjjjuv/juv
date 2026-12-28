//! `juv ingest <f.py>` — X1 v0: lowers Python code into Juv.
//! `python -c` (`ast` → JSON via `pyast`) → `.juv` source alongside:
//! foreign code becomes native Juv — same lexer → same GSP →
//! same C crystallization. `import` → comment + warn.

pub use ingdrv::ingest;

mod cc;
mod rc; mod rcd; mod rcd2; mod rcd3; mod rcd4; mod rct;
mod rce; mod rce2; mod rce2b; mod rce3; mod rce4; mod rce5; mod rce6;
mod rcs; mod rcs2; mod rcs3; mod rcs4; mod rcs5; mod rch; mod rlx; mod rlx2;
mod elp; mod elpb; mod elx; mod elx2;
mod elpe; mod elpe2; mod elpe2b; mod elpe2c; mod elpe3; mod elpe4; mod elpe5;
mod elps; mod elps2; mod elps3; mod elps3b; mod elps4; mod elps4b; mod elps5;
mod elps6; mod elps7; mod elps8; mod elps9;
mod rrp; mod rrpb; mod rrx; mod rmet;
mod rrpe; mod rrpe2; mod rrpe3; mod rrpe4; mod rrpe5; mod rrpe6; mod rrps; mod rrps2;
mod ccd; mod ccd2; mod cce; mod cce2; mod cce3;
mod ccs; mod ccs2; mod ccs3; mod ccsr; mod clx; mod clx2;
mod jlp; mod jlpb; mod jlx; mod jlx2;
mod jlpe; mod jlpe2; mod jlpe3; mod jlpe3b; mod jlpe4; mod jlpe5; mod jlpe6; mod jlpe7;
mod jlps; mod jlps2; mod jlps3; mod jlps4;
mod jse; mod jse2; mod jse3; mod jse3b; mod jse4; mod jse5; mod jse6; mod jse7; mod jsex;
mod ll; mod ll2; mod lmod;
mod lp; mod lpf; mod lpe; mod lpe2; mod lpe3; mod lps; mod lps2; mod lps3;
mod jsarg; mod jscnt; mod jsj; mod jsj2; mod jsj3;
mod jsl; mod jsl2; mod jslbl; mod jslr; mod jsobj; mod jsobj2; mod jls;
mod jsm; mod jsm2; mod jsm2b; mod jsm3; mod jsm3b; mod jsm4; mod jsm4b; mod jsm5;
mod jsp; mod jsp2; mod jsp3; mod jsp4; mod jsp5; mod jspd; mod jspd2; mod jspf; mod jspf2;
mod jsimp; mod jspi; mod jspi2;
mod pat; mod pyast; mod pyp; mod pypat; mod pypat2; mod pyimp;
mod pydunder;
mod pyexpr; mod pyexpr2; mod pyexpr3; mod pyexpr4; mod pyexpr5;
mod pypexpr; mod pypexpr2; mod pypexpr3; mod pypexpr4; mod pypexpr5;
mod pypstmt; mod pypstmt2; mod pypstmt3; mod pypstmt4;
mod pytok; mod pytok2; mod pytoks; mod pytoks2; mod pytoke; mod pytokf;
mod stmt; mod stmt2; mod stmt_extra; mod stmt_extra2;
mod ingchk; mod ingdrv; mod ingast;
