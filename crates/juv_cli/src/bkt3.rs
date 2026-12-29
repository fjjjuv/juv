//! `JuvActivity.java` — blocs générés : pont fichier
//! `.juv_bridge_req/resp` (zero-config) + WebView `ui="web"` (N61).

/// Watcher `.juv_bridge_req` → dispatch → `.juv_bridge_resp` (atomique).
/// Ops : `perm` (N63) et `http` (N60 → HttpURLConnection, HTTPS+certs
/// plateforme). Erreur d'op → resp `err`, jamais de req perdue.
pub fn bridge_java() -> &'static str {
    "    // --- pont fichier natif↔Java (zero-config) ---\n\
     \x20   private Thread bridge;\n\
     \x20   private void startBridge(final File dir) {\n\
     \x20       bridge = new Thread(() -> bridgeLoop(dir));\n\
     \x20       bridge.setDaemon(true);\n\
     \x20       bridge.start();\n\
     \x20   }\n\
     \x20   private void bridgeLoop(File dir) {\n\
     \x20       File req = new File(dir, \".juv_bridge_req\");\n\
     \x20       while (!Thread.currentThread().isInterrupted()) {\n\
     \x20           try {\n\
     \x20               if (req.exists()) {\n\
     \x20                   String s = new String(readAll(req), \"UTF-8\");\n\
     \x20                   req.delete();\n\
     \x20                   String[] p = s.split(\"\\n\", 3);\n\
     \x20                   String ans;\n\
     \x20                   try { ans = p.length == 3 ? dispatch(p[1], p[2]) : \"err\\nbad req\"; }\n\
     \x20                   catch (Exception ex) { ans = \"err\\n\" + ex.getMessage(); }\n\
     \x20                   writeResp(dir, p[0], ans);\n\
     \x20               }\n\
     \x20               Thread.sleep(40);\n\
     \x20           } catch (InterruptedException e) { return; }\n\
     \x20             catch (Exception e) { /* req illisible — on continue */ }\n\
     \x20       }\n\
     \x20   }\n\
     \x20   private String dispatch(String op, String pay) throws Exception {\n\
     \x20       if (\"perm\".equals(op)) return askPerm(pay.trim());\n\
     \x20       if (\"http\".equals(op)) return \"ok\\n\" + doHttp(pay);\n\
     \x20       return \"err\\nunknown op \" + op;\n\
     \x20   }\n\
     \x20   private String doHttp(String pay) throws Exception {\n\
     \x20       String[] p = pay.split(\"\\n\", 3);\n\
     \x20       HttpURLConnection c = (HttpURLConnection) new URL(p[1]).openConnection();\n\
     \x20       c.setRequestMethod(p[0]);\n\
     \x20       c.setConnectTimeout(15000); c.setReadTimeout(15000);\n\
     \x20       if (p.length == 3 && !p[2].isEmpty()) {\n\
     \x20           c.setDoOutput(true);\n\
     \x20           c.getOutputStream().write(p[2].getBytes(\"UTF-8\"));\n\
     \x20       }\n\
     \x20       int code = c.getResponseCode();\n\
     \x20       InputStream in = code >= 400 ? c.getErrorStream() : c.getInputStream();\n\
     \x20       ByteArrayOutputStream buf = new ByteArrayOutputStream();\n\
     \x20       if (in != null) { byte[] b = new byte[8192]; int r;\n\
     \x20           while ((r = in.read(b)) > 0) buf.write(b, 0, r); in.close(); }\n\
     \x20       c.disconnect();\n\
     \x20       return code + \"\\n\" + buf.toString(\"UTF-8\");\n\
     \x20   }\n\
     \x20   private void writeResp(File dir, String id, String ans) throws Exception {\n\
     \x20       File t = new File(dir, \".juv_bridge_resp.tmp\");\n\
     \x20       FileOutputStream f = new FileOutputStream(t);\n\
     \x20       f.write((id + \"\\n\" + ans).getBytes(\"UTF-8\"));\n\
     \x20       f.close();\n\
     \x20       t.renameTo(new File(dir, \".juv_bridge_resp\"));\n\
     \x20   }\n\
     \x20   private byte[] readAll(File f) throws Exception {\n\
     \x20       FileInputStream in = new FileInputStream(f);\n\
     \x20       byte[] b = new byte[(int) f.length()]; int off = 0, r;\n\
     \x20       while (off < b.length && (r = in.read(b, off, b.length - off)) > 0) off += r;\n\
     \x20       in.close(); return b;\n\
     \x20   }\n"
}

