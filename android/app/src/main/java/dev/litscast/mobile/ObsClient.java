package dev.litscast.mobile;

import android.os.Handler;
import android.os.Looper;
import android.util.Base64;
import android.util.Log;

import org.json.JSONObject;

import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.HashMap;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Small obs-websocket v5 client (the OBS compatibility server built into
 * Litscast). No third-party WebSocket library: the protocol here is one TCP
 * socket, text frames and JSON.
 */
final class ObsClient {
    interface Listener {
        void onState(String state, boolean connected, boolean retryable);
        void onResponse(String requestType, JSONObject data);
        void onEvent(String eventType, JSONObject data);
    }

    /** No frame from the server for this long means the PC stopped answering. */
    static final int READ_TIMEOUT_MS = 10000;

    interface Callback {
        void done(boolean ok, String comment, JSONObject data);
    }

    private final Handler main = new Handler(Looper.getMainLooper());
    private final AtomicInteger nextId = new AtomicInteger(1);
    private final Map<String, Callback> waiting = new HashMap<>();
    private final Object writeLock = new Object();
    private final Object callbackLock = new Object();
    // Android forbids socket writes on the main thread, so requests go out
    // on one worker thread (which also keeps them in order).
    private final ExecutorService writer = Executors.newSingleThreadExecutor(r -> {
        Thread t = new Thread(r, "obs-writer");
        t.setDaemon(true);
        return t;
    });

    private volatile Socket socket;
    private volatile InputStream in;
    private volatile OutputStream out;
    private Thread reader;
    private volatile boolean open;
    private volatile boolean userStopped;
    /** Bumped on every connect/close so a stale reader thread from a
     *  previous connection can neither report state nor close the new
     *  connection's socket. */
    private volatile int generation;
    private volatile Listener listener;

    void setListener(Listener listener) {
        this.listener = listener;
    }

    boolean isOpen() {
        return open;
    }

    void connect(String host, int port, String password, Listener listener) {
        closeInternal(true);
        userStopped = false;
        this.listener = listener;
        final int gen = ++generation;
        postState("Connectant…", false, false);
        Thread t = new Thread(() -> {
            try {
                Socket s = new Socket();
                s.connect(new InetSocketAddress(host, port), 5000);
                s.setTcpNoDelay(true);
                s.setSoTimeout(5000);
                BufferedInputStream input = new BufferedInputStream(s.getInputStream());
                OutputStream output = s.getOutputStream();
                synchronized (writeLock) {
                    socket = s;
                    in = input;
                    out = output;
                }
                handshake(input, output, host, port);
                s.setSoTimeout(READ_TIMEOUT_MS);
                if (gen != generation) {
                    s.close();
                    return;
                }
                open = true;
                // The server sends Hello first; the read loop answers with Identify.
                readLoop(gen, input);
            } catch (Exception e) {
                if (gen == generation) {
                    if (!userStopped) {
                        String msg = isTimeout(e)
                                ? "El PC no respon. Es reconnecta automàticament…"
                                : "No s'ha pogut connectar: " + shortMessage(e);
                        postState(msg, false, true);
                    }
                    closeInternal(true);
                }
            }
        }, "obs-websocket");
        t.setDaemon(true);
        reader = t;
        t.start();
    }

    private String shortMessage(Exception e) {
        String m = e.getMessage();
        return (m == null || m.isEmpty()) ? e.getClass().getSimpleName() : m;
    }

    /** The user disconnected: close without reporting a failure. */
    void disconnect() {
        userStopped = true;
        authPassword = null;
        closeInternal(false);
    }

    /** Activity is going away: also stop the writer thread. */
    void close() {
        disconnect();
        writer.shutdown();
    }

    private void closeInternal(boolean notifyWaiting) {
        generation++;
        open = false;
        Socket s = socket;
        socket = null;
        in = null;
        out = null;
        if (s != null) {
            try {
                s.close();
            } catch (IOException ignored) {
            }
        }
        java.util.List<Callback> pending;
        synchronized (callbackLock) {
            pending = new java.util.ArrayList<>(waiting.values());
            waiting.clear();
        }
        if (notifyWaiting) {
            // Empty comment = "connection went away", callers stay quiet.
            for (Callback cb : pending) {
                main.post(() -> cb.done(false, "", null));
            }
        }
    }

    private static boolean isTimeout(Exception e) {
        return e instanceof java.net.SocketTimeoutException
                || (e.getMessage() != null && e.getMessage().toLowerCase().contains("timed out"));
    }

