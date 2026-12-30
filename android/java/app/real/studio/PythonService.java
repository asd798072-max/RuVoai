package app.real.studio;

import android.app.Service;
import android.content.Intent;
import android.os.Binder;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.Parcel;
import android.os.Process;
import android.os.RemoteException;
import android.util.Log;
import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;

/** Runs Python in a disposable Android process so a native worker crash cannot kill the editor. */
public final class PythonService extends Service {
    private final Handler clock = new Handler(Looper.getMainLooper());

    private static void note(String folder, String message) {
        try (FileOutputStream out = new FileOutputStream(new File(folder, "service.log"), true)) {
            String line = "[" + System.currentTimeMillis() + "] pid=" + Process.myPid() + " " + message + "\n";
            out.write(line.getBytes(StandardCharsets.UTF_8));
            out.getFD().sync();
        } catch (Exception e) {
            Log.e("RuVoai", "Could not persist Python service diagnostic", e);
        }
    }

    private final Binder endpoint = new Binder() {
        @Override protected synchronized boolean onTransact(int code, Parcel data, Parcel reply, int flags) throws RemoteException {
            if (code != IBinder.FIRST_CALL_TRANSACTION) return super.onTransact(code, data, reply, flags);
            data.enforceInterface("app.real.studio.Python");
            if (Binder.getCallingUid() != Process.myUid()) throw new SecurityException("Only RuVoai may run Python");
            String folder = data.readString();
            if (folder == null || folder.isEmpty()) throw new IllegalArgumentException("Python job folder is empty");
            note(folder, "SERVICE_TRANSACTION_RECEIVED");
            Runnable timeout = () -> {
                note(folder, "SERVICE_HARD_TIMEOUT_80S process_will_be_killed");
                Process.killProcess(Process.myPid());
            };
            clock.postDelayed(timeout, 80_000L);
            try {
                note(folder, "NATIVE_INTERPRET_ENTER");
                boolean saved = Core.interpret(folder);
                note(folder, "NATIVE_INTERPRET_RETURN saved=" + saved);
                reply.writeNoException();
                reply.writeInt(saved ? 1 : 0);
                return true;
            } catch (RuntimeException e) {
                note(folder, "JAVA_RUNTIME_EXCEPTION " + Log.getStackTraceString(e));
                Log.e("RuVoai", "Python service transaction failed", e);
                reply.writeNoException();
                reply.writeInt(0);
                return true;
            } finally {
                clock.removeCallbacks(timeout);
                note(folder, "SERVICE_TRANSACTION_FINISHED");
            }
        }
    };

    @Override public IBinder onBind(Intent intent) { return endpoint; }
}