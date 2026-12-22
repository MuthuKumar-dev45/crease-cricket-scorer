package io.crease.local;
import android.app.Activity;
import android.net.Uri;
import android.content.*;
import android.util.Base64;
import android.widget.Toast;
import java.util.UUID;
import java.io.*;
import java.nio.charset.StandardCharsets;
import android.os.Bundle;
import android.webkit.*;
public final class Main extends Activity {
 static {System.loadLibrary("crease");}
 private native String dispatch(String dir,String input);
 private WebView w;
 private static final int SAVE=11, RESTORE=12, IMAGE=13;
 private byte[] pending;
 private void notifyUser(String msg){
  runOnUiThread(()->Toast.makeText(this,msg,Toast.LENGTH_LONG).show());
 }
 private void picker(String mime,String name,int code){
  Intent intent=new Intent(code==RESTORE?Intent.ACTION_OPEN_DOCUMENT:Intent.ACTION_CREATE_DOCUMENT);
  intent.addCategory(Intent.CATEGORY_OPENABLE).setType(mime);
  if(name!=null)intent.putExtra(Intent.EXTRA_TITLE,name);
  runOnUiThread(()->{
   try{startActivityForResult(intent,code);}
   catch(ActivityNotFoundException ex){notifyUser("No document picker available");}
  });
 }
 private void share(byte[] png)throws IOException{
  String name="crease-"+UUID.randomUUID()+".png";
  File file=new File(getCacheDir(),name);
  try(FileOutputStream output=new FileOutputStream(file)){output.write(png);}
  Uri uri=Uri.parse("content://io.crease.local.posters/"+name);
  Intent intent=new Intent(Intent.ACTION_SEND).setType("image/png")
    .putExtra(Intent.EXTRA_STREAM,uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
  intent.setClipData(ClipData.newUri(getContentResolver(),"Match result",uri));
  runOnUiThread(()->startActivity(Intent.createChooser(intent,"Share match poster")));
 }
 private byte[] read(InputStream stream)throws IOException{
  if(stream==null)throw new IOException();
  try(InputStream src=stream; ByteArrayOutputStream data=new ByteArrayOutputStream()){
   byte[] buf=new byte[8192]; int n;
   while((n=src.read(buf))!=-1){
    if(data.size()+n>32*1024*1024)throw new IOException("File too large");
    data.write(buf,0,n);
   }
   return data.toByteArray();
  }
 }
 @Override protected void onActivityResult(int code,int result,Intent data){
  super.onActivityResult(code,result,data);
  byte[] bytes=pending; pending=null;
  if(result!=RESULT_OK||data==null||data.getData()==null)return;
  Uri uri=data.getData();
  if(!"content".equals(uri.getScheme()))return;
  new Thread(()->{
   try {
    if(code==RESTORE){
     String json=new String(read(getContentResolver().openInputStream(uri)),StandardCharsets.UTF_8);
     String response=dispatch(getFilesDir().getAbsolutePath(),new org.json.JSONArray().put("restoredata").put(json).toString());
     runOnUiThread(()->w.evaluateJavascript("renderResponse("+org.json.JSONObject.quote(response)+")",null));
    } else {
     if(bytes==null)throw new IOException();
     try(OutputStream out=getContentResolver().openOutputStream(uri,"wt")){
      if(out==null)throw new IOException();
      out.write(bytes);
     }
     notifyUser(code==IMAGE?"Poster saved":"Backup saved");
    }
   }catch(Exception ex){notifyUser("Could not complete file operation. Please try again.");}
  }).start();
 }
 public final class Bridge {
  @JavascriptInterface public void files(String action,String value){
   try{
    if("export".equals(action)){
     pending=read(new FileInputStream(new File(getFilesDir(),"matches.json")));
     picker("application/json","Crease-backup.json",SAVE);
    }else if("import".equals(action)){picker("*/*",null,RESTORE);}
    else {
     byte[] png=Base64.decode(value,Base64.DEFAULT);
     if("share".equals(action))share(png);
     else {pending=png;picker("image/png","Crease-match.png",IMAGE);}
    }
   }catch(Exception ex){notifyUser("Unable to prepare the file");}
  }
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
