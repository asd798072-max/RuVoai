package app.real.studio;

import android.app.Service;
import android.content.Intent;
import android.os.Binder;
import android.os.IBinder;
import android.os.Parcel;
import android.os.Process;
import android.os.RemoteException;
import android.util.Log;
import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;

/** Dedicated process boundary for local AI tool execution. No renderer or Activity lives here. */
public final class AiService extends Service {
    private static void note(String folder, String message) {
        try (FileOutputStream out = new FileOutputStream(new File(folder, "ai-service.log"), true)) {
            String line = "[" + System.currentTimeMillis() + "] pid=" + Process.myPid() + " " + message + "\n";
            out.write(line.getBytes(StandardCharsets.UTF_8));
            out.getFD().sync();
        } catch (Exception e) {
            Log.e("RuVoai", "Could not persist AI worker diagnostic", e);
        }
    }

    private final Binder endpoint = new Binder() {
        @Override protected synchronized boolean onTransact(int code, Parcel data, Parcel reply, int flags) throws RemoteException {
            if (code != IBinder.FIRST_CALL_TRANSACTION) return super.onTransact(code, data, reply, flags);
            data.enforceInterface("app.real.studio.AI");
            if (Binder.getCallingUid() != Process.myUid()) throw new SecurityException("Only RuVoai may run AI tools");
            String folder = data.readString();
            if (folder == null || folder.isEmpty()) throw new IllegalArgumentException("AI task folder is empty");
            note(folder, "TASK_RECEIVED");
            try {
                note(folder, "NATIVE_AI_ENTER");
                boolean completed = Core.interpretAi(folder);
                note(folder, "NATIVE_AI_RETURN completed=" + completed);
                reply.writeNoException();
                reply.writeInt(completed ? 1 : 0);
                return true;
            } catch (RuntimeException e) {
                note(folder, "JAVA_RUNTIME_EXCEPTION " + Log.getStackTraceString(e));
                Log.e("RuVoai", "AI worker transaction failed", e);
                reply.writeNoException();
                reply.writeInt(0);
                return true;
            } finally {
                note(folder, "TASK_FINISHED");
            }
        }
    };

    @Override public IBinder onBind(Intent intent) { return endpoint; }
}
