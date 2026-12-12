# M9 — Multi-OS packaging & universal orchestration

`juv build <target>` produces a native package from a single Juv
manifest (`app.juv`): zero hand-edited `AndroidManifest.xml`,
`Info.plist`, Gradle or Xcode. Juv is the conductor — the SDKs
installed on the machine do the rest (zero dependency in the Rust
compiler: everything is invoked through `std::process`).

## `app.juv` manifest (Juv syntax, nothing else)

```juv
app {
    name = "My Calculator"
    id = "com.me.calc"               # unique reverse-DNS
    version = "1.0.0"
    main = "src/main.juv"
    icon = "assets/icon.png"
    ui = "web"                        # web | native (cf. recycling)
    perms = ["reseau", "stockage", {"camera" = "scan rooms"}]
    wired = ["usb", "serial"]         # wired peripherals
    lifecycle = ["on_start", "on_pause", "on_resume"]
}
```

`juv build` parses this file with the existing Juv parser (an
`app {}` block = dict evaluated in a sandbox — no code executed).

## Juv → OS permission table

(Permission names are part of the public API surface — kept as-is.)

| Juv | Android | iOS (Info.plist) | Windows | macOS | Linux |
|---|---|---|---|---|---|
| `camera` | `CAMERA` | `NSCameraUsageDescription` | `webcam` capability | `NSCameraUsageDescription` | — |
| `micro` | `RECORD_AUDIO` | `NSMicrophoneUsageDescription` | `microphone` | `NSMicrophoneUsageDescription` | — |
| `gps` | `ACCESS_FINE_LOCATION` | `NSLocationWhenInUseUsageDescription` | `location` | `NSLocationWhenInUseUsageDescription` | — |
| `gps_background` | `ACCESS_BACKGROUND_LOCATION` | `NSLocationAlwaysAndWhenInUseUsageDescription` | `location` | same + bg mode | — |
| `stockage` | `READ/WRITE_EXTERNAL_STORAGE` + scoped | `—` | `documentsLibrary`+ | `NSDocumentsFolderUsageDescription` | — |
| `bluetooth` | `BLUETOOTH_CONNECT/SCAN` | `NSBluetoothAlwaysUsageDescription` | `bluetooth` | `NSBluetoothAlwaysUsageDescription` | — |
| `usb` | intent-filter `USB_DEVICE_ATTACHED` + `android.hardware.usb.host` | `com.apple.developer.usb` entitlement | `DeviceCapability` | USB entitlement | generated udev rules |
| `serial` | via `usb` (OTG CDC) | — | `serialcommunication` | — | documented `dialout` group |
| `reseau` | `INTERNET` | `NSAppTransportSecurity` | `internetClient` | `com.apple.security.network.client` | — |
| `notifications` | `POST_NOTIFICATIONS` (33+) | `UNUserNotificationCenter` | `toast` capability | `NSUserNotification` | — |

Dict key `{ "perm" = "message" }` → iOS/macOS `UsageDescription`
text; `wired` generates the filters/entitlements automatically.

## Multi-language detection & conflict guards

`juv build` scans the project once:

```
.juv          → compiled by juv_cgen (crystal) or embedded (VM)
.c/.cpp/.rs   → C ABI: compiled to target .so/.dll, boundary = i64/ptr
.java/.kt     → Android: javac/kotlinc → .dex, isolated in its package
.html/.css/.js→ UI recycled (WebView) or translated if ui = "native"
```

Guards (never a blind crash):

- **Namespaces**: each language under its prefix (`c:`, `java:`…),
  symbol collisions detected before link (`native_sig` table).
- **Memory boundary**: crossing through the existing C ABI (i64/f64/
  ptr, buffers `[err|len|cap|data]`) — never a live object shared
  between two GC/RAII worlds; foreign handles are opaque integers.
- **Types**: marshalling already specified (`foreign_sig`); an
  untranslatable type → named build error (file:line), no UB.
