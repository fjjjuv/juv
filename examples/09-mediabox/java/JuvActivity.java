// media-box — JuvActivity : WebView de controle invisible (poll /ctl)
// + WebView visible (contenu). Pont JS : JuvApp.open(kind, url).
package com.juv.app;
import android.app.Activity;
import android.content.pm.PackageManager;
import android.content.res.AssetManager;
import android.os.Bundle;
import android.view.Gravity;
import android.view.ViewGroup;
import android.webkit.WebChromeClient;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.FrameLayout;
import com.juv.runtime.JuvBridge;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.net.URLEncoder;

public class JuvActivity extends Activity {
    private static final String JUV_MAIN = "main.juv";
    // TODO: IP LAN de ton PC (celle affichee par serveur_pc.py au lancement).
    private static final String PC = "http://<pc-ip>:8080";
    private WebView wvMain, wvCtl;

    private static final String[] JUV_PERMS = {
        "android.permission.INTERNET",
        "android.permission.CAMERA",
        "android.permission.RECORD_AUDIO",
        "android.permission.ACCESS_FINE_LOCATION",
        "android.permission.ACCESS_COARSE_LOCATION",
        "android.permission.READ_EXTERNAL_STORAGE",
        "android.permission.WRITE_EXTERNAL_STORAGE",
        "android.permission.READ_MEDIA_IMAGES",
        "android.permission.READ_MEDIA_VIDEO",
        "android.permission.READ_MEDIA_AUDIO",
        "android.permission.BLUETOOTH_CONNECT",
        "android.permission.BLUETOOTH_SCAN",
        "android.permission.BLUETOOTH_ADVERTISE",
        "android.permission.POST_NOTIFICATIONS",
        "android.permission.READ_CONTACTS",
        "android.permission.READ_PHONE_STATE",
        "android.permission.BODY_SENSORS",
        "android.permission.ACTIVITY_RECOGNITION",
        "android.permission.NEARBY_WIFI_DEVICES",
        "android.permission.READ_CALENDAR",
    };

    private void askPermissions() {
        String[] need = new String[JUV_PERMS.length];
        int n = 0;
        for (String p : JUV_PERMS)
            try { if (checkSelfPermission(p) != PackageManager.PERMISSION_GRANTED) need[n++] = p; }
            catch (Throwable t) { }
        if (n > 0) {
            String[] real = new String[n];
            System.arraycopy(need, 0, real, 0, n);
            requestPermissions(real, 1);
        }
    }

    private void extractAssets(String from, File to) throws Exception {
        AssetManager am = getAssets();
        String[] list = am.list(from);
        if (list == null) return;
        for (String n : list) {
            String child = from.isEmpty() ? n : from + "/" + n;
            String[] sub = am.list(child);
            if (sub != null && sub.length > 0) { extractAssets(child, new File(to, n)); continue; }
            to.mkdirs();
            InputStream in = am.open(child);
            FileOutputStream out = new FileOutputStream(new File(to, n));
            byte[] buf = new byte[8192]; int r;
            while ((r = in.read(buf)) > 0) out.write(buf, 0, r);
            in.close(); out.close();
        }
    }

    private WebView makeWebView(boolean control) {
        WebView w = new WebView(this);
        w.getSettings().setJavaScriptEnabled(true);
        w.getSettings().setDomStorageEnabled(true);
        w.getSettings().setMediaPlaybackRequiresUserGesture(false);
        w.setWebViewClient(new WebViewClient());
        w.setWebChromeClient(new WebChromeClient());
        return w;
    }

    void showContent(final String kind, final String url) {
        runOnUiThread(() -> {
            String u;
            try { u = URLEncoder.encode(url, "UTF-8"); }
            catch (Exception e) { u = url; }
            if ("html".equals(kind)) {
                wvMain.loadUrl(url);              // site -> navigation reelle
            } else {
                wvMain.loadUrl(PC + "/play?k=" + kind + "&u=" + u);  // media/file/error
            }
        });
    }

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        askPermissions();
        File dir = new File(getFilesDir(), "juvapp");
        try { if (!new File(dir, JUV_MAIN).exists()) extractAssets("", dir); }
        catch (Exception e) { throw new RuntimeException(e); }
        JuvBridge.juvStart(dir.getAbsolutePath(), JUV_MAIN);

        // --- UI : WebView visible (contenu) + WebView controle 1px (poll) ---
        wvMain = makeWebView(false);
        wvCtl = makeWebView(true);
        wvCtl.addJavascriptInterface(new JuvJsBridge(this), "JuvApp");

        FrameLayout root = new FrameLayout(this);
        root.addView(wvCtl, new FrameLayout.LayoutParams(1, 1));
        root.addView(wvMain, new FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));

        Button home = new Button(this);
        home.setText("⌂");
        FrameLayout.LayoutParams hp = new FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        hp.gravity = Gravity.TOP | Gravity.END;
        hp.setMargins(0, 24, 24, 0);
        home.setOnClickListener(v -> wvMain.loadUrl(PC + "/home"));
        root.addView(home, hp);

        setContentView(root);
        wvCtl.loadUrl(PC + "/ctl");
        wvMain.loadUrl(PC + "/home");
    }

    @Override public void onBackPressed() {
        if (wvMain != null && wvMain.canGoBack()) wvMain.goBack();
        else super.onBackPressed();
    }

    @Override protected void onDestroy() { super.onDestroy(); JuvBridge.juvStop(); }
}
