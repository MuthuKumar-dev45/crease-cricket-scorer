package io.crease.local;
import android.app.Activity;
import android.os.Bundle;
import android.webkit.*;
public final class Main extends Activity {
 static {System.loadLibrary("crease");}
 private native String dispatch(String dir,String input);
 private WebView w;
 public final class Bridge {
  @JavascriptInterface public String run(String args){return dispatch(getFilesDir().getAbsolutePath(),args);}
 }
 @Override public void onCreate(Bundle state){
  super.onCreate(state);
  getWindow().setStatusBarColor(0xff112452);
  getWindow().setNavigationBarColor(0xff12203d);
  w=new WebView(this);
  w.setBackgroundColor(0xff101937);
  w.getSettings().setJavaScriptEnabled(true);
  w.getSettings().setAllowContentAccess(false);
  w.getSettings().setBlockNetworkLoads(true);
  w.setWebViewClient(new WebViewClient(){
   @Override public boolean shouldOverrideUrlLoading(WebView v,WebResourceRequest r){return true;}
  });
  w.addJavascriptInterface(new Bridge(),"Android");
  setContentView(w);w.loadUrl("file:///android_asset/index.html");
 }
 @Override public void onBackPressed(){
  w.evaluateJavascript("run('back')",r->{if("false".equals(r))moveTaskToBack(true);});
 }
}
