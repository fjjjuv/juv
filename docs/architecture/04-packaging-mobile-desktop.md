# M9 — Packaging multi-OS & orchestration universelle

`juv build <cible>` produit un paquet natif à partir d'un manifeste
Juv unique (`app.juv`) : zéro `AndroidManifest.xml`, `Info.plist`,
Gradle ou Xcode édités à la main. Juv est le chef d'orchestre —
les SDKs installés sur la machine font le reste (zéro dépendance
dans le compilateur Rust : tout est invoqué par `std::process`).

## Manifeste `app.juv` (syntaxe Juv, rien d'autre)

```juv
app {
    name = "Ma Calculette"
    id = "com.moi.calc"              # reverse-DNS unique
    version = "1.0.0"
    main = "src/main.juv"
    icon = "assets/icon.png"
    ui = "web"                        # web | native (cf. recyclage)
    perms = ["reseau", "stockage", {"camera" = "scanner les pièces"}]
    wired = ["usb", "serial"]         # périphériques filaires
    lifecycle = ["on_start", "on_pause", "on_resume"]
}
```

`juv build` parse ce fichier avec le parseur Juv existant (un bloc
`app {}` = dict évalué en sandbox — aucun code exécuté).

## Table permissions Juv → OS

| Juv | Android | iOS (Info.plist) | Windows | macOS | Linux |
|---|---|---|---|---|---|
| `camera` | `CAMERA` | `NSCameraUsageDescription` | `webcam` capability | `NSCameraUsageDescription` | — |
| `micro` | `RECORD_AUDIO` | `NSMicrophoneUsageDescription` | `microphone` | `NSMicrophoneUsageDescription` | — |
| `gps` | `ACCESS_FINE_LOCATION` | `NSLocationWhenInUseUsageDescription` | `location` | `NSLocationWhenInUseUsageDescription` | — |
| `gps_background` | `ACCESS_BACKGROUND_LOCATION` | `NSLocationAlwaysAndWhenInUseUsageDescription` | `location` | idem + mode bg | — |
| `stockage` | `READ/WRITE_EXTERNAL_STORAGE` + scoped | `—` | `documentsLibrary`+ | `NSDocumentsFolderUsageDescription` | — |
| `bluetooth` | `BLUETOOTH_CONNECT/SCAN` | `NSBluetoothAlwaysUsageDescription` | `bluetooth` | `NSBluetoothAlwaysUsageDescription` | — |
| `usb` | intent-filter `USB_DEVICE_ATTACHED` + `android.hardware.usb.host` | `com.apple.developer.usb` entitlement | `DeviceCapability` | entitlement USB | rules udev générées |
| `serial` | via `usb` (OTG CDC) | — | `serialcommunication` | — | groupe `dialout` documenté |
| `reseau` | `INTERNET` | `NSAppTransportSecurity` | `internetClient` | `com.apple.security.network.client` | — |
| `notifications` | `POST_NOTIFICATIONS` (33+) | `UNUserNotificationCenter` | `toast` capability | `NSUserNotification` | — |

Clé dict `{ "perm" = "message" }` → texte `UsageDescription` iOS/macOS ;
`wired` génère les filtres/entitlements automatiquement.

## Détection multi-langages & anti-conflits

`juv build` scanne le projet une fois :

```
.juv          → compilé par juv_cgen (cristal) ou embarqué (VM)
.c/.cpp/.rs   → ABI C : compilé en .so/.dll cible, frontière = i64/ptr
.java/.kt     → Android : javac/kotlinc → .dex, isolé dans son package
.html/.css/.js→ UI recyclée (WebView) ou traduite si ui = "native"
```

Garde-fous (jamais de plantage aveugle) :

- **Espaces de noms** : chaque langage dans son préfixe (`c:`, `java:`…),
  collisions de symboles détectées avant link (table `native_sig`).
- **Frontière mémoire** : passage par la C-ABI existante (i64/f64/ptr,
  buffers `[err|len|cap|data]`) — jamais d'objet vivant partagé entre
  deux GC/RAII ; les handles étrangers sont des entiers opaques.
- **Types** : marshalling déjà spécifié (`foreign_sig`) ; un type non
  traductible → erreur de build nommée (fichier:ligne), pas de UB.
- **Arch/OS** : cible = `(os, abi)` — `aarch64-android`, `x86_64-pc`…
  chaque source vérifie que son toolchain produit la bonne cible ;
  incompatibilité → diagnostic français clair (« `serial` indisponible
  sous iOS — retiré de `wired` ou conditionner `cible == "android"` »).
