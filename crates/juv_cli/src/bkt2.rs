//! `JuvActivity.java` — blocs générés : permissions (N62/N63) +
//! pont fichier natif↔Java (zero-config `.juv_bridge_req/resp`).
//! `permFor` reprend la même table que [`perm_const`] — source
//! unique juv-name → constante Android.

use crate::bman::Manifest;

/// Juv → constante `Manifest.permission.*` Android.
fn perm_const(n: &str) -> Option<&'static str> {
    Some(match n {
        "camera" => "android.Manifest.permission.CAMERA",
        "micro" => "android.Manifest.permission.RECORD_AUDIO",
        "gps" => "android.Manifest.permission.ACCESS_FINE_LOCATION",
        "gps_background" => "android.Manifest.permission.ACCESS_BACKGROUND_LOCATION",
        "stockage" => "android.Manifest.permission.READ_EXTERNAL_STORAGE",
        "bluetooth" => "android.Manifest.permission.BLUETOOTH_CONNECT",
        "reseau" => "android.Manifest.permission.INTERNET",
        "notifications" => "android.Manifest.permission.POST_NOTIFICATIONS",
        _ => return None,
    })
}

/// Tableau JUV_PERMS/JUV_PERM_NAMES + demandes runtime + `.juv_perms`
/// (N62) + `permFor`/`askPerm` = demande mid-app du pont (N63).
pub fn perms_java(m: &Manifest) -> String {
    let mut names: Vec<&str> = vec!["reseau"];
    let mut s = String::from(
        "    // --- autorisations unifiées (manifeste app.juv) ---\n\
         \x20   private static final String[] JUV_PERMS = {\n\
         \x20       android.Manifest.permission.INTERNET,\n",
    );
    for p in &m.perms {
        if let Some(c) = perm_const(&p.name) {
            if !names.contains(&p.name.as_str()) {
                names.push(&p.name);
                s.push_str(&format!("        {c},\n"));
            }
        }
    }
    s.push_str("    };\n    private static final String[] JUV_PERM_NAMES = {\n");
    for n in &names {
        s.push_str(&format!("        \"{n}\",\n"));
    }
    s.push_str(
        "    };\n\
         \x20   private void askPermissions() {\n\
         \x20       ArrayList<String> need = new ArrayList<>();\n\
         \x20       for (String p : JUV_PERMS)\n\
         \x20           if (checkSelfPermission(p) != PackageManager.PERMISSION_GRANTED)\n\
         \x20               need.add(p);\n\
         \x20       if (!need.isEmpty())\n\
         \x20           requestPermissions(need.toArray(new String[0]), 1);\n\
         \x20   }\n\n\
         \x20   // N62 — granted → `{app}/.juv_perms`, lu par juv.\n\
         \x20   private void writePerms(File dir) {\n\
         \x20       StringBuilder sb = new StringBuilder();\n\
         \x20       for (int i = 0; i < JUV_PERMS.length; i++)\n\
         \x20           if (checkSelfPermission(JUV_PERMS[i]) == PackageManager.PERMISSION_GRANTED)\n\
         \x20               sb.append(JUV_PERM_NAMES[i]).append('\\n');\n\
         \x20       try {\n\
         \x20           FileOutputStream f = new FileOutputStream(new File(dir, \".juv_perms\"));\n\
         \x20           f.write(sb.toString().getBytes(\"UTF-8\"));\n\
         \x20           f.close();\n\
         \x20       } catch (Exception e) { /* pas de fichier = rien d'accordé */ }\n\
         \x20   }\n\
         \x20   @Override public void onRequestPermissionsResult(int r, String[] p, int[] g) {\n\
         \x20       super.onRequestPermissionsResult(r, p, g);\n\
         \x20       writePerms(new File(getFilesDir(), \"juvapp\"));\n\
         \x20       if (r == 42 && permLatch != null) {\n\
         \x20           permAns = g.length > 0 && g[0] == PackageManager.PERMISSION_GRANTED;\n\
         \x20           permLatch.countDown();\n\
         \x20       }\n\
         \x20   }\n\n\
         \x20   // N63 — ask_permission mid-app via le pont (latch : le\n\
         \x20   // thread natif attend la réponse du dialogue).\n\
         \x20   private volatile boolean permAns;\n\
         \x20   private volatile CountDownLatch permLatch;\n\
         \x20   private static String permFor(String n) {\n\
         \x20       switch (n) {\n",
    );
    for n in ["camera", "micro", "gps", "gps_background", "stockage", "bluetooth", "reseau", "notifications"] {
        s.push_str(&format!("            case \"{n}\": return {};\n", perm_const(n).unwrap()));
    }
    s.push_str(
        "            default: return null;\n\
         \x20       }\n\
         \x20   }\n\
         \x20   private String askPerm(final String juvName) throws Exception {\n\
         \x20       final String ap = permFor(juvName);\n\
         \x20       if (ap == null) return \"err\\nunknown perm \" + juvName;\n\
         \x20       if (checkSelfPermission(ap) == PackageManager.PERMISSION_GRANTED)\n\
         \x20           return \"ok\\n1\";\n\
         \x20       permLatch = new CountDownLatch(1);\n\
         \x20       runOnUiThread(() -> requestPermissions(new String[]{ap}, 42));\n\
         \x20       permLatch.await();\n\
         \x20       return permAns ? \"ok\\n1\" : \"ok\\n0\";\n\
         \x20   }\n",
    );
    s
}
