package dev.litscast.mobile;

import android.content.Context;
import android.media.projection.MediaProjection;
import android.os.Build;
import android.os.SystemClock;
import android.util.Log;
import android.view.TextureView;

import com.pedro.common.ConnectChecker;
import com.pedro.encoder.input.sources.audio.AudioSource;
import com.pedro.encoder.input.sources.audio.InternalAudioSource;
import com.pedro.encoder.input.sources.audio.MicrophoneSource;
import com.pedro.encoder.input.gl.render.filters.object.SurfaceFilterRender;
import com.pedro.encoder.input.sources.video.Camera2Source;
import com.pedro.encoder.input.sources.video.ScreenSource;
import com.pedro.encoder.input.video.CameraCallbacks;
import com.pedro.encoder.input.video.CameraHelper;
import com.pedro.encoder.utils.gl.TranslateTo;
import com.pedro.library.generic.GenericStream;

/**
 * Motor únic de Litscast per a Android. Fa servir RootEncoder (MediaCodec +
 * RTMP/RTMPS) amb dues fonts de vídeo: pantalla del mòbil o càmera.
 */
public final class Engine {

    public interface Listener {
        void status(String message, boolean streaming);

        /** Real outgoing bitrate reported by the encoder, in bits/s. */
        default void bitrate(long bitsPerSecond) {
        }
    }

    private static final String TAG = "Litscast";
    private static final Engine INSTANCE = new Engine();

    public static Engine get() {
        return INSTANCE;
    }

    private GenericStream stream;
    private Camera2Source camera;
    private Camera2Source secondaryCamera;
    private SurfaceFilterRender secondaryFilter;
    private MediaProjection projection;
    private Listener listener;
    private volatile boolean prepared;
    private volatile boolean streaming;
    /** True only once the server accepted the stream (not just connecting). */
    private volatile boolean onAir;
    private volatile long sessionStartElapsedMs;
    private volatile long lastBitrateBps;
    private volatile long lastBitrateAtMs;
    private volatile String lastStatusMessage = "A punt.";
    private volatile boolean lastStatusLive;
    /** Run when streaming dies for good (bad key) so the service can stop. */
    private volatile Runnable fatalListener;
    private volatile ConnectChecker activeCallbacks;
    private volatile boolean dualCameraOpened;
    private volatile boolean dualCameraFailed;
    private volatile Camera2Source dualCameraSource;
    private String lastUrl;
    private volatile boolean wantStreaming;
    private volatile boolean rotating;
    private boolean reconnecting;
    private int retryAttempt;
    private Context camContext;
    private int camWidth;
    private int camHeight;
    private int camBitrate;
    private int camFps;
    private boolean camDual;
    private boolean camFront;
    private boolean frontCamera;
    private boolean cameraMode;
    private TextureView previewView;
    private final android.os.Handler reconnectHandler =
            new android.os.Handler(android.os.Looper.getMainLooper());
    private final Runnable reconnectTask = new Runnable() {
        @Override
        public void run() {
            reconnectNow();
        }
    };

    private void reconnectNow() {
        reconnecting = false;
        if (!wantStreaming || rotating) return;
        String url = lastUrl;
        if (url == null || url.isEmpty()) return;
        if (cameraMode && camContext != null) {
            boolean ok = restartCamera(camContext, camWidth, camHeight, camBitrate, camFps,
                    camDual, previewView, url, camFront);
            if (!ok) {
                wantStreaming = true;
                lastUrl = url;
                scheduleReconnect("No s'ha pogut reconnectar");
            }
            return;
        }
        if (stream == null || !prepared || streaming) return;
        try {
            streaming = true;
            stream.startStream(url);
            reportStatus("Reconnectant amb el servidor…", true);
        } catch (Exception e) {
            streaming = false;
            scheduleReconnect("No s'ha pogut reconnectar");
        }
    }

    private Engine() {
    }

    private ConnectChecker callbacks() {
        StreamCallbacks cb = new StreamCallbacks(this);
        activeCallbacks = cb;
        return cb;
    }

    private boolean isCurrent(ConnectChecker cb) {
        return activeCallbacks == cb;
    }

    private static final class StreamCallbacks implements ConnectChecker {
        private final Engine engine;

        StreamCallbacks(Engine engine) {
            this.engine = engine;
        }

        @Override
        public void onConnectionStarted(String url) {
            if (engine.isCurrent(this)) engine.onConnectionStarted(url);
        }

        @Override
        public void onConnectionSuccess() {
            if (engine.isCurrent(this)) engine.onConnectionSuccess();
        }

