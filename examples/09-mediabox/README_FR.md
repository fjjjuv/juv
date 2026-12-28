# 09 — media-box (Android : navigateur + lecteur piloté depuis le PC)

**Français** · [English](README.md)

Une vraie app Android autour d'une payload `.juv` : un **panneau de
contrôle sur PC** envoie des URL ; le **téléphone** les affiche
automatiquement — page web (navigation réelle), image, vidéo,
audio ou fichier.

```
PC :  http://<ip-du-pc>:8080/  → panneau (colle n'importe quelle URL)
Tel:  app media-box            → WebView visible + WebView contrôle 1 px
```

## Contenu

| Fichier | Rôle |
|---|---|
| `app.juv` | manifeste `app {}` — nom, `main`, toutes les permissions |
| `main.juv` | payload `.juv` lancée par `juvStart` — teste `has_permission`/`ask_permission`, écrit l'état réel dans `perms.txt` |
| `serveur_pc.py` | serveur PC : panneau + `/api/state` `/api/set` `/api/classify` `/api/history` `/play` `/ctl` `/home` `/proxy` |
| `media_srv.py` | état partagé + classification d'URL (magic bytes + content-type) |
| `media_pages.py` | pages HTML (panneau, contrôle, lecteur, accueil) |
| `android/AndroidManifest.xml` | manifeste complet de référence (uses-sdk, cleartext, USB) |
| `java/JuvActivity.java` | activity custom : 2 WebViews + bouton ⌂ + `requestPermissions` |
| `java/JuvJsBridge.java` | pont JS→Java (`window.JuvApp.open(kind, url)`) — classe nommée : `d8` refuse les classes internes anonymes |
| `java/JuvBridge.java` | bridge JNI (généré par `juv build android`, patché pour pré-charger `shmfix` — legacy) |
| `natif/minihttp.c` | client HTTP sockets bruts → `libminihttp.so` (contournement : `http_get` = libcurl absente sous Android — N60) |
| `natif/shmfix.c` | **legacy** stubs `shm_open` — pour les anciens `libjuv.so` (pré-N59) |

## Architecture

```
serveur_pc.py (PC)
 ├── /            panneau (POST /api/set, toast, rafraîchi en live)
 ├── /api/state   {url, ver}        ← pollé par le WebView invisible
 ├── /api/classify?url=             → {kind: html|image|video|audio|file|error, final}
 ├── /proxy?url=                    → flux HTTP + content-type (+Range)
 ├── /play?k=&u=                    → page lecteur HTML5 (img/video/audio)
 ├── /ctl                           → page contrôle (poll + JuvApp.open)
 └── /home                          → écran d'accueil

JuvActivity (téléphone)
 ├── wvCtl   1×1 px : charge /ctl, poll /api/state toutes les 1,2 s,
 │           classifie côté serveur, appelle JuvApp.open(kind, url)
 ├── wvMain  plein écran : html → loadUrl(url) ; media → /play?k=…
 └── bouton ⌂ → /home
```

Le polling vit dans le WebView **invisible** → il continue quand
`wvMain` navigue sur un site externe : chaque nouvelle URL du
panneau s'affiche **automatiquement**, ~2–3 s de latence.

## Rebuild de l'APK (pipeline, SDK dans `~/.juvsdk`)

```bash
SDK=~/.juvsdk
BT=$SDK/build-tools/34.0.0
JAR=$SDK/platforms/android-34/android.jar
NDKCLANG=$SDK/ndk/26.1.10909125/toolchains/llvm/prebuilt/windows-x86_64/bin/aarch64-linux-android21-clang

# 1. libs natives (flag de lien pages 16 Ko requis)
$NDKCLANG -O2 -shared -fPIC -Wl,-z,max-page-size=16384 -o libminihttp.so natif/minihttp.c

# 2. Java -> dex — `javac -source 8 -target 8` OBLIGATOIRE (d8 refuse Java 21)
javac -source 8 -target 8 -cp "$JAR" -d classes java/*.java
cd classes && jar cf ../classes.jar . && cd ..
$BT/d8.bat --lib "$JAR" --min-api 24 --output dex classes.jar

# 3. libjuv.so — JUV_WS=<checkout juv> juv build android (ou
#    cargo build -p juv_ffi --target aarch64-linux-android)

# 4. package + align + sign
$BT/aapt2.exe link -o base.apk -I "$JAR" --manifest android/AndroidManifest.xml -A assets
#    ajouter classes.dex + lib/arm64-v8a/*.so dans le zip
$BT/zipalign.exe -f -P 16 -p 4 full.apk aligned.apk   # -P 16 sur build-tools 35+
$BT/apksigner.bat sign --ks juv-debug.keystore --ks-pass pass:android \
    --key-pass pass:android --out media-box.apk aligned.apk
```

## Lancement

```bash
python serveur_pc.py        # affiche l'URL du panneau — mets cette IP
                            # dans `PC` de java/JuvActivity.java avant le build
adb install media-box.apk
```

## Pourquoi du Java/manifest custom (et ce qui a été corrigé depuis)

L'exemple vient de la campagne d'audit 0.2.3 et a exercé chaque
arête ; la plupart sont **corrigées désormais** :

1. ~~crash au lancement (`shm_open` absent de bionic)~~ — **corrigé
   (N59)** : shm via `memfd_create` sous Android ; `natif/shmfix.c`
   conservé comme référence pour les vieux binaires.
2. ~~manifeste sans INTERNET/uses-sdk/cleartext~~ — **corrigé
   (N57/N58/N64)** : `juv build android` les génère ; le manifeste
   livré n'ajoute que les extras média (`READ_MEDIA_*`, contacts…).
3. `http_get`/`http_post` inutilisables — `dlopen("libcurl.so")`
   bloqué par le namespace Android (**N60, ouvert**) →
   `libminihttp.so` (foreign C-ABI). L'app passe par le WebView.
4. pas d'UI — `ui = "web"` ignoré (**N61, ouvert**) → la
   `JuvActivity` custom ajoute les WebViews.
5. ~~`has_permission`/`ask_permission` stub~~ — **corrigé (N62)** :
   le lanceur généré écrit les perms accordées dans `.juv_perms`,
   `main.juv` lit l'état réel.

## Limites connues

- `ask_permission` rend la réponse du démarrage — les re-demandes
  en cours d'app ne sont pas câblées.
- La vidéo passe par le proxy PC (bande passante partagée).
- Sites `X-Frame-Options` : navigation directe, pas d'iframes.

Dépendances : Python 3 + un téléphone sur le même LAN.
