//! Lanceur Android généré (M9.3) — `JuvActivity.java` complet :
//! extraction des assets `.juv` → stockage interne, démarrage du
//! runtime via `JuvBridge.juvStart` (libjuv.so), demande runtime des
//! permissions du manifeste, cycle de vie → `JuvBridge.juvHook`,
//! USB OTG via `UsbManager`. Java (pas Kotlin) → compile sans plugin.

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

/// `JuvActivity.java` — point d'entrée : assets → runtime → hooks.
pub fn juv_activity(m: &Manifest) -> String {
    let pkg = if m.id.is_empty() { "com.juv.app" } else { &m.id };
    let mut s = format!(
        "// Généré par `juv build android` — ne pas éditer à la main.\n\
         package {pkg};\n\
         import android.app.Activity;\n\
         import android.content.pm.PackageManager;\n\
         import android.content.res.AssetManager;\n\
         import android.hardware.usb.UsbDevice;\n\
         import android.hardware.usb.UsbManager;\n\
         import android.os.Bundle;\n\
         import com.juv.runtime.JuvBridge;\n\
         import java.io.File;\n\
         import java.io.FileOutputStream;\n\
         import java.io.InputStream;\n\
         import java.util.ArrayList;\n\
         public class JuvActivity extends Activity {{\n\
         \x20   private static final String JUV_MAIN = \"{main}\";\n\n\
         \x20   // --- autorisations unifiées (manifeste app.juv) ---\n\
         \x20   private static final String[] JUV_PERMS = {{\n",
        main = m.main
    );
    for p in &m.perms {
        if let Some(c) = perm_const(&p.name) {
            s.push_str(&format!("        {c},\n"));
        }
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
         \x20   // --- assets .juv → stockage interne (assets: = read-only) ---\n\
         \x20   private void extractAssets(String from, File to) throws Exception {\n\
         \x20       AssetManager am = getAssets();\n\
         \x20       String[] list = am.list(from);\n\
         \x20       if (list == null) return;\n\
         \x20       for (String n : list) {\n\
         \x20           String child = from.isEmpty() ? n : from + \"/\" + n;\n\
         \x20           String[] sub = am.list(child);\n\
         \x20           if (sub != null && sub.length > 0) { extractAssets(child, new File(to, n)); continue; }\n\
         \x20           to.mkdirs();\n\
         \x20           InputStream in = am.open(child);\n\
         \x20           FileOutputStream out = new FileOutputStream(new File(to, n));\n\
         \x20           byte[] buf = new byte[8192]; int r;\n\
         \x20           while ((r = in.read(buf)) > 0) out.write(buf, 0, r);\n\
         \x20           in.close(); out.close();\n\
         \x20       }\n\
         \x20   }\n\n\
         \x20   // --- cycle de vie → runtime Juv ---\n\
         \x20   @Override protected void onCreate(Bundle b) {\n\
         \x20       super.onCreate(b);\n\
         \x20       askPermissions();\n\
         \x20       File dir = new File(getFilesDir(), \"juvapp\");\n\
         \x20       try { if (!new File(dir, JUV_MAIN).exists()) extractAssets(\"\", dir); }\n\
         \x20       catch (Exception e) { throw new RuntimeException(e); }\n\
         \x20       JuvBridge.juvStart(dir.getAbsolutePath(), JUV_MAIN);\n",
    );
    if m.wired.iter().any(|w| w == "usb" || w == "serial") {
        s.push_str(
            "        // USB OTG — périphérique déjà branché ?\n\
             \x20       UsbDevice d = getIntent().getParcelableExtra(UsbManager.EXTRA_DEVICE);\n\
             \x20       if (d != null) JuvBridge.juvHook(\"on_usb\");\n",
        );
    }
    s.push_str("    }\n");
    for (hook, meth) in [("on_resume", "onResume"), ("on_pause", "onPause"), ("on_stop", "onStop")] {
        if m.lifecycle.iter().any(|h| h == hook) {
            s.push_str(&format!(
                "    @Override protected void {meth}() {{ super.{meth}(); JuvBridge.juvHook(\"{hook}\"); }}\n"
            ));
        }
    }
    s.push_str(
        "    @Override protected void onDestroy() { super.onDestroy(); JuvBridge.juvStop(); }\n}\n",
    );
    s
}