        @Override
        public void onConnectionFailed(String reason) {
            if (engine.isCurrent(this)) engine.onConnectionFailed(reason);
        }

        @Override
        public void onNewBitrate(long bitrate) {
            if (engine.isCurrent(this)) engine.onNewBitrate(bitrate);
        }

        @Override
        public void onDisconnect() {
            if (engine.isCurrent(this)) engine.onDisconnect();
        }

        @Override
        public void onAuthError() {
            if (engine.isCurrent(this)) engine.onAuthError();
        }

        @Override
        public void onAuthSuccess() {
            if (engine.isCurrent(this)) engine.onAuthSuccess();
        }
    }

    private void cancelReconnect() {
        reconnectHandler.removeCallbacks(reconnectTask);
        reconnecting = false;
    }

    private void scheduleReconnect(String message) {
        if (!wantStreaming || rotating || lastUrl == null || lastUrl.isEmpty()) return;
        if (reconnecting) return;
        reconnecting = true;
        retryAttempt++;
        long delay = Math.min(1000L * retryAttempt, 5000L);
        reportStatus(message + " · reintent en " + (delay / 1000) + " s", true);
        reconnectHandler.removeCallbacks(reconnectTask);
        reconnectHandler.postDelayed(reconnectTask, delay);
    }

    public boolean isActive() {
        return streaming || wantStreaming;
    }

    public void setListener(Listener listener) {
        this.listener = listener;
    }

    public boolean isPrepared() {
        return prepared;
    }

    public boolean isFrontCamera() {
        return frontCamera;
    }

    public int cameraFps() {
        return camFps;
    }

    public boolean isStreaming() {
        return streaming;
    }

    public boolean isOnAir() {
        return onAir;
    }

    public void setFatalListener(Runnable listener) {
        fatalListener = listener;
    }

    public String lastStatusMessage() {
        return lastStatusMessage;
    }

    public boolean lastStatusLive() {
        return lastStatusLive;
    }

    /** Elapsed time of the current session, reconnects included; 0 if none. */
    public long sessionElapsedMs() {
        long start = sessionStartElapsedMs;
        return start == 0 ? 0 : Math.max(0, SystemClock.elapsedRealtime() - start);
    }

    public long lastBitrateBps() {
        return lastBitrateBps;
    }

    public long lastBitrateAtMs() {
        return lastBitrateAtMs;
    }

    private void reportStatus(String message, boolean live) {
        lastStatusMessage = message;
        lastStatusLive = live;
        Listener l = listener;
        if (l != null) l.status(message, live);
    }

    private synchronized void dualCameraFailed(String detail) {
        if (dualCameraFailed) return;
        dualCameraFailed = true;
        Log.w(TAG, "dual camera failed: " + detail);
        String extra = (detail == null || detail.isBlank()) ? "" : " (" + detail + ")";
        reportStatus("No s'ha pogut obrir la segona càmera" + extra
                + "; el directe continua només amb la principal.", streaming);
    }

    public void report(String message) {
        reportStatus(message, streaming);
    }

    public boolean prepareCamera(Context context, int width, int height, int bitrate, int fps, boolean dualCamera) {
        return prepareCamera(context, width, height, bitrate, fps, dualCamera, false);
    }

