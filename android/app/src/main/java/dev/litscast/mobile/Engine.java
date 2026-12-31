package dev.litscast.mobile;

import android.content.Context;
import android.media.projection.MediaProjection;
import android.os.Build;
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
public final class Engine implements ConnectChecker {

    public interface Listener {
        void status(String message, boolean streaming);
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
    private boolean prepared;
    private boolean streaming;
    private volatile boolean dualCameraOpened;
    private volatile boolean dualCameraFailed;
    private volatile Camera2Source dualCameraSource;
    private String lastUrl;

    private Engine() {
    }

    public void setListener(Listener listener) {
        this.listener = listener;
    }

    public boolean isPrepared() {
        return prepared;
    }

    public boolean isStreaming() {
        return streaming;
    }

    private void reportStatus(String message, boolean live) {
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
        try {
            release();
            lastUrl = null;
            camera = new Camera2Source(context);
            stream = new GenericStream(context, this, camera, new MicrophoneSource());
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
                // The main camera starts on the back camera; this one starts on the selfie camera.
                secondaryCamera.switchCamera();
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
            projection = mediaProjection;
            AudioSource audio = (systemAudio && Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q)
                    ? new InternalAudioSource(mediaProjection, null)
                    : new MicrophoneSource();
            stream = new GenericStream(context, this, new ScreenSource(context, mediaProjection), audio);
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
            if (!stream.isOnPreview()) stream.startPreview(view);
        } catch (Exception e) {
            reportStatus("No s'ha pogut iniciar la previsualització: " + e.getMessage(), false);
        }
    }

    public void detachPreview() {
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
            } catch (Exception e) {
                reportStatus("No s'ha pogut girar la càmera: " + e.getMessage(), false);
            }
        }
    }

    public boolean startStream(String url) {
        if (stream == null || !prepared || streaming) return false;
        try {
            lastUrl = url;
            streaming = true;
            stream.startStream(url);
            reportStatus("Connectant amb el servidor…", true);
            return true;
        } catch (Exception e) {
            streaming = false;
            reportStatus("No s'ha pogut iniciar la retransmissió: " + e.getMessage(), false);
            return false;
        }
    }

    public boolean stopStream() {
        boolean was = streaming;
        streaming = false;
        if (stream != null) {
            try {
                if (stream.isStreaming()) stream.stopStream();
            } catch (Exception ignored) {
            }
        }
        return was;
    }

    /**
     * Torna a preparar la càmera amb la mida d'un gir (720×1280 vertical o
     * 1280×720 apaïsat). Si ja s'estava retransmetent, atura, canvia la mida
     * i torna a connectar tot sol.
     */
    public boolean rotateCamera(Context context, int width, int height, int bitrate, int fps,
                                boolean dualCamera, TextureView preview) {
        boolean live = streaming;
        String url = lastUrl;
        stopStream();
        release();
        boolean ok = prepareCamera(context, width, height, bitrate, fps, dualCamera);
        if (!ok) return false;
        if (preview != null && preview.isAvailable()) attachPreview(preview);
        if (live && url != null && !url.isEmpty()) startStream(url);
        return true;
    }

    public void release() {
        streaming = false;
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

    // ConnectChecker

    @Override
    public void onConnectionStarted(String url) {
        reportStatus("Connectant amb el servidor…", true);
    }

    @Override
    public void onConnectionSuccess() {
        reportStatus("En directe!", true);
    }

    @Override
    public void onConnectionFailed(String reason) {
        streaming = false;
        reportStatus("La connexió ha fallat: " + reason, false);
    }

    @Override
    public void onNewBitrate(long bitrate) {
        if (streaming) reportStatus("En directe · " + (bitrate / 1000) + " kb/s", true);
    }

    @Override
    public void onDisconnect() {
        streaming = false;
        reportStatus("Retransmissió aturada.", false);
    }

    @Override
    public void onAuthError() {
        streaming = false;
        reportStatus("Clau o autenticació incorrecta.", false);
    }

    @Override
    public void onAuthSuccess() {
    }
}
