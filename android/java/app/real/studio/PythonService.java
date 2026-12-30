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

/** Runs Python in a disposable Android process so a native worker crash cannot kill the editor. */
public final class PythonService extends Service {
    private final Handler clock = new Handler(Looper.getMainLooper());
    private final Binder endpoint = new Binder() {
        @Override protected synchronized boolean onTransact(int code, Parcel data, Parcel reply, int flags) throws RemoteException {
            if (code != IBinder.FIRST_CALL_TRANSACTION) return super.onTransact(code, data, reply, flags);
            data.enforceInterface("app.real.studio.Python");
            if (Binder.getCallingUid() != Process.myUid()) throw new SecurityException("Only RuVoai may run Python");
            String folder = data.readString();
            Runnable timeout = () -> Process.killProcess(Process.myPid());
            clock.postDelayed(timeout, 80_000L);
            try {
                boolean saved = Core.interpret(folder);
                reply.writeNoException();
                reply.writeInt(saved ? 1 : 0);
                return true;
            } finally {
                clock.removeCallbacks(timeout);
            }
        }
    };

    @Override public IBinder onBind(Intent intent) { return endpoint; }
}