- **Arch/OS**: target = `(os, abi)` — `aarch64-android`,
  `x86_64-pc`… each source verifies its toolchain produces the right
  target; incompatibility → clear diagnostic ("`serial` unavailable
  on iOS — remove it from `wired` or gate on `cible == \"android\"`").
- **Incremental cache**: `.juvbuild/` hash (mtime+short sha) per
  language-file — an unchanged source is never recompiled.

## UI recycling (HTML/UI → native)

- `ui = "web"`: the existing HTML/CSS UI is embedded in a
  **native OS WebView** (WebView2 Android, WKWebView iOS,
  WebView2 Windows, WKWebView macOS, optional WebKitGTK Linux) —
  JS↔Juv bridge injected (`window.juv.call(name, args)` → Juv builtin).
- `ui = "native"`: the simple UI description (Juv dicts
  `{btn:"OK", on:fn}` or basic HTML tags) is translated into
  native OS widgets — MVP: button/label/field/list.

## `juv build <target>` pipeline

```
app.juv → file scan → per-language plan → parallel compile
        → .so/.dll per target ABI + minimal native launcher (C, ~200
          lines, OS entry point that loads the VM + the bundle)
        → local SDK packager: aapt/gradle (apk,xapk), xcodebuild (ipa),
          juv_cgen + rc (exe), app bundler (app/dmg), AppImage tool (linux)
        → signature checks (auto-generated debug keystore, Android) + size
```

The native launcher is **implemented** (`libjuv` = `juv_ffi` crate,
cdylib+staticlib, zero-dep): C API `juv_app_start(dir,main)` →
`juv_eval::AppSession` (dedicated thread: boot → `on_start` → body →
hook pump), `juv_app_hook("on_pause")` calls the Juv fn of the
same name, `juv_app_stop`/`juv_last_error`. Android: JNI
`com.juv.runtime.JuvBridge` (direct JNIEnv vtable — no jni
crate) via generated `JuvBridge.java` + `JuvActivity.java` (asset
extraction → `filesDir`, `requestPermissions`, `UsbManager`). iOS:
`AppDelegate.swift` + `juvapp.h` (bridging header). Missing target
SDK → named error with the suggested install command, never a
mid-build crash.

## Unified runtime API

```juv
if has_permission("camera") == false:
    ok = ask_permission("camera")          # native OS API call
usb = wired_open("usb", {vid=0x2341})      # manifest-generated filter
serial = wired_open("serial", {port="COM3", baud=115200})
def on_start(): ...  # lifecycle hooks wired by the launcher
```

`ask_permission` routes: `requestPermissions` Android,
`requestAVCaptureAccess` iOS/macOS, `DeviceAccessInformation`
Windows — each via `foreign` (existing ABI layer), desktop stub
`true`. `juv dev`: push + run on the USB-plugged device (adb/WiFi
debug) with logs filtered to the process.

## Incremental status

1. `app.juv` manifest (sandboxed parse) + file detection +
   `ui=web` desktop recycling + `AndroidManifest.xml` /
   `Info.plist` generators (snapshot-tested, no SDK). **[delivered]**
2. `juv build windows` self-extracting exe **[delivered]**;
   `linux` → real musl ELF x86_64+aarch64 (rustup self-contained +
   rust-lld, zero toolchain — `bx.rs`) **[delivered]**; `macos` →
   abstention (Apple SDK).
3. `ask_permission`/`has_permission` + `wired_open` usb/serial +
   lifecycle hooks + `juv dev` **[delivered]**; `libjuv` bridge
   (`juv_ffi` JNI/C ABI + `AppSession`) **[delivered]**.
4. `android` real signed `.apk` — auto-installed `~/.juvsdk`
   (cmdline-tools→sdkmanager→platform+build-tools+NDK), pipeline
   javac→d8→aapt→zipalign→apksigner + `libjuv.so` via NDK clang.exe
   **[delivered, verified `apksigner verify`]**; real `.xapk` via `zipw`.
5. Unsigned iOS `.ipa` via `zipw` (real Payload/) **[delivered]**;
   **signed** `.ipa` = `bipa::signed_ipa` (xcrun clang + `codesign
   -fs -` ad-hoc + zip) on macOS, generated `juv-ios.yml` workflow
   (`macos-14` runner → artifact) **[delivered]** — only external
   step: real Apple identity for non-sideload distribution.
