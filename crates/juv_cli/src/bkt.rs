//! Lanceur Android généré (M9.3) — `JuvActivity.java` complet :
//! demande runtime des permissions du manifeste, cycle de vie
//! `on_start`/`on_pause`/`on_resume` → Juv, USB OTG via
//! `UsbManager`. Java (pas Kotlin) → compile sans plugin.

use crate::bman::Manifest;

/// Juv → constante `Manifest.permission.*` Android.
fn perm_const(n: &str) -> Option<&'static str> {
    Some(match n {
        "camera" => "Manifest.permission.CAMERA",
        "micro" => "Manifest.permission.RECORD_AUDIO",
        "gps" => "Manifest.permission.ACCESS_FINE_LOCATION",
        "gps_background" => "Manifest.permission.ACCESS_BACKGROUND_LOCATION",
        "stockage" => "Manifest.permission.READ_EXTERNAL_STORAGE",
        "bluetooth" => "Manifest.permission.BLUETOOTH_CONNECT",
        "reseau" => "Manifest.permission.INTERNET",
        "notifications" => "Manifest.permission.POST_NOTIFICATIONS",
        _ => return None,
    })
}

/// `JuvActivity.java` — pont unique : permissions → cycle de vie
/// → runtime Juv (via `libjuv.so` quand présent — JNI standard).
pub fn juv_activity(m: &Manifest) -> String {
    let pkg = if m.id.is_empty() { "com.juv.app" } else { &m.id };
    let mut s = format!(
        "// Généré par `juv build android` — ne pas éditer à la main.\n\
         package {pkg};\n\
         import android.app.Activity;\n\
         import android.content.pm.PackageManager;\n\
         import android.hardware.usb.UsbDevice;\n\
         import android.hardware.usb.UsbManager;\n\
         import android.os.Bundle;\n\
         import java.util.ArrayList;\n\
         public class JuvActivity extends Activity {{\n\
         \x20   static {{ try {{ System.loadLibrary(\"juv\"); }} catch (Throwable t) {{}} }}\n\
         \x20   private static native void juvLifecycle(String hook);\n\
         \x20   private static native String juvEval(String name);\n\n\
         \x20   // --- autorisations unifiées (manifeste app.juv) ---\n\
         \x20   private static final String[] JUV_PERMS = {{\n"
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
         \x20   // --- cycle de vie → hooks Juv ---\n\
         \x20   @Override protected void onCreate(Bundle b) {\n\
         \x20       super.onCreate(b);\n\
         \x20       askPermissions();\n",
    );
    if m.wired.iter().any(|w| w == "usb" || w == "serial") {
        s.push_str(
            "        // USB OTG — périphérique déjà branché ?\n\
             \x20       UsbDevice d = getIntent().getParcelableExtra(UsbManager.EXTRA_DEVICE);\n\
             \x20       if (d != null) juvLifecycle(\"on_usb\");\n",
        );
    }
    s.push_str("        juvLifecycle(\"on_start\");\n    }\n");
    for (hook, meth) in [("on_resume", "onResume"), ("on_pause", "onPause"), ("on_stop", "onStop")] {
        if m.lifecycle.iter().any(|h| h == hook) {
            s.push_str(&format!(
                "    @Override protected void {meth}() {{ super.{meth}(); juvLifecycle(\"{hook}\"); }}\n"
            ));
        }
    }
    s.push_str("}\n");
    s
}

/// `AppDelegate.swift` minimal (iOS) — cycle de vie → hooks Juv ;
/// permissions = Info.plist + appels système (pas de boilerplate).
pub fn app_delegate(m: &Manifest) -> String {
    let mut s = String::from(
        "// Généré par `juv build ios` — squelette lanceur.\n\
         import UIKit\n\
         @main class AppDelegate: UIResponder, UIApplicationDelegate {\n\
         \x20   var window: UIWindow?\n\
         \x20   // Cycle de vie → hooks Juv (pont libjuv)\n",
    );
    if m.lifecycle.iter().any(|h| h == "on_start") {
        s.push_str(
            "    func application(_ a: UIApplication, didFinishLaunchingWithOptions o: [UIApplication.LaunchOptionsKey: Any]?) -> Bool { juvHook(\"on_start\"); return true }\n",
        );
    }
    if m.lifecycle.iter().any(|h| h == "on_resume") {
        s.push_str(
            "    func applicationDidBecomeActive(_ a: UIApplication) { juvHook(\"on_resume\") }\n",
        );
    }
    if m.lifecycle.iter().any(|h| h == "on_pause") {
        s.push_str(
            "    func applicationWillResignActive(_ a: UIApplication) { juvHook(\"on_pause\") }\n",
        );
    }
    s.push_str("}\n");
    s
}
