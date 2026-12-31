package dev.litscast.mobile;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.media.projection.MediaProjection;
import android.media.projection.MediaProjectionManager;
import android.os.Build;
import android.os.IBinder;

/**
 * Servei en primer pla que manté la retransmissió activa mentre l'aplicació
 * és en segon pla. També és obligatori per a MediaProjection en Android 14+.
 */
public class StreamService extends Service {

    public static final String ACTION_START_SCREEN = "dev.litscast.mobile.START_SCREEN";
    public static final String ACTION_START_CAMERA = "dev.litscast.mobile.START_CAMERA";
    public static final String ACTION_STOP = "dev.litscast.mobile.STOP";

    public static final String EXTRA_RESULT_CODE = "resultCode";
    public static final String EXTRA_DATA = "data";
    public static final String EXTRA_SYSTEM_AUDIO = "systemAudio";
    public static final String EXTRA_DUAL_CAMERA = "dualCamera";
    public static final String EXTRA_WIDTH = "width";
    public static final String EXTRA_HEIGHT = "height";
    public static final String EXTRA_BITRATE = "bitrate";
    public static final String EXTRA_FPS = "fps";
    public static final String EXTRA_URL = "url";

    private static final String CHANNEL_ID = "litscast_stream";
    private static final int NOTIFICATION_ID = 1987;

    @Override
    public void onCreate() {
        super.onCreate();
        // Bad stream key: the engine will not reconnect, so do not keep
        // the foreground service (camera/mic/notification) alive.
        Engine.get().setFatalListener(() -> {
            stopForeground(STOP_FOREGROUND_REMOVE);
            stopSelf();
        });
        NotificationManager nm = getSystemService(NotificationManager.class);
        if (nm != null) {
            NotificationChannel channel = new NotificationChannel(
                    CHANNEL_ID, getString(R.string.notification_channel), NotificationManager.IMPORTANCE_LOW);
            nm.createNotificationChannel(channel);
        }
    }

    private Notification buildNotification() {
        Intent open = new Intent(this, MainActivity.class);
        PendingIntent openPi = PendingIntent.getActivity(this, 0, open,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        Intent stop = new Intent(this, StreamService.class).setAction(ACTION_STOP);
        PendingIntent stopPi = PendingIntent.getService(this, 1, stop,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        return new Notification.Builder(this, CHANNEL_ID)
                .setSmallIcon(R.drawable.litscast_logo)
                .setContentTitle(getString(R.string.notification_title))
                .setContentText(getString(R.string.notification_text))
                .setContentIntent(openPi)
                .setOngoing(true)
                // Real elapsed time of the session, ticking in the shade.
                .setWhen(System.currentTimeMillis())
                .setShowWhen(true)
                .setUsesChronometer(true)
                .addAction(new Notification.Action.Builder(null, "Atura", stopPi).build())
                .build();
    }

    private void enterForeground(int type) {
        Notification n = buildNotification();
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(NOTIFICATION_ID, n, type);
        } else {
            startForeground(NOTIFICATION_ID, n);
        }
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (intent == null || intent.getAction() == null) {
            stopSelf();
            return START_NOT_STICKY;
        }
        String action = intent.getAction();
        Engine engine = Engine.get();

        if (ACTION_STOP.equals(action)) {
            engine.stopStream();
            engine.release();
            engine.report("Retransmissió aturada.");
            stopForeground(STOP_FOREGROUND_REMOVE);
            stopSelf();
            return START_NOT_STICKY;
        }

        int width = intent.getIntExtra(EXTRA_WIDTH, 1280);
        int height = intent.getIntExtra(EXTRA_HEIGHT, 720);
        int bitrate = intent.getIntExtra(EXTRA_BITRATE, 2500000);
        int fps = intent.getIntExtra(EXTRA_FPS, 30);
        String url = intent.getStringExtra(EXTRA_URL);

        if (ACTION_START_SCREEN.equals(action)) {
            boolean systemAudio = intent.getBooleanExtra(EXTRA_SYSTEM_AUDIO, false);
            // Microphone capture needs its own foreground type on Android 14+.
            int type = ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION
                    | (systemAudio ? 0 : ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE);
            enterForeground(type);
            int resultCode = intent.getIntExtra(EXTRA_RESULT_CODE, 0);
            Intent data = intent.getParcelableExtra(EXTRA_DATA, Intent.class);
            MediaProjectionManager mpm = getSystemService(MediaProjectionManager.class);
            MediaProjection projection = (mpm != null && data != null)
                    ? mpm.getMediaProjection(resultCode, data) : null;
            if (projection == null) {
                engine.report("Android ha denegat la captura de pantalla.");
                stopForeground(STOP_FOREGROUND_REMOVE);
                stopSelf();
                return START_NOT_STICKY;
            }
            boolean started = url != null
                    && engine.prepareScreen(this, projection, systemAudio, width, height, bitrate, fps)
                    && engine.startStream(url);
            if (!started && !engine.isActive()) shutdown();
        } else if (ACTION_START_CAMERA.equals(action)) {
            int type = ServiceInfo.FOREGROUND_SERVICE_TYPE_CAMERA
                    | ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE;
            enterForeground(type);
            boolean dualCamera = intent.getBooleanExtra(EXTRA_DUAL_CAMERA, false);
            boolean started = url != null
                    && engine.prepareCamera(this, width, height, bitrate, fps, dualCamera)
                    && engine.startStream(url);
            // startStream can fail into the auto-reconnect loop; only give
            // up the foreground service when nothing is trying any more.
            if (!started && !engine.isActive()) shutdown();
        } else {
            stopSelf();
        }
        return START_NOT_STICKY;
    }

    private void shutdown() {
        stopForeground(STOP_FOREGROUND_REMOVE);
        stopSelf();
    }

    @Override
    public void onDestroy() {
        Engine engine = Engine.get();
        engine.setFatalListener(null);
        engine.stopStream();
        engine.release();
        stopForeground(STOP_FOREGROUND_REMOVE);
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