    void request(String type, JSONObject data, Callback cb) {
        String id = String.valueOf(nextId.getAndIncrement());
        if (cb != null) {
            synchronized (callbackLock) {
                waiting.put(id, cb);
            }
        }
        JSONObject d = new JSONObject();
        try {
            d.put("requestType", type);
            d.put("requestId", id);
            if (data != null) d.put("requestData", data);
            JSONObject msg = new JSONObject();
            msg.put("op", 6);
            msg.put("d", d);
            final String text = msg.toString();
            writer.execute(() -> {
                try {
                    sendText(text);
                } catch (Exception e) {
                    Log.d("LitscastObs", "send failed: " + e);
                    if (cb != null) main.post(() -> cb.done(false, shortMessage(e), null));
                }
            });
        } catch (Exception e) {
            if (cb != null) main.post(() -> cb.done(false, shortMessage(e), null));
        }
    }

    private void handshake(InputStream input, OutputStream output,
                           String host, int port) throws Exception {
        byte[] nonce = new byte[16];
        new SecureRandom().nextBytes(nonce);
        String key = Base64.encodeToString(nonce, Base64.NO_WRAP);
        String req = "GET / HTTP/1.1\r\n"
                + "Host: " + host + ":" + port + "\r\n"
                + "Upgrade: websocket\r\n"
                + "Connection: Upgrade\r\n"
                + "Sec-WebSocket-Key: " + key + "\r\n"
                + "Sec-WebSocket-Version: 13\r\n\r\n";
        synchronized (writeLock) {
            output.write(req.getBytes(StandardCharsets.US_ASCII));
            output.flush();
        }
        StringBuilder head = new StringBuilder();
        int prev = 0;
        while (true) {
            int b = input.read();
            if (b < 0) throw new IOException("El servidor ha tancat la connexió");
            head.append((char) b);
            if (prev == '\r' && b == '\n' && head.length() >= 4) {
                int n = head.length();
                if (head.charAt(n - 4) == '\r' && head.charAt(n - 3) == '\n') break;
            }
            prev = b;
            if (head.length() > 8192) throw new IOException("Resposta no vàlida");
        }
        String first = head.substring(0, head.indexOf("\r\n"));
        if (!first.contains(" 101")) {
            throw new IOException("El servidor no parla obs-websocket (" + first + ")");
        }
    }

    private void readLoop(int gen, InputStream input) {
        boolean identified = false;
        boolean reported = false;
        try {
            while (open) {
                String text = readText(input);
                if (text == null) break;
                JSONObject msg = new JSONObject(text);
                int op = msg.optInt("op", -1);
                JSONObject d = msg.optJSONObject("d");
                if (op == 0 && d != null) {
                    // Hello: answer with Identify, with authentication if asked.
                    JSONObject identify = new JSONObject();
                    JSONObject data = new JSONObject();
                    data.put("rpcVersion", 1);
                    JSONObject auth = d.optJSONObject("authentication");
                    if (auth != null) {
                        String password = authPassword;
                        if (password == null || password.isEmpty()) {
                            postState("Cal la contrasenya del servidor", false, false);
                            closeInternal(true);
                            return;
                        }
                        String token = authentication(password,
                                auth.optString("salt", ""),
                                auth.optString("challenge", ""));
                        data.put("authentication", token);
                    }
                    identify.put("op", 1);
                    identify.put("d", data);
                    sendText(identify.toString());
                } else if (op == 2) {
                    identified = true;
                    postState("Connectat a l'ordinador", true, false);
                } else if (op == 7 && d != null) {
                    String id = d.optString("requestId", "");
                    Callback cb;
                    synchronized (callbackLock) {
                        cb = waiting.remove(id);
                    }
                    JSONObject status = d.optJSONObject("requestStatus");
                    boolean ok = status != null && status.optBoolean("result", false);
                    String comment = status != null ? status.optString("comment", "") : "";
                    JSONObject response = d.optJSONObject("responseData");
                    String type = d.optString("requestType", "");
                    if (cb != null) {
                        main.post(() -> cb.done(ok, comment, response));
                    }
                    fireResponse(type, response);
                } else if (op == 5 && d != null) {
                    fireEvent(d.optString("eventType", ""), d.optJSONObject("eventData"));
                }
            }
        } catch (Exception e) {
            Log.d("LitscastObs", "read loop ended: " + e);
            if (gen != generation) return;
            if (!userStopped) {
                String msg = isTimeout(e)
                        ? "El PC no respon. Es reconnecta automàticament…"
                        : "S'ha perdut la connexió amb el PC. Es reconnecta automàticament…";
                postState(msg, false, true);
                reported = true;
            }
        }
        if (gen != generation) return;
        boolean wasOpen = open;
        open = false;
        Socket s = socket;
        socket = null;
        in = null;
        out = null;
        if (s != null) {
            try {
                s.close();
            } catch (IOException ignored) {
            }
        }
        if (wasOpen && !userStopped && identified && !reported) {
            postState("S'ha perdut la connexió amb el PC. Es reconnecta automàticament…", false, true);
        }
    }

    private volatile String authPassword;

    void setPassword(String password) {
        authPassword = password;
    }

    private void fireResponse(String type, JSONObject data) {
        Listener l = listener;
        if (l != null) main.post(() -> l.onResponse(type, data == null ? new JSONObject() : data));
    }