- **Cache incrémental** : `.juvbuild/` hash (mtime+sha court) par
  fichier-langue — une source inchangée n'est jamais recompilée.

## Recyclage d'interface (HTML/UI → natif)

- `ui = "web"` : l'UI HTML/CSS existante est embarquée dans une
  **WebView native** de l'OS (WebView2 Android, WKWebView iOS,
  WebView2 Windows, WKWebView macOS, WebKitGTK optionnel Linux) —
  pont JS↔Juv injecté (`window.juv.call(name, args)` → builtin Juv).
- `ui = "native"` : la description UI simple (dicts Juv
  `{btn:"OK", on:fn}` ou balises HTML basiques) est traduite en
  widgets natifs de l'OS — MVP : bouton/label/champ/liste.

## Pipeline `juv build <cible>`

```
app.juv → scan fichiers → plan par langue → compile parallèle
        → .so/.dll par ABI cible + lanceur natif minimal (C, ~200 lignes,
          point d'entrée OS qui charge la VM + le bundle)
        → packager SDK local : aapt/gradle (apk,xapk), xcodebuild (ipa),
          juv_cgen + rc (exe), app bundler (app/dmg), AppImage tool (linux)
        → vérif signatures (keystore debug auto-généré, Android) + taille
```

Le lanceur natif est **implémenté** (`libjuv` = crate `juv_ffi`,
cdylib+staticlib, zéro-dep) : API C `juv_app_start(dir,main)` →
`juv_eval::AppSession` (thread dédié : boot → `on_start` → corps →
pompe à hooks), `juv_app_hook("on_pause")` appelle la fn Juv du
même nom, `juv_app_stop`/`juv_last_error`. Android : JNI
`com.juv.runtime.JuvBridge` (vtable JNIEnv directe — pas de crate
jni) via `JuvBridge.java` généré + `JuvActivity.java` (extraction
assets → `filesDir`, `requestPermissions`, `UsbManager`). iOS :
`AppDelegate.swift` + `juvapp.h` (bridging header). Absence de SDK
cible → erreur nommée avec la commande d'installation suggérée,
jamais un crash mi-build.

## API runtime unifiée

```juv
if has_permission("camera") == false:
    ok = ask_permission("camera")          # appel API native de l'OS
usb = wired_open("usb", {vid=0x2341})      # filtre généré du manifeste
serial = wired_open("serial", {port="COM3", baud=115200})
def on_start(): ...  # hooks lifecycle branchés par le lanceur
```

`ask_permission` route : `requestPermissions` Android,
`requestAVCaptureAccess` iOS/macOS, `DeviceAccessInformation` Windows
— chacun via `foreign` (couche ABI existante), stub `true` desktop.
`juv dev` : push + run sur l'appareil USB branché (adb/WiFi debug)
avec logs filtrés sur le process.

## Incrémental

1. Manifeste `app.juv` (parse sandbox) + détection fichiers +
   recyclage `ui=web` desktop + générateurs `AndroidManifest.xml` /
   `Info.plist` (testés par snapshots, sans SDK). **[livré]**
2. `juv build windows` exe auto-extractible **[livré]** ;
   `linux` → ELF musl réel x86_64+aarch64 (rustup self-contained +
   rust-lld, zéro toolchain — `bx.rs`) **[livré]** ; `macos` →
   abstention (SDK Apple).
3. `ask_permission`/`has_permission` + `wired_open` usb/serial +
   hooks lifecycle + `juv dev` **[livré]** ; pont `libjuv`
   (`juv_ffi` JNI/C ABI + `AppSession`) **[livré]**.
4. `android` `.apk` réel signé — SDK auto-installé `~/.juvsdk`
   (cmdline-tools→sdkmanager→platform+build-tools+NDK), pipeline
   javac→d8→aapt→zipalign→apksigner + `libjuv.so` via clang.exe NDK
   **[livré, vérifié `apksigner verify`]** ; `.xapk` réel via `zipw`.
5. iOS `.ipa` non signé via `zipw` (Payload/ réel) **[livré]** ;
   `.ipa` **signé** = `bipa::signed_ipa` (xcrun clang + `codesign
   -fs -` ad-hoc + zip) sur macOS, workflow `juv-ios.yml` généré
   (runner `macos-14` → artifact) **[livré]** — seule étape externe :
   identité Apple réelle pour distribution hors sideload.
