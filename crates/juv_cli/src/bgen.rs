//! Générateurs de manifestes OS (M9.1) — `AndroidManifest.xml`
//! and `Info.plist` from the Juv manifest. Tables of
//! correspondance : `docs/architecture/04-packaging-mobile-desktop.md`.

use crate::bman::Manifest;

/// Juv → Android `uses-permission` (per the spec's table).
fn android_perm(n: &str) -> &'static [&'static str] {
    match n {
        "camera" => &["android.permission.CAMERA"],
        "micro" => &["android.permission.RECORD_AUDIO"],
        "gps" => &["android.permission.ACCESS_FINE_LOCATION"],
        "gps_background" => &["android.permission.ACCESS_BACKGROUND_LOCATION"],
        "stockage" => &[
            "android.permission.READ_EXTERNAL_STORAGE",
            "android.permission.WRITE_EXTERNAL_STORAGE",
        ],
        "bluetooth" => &[
            "android.permission.BLUETOOTH_CONNECT",
            "android.permission.BLUETOOTH_SCAN",
        ],
        "reseau" => &["android.permission.INTERNET"],
        "notifications" => &["android.permission.POST_NOTIFICATIONS"],
        _ => &[],
    }
}

/// Juv → Apple `*UsageDescription` key (iOS + macOS).
fn apple_perm(n: &str) -> Option<&'static str> {
    Some(match n {
        "camera" => "NSCameraUsageDescription",
        "micro" => "NSMicrophoneUsageDescription",
        "gps" => "NSLocationWhenInUseUsageDescription",
        "gps_background" => "NSLocationAlwaysAndWhenInUseUsageDescription",
        "stockage" => "NSDocumentsFolderUsageDescription",
        "bluetooth" => "NSBluetoothAlwaysUsageDescription",
        _ => return None,
    })
}

/// Minimal XML escaping for manifest values.
fn xe(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}

/// `AndroidManifest.xml` complet (permissions + wired usb/serial).
pub fn android_manifest(m: &Manifest) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <manifest xmlns:android=\"http://schemas.android.com/apk/res/android\"\n\
         \x20   package=\"",
    );
    s.push_str(&xe(if m.id.is_empty() { "com.juv.app" } else { &m.id }));
    s.push_str("\">\n");
    // Sans `uses-sdk`, targetSdk=1 → Android 14+ refuse l'install (N57) ;
    // minSdk 24 = API du `--target` NDK (bapk2), target 34 = platform installée.
    s.push_str("  <uses-sdk android:minSdkVersion=\"24\" android:targetSdkVersion=\"34\"/>\n");
    // INTERNET toujours : les builtins `http_*` en dépendent (N58) —
    // dédupliqué si `perms = ["reseau"]` l'ajoute aussi.
    let mut perms: Vec<&str> = vec!["android.permission.INTERNET"];
    for p in &m.perms {
        for a in android_perm(&p.name) {
            if !perms.contains(a) {
                perms.push(*a);
            }
        }
        if p.name == "usb" || p.name == "serial" {
            s.push_str("  <uses-feature android:name=\"android.hardware.usb.host\"/>\n");
        }
    }
    for a in perms {
        s.push_str(&format!("  <uses-permission android:name=\"{a}\"/>\n"));
    }
    if m.wired.iter().any(|w| w == "usb" || w == "serial") {
        s.push_str("  <uses-feature android:name=\"android.hardware.usb.host\"/>\n");
    }
    // APK signé debug → debuggable (run-as, logcat) : cohérent avec
    // `signature debug` — les builds release viendront avec le sign-
    // ing release (pas encore implémenté).
    s.push_str(
        "  <application android:usesCleartextTraffic=\"true\" android:debuggable=\"true\" android:label=\"",
    );
    s.push_str(&xe(&m.name));
    if !m.icon.is_empty() {
        s.push_str(&format!("\" android:icon=\"@mipmap/{}", xe(&m.icon)));
    }
    s.push_str(
        "\">\n    <activity android:name=\".JuvActivity\" android:exported=\"true\">\n\
         \x20     <intent-filter>\n\
         \x20       <action android:name=\"android.intent.action.MAIN\"/>\n\
         \x20       <category android:name=\"android.intent.category.LAUNCHER\"/>\n\
         \x20     </intent-filter>\n",
    );
    if m.wired.iter().any(|w| w == "usb" || w == "serial") || m.perms.iter().any(|p| p.name == "usb")
    {
        s.push_str(
            "      <intent-filter>\n\
             \x20       <action android:name=\"android.hardware.usb.action.USB_DEVICE_ATTACHED\"/>\n\
             \x20     </intent-filter>\n",
        );
    }
    s.push_str("    </activity>\n  </application>\n</manifest>\n");
    s
}

/// `Info.plist` (iOS + macOS) — UsageDescriptions + ATS réseau.
pub fn info_plist(m: &Manifest) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <plist version=\"1.0\">\n<dict>\n\
         \x20 <key>CFBundleName</key><string>",
    );
    s.push_str(&xe(&m.name));
    s.push_str("</string>\n  <key>CFBundleIdentifier</key><string>");
    s.push_str(&xe(if m.id.is_empty() { "com.juv.app" } else { &m.id }));
    s.push_str("</string>\n  <key>CFBundleShortVersionString</key><string>");
    s.push_str(&xe(if m.version.is_empty() { "1.0.0" } else { &m.version }));
    s.push_str("</string>\n");
    for p in &m.perms {
        if let Some(k) = apple_perm(&p.name) {
            s.push_str(&format!(
                "  <key>{k}</key><string>{}</string>\n",
                xe(p.msg.as_deref().unwrap_or(&juv_rt::terr!("required by the application", "requis par l'application")))
            ));
        }
    }
    if m.perms.iter().any(|p| p.name == "reseau") {
        s.push_str(
            "  <key>NSAppTransportSecurity</key><dict>\n\
             \x20   <key>NSAllowsArbitraryLoads</key><true/>\n  </dict>\n",
        );
    }
    s.push_str("</dict>\n</plist>\n");
    s
}