    private void fireEvent(String type, JSONObject data) {
        Listener l = listener;
        if (l != null) main.post(() -> l.onEvent(type, data == null ? new JSONObject() : data));
    }

    private void postState(String state, boolean connected, boolean retryable) {
        Listener l = listener;
        if (l != null) main.post(() -> l.onState(state, connected, retryable));
    }

    private static String authentication(String password, String salt, String challenge) throws Exception {
        String secret = base64Sha256(password + salt);
        return base64Sha256(secret + challenge);
    }

    private static String base64Sha256(String value) throws Exception {
        MessageDigest sha = MessageDigest.getInstance("SHA-256");
        byte[] digest = sha.digest(value.getBytes(StandardCharsets.UTF_8));
        return Base64.encodeToString(digest, Base64.NO_WRAP);
    }

    private void sendText(String text) throws Exception {
        byte[] payload = text.getBytes(StandardCharsets.UTF_8);
        byte[] frame = new byte[14 + payload.length];
        int p = 0;
        frame[p++] = (byte) 0x81; // FIN + text
        if (payload.length <= 125) {
            frame[p++] = (byte) (0x80 | payload.length);
        } else if (payload.length <= 65535) {
            frame[p++] = (byte) (0x80 | 126);
            frame[p++] = (byte) (payload.length >> 8);
            frame[p++] = (byte) payload.length;
        } else {
            frame[p++] = (byte) (0x80 | 127);
            long len = payload.length;
            for (int i = 7; i >= 0; i--) {
                frame[p++] = (byte) (len >> (8 * i));
            }
        }
        byte[] mask = new byte[4];
        new SecureRandom().nextBytes(mask);
        System.arraycopy(mask, 0, frame, p, 4);
        p += 4;
        for (int i = 0; i < payload.length; i++) {
            frame[p + i] = (byte) (payload[i] ^ mask[i & 3]);
        }
        p += payload.length;
        synchronized (writeLock) {
            OutputStream stream = out;
            if (stream == null) throw new IOException("Sense connexió");
            stream.write(frame, 0, p);
            stream.flush();
        }
    }

    private String readText(InputStream input) throws Exception {
        ByteArrayOutputStream fragments = null;
        while (open) {
            int b0 = input.read();
            if (b0 < 0) return null;
            int b1 = input.read();
            if (b1 < 0) return null;
            int opcode = b0 & 0x0F;
            boolean masked = (b1 & 0x80) != 0;
            long len = b1 & 0x7F;
            if (len == 126) {
                len = ((long) readByte(input) << 8) | readByte(input);
            } else if (len == 127) {
                len = 0;
                for (int i = 0; i < 8; i++) len = (len << 8) | readByte(input);
            }
            if (len < 0 || len > 16 * 1024 * 1024) throw new IOException("Missatge massa gran");
            byte[] mask = null;
            if (masked) {
                mask = new byte[4];
                readFully(input, mask, 4);
            }
            byte[] payload = new byte[(int) len];
            readFully(input, payload, payload.length);
            if (mask != null) {
                for (int i = 0; i < payload.length; i++) payload[i] ^= mask[i & 3];
            }
            boolean fin = (b0 & 0x80) != 0;
            if (opcode == 0x9) { // ping -> pong
                sendControl(0xA, payload);
            } else if (opcode == 0x8) { // close
                return null;
            } else if (opcode == 0x1) {
                if (fin) return new String(payload, StandardCharsets.UTF_8);
                fragments = new ByteArrayOutputStream();
                fragments.write(payload);
            } else if (opcode == 0x0 && fragments != null) {
                fragments.write(payload);
                if (fragments.size() > 16 * 1024 * 1024) {
                    throw new IOException("Missatge massa gran");
                }
                if (fin) return new String(fragments.toByteArray(), StandardCharsets.UTF_8);
            }
            // Binary, pong and other frames are ignored.
        }
        return null;
    }

    private void sendControl(int opcode, byte[] payload) {
        try {
            byte[] frame = new byte[6 + payload.length];
            frame[0] = (byte) (0x80 | opcode);
            frame[1] = (byte) (0x80 | payload.length);
            byte[] mask = new byte[4];
            new SecureRandom().nextBytes(mask);
            System.arraycopy(mask, 0, frame, 2, 4);
            for (int i = 0; i < payload.length; i++) frame[6 + i] = (byte) (payload[i] ^ mask[i & 3]);
            synchronized (writeLock) {
                if (out != null) {
                    out.write(frame);
                    out.flush();
                }
            }
        } catch (IOException ignored) {
        }
    }

    private int readByte(InputStream input) throws IOException {
        int b = input.read();
        if (b < 0) throw new IOException("Connexió tancada");
        return b;
    }

    private void readFully(InputStream input, byte[] buf, int len) throws IOException {
        int got = 0;
        while (got < len) {
            int n = input.read(buf, got, len - got);
            if (n < 0) throw new IOException("Connexió tancada");
            got += n;
        }
    }
}
