// Pont JS->Java pour le WebView de controle : window.JuvApp.open(kind, url)
package com.juv.app;
import android.webkit.JavascriptInterface;

public class JuvJsBridge {
    private final JuvActivity act;
    public JuvJsBridge(JuvActivity a) { act = a; }
    @JavascriptInterface public void open(String kind, String url) { act.showContent(kind, url); }
}
