//! Pont natif généré (M9) — `JuvBridge.java` (paquet FIXE
//! `com.juv.runtime` : les symboles JNI exportés par `libjuv.so`
//! portent ce nom, cf. `juv_ffi`), header `juvapp.h` pour iOS/desktop,
//! et `AppDelegate.swift` (lanceur iOS → API C `juv_app_*`).

use crate::bman::Manifest;

/// `com/juv/runtime/JuvBridge.java` — facade native unique : tous
/// les `JuvActivity` générés (quel que soit leur package) passent par
/// cette classe → noms de symboles JNI stables dans `libjuv.so`.
pub fn juv_bridge() -> String {
    String::from(
        "// Généré par `juv build android` — pont vers libjuv.so.\n\
         package com.juv.runtime;\n\
         public class JuvBridge {\n\
         \x20   static { System.loadLibrary(\"juv\"); }\n\
         \x20   // Démarre l'app : dir = dossier contenant `main` (assets extraits).\n\
         \x20   public static native int juvStart(String dir, String main);\n\
         \x20   // Hook de cycle de vie → fn Juv du même nom.\n\
         \x20   public static native void juvHook(String name);\n\
         \x20   // Arrêt propre de la session applicative.\n\
         \x20   public static native void juvStop();\n\
         \x20   // Dernier message d'erreur natif (ou \"\").\n\
         \x20   public static native String juvLastError();\n\
         }\n",
    )
}

/// `juvapp.h` — bridging header iOS/desktop : surface C de libjuv.
pub fn juvapp_h() -> String {
    String::from(
        "// juvapp.h — pont C vers libjuv (généré par `juv build`).\n\
         // iOS : ajouter au bridging header — #include \"juvapp.h\"\n\
         #pragma once\n\
         #ifdef __cplusplus\nextern \"C\" {\n#endif\n\
         int         juv_app_start(const char* dir, const char* main);\n\
         void        juv_app_hook(const char* name);\n\
         void        juv_app_stop(void);\n\
         const char* juv_last_error(void);\n\
         #ifdef __cplusplus\n}\n#endif\n",
    )
}

/// `AppDelegate.swift` (iOS) — démarre le runtime sur les ressources
/// du bundle, puis cycle de vie → `juv_app_hook`. Permissions =
/// Info.plist généré (le système affiche ses propres dialogues).
pub fn app_delegate(m: &Manifest) -> String {
    let mut s = format!(
        "// Généré par `juv build ios` — lanceur (nécessite juvapp.h\n\
         // dans le bridging header + libjuv.a lié à la cible).\n\
         import UIKit\n\
         @main class AppDelegate: UIResponder, UIApplicationDelegate {{\n\
         \x20   var window: UIWindow?\n\
         \x20   func application(_ a: UIApplication, didFinishLaunchingWithOptions o: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {{\n\
         \x20       let dir = Bundle.main.resourcePath ?? \".\"\n\
         \x20       juv_app_start(dir, \"{main}\")\n\
         \x20       return true\n\
         \x20   }}\n",
        main = m.main
    );
    if m.lifecycle.iter().any(|h| h == "on_resume") {
        s.push_str(
            "    func applicationDidBecomeActive(_ a: UIApplication) { juv_app_hook(\"on_resume\") }\n",
        );
    }
    if m.lifecycle.iter().any(|h| h == "on_pause") {
        s.push_str(
            "    func applicationWillResignActive(_ a: UIApplication) { juv_app_hook(\"on_pause\") }\n",
        );
    }
    s.push_str(
        "    func applicationWillTerminate(_ a: UIApplication) { juv_app_stop() }\n}\n",
    );
    s
}