    private boolean prepareCamera(Context context, int width, int height, int bitrate, int fps,
                                  boolean dualCamera, boolean front) {
        try {
            release();
            lastUrl = null;
            cameraMode = true;
            camContext = context.getApplicationContext();
            camWidth = width;
            camHeight = height;
            camBitrate = bitrate;
            camFps = fps;
            camDual = dualCamera;
            camFront = front;
            frontCamera = front;
            camera = new Camera2Source(context);
            if (front) camera.switchCamera();
            stream = new GenericStream(context, callbacks(), camera, new MicrophoneSource());
            prepared = stream.prepareVideo(width, height, bitrate, fps)
                    && stream.prepareAudio(44100, true, 128000, true, true);
            if (prepared && dualCamera) {
                dualCameraOpened = false;
                dualCameraFailed = false;
                secondaryCamera = new Camera2Source(context);
                final Camera2Source overlay = secondaryCamera;
                dualCameraSource = overlay;
                overlay.setCameraCallback(new CameraCallbacks() {
                    @Override
                    public void onCameraChanged(CameraHelper.Facing facing) {
                    }

                    @Override
                    public void onCameraError(String error) {
                        if (overlay == dualCameraSource) dualCameraFailed(error);
                    }

                    @Override
                    public void onCameraOpened() {
                        if (overlay == dualCameraSource && !dualCameraOpened) {
                            dualCameraOpened = true;
                            Log.i(TAG, "dual camera opened");
                            reportStatus("Càmera dual activada.", streaming);
                        }
                    }

                    @Override
                    public void onCameraDisconnected() {
                        if (overlay == dualCameraSource) dualCameraFailed("la càmera s'ha desconnectat");
                    }
                });
                // The overlay shows the opposite camera to the main one.
                if (!front) secondaryCamera.switchCamera();
                secondaryFilter = new SurfaceFilterRender(surfaceTexture -> {
                    if (overlay != dualCameraSource || overlay.isRunning()) return;
                    try {
                        if (!overlay.init(640, 480, 15, 0)) {
                            dualCameraFailed("la resolució no és compatible");
                            return;
                        }
                        overlay.start(surfaceTexture);
                    } catch (Exception e) {
                        // Some phones cannot open both cameras at once; keep the main camera.
                        dualCameraFailed(e.getMessage());
                    }
                });
                secondaryFilter.setScale(0.28f, 0.37f);
                secondaryFilter.setPosition(TranslateTo.TOP_RIGHT);
                stream.getGlInterface().addFilter(secondaryFilter);
            }
            if (!prepared) {
                release();
                reportStatus("No s'han pogut preparar els ajustos de càmera o so.", false);
            }
            return prepared;
        } catch (Exception e) {
            release();
            reportStatus("Error en preparar la càmera: " + e.getMessage(), false);
            return false;
        }
    }

    public boolean prepareScreen(Context context, MediaProjection mediaProjection, boolean systemAudio,
                                 int width, int height, int bitrate, int fps) {
        try {
            release();
            lastUrl = null;
            cameraMode = false;
            camContext = null;
            projection = mediaProjection;
            AudioSource audio = (systemAudio && Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q)
                    ? new InternalAudioSource(mediaProjection, null)
                    : new MicrophoneSource();
            stream = new GenericStream(context, callbacks(), new ScreenSource(context, mediaProjection), audio);
            // MediaProjection només envia fotogrames quan la pantalla canvia.
            stream.getGlInterface().setForceRender(true, fps);
            prepared = stream.prepareVideo(width, height, bitrate, fps)
                    && stream.prepareAudio(44100, true, 128000, true, true);
            if (!prepared) {
                release();
                reportStatus("No s'han pogut preparar els ajustos de pantalla o so.", false);
            }
            return prepared;
        } catch (Exception e) {
            release();
            reportStatus("Error en preparar la captura de pantalla: " + e.getMessage(), false);
            return false;
        }
    }

    public void attachPreview(TextureView view) {
        if (stream == null || camera == null || view == null) return;
        try {
            if (!view.isAvailable()) return;
            previewView = view;
            if (!stream.isOnPreview()) stream.startPreview(view);
        } catch (Exception e) {
            reportStatus("No s'ha pogut iniciar la previsualització: " + e.getMessage(), false);
        }
    }

    public void detachPreview() {
        previewView = null;
        if (stream == null || camera == null) return;
        try {
            if (stream.isOnPreview()) stream.stopPreview();
        } catch (Exception ignored) {
        }
    }

    public void switchCamera() {
        if (camera != null) {
            try {
                camera.switchCamera();
                if (secondaryCamera != null) secondaryCamera.switchCamera();
                frontCamera = !frontCamera;
                camFront = frontCamera;
            } catch (Exception e) {
                reportStatus("No s'ha pogut girar la càmera: " + e.getMessage(), false);
            }
        }
    }

    public boolean startStream(String url) {
        if (stream == null || !prepared || streaming) return false;
        try {
            cancelReconnect();
            lastUrl = url;
            if (!wantStreaming) {
                sessionStartElapsedMs = SystemClock.elapsedRealtime();
            }
            onAir = false;
            wantStreaming = true;
            retryAttempt = 0;
            streaming = true;
            stream.startStream(url);
            reportStatus("Connectant amb el servidor…", true);
            return true;
        } catch (Exception e) {
            streaming = false;
            reportStatus("No s'ha pogut iniciar la retransmissió: " + e.getMessage(), true);
            scheduleReconnect("No s'ha pogut iniciar la retransmissió");
            return false;
        }
    }

