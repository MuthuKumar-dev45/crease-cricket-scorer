package io.crease.local;

import android.content.*;
import android.database.*;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import java.io.*;

public final class PosterProvider extends ContentProvider {
    @Override public boolean onCreate(){return true;}
    @Override public String getType(Uri uri){return "image/png";}
    private File poster(Uri uri) {
        String name=uri.getLastPathSegment();
        if(name==null || !name.matches("crease-[a-f0-9-]{36}\\.png")) throw new SecurityException();
        return new File(getContext().getCacheDir(),name);
    }
    @Override public ParcelFileDescriptor openFile(Uri uri,String mode) throws FileNotFoundException {
        if(!"r".equals(mode)) throw new SecurityException();
        return ParcelFileDescriptor.open(poster(uri),ParcelFileDescriptor.MODE_READ_ONLY);
    }
    @Override public Cursor query(Uri uri,String[] cols,String where,String[] args,String order){
        File file=poster(uri);
        if(cols==null) cols=new String[]{OpenableColumns.DISPLAY_NAME,OpenableColumns.SIZE};
        MatrixCursor result=new MatrixCursor(cols);
        MatrixCursor.RowBuilder row=result.newRow();
        for(String key:cols){
            if(OpenableColumns.DISPLAY_NAME.equals(key))row.add("Crease.png");
            else if(OpenableColumns.SIZE.equals(key))row.add(file.length());
            else row.add(null);
        }
        return result;
    }
    @Override public Uri insert(Uri uri,ContentValues v){throw new UnsupportedOperationException();}
    @Override public int update(Uri uri,ContentValues v,String w,String[] a){throw new UnsupportedOperationException();}
    @Override public int delete(Uri uri,String w,String[] a){throw new UnsupportedOperationException();}
}
