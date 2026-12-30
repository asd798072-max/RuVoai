package app.real.studio;

/** The Rust side (src/mobile.rs). Everything but init runs on the drawing thread. */
final class Core {
    static { System.loadLibrary("real"); }
    static native void init(Object context, String settings, String projects, String scratch);
    static native void start();
    static native void resize(float w, float h, float scale, float left, float top, float right, float bottom);
    static native void touch(int phase, int id, float x, float y);
    static native void text(String s);
    static native void key(int k);
    static native void picked(String kind, String path);
    static native void pause();
    static native boolean work();
    static native int frame();
    static native String ask();
    static native boolean interpret(String folder);
    static native boolean interpretAi(String folder);

    private static volatile android.content.Context application;
    static void attach(android.content.Context context) { application = context.getApplicationContext(); }

    /** Synchronously asks the isolated :python process to run one saved job. */
    static boolean pythonJob(String folder) {
        final android.content.Context context = application;
        if (context == null) {
            android.util.Log.e("RuVoai", "Python job requested before application context was attached");
            return false;
        }
        final java.util.concurrent.CountDownLatch connected = new java.util.concurrent.CountDownLatch(1);
        final android.os.IBinder[] endpoint = new android.os.IBinder[1];
        android.content.ServiceConnection link = new android.content.ServiceConnection() {
            @Override public void onServiceConnected(android.content.ComponentName name, android.os.IBinder service) {
                endpoint[0] = service;
                connected.countDown();
            }
            @Override public void onServiceDisconnected(android.content.ComponentName name) {
                endpoint[0] = null;
                connected.countDown();
                android.util.Log.e("RuVoai", "Isolated Python service disconnected: " + name);
            }
            @Override public void onBindingDied(android.content.ComponentName name) {
                endpoint[0] = null;
                connected.countDown();
                android.util.Log.e("RuVoai", "Isolated Python service binding died: " + name);
            }
            @Override public void onNullBinding(android.content.ComponentName name) {
                endpoint[0] = null;
                connected.countDown();
                android.util.Log.e("RuVoai", "Isolated Python service returned a null binding: " + name);
            }
        };
        android.content.Intent intent = new android.content.Intent(context, PythonService.class);
        boolean bound = false;
        try {
            bound = context.bindService(intent, link, android.content.Context.BIND_AUTO_CREATE);
            if (!bound) {
                android.util.Log.e("RuVoai", "Could not bind isolated Python service");
                return false;
            }
            if (!connected.await(20, java.util.concurrent.TimeUnit.SECONDS)) {
                android.util.Log.e("RuVoai", "Timed out waiting 20 seconds for isolated Python service connection");
                return false;
            }
            if (endpoint[0] == null || !endpoint[0].isBinderAlive()) {
                android.util.Log.e("RuVoai", "Isolated Python service connected without a live Binder");
                return false;
            }
            android.os.Parcel data = android.os.Parcel.obtain();
            android.os.Parcel reply = android.os.Parcel.obtain();
            try {
                data.writeInterfaceToken("app.real.studio.Python");
                data.writeString(folder);
                if (!endpoint[0].transact(android.os.IBinder.FIRST_CALL_TRANSACTION, data, reply, 0)) {
                    android.util.Log.e("RuVoai", "Isolated Python Binder rejected the job transaction");
                    return false;
                }
                reply.readException();
                return reply.readInt() != 0;
            } finally {
                data.recycle();
                reply.recycle();
            }
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            android.util.Log.e("RuVoai", "Interrupted while waiting for isolated Python service", e);
            return false;
        } catch (android.os.RemoteException | RuntimeException e) {
            android.util.Log.e("RuVoai", "Isolated Python worker stopped or Binder transaction failed", e);
            return false;
        } finally {
            if (bound) try { context.unbindService(link); } catch (IllegalArgumentException ignored) { }
        }
    }

    /** Dispatches one AI tool task to the dedicated :ai process. */
    static boolean aiJob(String folder) {
        final android.content.Context context = application;
        if (context == null) return false;
        final java.util.concurrent.CountDownLatch connected = new java.util.concurrent.CountDownLatch(1);
        final android.os.IBinder[] endpoint = new android.os.IBinder[1];
        android.content.ServiceConnection link = new android.content.ServiceConnection() {
            @Override public void onServiceConnected(android.content.ComponentName name, android.os.IBinder service) { endpoint[0] = service; connected.countDown(); }
            @Override public void onServiceDisconnected(android.content.ComponentName name) { endpoint[0] = null; connected.countDown(); }
            @Override public void onBindingDied(android.content.ComponentName name) { endpoint[0] = null; connected.countDown(); }
            @Override public void onNullBinding(android.content.ComponentName name) { endpoint[0] = null; connected.countDown(); }
        };
        boolean bound = false;
        try {
            bound = context.bindService(new android.content.Intent(context, AiService.class), link, android.content.Context.BIND_AUTO_CREATE);
            if (!bound || !connected.await(20, java.util.concurrent.TimeUnit.SECONDS) || endpoint[0] == null || !endpoint[0].isBinderAlive()) return false;
            android.os.Parcel data = android.os.Parcel.obtain();
            android.os.Parcel reply = android.os.Parcel.obtain();
            try {
                data.writeInterfaceToken("app.real.studio.AI");
                data.writeString(folder);
                if (!endpoint[0].transact(android.os.IBinder.FIRST_CALL_TRANSACTION, data, reply, 0)) return false;
                reply.readException();
                return reply.readInt() != 0;
            } finally { data.recycle(); reply.recycle(); }
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            android.util.Log.e("RuVoai", "Interrupted waiting for isolated AI worker", e);
            return false;
        } catch (android.os.RemoteException | RuntimeException e) {
            android.util.Log.e("RuVoai", "Isolated AI worker failed or died", e);
            return false;
        } finally {
            if (bound) try { context.unbindService(link); } catch (IllegalArgumentException ignored) { }
        }
    }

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