    public boolean stopStream() {
        boolean was = streaming || wantStreaming;
        wantStreaming = false;
        cancelReconnect();
        retryAttempt = 0;
        streaming = false;
        onAir = false;
        sessionStartElapsedMs = 0;
        lastBitrateBps = 0;
        if (stream != null) {
            try {
                if (stream.isStreaming()) stream.stopStream();
            } catch (Exception ignored) {
            }
        }
        return was;
    }

    /**
     * Torna a preparar la càmera amb una mida i qualitat noves i reconnecta el
     * directe si estava actiu. Serveix per girar el mòbil, canviar de perfil i
     * recuperar-se d'una desconnexió.
     */
    private boolean restartCamera(Context context, int width, int height, int bitrate, int fps,
                                  boolean dualCamera, TextureView preview, String url, boolean front) {
        rotating = true;
        long sessionStart = sessionStartElapsedMs;
        try {
            stopStream();
            boolean ok = prepareCamera(context, width, height, bitrate, fps, dualCamera, front);
            if (!ok) return false;
            if (preview != null && preview.isAvailable()) attachPreview(preview);
            if (url != null && !url.isEmpty()) {
                startStream(url);
                if (sessionStart != 0) sessionStartElapsedMs = sessionStart;
            }
            return true;
        } finally {
            rotating = false;
        }
    }

    public boolean restartCamera(Context context, int width, int height, int bitrate, int fps,
                                 boolean dualCamera, TextureView preview) {
        boolean live = streaming || wantStreaming;
        return restartCamera(context, width, height, bitrate, fps, dualCamera, preview,
                live ? lastUrl : null, frontCamera);
    }

    public boolean restartCamera(Context context, int width, int height, int bitrate, int fps,
                                 boolean dualCamera, TextureView preview, boolean front) {
        boolean live = streaming || wantStreaming;
        return restartCamera(context, width, height, bitrate, fps, dualCamera, preview,
                live ? lastUrl : null, front);
    }

    public void release() {
        activeCallbacks = null;
        wantStreaming = false;
        cancelReconnect();
        retryAttempt = 0;
        streaming = false;
        onAir = false;
        sessionStartElapsedMs = 0;
        lastBitrateBps = 0;
        prepared = false;
        camera = null;
        Camera2Source secondary = secondaryCamera;
        secondaryCamera = null;
        dualCameraSource = null;
        dualCameraOpened = false;
        dualCameraFailed = false;
        if (secondary != null) {
            try {
                secondary.stop();
                secondary.release();
            } catch (Exception ignored) {
            }
        }
        secondaryFilter = null;
        if (stream != null) {
            try {
                stream.release();
            } catch (Exception ignored) {
            }
            stream = null;
        }
        if (projection != null) {
            try {
                projection.stop();
            } catch (Exception ignored) {
            }
            projection = null;
        }
    }

    // Callbacks del flux actiu

    private void onConnectionStarted(String url) {
        if (rotating) return;
        reportStatus("Connectant amb el servidor…", wantStreaming || streaming);
    }

    private void onConnectionSuccess() {
        if (rotating) return;
        reconnecting = false;
        retryAttempt = 0;
        onAir = true;
        reportStatus("En directe!", true);
    }

    private void onConnectionFailed(String reason) {
        if (rotating) return;
        streaming = false;
        onAir = false;
        if (wantStreaming) {
            scheduleReconnect("La connexió ha fallat");
        } else {
            reportStatus("La connexió ha fallat: " + reason, false);
        }
    }

    private void onNewBitrate(long bitrate) {
        if (!rotating && streaming && wantStreaming) {
            // Feed the metrics row; do not spam the status line (or a
            // screen reader) with a new message every second.
            lastBitrateBps = bitrate;
            lastBitrateAtMs = SystemClock.elapsedRealtime();
            Listener l = listener;
            if (l != null) l.bitrate(bitrate);
        }
    }

    private void onDisconnect() {
        if (rotating) return;
        streaming = false;
        onAir = false;
        if (wantStreaming) {
            scheduleReconnect("S'ha perdut la connexió");
        } else {
            reportStatus("Retransmissió aturada.", false);
        }
    }

    private void onAuthError() {
        if (rotating) return;
        streaming = false;
        onAir = false;
        wantStreaming = false;
        sessionStartElapsedMs = 0;
        cancelReconnect();
        reportStatus("Clau o autenticació incorrecta.", false);
        // Nothing will reconnect: let the foreground service stop instead
        // of holding camera, microphone and notification forever.
        Runnable fatal = fatalListener;
        if (fatal != null) fatal.run();
    }

    private void onAuthSuccess() {
    }
}