/// `ui = "web"` : WebView plein écran. `index.html` du bundle si
/// présent, sinon console auto — `print()` y défile via la pompe
/// `.juv_bridge_out` (N61). `add()` JS reçoit une ligne échappée.
pub fn webview_java() -> &'static str {
    "    // --- ui=\"web\" — WebView + console print (N61) ---\n\
     \x20   private WebView web;\n\
     \x20   private static final String CONSOLE_HTML =\n\
     \x20       \"<html><body style='background:#111;color:#ddd;font:14px monospace'><div id='c'></div>\"\n\
     \x20       + \"<script>function add(t){var e=document.createElement('div');e.textContent=t;\"\n\
     \x20       + \"document.getElementById('c').appendChild(e);window.scrollTo(0,1e9)}\"\n\
     \x20       + \"</script></body></html>\";\n\
     \x20   private volatile boolean jsReady;\n\
     \x20   private void showWeb(final File dir) {\n\
     \x20       web = new WebView(this);\n\
     \x20       web.getSettings().setJavaScriptEnabled(true);\n\
     \x20       setContentView(web);\n\
     \x20       web.setWebViewClient(new JuvWebClient(dir));\n\
     \x20       File idx = new File(dir, \"index.html\");\n\
     \x20       // file:// vers files/ = ERR_ACCESS_DENIED → le dir de l'app\n\
     \x20       // est servi par JuvWebClient (hôte factice, interception).\n\
     \x20       if (idx.exists()) web.loadUrl(\"https://appassets.juv/index.html\");\n\
     \x20       else web.loadDataWithBaseURL(null, CONSOLE_HTML, \"text/html\", \"UTF-8\", null);\n\
     \x20       Thread out = new Thread(() -> outPump(dir));\n\
     \x20       out.setDaemon(true);\n\
     \x20       out.start();\n\
     \x20   }\n\
     \x20   private void outPump(File dir) {\n\
     \x20       File out = new File(dir, \".juv_bridge_out\");\n\
     \x20       long off = 0;\n\
     \x20       // `onPageFinished` tire trop tôt (about:blank) → on sonde\n\
     \x20       // `typeof add` : les lignes ne partent qu'une fois le\n\
     \x20       // handler JS réellement défini (sinon elles sont perdues).\n\
     \x20       try { while (!jsReady) {\n\
     \x20           runOnUiThread(() -> web.evaluateJavascript(\"typeof add==='function'\",\n\
     \x20               v -> jsReady = \"true\".equals(v)));\n\
     \x20           Thread.sleep(200);\n\
     \x20       } } catch (Exception e) { return; }\n\
     \x20       try {\n\
     \x20           for (;;) {\n\
     \x20               if (out.exists() && out.length() > off) {\n\
     \x20                   FileInputStream in = new FileInputStream(out);\n\
     \x20                   in.skip(off);\n\
     \x20                   byte[] b = new byte[(int) (out.length() - off)];\n\
     \x20                   int r = in.read(b); in.close();\n\
     \x20                   if (r > 0) { off += r; pushLines(new String(b, 0, r, \"UTF-8\")); }\n\
     \x20               }\n\
     \x20               Thread.sleep(80);\n\
     \x20           }\n\
     \x20       } catch (Exception e) { /* pompe stoppée avec l'app */ }\n\
     \x20   }\n\
     \x20   private void pushLines(String chunk) {\n\
     \x20       if (web == null) return;\n\
     \x20       StringBuilder js = new StringBuilder();\n\
     \x20       for (String l : chunk.split(\"\\n\", -1))\n\
     \x20           if (!l.isEmpty()) js.append(\"add(\").append(jsq(l)).append(\");\");\n\
     \x20       final String j = js.toString();\n\
     \x20       if (j.length() > 0)\n\
     \x20           runOnUiThread(() -> web.evaluateJavascript(j, null));\n\
     \x20   }\n\
     \x20   private static String jsq(String s) {\n\
     \x20       return \"'\" + s.replace(\"\\\\\", \"\\\\\\\\\").replace(\"'\", \"\\\\'\")\n\
     \x20           .replace(\"\\r\", \"\") + \"'\";\n\
     \x20   }\n"
}
