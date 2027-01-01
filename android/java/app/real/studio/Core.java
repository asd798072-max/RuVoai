package app.real.studio;

/** The Rust side (src/mobile.rs). Everything but init runs on the drawing thread. */
final class Core {
    static { System.loadLibrary("real"); }
    static native void init(Object context, String settings, String projects, String scratch);
    static native void start();
    static volatile android.content.Context app;
    static native boolean interpret(String folder);
    static native boolean preparePythonSmoke(String folder);
    private static volatile boolean smokeActive;
    private static void smokeLog(String message) { if(smokeActive) android.util.Log.i("RuVoaiPythonSmoke",message); }

    // CI-only launch path: prepare a real worker input and call the same Binder service as the editor.
    static boolean pythonSmokeTest(java.io.File folder) {
        smokeActive=true;
        try {
            smokeLog("PREPARE_START");
            if (folder.exists()) {
                java.io.File[] old=folder.listFiles();
                if(old!=null) for(java.io.File f:old) if(!f.delete()) smokeLog("OLD_FILE_DELETE_FAILED");
            } else if(!folder.mkdirs()) { smokeLog("PREPARE_DIRECTORY_FAILED"); return false; }
            if(!preparePythonSmoke(folder.getAbsolutePath())) { smokeLog("PREPARE_INPUT_FAILED"); return false; }
            smokeLog("INPUT_READY");
            if(!runPython(folder.getAbsolutePath())) {
                String phase=readSmokeFile(new java.io.File(folder,"phase"));
                String panic=readSmokeFile(new java.io.File(folder,"panic"));
                smokeLog("WORKER_FAILED phase="+phase+" panic="+panic);
                return false;
            }
            String output=new String(java.nio.file.Files.readAllBytes(new java.io.File(folder,"out").toPath()),java.nio.charset.StandardCharsets.UTF_8);
            boolean ok=output.contains("\"said\":\"hi 9.0") && output.contains("\"name\":\"Cube\"");
            smokeLog(ok ? "OUTPUT_CONTRACT_PASS" : "OUTPUT_CONTRACT_FAIL");
            return ok;
        } catch(Exception e) { android.util.Log.e("RuVoaiPythonSmoke","Smoke test failed",e); return false; }
        finally { smokeActive=false; }
    }
    private static String readSmokeFile(java.io.File file) {
        try { return java.nio.file.Files.readString(file.toPath(),java.nio.charset.StandardCharsets.UTF_8).replaceAll("[\\r\\n]+"," ").substring(0,Math.min(180,java.nio.file.Files.readString(file.toPath(),java.nio.charset.StandardCharsets.UTF_8).length())); }
        catch(Exception ignored) { return "unavailable"; }
    }

    // Runs on the Rust client thread. Binder carries only a private path.
    static boolean runPython(String folder) {
        android.content.Context context=app;
        if(context==null) return false;
        java.util.concurrent.ArrayBlockingQueue<android.os.IBinder> ready=new java.util.concurrent.ArrayBlockingQueue<>(1);
        android.content.ServiceConnection connection=new android.content.ServiceConnection(){
            public void onServiceConnected(android.content.ComponentName n,android.os.IBinder b){ smokeLog("SERVICE_CONNECTED"); ready.offer(b); }
            public void onServiceDisconnected(android.content.ComponentName n){ smokeLog("SERVICE_DISCONNECTED"); }
        };
        boolean bound=false;
        try {
            bound=context.bindService(new android.content.Intent(context,PythonService.class),connection,android.content.Context.BIND_AUTO_CREATE);
            if(!bound) { smokeLog("SERVICE_BIND_FAILED"); return false; }
            smokeLog("SERVICE_BIND_REQUESTED");
            android.os.IBinder remote=ready.poll(12,java.util.concurrent.TimeUnit.SECONDS);
            if(remote==null) { smokeLog("SERVICE_CONNECT_TIMEOUT"); return false; }
            android.os.Parcel in=android.os.Parcel.obtain(), out=android.os.Parcel.obtain();
            try {
                in.writeInterfaceToken("app.real.studio.Python");
                in.writeString(folder);
                smokeLog("BINDER_TRANSACTION_START");
                if(!remote.transact(android.os.IBinder.FIRST_CALL_TRANSACTION,in,out,0)) { smokeLog("BINDER_TRANSACTION_REJECTED"); return false; }
                out.readException();
                boolean ok=out.readInt()==1;
                smokeLog(ok ? "BINDER_TRANSACTION_PASS" : "BINDER_TRANSACTION_FAIL");
                return ok;
            } finally {in.recycle(); out.recycle();}
        } catch(Exception stopped) { smokeLog("BINDER_EXCEPTION "+stopped.getClass().getSimpleName()); return false; }
        finally { if(bound) context.unbindService(connection); }
    }
    static native void resize(float w, float h, float scale, float left, float top, float right, float bottom);
    static native void touch(int phase, int id, float x, float y);
    static native void text(String s);
    static native void pairCode(String s);
    static native void key(int k);
    static native void picked(String kind, String path);
    static native void pause();
    static native boolean work();
    static native int frame();
    static native String ask();

    /** Pictures out of a video only the phone can read. Leaves 0.jpg, 1.jpg and so on in dir and returns the seconds between them, or 0. */
    static float stills(String path, String dir, int most, float fps, int side) {
        android.media.MediaMetadataRetriever r = new android.media.MediaMetadataRetriever();
        try {
            r.setDataSource(path);
            float secs = Long.parseLong(r.extractMetadata(android.media.MediaMetadataRetriever.METADATA_KEY_DURATION)) / 1000f;
            // Each picture is looked up on its own, which is slow, so take fewer.
            most = Math.min(most, 80);
            float every = Math.max(1f / fps, secs / most);
            int n = 0;
            for (int i = 0; i < most && i * every < secs; i++) {
                android.graphics.Bitmap b = r.getFrameAtTime((long) (i * every * 1e6), android.media.MediaMetadataRetriever.OPTION_CLOSEST);
                if (b == null) break;
                float k = Math.min(1f, side / (float) Math.max(b.getWidth(), b.getHeight()));
                b = android.graphics.Bitmap.createScaledBitmap(b, Math.max(1, Math.round(b.getWidth() * k)), Math.max(1, Math.round(b.getHeight() * k)), true);
                try (java.io.FileOutputStream o = new java.io.FileOutputStream(new java.io.File(dir, n + ".jpg"))) { b.compress(android.graphics.Bitmap.CompressFormat.JPEG, 85, o); }
                n++;
            }
            return n > 0 ? every : 0;
        } catch (Exception e) { return 0; } finally { try { r.release(); } catch (Exception e) { /* already gone */ } }
    }
}
