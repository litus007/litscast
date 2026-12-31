package dev.litscast.mobile;

import android.Manifest;
import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.content.res.ColorStateList;
import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.SurfaceTexture;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.hardware.camera2.CameraCharacteristics;
import android.hardware.camera2.CameraManager;
import android.media.projection.MediaProjectionManager;
import android.os.Build;
import android.os.Bundle;
import android.text.InputType;
import android.util.Range;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.TextureView;
import android.view.View;
import android.view.Window;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.RadioButton;
import android.widget.RadioGroup;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

public class MainActivity extends Activity implements Engine.Listener, ObsClient.Listener {

    private static final int REQ_PERMISSIONS = 10;
    private static final int REQ_PROJECTION = 11;
    private static final String PREFS = "litscast";

    // Emit tab
    private RadioButton modeScreen;
    private RadioButton modeCamera;
    private TextureView preview;
    private EditText urlField;
    private EditText bitrateField;
    private EditText fpsField;
    private CheckBox systemAudio;
    private CheckBox dualCamera;
    private CheckBox autoVertical;
    private boolean lastPortrait = false;
    private Button startButton;
    private Button flipButton;
    private TextView statusText;
    private SharedPreferences prefs;
    private boolean pendingCamera = false;
    private Button settingsButton;
    private Button chatButton;
    private FrameLayout previewBox;
    private LinearLayout emitTop;
    private LinearLayout emitActions;
    private LinearLayout settingsPanel;
    private LinearLayout chatPanel;
    private EditText chatField;
    private WebView chatView;
    private String chatLoaded = "";

    // Tabs
    private TextView tabEmit;
    private TextView tabAssist;
    private ScrollView emitScroll;
    private ScrollView assistScroll;

    // Assistant tab
    private final ObsClient obs = new ObsClient();
    private EditText hostField;
    private EditText portField;
    private EditText passField;
    private Button connectButton;
    private Button retryButton;
    private View assistDot;
    private TextView assistState;
    private LinearLayout assistControls;
    private TextView streamState;
    private Button streamButton;
    private TextView recordState;
    private Button recordButton;
    private LinearLayout scenesBox;
    private LinearLayout audioBox;
    private Button studioButton;
    private Button studioOffButton;
    private LinearLayout emptyAssist;
    private boolean pcConnected;
    private boolean wantConnected;
    private int retryDelayMs = 2000;
    private final android.os.Handler retryHandler = new android.os.Handler(android.os.Looper.getMainLooper());
    private final Runnable retryTask = new Runnable() {
        @Override
        public void run() {
            if (wantConnected && !pcConnected) {
                startConnect(true);
            }
        }
    };
    private boolean pcStreaming;
    private boolean pcRecording;
    private boolean pcStudio;
    private String pcScene = "";
    private final List<String> scenes = new ArrayList<>();
    private final Map<String, Button> sceneButtons = new HashMap<>();
    private final List<String> audioNames = new ArrayList<>();
    private final List<Boolean> audioMuted = new ArrayList<>();
    private final Map<String, Button> audioButtons = new HashMap<>();
    private final android.os.Handler poll = new android.os.Handler(android.os.Looper.getMainLooper());
    private final Runnable pollTask = new Runnable() {
        @Override
        public void run() {
            if (pcConnected) {
                refreshAssistant();
                poll.postDelayed(this, 2500);
            }
        }
    };

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Window w = getWindow();
        w.setStatusBarColor(Theme.STAGE);
        w.setNavigationBarColor(Theme.STAGE);
        if (Build.VERSION.SDK_INT >= 23) {
            w.getDecorView().setSystemUiVisibility(0);
        }
        prefs = getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        Engine.get().setListener(this);
        obs.setListener(this);
        setContentView(buildUi());
        loadPrefs();
        updateOrientationLayout();
    }

    private LinearLayout row() {
        LinearLayout r = new LinearLayout(this);
        r.setOrientation(LinearLayout.HORIZONTAL);
        r.setGravity(Gravity.CENTER_VERTICAL);
        return r;
    }

    private LinearLayout column() {
        LinearLayout c = new LinearLayout(this);
        c.setOrientation(LinearLayout.VERTICAL);
        return c;
    }

    private int dp(int value) {
        return Theme.dp(this, value);
    }

    private TextView title(String text, float size, int color, boolean bold) {
        TextView t = new TextView(this);
        t.setText(text);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, size);
        t.setTextColor(color);
        if (bold) t.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
        return t;
    }

    private View buildUi() {
        LinearLayout root = column();
        root.setBackgroundColor(Theme.PANEL);
        root.setFitsSystemWindows(true);

        // Header
        LinearLayout header = row();
        header.setBackgroundColor(Theme.HEADER);
        header.setPadding(dp(16), dp(12), dp(16), dp(12));
        ImageView logo = new ImageView(this);
        logo.setImageResource(R.drawable.litscast_logo);
        int size = dp(36);
        header.addView(logo, new LinearLayout.LayoutParams(size, size));
        LinearLayout titles = column();
        titles.setPadding(dp(10), 0, 0, 0);
        titles.addView(title("Litscast", 20f, Theme.INK, true));
        titles.addView(title("Directe IRL i control del PC", 11f, Theme.DIM2, false));
        header.addView(titles);
        root.addView(header, Theme.matchWrap());
        root.addView(Theme.hairline(this));

        // Tabs
        LinearLayout tabs = row();
        tabs.setBackgroundColor(Theme.CHROME);
        tabs.setPadding(dp(8), dp(6), dp(8), dp(6));
        tabEmit = tab("Directe IRL");
        tabAssist = tab("Control del PC");
        LinearLayout.LayoutParams tabLp = new LinearLayout.LayoutParams(0,
                LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        tabLp.setMargins(dp(2), 0, dp(2), 0);
        tabs.addView(tabEmit, tabLp);
        LinearLayout.LayoutParams tabLp2 = new LinearLayout.LayoutParams(0,
                LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        tabLp2.setMargins(dp(2), 0, dp(2), 0);
        tabs.addView(tabAssist, tabLp2);
        root.addView(tabs, Theme.matchWrap());
        root.addView(Theme.hairline(this));

        // Content area
        FrameLayout body = new FrameLayout(this);
        body.setLayoutParams(new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f));
        emitScroll = new ScrollView(this);
        emitScroll.setBackgroundColor(Theme.PANEL);
        emitScroll.setFillViewport(true);
        emitScroll.addView(buildEmitTab());
        assistScroll = new ScrollView(this);
        assistScroll.setBackgroundColor(Theme.PANEL);
        assistScroll.setFillViewport(true);
        assistScroll.addView(buildAssistTab());
        body.addView(emitScroll);
        body.addView(assistScroll);
        root.addView(body);
        root.addView(Theme.hairline(this));

        // Status bar, like the desktop's bottom strip
        TextView bar = title("Litscast mòbil", 10.5f, Theme.DIM2, false);
        bar.setBackgroundColor(Theme.CHROME);
        bar.setPadding(dp(12), dp(6), dp(12), dp(6));
        bar.setText("Litscast mòbil · 0.2.0");
        root.addView(bar, Theme.matchWrap());

        tabEmit.setOnClickListener(v -> showTab(true));
        tabAssist.setOnClickListener(v -> showTab(false));
        showTab(true);
        return root;
    }

    private TextView tab(String text) {
        TextView t = new TextView(this);
        t.setText(text);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        t.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        t.setGravity(Gravity.CENTER);
        t.setPadding(dp(8), dp(8), dp(8), dp(8));
        return t;
    }

    private void showTab(boolean emit) {
        emitScroll.setVisibility(emit ? View.VISIBLE : View.GONE);
        assistScroll.setVisibility(emit ? View.GONE : View.VISIBLE);
        tabEmit.setBackground(emit
                ? Theme.bordered(this, Theme.SELECTED, Theme.ACCENT, 2)
                : Theme.states(Theme.bordered(this, 0x00000000, 0, 0),
                        Theme.bordered(this, Theme.CONTROL, 0, 0)));
        tabEmit.setTextColor(emit ? Theme.ACCENT : Theme.DIM);
        tabAssist.setBackground(!emit
                ? Theme.bordered(this, Theme.SELECTED, Theme.ACCENT, 2)
                : Theme.states(Theme.bordered(this, 0x00000000, 0, 0),
                        Theme.bordered(this, Theme.CONTROL, 0, 0)));
        tabAssist.setTextColor(!emit ? Theme.ACCENT : Theme.DIM);
    }

    // ---------------------------------------------------------------- Emit tab

    private View buildEmitTab() {
        LinearLayout root = column();
        root.setPadding(dp(12), dp(10), dp(12), dp(20));

        previewBox = new FrameLayout(this);
        previewBox.setBackground(Theme.bordered(this, Theme.STAGE, Theme.LINE, 2));
        preview = new TextureView(this);
        previewBox.addView(preview, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.WRAP_CONTENT, FrameLayout.LayoutParams.WRAP_CONTENT,
                Gravity.CENTER));
        preview.setSurfaceTextureListener(new TextureView.SurfaceTextureListener() {
            @Override
            public void onSurfaceTextureAvailable(SurfaceTexture surface, int width, int height) {
                Engine.get().attachPreview(preview);
            }

            @Override
            public void onSurfaceTextureSizeChanged(SurfaceTexture surface, int width, int height) {
            }

            @Override
            public boolean onSurfaceTextureDestroyed(SurfaceTexture surface) {
                Engine.get().detachPreview();
                return true;
            }

            @Override
            public void onSurfaceTextureUpdated(SurfaceTexture surface) {
            }
        });
        statusText = title("A punt.", 11.5f, Theme.INK, false);
        statusText.setBackground(Theme.bordered(this, 0xB3080808, Theme.LINE, 2));
        statusText.setPadding(dp(8), dp(4), dp(8), dp(4));
        FrameLayout.LayoutParams statusLp = new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.WRAP_CONTENT, FrameLayout.LayoutParams.WRAP_CONTENT,
                Gravity.BOTTOM | Gravity.START);
        statusLp.setMargins(dp(8), 0, dp(8), dp(8));
        previewBox.addView(statusText, statusLp);

        emitTop = column();
        emitTop.addView(previewBox);
        emitActions = column();

        startButton = Theme.primary(this, "Inicia la retransmissió");
        startButton.setOnClickListener(v -> onStartStop());
        LinearLayout.LayoutParams startLp = Theme.matchWrap();
        startLp.topMargin = dp(10);
        emitActions.addView(startButton, startLp);

        LinearLayout tools = row();
        tools.setPadding(0, dp(8), 0, 0);
        settingsButton = Theme.secondary(this, "Ajustos");
        settingsButton.setOnClickListener(v -> toggleSettings());
        LinearLayout.LayoutParams tool1 = new LinearLayout.LayoutParams(0,
                LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        tools.addView(settingsButton, tool1);
        flipButton = Theme.secondary(this, "Gira càmera");
        flipButton.setOnClickListener(v -> Engine.get().switchCamera());
        LinearLayout.LayoutParams tool2 = new LinearLayout.LayoutParams(0,
                LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        tool2.setMargins(dp(6), 0, 0, 0);
        tools.addView(flipButton, tool2);
        chatButton = Theme.secondary(this, "Xat");
        chatButton.setOnClickListener(v -> toggleChat());
        LinearLayout.LayoutParams tool3 = new LinearLayout.LayoutParams(0,
                LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        tool3.setMargins(dp(6), 0, 0, 0);
        tools.addView(chatButton, tool3);
        emitActions.addView(tools);
        emitTop.addView(emitActions);
        root.addView(emitTop);

        chatPanel = column();
        chatPanel.setVisibility(View.GONE);
        chatPanel.setPadding(0, dp(10), 0, 0);
        chatPanel.addView(Theme.section(this, "Xat del directe"));
        chatPanel.addView(Theme.label(this, "Canal de Twitch o URL del xat"));
        LinearLayout chatRow = row();
        chatField = Theme.field(this, "el_teu_canal");
        chatField.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        LinearLayout.LayoutParams chatFieldLp = new LinearLayout.LayoutParams(0,
                LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        chatRow.addView(chatField, chatFieldLp);
        Button chatGo = Theme.secondary(this, "Carrega");
        chatGo.setOnClickListener(v -> loadChat());
        LinearLayout.LayoutParams chatGoLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        chatGoLp.setMargins(dp(6), 0, 0, 0);
        chatRow.addView(chatGo, chatGoLp);
        chatPanel.addView(chatRow);
        chatView = new WebView(this);
        chatView.setBackgroundColor(Theme.STAGE);
        chatView.getSettings().setJavaScriptEnabled(true);
        chatView.getSettings().setDomStorageEnabled(true);
        chatView.setWebViewClient(new WebViewClient());
        chatView.setOnTouchListener((v, event) -> {
            v.getParent().requestDisallowInterceptTouchEvent(true);
            return false;
        });
        LinearLayout.LayoutParams chatLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, dp(300));
        chatLp.topMargin = dp(8);
        chatPanel.addView(chatView, chatLp);
        root.addView(chatPanel);

        settingsPanel = column();
        settingsPanel.setVisibility(View.GONE);

        TextView directNote = title("El directe va directe al teu canal RTMP (Twitch, YouTube o el teu servidor). No cal cap ordinador.", 12f, Theme.DIM, false);
        directNote.setLineSpacing(0, 1.15f);
        directNote.setPadding(0, dp(8), 0, 0);
        settingsPanel.addView(directNote);

        settingsPanel.addView(Theme.section(this, "Què vols retransmetre"));
        RadioGroup modes = new RadioGroup(this);
        modeScreen = radio("Pantalla del mòbil");
        modeCamera = radio("Càmera (selfie o del darrere)");
        modes.addView(modeScreen);
        modes.addView(modeCamera);
        modes.setOnCheckedChangeListener((group, checkedId) -> updateVisibility());
        settingsPanel.addView(modes);

        dualCamera = check("Càmera dual: darrere gran i selfie petita a dalt a la dreta");
        LinearLayout.LayoutParams dualLp = Theme.matchWrap();
        dualLp.topMargin = dp(6);
        settingsPanel.addView(dualCamera, dualLp);

        autoVertical = check("Vertical automàtic en tombar el mòbil (9:16)");
        autoVertical.setOnCheckedChangeListener((b, c) -> updateOrientationLayout());
        LinearLayout.LayoutParams avLp = Theme.matchWrap();
        avLp.topMargin = dp(2);
        settingsPanel.addView(autoVertical, avLp);

        settingsPanel.addView(Theme.section(this, "Perfils"));
        LinearLayout profiles = row();
        Button simpleProfile = Theme.secondary(this, "Senzill");
        simpleProfile.setOnClickListener(v -> applyProfile(4500, 60));
        profiles.addView(simpleProfile, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        Button highProfile = Theme.secondary(this, "Alta 60");
        highProfile.setOnClickListener(v -> applyProfile(8000, 60));
        LinearLayout.LayoutParams p2 = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        p2.setMargins(dp(6), 0, 0, 0);
        profiles.addView(highProfile, p2);
        Button verticalProfile = Theme.secondary(this, "Vertical");
        verticalProfile.setOnClickListener(v -> {
            autoVertical.setChecked(true);
            applyProfile(6000, 60);
        });
        LinearLayout.LayoutParams p3 = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        p3.setMargins(dp(6), 0, 0, 0);
        profiles.addView(verticalProfile, p3);
        Button lowProfile = Theme.secondary(this, "Estalvi");
        lowProfile.setOnClickListener(v -> applyProfile(1800, 24));
        LinearLayout.LayoutParams p4 = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        p4.setMargins(dp(6), 0, 0, 0);
        profiles.addView(lowProfile, p4);
        LinearLayout.LayoutParams profLp = Theme.matchWrap();
        profLp.topMargin = dp(4);
        settingsPanel.addView(profiles, profLp);

        settingsPanel.addView(Theme.section(this, "Destí"));
        settingsPanel.addView(Theme.label(this, "Adreça del servidor (RTMP o RTMPS)"));
        urlField = Theme.field(this, "rtmp://live.twitch.tv/app/clau");
        urlField.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        settingsPanel.addView(urlField);

        LinearLayout quality = row();
        LinearLayout bitrateBox = column();
        bitrateBox.setLayoutParams(new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        bitrateBox.addView(Theme.label(this, "Bits per segon (kb/s)"));
        bitrateField = Theme.field(this, "6000");
        bitrateField.setInputType(InputType.TYPE_CLASS_NUMBER);
        bitrateBox.addView(bitrateField);
        quality.addView(bitrateBox);

        LinearLayout fpsBox = column();
        fpsBox.setPadding(dp(8), 0, 0, 0);
        fpsBox.setLayoutParams(new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        fpsBox.addView(Theme.label(this, "Fotogrames per segon"));
        fpsField = Theme.field(this, "60");
        fpsField.setInputType(InputType.TYPE_CLASS_NUMBER);
        fpsBox.addView(fpsField);
        quality.addView(fpsBox);
        LinearLayout.LayoutParams qLp = Theme.matchWrap();
        qLp.topMargin = dp(2);
        settingsPanel.addView(quality, qLp);

        systemAudio = check("So del sistema (només en pantalla; si no, micròfon)");
        LinearLayout.LayoutParams saLp = Theme.matchWrap();
        saLp.topMargin = dp(12);
        settingsPanel.addView(systemAudio, saLp);

        TextView note = title("En capturar la pantalla, Android demanarà permís. La retransmissió continua en segon pla amb una notificació.", 11.5f, Theme.DIM2, false);
        note.setPadding(0, dp(16), 0, 0);
        note.setLineSpacing(0, 1.15f);
        settingsPanel.addView(note);
        root.addView(settingsPanel);

        modeCamera.setChecked(true);
        return root;
    }

    private void toggleSettings() {
        boolean show = settingsPanel.getVisibility() != View.VISIBLE;
        settingsPanel.setVisibility(show ? View.VISIBLE : View.GONE);
        settingsButton.setText(show ? "Tanca" : "Ajustos");
    }

    private void toggleChat() {
        boolean show = chatPanel.getVisibility() != View.VISIBLE;
        chatPanel.setVisibility(show ? View.VISIBLE : View.GONE);
        chatButton.setText(show ? "Tanca xat" : "Xat");
        if (show && !chatField.getText().toString().trim().isEmpty()) loadChat();
    }

    private void loadChat() {
        String value = chatField.getText().toString().trim();
        if (value.isEmpty()) {
            toast("Escriu un canal de Twitch o una URL de xat");
            return;
        }
        prefs.edit().putString("chatSource", value).apply();
        String url;
        if (value.startsWith("http://") || value.startsWith("https://")) {
            url = value;
        } else {
            String channel = value.replace("@", "").replace(" ", "").replace("#", "");
            if (channel.isEmpty()) {
                toast("Escriu un canal de Twitch o una URL de xat");
                return;
            }
            url = "https://www.twitch.tv/popout/" + channel + "/chat?popout=";
        }
        if (url.equals(chatLoaded)) return;
        chatLoaded = url;
        chatView.loadUrl(url);
    }

    private RadioButton radio(String text) {
        RadioButton r = new RadioButton(this);
        r.setText(text);
        r.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        r.setTextColor(Theme.INK);
        r.setButtonTintList(new ColorStateList(
                new int[][]{
                        new int[]{android.R.attr.state_checked},
                        new int[]{}
                },
                new int[]{Theme.ACCENT, Theme.DIM2}));
        r.setPadding(0, dp(4), 0, dp(4));
        return r;
    }

    private CheckBox check(String text) {
        CheckBox c = new CheckBox(this);
        c.setText(text);
        c.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12.5f);
        c.setTextColor(Theme.DIM);
        c.setButtonTintList(new ColorStateList(
                new int[][]{
                        new int[]{android.R.attr.state_checked},
                        new int[]{}
                },
                new int[]{Theme.ACCENT, Theme.DIM2}));
        return c;
    }

    // ----------------------------------------------------------- Assistant tab

    private View buildAssistTab() {
        LinearLayout root = column();
        root.setPadding(dp(16), dp(12), dp(16), dp(24));

        TextView intro = title("Modalitat de control: enllaça el mòbil amb el directe del teu PC a la mateixa xarxa i controla'l a distància (escenes, directe, gravació, so i mode estudi).", 13f, Theme.DIM, false);
        intro.setLineSpacing(0, 1.15f);
        root.addView(intro);

        root.addView(Theme.section(this, "Ordinador"));
        LinearLayout addr = row();
        LinearLayout hostBox = column();
        hostBox.setLayoutParams(new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 2f));
        hostBox.addView(Theme.label(this, "Adreça o nom"));
        hostField = Theme.field(this, "192.168.1.50");
        hostField.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        hostBox.addView(hostField);
        addr.addView(hostBox);

        LinearLayout portBox = column();
        portBox.setPadding(dp(8), 0, 0, 0);
        portBox.setLayoutParams(new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        portBox.addView(Theme.label(this, "Port"));
        portField = Theme.field(this, "4455");
        portField.setInputType(InputType.TYPE_CLASS_NUMBER);
        portBox.addView(portField);
        addr.addView(portBox);
        root.addView(addr);

        root.addView(Theme.label(this, "Contrasenya"));
        passField = Theme.field(this, "La que va mostrar l'ordre websocket enable");
        passField.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
        root.addView(passField);

        connectButton = Theme.secondary(this, "Connecta");
        connectButton.setOnClickListener(v -> onConnectClick());
        LinearLayout.LayoutParams cbLp = Theme.matchWrap();
        cbLp.topMargin = dp(12);
        root.addView(connectButton, cbLp);

        LinearLayout stateRow = row();
        stateRow.setPadding(0, dp(12), 0, 0);
        assistDot = new View(this);
        assistDot.setBackground(Theme.shape(Theme.DIM2, 0, dp(4)));
        LinearLayout.LayoutParams dotLp = new LinearLayout.LayoutParams(dp(8), dp(8));
        dotLp.setMargins(0, 0, dp(8), 0);
        stateRow.addView(assistDot, dotLp);
        assistState = title("Desconnectat", 12.5f, Theme.DIM, false);
        stateRow.addView(assistState);
        root.addView(stateRow);

        retryButton = Theme.secondary(this, "Reintenta ara");
        retryButton.setOnClickListener(v -> {
            cancelRetry();
            startConnect(true);
        });
        retryButton.setVisibility(View.GONE);
        LinearLayout.LayoutParams retryLp = Theme.matchWrap();
        retryLp.topMargin = dp(8);
        root.addView(retryButton, retryLp);

        emptyAssist = column();
        TextView help = title("Al PC: executa `litscast websocket enable --bind 0.0.0.0` i anota l'adreça i la contrasenya que surten una sola vegada. El mòbil i el PC han de ser a la mateixa xarxa.", 11.5f, Theme.DIM2, false);
        help.setLineSpacing(0, 1.15f);
        help.setPadding(0, dp(14), 0, 0);
        emptyAssist.addView(help);
        root.addView(emptyAssist);

        assistControls = column();
        assistControls.setVisibility(View.GONE);

        TextView streamHead = Theme.section(this, "Directe");
        assistControls.addView(streamHead);
        streamState = title("Aturat", 10.5f, Theme.DIM2, false);
        streamState.setTypeface(Typeface.create("monospace", Typeface.NORMAL));
        streamState.setPadding(0, 0, 0, dp(6));
        assistControls.addView(streamState);
        LinearLayout streamRow = row();
        streamButton = Theme.primary(this, "Inicia el directe");
        streamButton.setOnClickListener(v -> toggleStream());
        LinearLayout.LayoutParams half1 = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        streamRow.addView(streamButton, half1);
        recordButton = Theme.secondary(this, "Inicia la gravació");
        recordButton.setOnClickListener(v -> toggleRecord());
        LinearLayout.LayoutParams half2 = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        half2.setMargins(dp(8), 0, 0, 0);
        streamRow.addView(recordButton, half2);
        assistControls.addView(streamRow);
        recordState = title("Gravació aturada", 10.5f, Theme.DIM2, false);
        recordState.setTypeface(Typeface.create("monospace", Typeface.NORMAL));
        recordState.setPadding(0, dp(6), 0, 0);
        assistControls.addView(recordState);

        assistControls.addView(Theme.section(this, "Escenes"));
        scenesBox = column();
        assistControls.addView(scenesBox);

        assistControls.addView(Theme.section(this, "So"));
        audioBox = column();
        assistControls.addView(audioBox);

        assistControls.addView(Theme.section(this, "Estudi"));
        studioButton = Theme.secondary(this, "Activa el mode estudi");
        studioButton.setOnClickListener(v -> toggleStudio());
        assistControls.addView(studioButton, Theme.matchWrap());
        studioOffButton = Theme.secondary(this, "Desactiva el mode estudi");
        studioOffButton.setOnClickListener(v -> setStudio(false));
        studioOffButton.setVisibility(View.GONE);
        LinearLayout.LayoutParams offLp = Theme.matchWrap();
        offLp.topMargin = dp(6);
        assistControls.addView(studioOffButton, offLp);

        root.addView(assistControls);

        root.addView(Theme.section(this, "Com connectar"));
        TextView note = title("Aquesta pantalla fa servir el servidor obs-websocket de Litscast: el mateix que fan servir Stream Deck i altres eines. No cal emparellar claus.", 11.5f, Theme.DIM2, false);
        note.setLineSpacing(0, 1.15f);
        root.addView(note);
        return root;
    }

    private void saveAssistantPrefs() {
        prefs.edit()
                .putString("pcHost", hostField.getText().toString().trim())
                .putString("pcPort", portField.getText().toString().trim())
                .putString("pcPass", passField.getText().toString())
                .apply();
    }

    private void onConnectClick() {
        if (wantConnected) {
            userDisconnect();
            return;
        }
        startConnect(false);
    }

    private void userDisconnect() {
        wantConnected = false;
        cancelRetry();
        retryDelayMs = 2000;
        obs.disconnect();
        pcConnected = false;
        poll.removeCallbacks(pollTask);
        updateAssistant();
        setAssistState("Desconnectat", Theme.DIM2, false);
    }

    private void startConnect(boolean autoRetry) {
        String host = hostField.getText().toString().trim();
        int port = parseInt(portField.getText().toString(), 4455);
        if (host.isEmpty()) {
            if (!autoRetry) {
                toast("Escriu l'adreça de l'ordinador");
                hostField.requestFocus();
            }
            wantConnected = false;
            updateAssistant();
            return;
        }
        if (port < 1 || port > 65535) {
            if (!autoRetry) toast("El port ha d'estar entre 1 i 65535.");
            wantConnected = false;
            updateAssistant();
            return;
        }
        saveAssistantPrefs();
        obs.setPassword(passField.getText().toString());
        if (!autoRetry) {
            scenes.clear();
            sceneButtons.clear();
            audioNames.clear();
            audioMuted.clear();
            audioButtons.clear();
            scenesBox.removeAllViews();
            audioBox.removeAllViews();
        }
        wantConnected = true;
        pcConnected = false;
        updateAssistant();
        if (autoRetry) {
            setAssistState("Reintentant la connexió…", Theme.ACCENT, false);
        } else {
            setAssistState("Connectant…", Theme.ACCENT, false);
        }
        obs.connect(host, port, passField.getText().toString(), this);
    }

    private void scheduleRetry() {
        cancelRetry();
        int delay = retryDelayMs;
        retryDelayMs = Math.min(retryDelayMs * 2, 15000);
        setAssistState(assistState.getText() + " (en " + (delay / 1000) + " s)", Theme.ACCENT, false);
        retryHandler.postDelayed(retryTask, delay);
    }

    private void cancelRetry() {
        retryHandler.removeCallbacks(retryTask);
    }

    private void refreshAssistant() {
        if (!pcConnected) return;
        obs.request("GetSceneList", null, (ok, comment, data) -> {
            if (!ok || data == null) return;
            pcScene = data.optString("currentProgramSceneName", "");
            JSONArray arr = data.optJSONArray("scenes");
            List<String> names = new ArrayList<>();
            if (arr != null) {
                for (int i = 0; i < arr.length(); i++) {
                    JSONObject s = arr.optJSONObject(i);
                    if (s != null) names.add(s.optString("sceneName", ""));
                }
            }
            if (!names.equals(scenes) || (scenes.isEmpty() && scenesBox.getChildCount() == 0)) {
                scenes.clear();
                scenes.addAll(names);
                rebuildScenes();
            }
            markScene();
        });
        obs.request("GetStreamStatus", null, (ok, comment, data) -> {
            if (!ok || data == null) return;
            pcStreaming = data.optBoolean("outputActive", false);
            boolean reconnecting = data.optBoolean("outputReconnecting", false);
            String time = data.optString("outputTimecode", "00:00:00.000");
            if (pcStreaming) {
                streamState.setText((reconnecting ? "Reconnectant · " : "EN DIRECTE · ") + shortTime(time));
                streamState.setTextColor(reconnecting ? Theme.ACCENT : Theme.ONAIR);
            } else {
                streamState.setText("Aturat");
                streamState.setTextColor(Theme.DIM2);
            }
            updateStreamButton();
        });
        obs.request("GetRecordStatus", null, (ok, comment, data) -> {
            if (!ok || data == null) return;
            pcRecording = data.optBoolean("outputActive", false);
            boolean paused = data.optBoolean("outputPaused", false);
            String time = data.optString("outputTimecode", "00:00:00.000");
            if (pcRecording) {
                recordState.setText((paused ? "EN PAUSA · " : "GRAVANT · ") + shortTime(time));
                recordState.setTextColor(paused ? Theme.ACCENT : Theme.DANGER);
            } else {
                recordState.setText("Gravació aturada");
                recordState.setTextColor(Theme.DIM2);
            }
            updateRecordButton();
        });
        obs.request("GetStudioModeEnabled", null, (ok, comment, data) -> {
            if (!ok || data == null) return;
            pcStudio = data.optBoolean("studioModeEnabled", false);
            studioButton.setText(pcStudio ? "Fes la transició" : "Activa el mode estudi");
            studioOffButton.setVisibility(pcStudio ? View.VISIBLE : View.GONE);
        });
        obs.request("GetInputList", null, (ok, comment, data) -> {
            if (!ok || data == null) return;
            JSONArray arr = data.optJSONArray("inputs");
            List<String> names = new ArrayList<>();
            List<String> kinds = new ArrayList<>();
            if (arr != null) {
                for (int i = 0; i < arr.length(); i++) {
                    JSONObject input = arr.optJSONObject(i);
                    if (input == null) continue;
                    String kind = input.optString("inputKind", "");
                    if (kind.contains("input_capture") || kind.contains("audio") || kind.equals("litscast_tone")) {
                        names.add(input.optString("inputName", ""));
                        kinds.add(kind);
                    }
                }
            }
            if (!names.equals(audioNames) || (audioNames.isEmpty() && audioBox.getChildCount() == 0)) {
                audioNames.clear();
                audioNames.addAll(names);
                audioMuted.clear();
                for (int i = 0; i < audioNames.size(); i++) audioMuted.add(false);
                rebuildAudio();
            }
            for (String name : audioNames) {
                JSONObject d = new JSONObject();
                try {
                    d.put("inputName", name);
                } catch (Exception ignored) {
                }
                obs.request("GetInputMute", d, (ok2, c2, data2) -> {
                    if (!ok2 || data2 == null) return;
                    int index = audioNames.indexOf(name);
                    if (index < 0) return;
                    boolean muted = data2.optBoolean("inputMuted", false);
                    if (index < audioMuted.size()) audioMuted.set(index, muted);
                    updateAudio(name, muted);
                });
            }
        });
    }

    private String shortTime(String timecode) {
        int dot = timecode.indexOf('.');
        return dot > 0 ? timecode.substring(0, dot) : timecode;
    }

    private void rebuildScenes() {
        scenesBox.removeAllViews();
        sceneButtons.clear();
        if (scenes.isEmpty()) {
            TextView none = title("Aquest ordinador no té escenes.", 12f, Theme.DIM2, false);
            none.setPadding(0, dp(4), 0, dp(4));
            scenesBox.addView(none);
            return;
        }
        for (String name : scenes) {
            Button b = Theme.secondary(this, name);
            b.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
            b.setOnClickListener(v -> switchScene(name));
            LinearLayout.LayoutParams lp = Theme.matchWrap();
            lp.topMargin = dp(4);
            scenesBox.addView(b, lp);
            sceneButtons.put(name, b);
        }
        markScene();
    }

    private void markScene() {
        for (Map.Entry<String, Button> e : sceneButtons.entrySet()) {
            boolean on = e.getKey().equals(pcScene);
            Button b = e.getValue();
            b.setTextColor(on ? Theme.ACCENT : Theme.INK);
            b.setBackground(on
                    ? Theme.bordered(this, Theme.SELECTED, Theme.ACCENT, 2)
                    : Theme.states(Theme.bordered(this, Theme.CONTROL, 0xFF3A3A3A, 2),
                    Theme.bordered(this, Theme.CONTROL_HOVER, 0xFF3A3A3A, 2)));
            b.setText((on ? "● " : "") + e.getKey());
        }
    }

    private void switchScene(String name) {
        JSONObject d = new JSONObject();
        try {
            d.put("sceneName", name);
        } catch (Exception ignored) {
        }
        obs.request("SetCurrentProgramScene", d, (ok, comment, data) -> {
            if (!ok) {
                toast("No s'ha pogut canviar d'escena: " + comment);
                return;
            }
            pcScene = name;
            markScene();
            refreshAssistant();
        });
    }

    private void rebuildAudio() {
        audioBox.removeAllViews();
        audioButtons.clear();
        if (audioNames.isEmpty()) {
            TextView none = title("Aquest ordinador no té entrades de so.", 12f, Theme.DIM2, false);
            none.setPadding(0, dp(4), 0, dp(4));
            audioBox.addView(none);
            return;
        }
        for (String name : audioNames) {
            Button b = Theme.secondary(this, name);
            b.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
            b.setOnClickListener(v -> toggleMute(name));
            LinearLayout.LayoutParams lp = Theme.matchWrap();
            lp.topMargin = dp(4);
            audioBox.addView(b, lp);
            audioButtons.put(name, b);
        }
        for (int i = 0; i < audioNames.size(); i++) {
            updateAudio(audioNames.get(i), i < audioMuted.size() && audioMuted.get(i));
        }
    }

    private void updateAudio(String name, boolean muted) {
        Button b = audioButtons.get(name);
        if (b == null) return;
        b.setText(name + (muted ? "  ·  Silenciat" : "  ·  Actiu"));
        b.setTextColor(muted ? Theme.DANGER : Theme.INK);
    }

    private void toggleMute(String name) {
        JSONObject toggle = new JSONObject();
        try {
            toggle.put("inputName", name);
        } catch (Exception ignored) {
        }
        obs.request("ToggleInputMute", toggle, (ok, comment, data) -> {
            if (!ok) {
                toast("No s'ha pogut canviar el so: " + comment);
            }
            refreshAssistant();
        });
    }

    private void toggleStream() {
        String type = pcStreaming ? "StopStream" : "StartStream";
        obs.request(type, null, (ok, comment, data) -> {
            if (!ok) {
                toast("No s'ha pogut canviar el directe: " + comment);
            }
            refreshAssistant();
        });
    }

    private void toggleRecord() {
        String type = pcRecording ? "StopRecord" : "StartRecord";
        obs.request(type, null, (ok, comment, data) -> {
            if (!ok) {
                toast("No s'ha pogut canviar la gravació: " + comment);
            }
            refreshAssistant();
        });
    }

    private void toggleStudio() {
        if (pcStudio) {
            obs.request("TriggerStudioModeTransition", null, (ok, comment, data) -> {
                if (!ok) toast("No s'ha pogut fer la transició: " + comment);
                refreshAssistant();
            });
        } else {
            setStudio(true);
        }
    }

    private void setStudio(boolean enabled) {
        JSONObject d = new JSONObject();
        try {
            d.put("studioModeEnabled", enabled);
        } catch (Exception ignored) {
        }
        obs.request("SetStudioModeEnabled", d, (ok, comment, data) -> {
            if (!ok) toast("No s'ha pogut canviar el mode estudi: " + comment);
            refreshAssistant();
        });
    }

    private void updateStreamButton() {
        if (pcStreaming) {
            Theme.styleButton(streamButton, Theme.DANGER, Theme.DANGER_PRESS, 0, Color.WHITE);
            streamButton.setText("Atura el directe");
        } else {
            Theme.styleButton(streamButton, Theme.ACCENT, Theme.ACCENT_PRESS, 0, Theme.ON_ACCENT);
            streamButton.setText("Inicia el directe");
        }
    }

    private void updateRecordButton() {
        if (pcRecording) {
            Theme.styleButton(recordButton, Theme.DANGER, Theme.DANGER_PRESS, 0, Color.WHITE);
            recordButton.setText("Atura la gravació");
        } else {
            Theme.styleButton(recordButton, Theme.CONTROL, Theme.CONTROL_HOVER, 0xFF3A3A3A, Theme.INK);
            recordButton.setText("Inicia la gravació");
        }
    }

    private void setAssistState(String text, int color, boolean connected) {
        assistState.setText(text);
        assistState.setTextColor(connected ? Theme.INK : Theme.DIM);
        assistDot.setBackground(Theme.shape(color, 0, dp(4)));
    }

    private void updateAssistant() {
        assistControls.setVisibility(pcConnected ? View.VISIBLE : View.GONE);
        emptyAssist.setVisibility(pcConnected ? View.GONE : View.VISIBLE);
        connectButton.setText(wantConnected ? "Desconnecta" : "Connecta");
        retryButton.setVisibility(wantConnected && !pcConnected ? View.VISIBLE : View.GONE);
        if (!pcConnected) {
            streamState.setText("Aturat");
            streamState.setTextColor(Theme.DIM2);
            recordState.setText("Gravació aturada");
            recordState.setTextColor(Theme.DIM2);
            updateStreamButton();
            updateRecordButton();
        }
    }

    // ObsClient.Listener

    @Override
    public void onState(String state, boolean connected, boolean retryable) {
        if (connected) {
            retryDelayMs = 2000;
            cancelRetry();
            pcConnected = true;
            wantConnected = true;
            setAssistState(state, Theme.ONAIR, true);
            updateAssistant();
            refreshAssistant();
            poll.removeCallbacks(pollTask);
            poll.postDelayed(pollTask, 2500);
        } else {
            poll.removeCallbacks(pollTask);
            pcConnected = false;
            updateAssistant();
            setAssistState(state, retryable ? Theme.ACCENT : Theme.DIM2, false);
            if (retryable && wantConnected) {
                scheduleRetry();
            }
        }
    }

    @Override
    public void onResponse(String requestType, JSONObject data) {
    }

    @Override
    public void onEvent(String eventType, JSONObject data) {
        if (pcConnected) {
            poll.removeCallbacks(pollTask);
            poll.postDelayed(this::refreshAssistant, 150);
            poll.postDelayed(pollTask, 2500);
        }
    }

    // ------------------------------------------------------------- Emit logic

    private void loadPrefs() {
        urlField.setText(prefs.getString("url", ""));
        bitrateField.setText(String.valueOf(prefs.getInt("bitrate", 6000)));
        fpsField.setText(String.valueOf(prefs.getInt("fps", 60)));
        systemAudio.setChecked(prefs.getBoolean("systemAudio", false));
        dualCamera.setChecked(prefs.getBoolean("dualCamera", false));
        autoVertical.setChecked(prefs.getBoolean("autoVertical", true));
        lastPortrait = isPortrait();
        if (prefs.getBoolean("modeScreen", false)) modeScreen.setChecked(true);
        chatField.setText(prefs.getString("chatSource", ""));
        hostField.setText(prefs.getString("pcHost", ""));
        portField.setText(prefs.getString("pcPort", "4455"));
        passField.setText(prefs.getString("pcPass", ""));
        updateVisibility();
    }

    private void savePrefs() {
        prefs.edit()
                .putString("url", urlField.getText().toString().trim())
                .putInt("bitrate", parseInt(bitrateField.getText().toString(), 6000))
                .putInt("fps", parseInt(fpsField.getText().toString(), 60))
                .putBoolean("systemAudio", systemAudio.isChecked())
                .putBoolean("dualCamera", dualCamera.isChecked())
                .putBoolean("autoVertical", autoVertical != null && autoVertical.isChecked())
                .putBoolean("modeScreen", modeScreen.isChecked())
                .apply();
    }

    private int parseInt(String text, int fallback) {
        try {
            return Integer.parseInt(text.trim());
        } catch (Exception e) {
            return fallback;
        }
    }

    private void updateVisibility() {
        boolean screen = modeScreen.isChecked();
        boolean previewVisible = !screen;
        preview.setVisibility(previewVisible ? View.VISIBLE : View.GONE);
        flipButton.setVisibility(previewVisible ? View.VISIBLE : View.GONE);
        systemAudio.setVisibility(screen ? View.VISIBLE : View.GONE);
        dualCamera.setVisibility(screen ? View.GONE : View.VISIBLE);
        updateOrientationLayout();
    }

    private void updateOrientationLayout() {
        if (emitTop == null || previewBox == null || emitActions == null || preview == null
                || startButton == null || modeCamera == null) {
            return;
        }
        boolean portrait = isPortrait();
        boolean vertical = modeCamera.isChecked() && autoVertical != null
                && autoVertical.isChecked() && portrait;
        int screenW = getResources().getDisplayMetrics().widthPixels;
        int boxWpx;
        int boxHpx;
        if (portrait) {
            emitTop.setOrientation(LinearLayout.VERTICAL);
            boxWpx = Math.max(dp(120), screenW - dp(24));
            boxHpx = vertical ? dp(330) : Math.round(boxWpx * 9f / 16f);
            previewBox.setLayoutParams(new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT, boxHpx));
            emitActions.setLayoutParams(new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT,
                    LinearLayout.LayoutParams.WRAP_CONTENT));
            emitActions.setGravity(Gravity.TOP);
            LinearLayout.LayoutParams sLp = (LinearLayout.LayoutParams) startButton.getLayoutParams();
            if (sLp != null) {
                sLp.topMargin = dp(10);
                startButton.setLayoutParams(sLp);
            }
        } else {
            emitTop.setOrientation(LinearLayout.HORIZONTAL);
            int available = Math.max(dp(240), screenW - dp(24));
            boxWpx = Math.min(dp(291), Math.round(available * 0.40f));
            boxHpx = Math.round(boxWpx * 9f / 16f);
            LinearLayout.LayoutParams pLp = new LinearLayout.LayoutParams(boxWpx, boxHpx);
            pLp.rightMargin = dp(10);
            previewBox.setLayoutParams(pLp);
            emitActions.setLayoutParams(new LinearLayout.LayoutParams(
                    0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
            emitActions.setGravity(Gravity.CENTER_VERTICAL);
            LinearLayout.LayoutParams sLp = (LinearLayout.LayoutParams) startButton.getLayoutParams();
            if (sLp != null) {
                sLp.topMargin = 0;
                startButton.setLayoutParams(sLp);
            }
        }
        float aspect = vertical ? 9f / 16f : 16f / 9f;
        int previewW;
        int previewH;
        if (boxWpx / (float) boxHpx > aspect) {
            previewH = boxHpx;
            previewW = Math.round(boxHpx * aspect);
        } else {
            previewW = boxWpx;
            previewH = Math.round(boxWpx / aspect);
        }
        preview.setLayoutParams(new FrameLayout.LayoutParams(
                previewW, previewH, Gravity.CENTER));
        previewBox.requestLayout();
        emitTop.requestLayout();
    }

    private boolean streaming() {
        return Engine.get().isStreaming();
    }

    @Override
    public void status(String message, boolean live) {
        runOnUiThread(() -> {
            statusText.setText(message);
            statusText.setTextColor(live ? Theme.ONAIR : Theme.DIM);
            if (message.startsWith("No s'ha pogut obrir la segona càmera")) toast(message);
            if (Engine.get().isPrepared() && modeCamera.isChecked() && preview.isAvailable()) {
                Engine.get().attachPreview(preview);
            }
            if (live) {
                Theme.styleButton(startButton, Theme.DANGER, Theme.DANGER_PRESS, 0, Color.WHITE);
                startButton.setText("Atura la retransmissió");
            } else {
                Theme.styleButton(startButton, Theme.ACCENT, Theme.ACCENT_PRESS, 0, Theme.ON_ACCENT);
                startButton.setText("Inicia la retransmissió");
                updateVisibility();
            }
        });
    }

    private void onStartStop() {
        if (streaming()) {
            savePrefs();
            Intent stop = new Intent(this, StreamService.class).setAction(StreamService.ACTION_STOP);
            startService(stop);
            return;
        }
        String url = urlField.getText().toString().trim();
        if (!(url.startsWith("rtmp://") || url.startsWith("rtmps://"))) {
            toast("Escriu una adreça rtmp:// o rtmps://");
            urlField.requestFocus();
            return;
        }
        int bitrate = parseInt(bitrateField.getText().toString(), 6000);
        int fps = parseInt(fpsField.getText().toString(), 60);
        if (bitrate < 300 || bitrate > 20000) {
            toast("Els kb/s han d'estar entre 300 i 20000.");
            return;
        }
        if (fps < 10 || fps > 60) {
            toast("Els fotogrames per segon han d'estar entre 10 i 60.");
            return;
        }
        int actualFps = modeCamera.isChecked() ? supportedFps(fps) : fps;
        if (actualFps < fps) {
            toast("Aquest mòbil arriba a " + actualFps + " fps; el directe va a " + actualFps + " fps.");
        }
        savePrefs();
        if (settingsPanel.getVisibility() == View.VISIBLE) {
            settingsPanel.setVisibility(View.GONE);
            settingsButton.setText("Ajustos");
        }
        pendingCamera = modeCamera.isChecked();
        if (!hasPermissions()) {
            requestPermissions(neededPermissions(), REQ_PERMISSIONS);
            return;
        }
        proceed();
    }

    private String[] neededPermissions() {
        List<String> list = new ArrayList<>();
        if (modeCamera.isChecked()) list.add(Manifest.permission.CAMERA);
        list.add(Manifest.permission.RECORD_AUDIO);
        if (Build.VERSION.SDK_INT >= 33) list.add(Manifest.permission.POST_NOTIFICATIONS);
        return list.toArray(new String[0]);
    }

    private boolean hasPermissions() {
        for (String p : neededPermissions()) {
            if (checkSelfPermission(p) != PackageManager.PERMISSION_GRANTED) return false;
        }
        return true;
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode != REQ_PERMISSIONS) return;
        boolean ok = grantResults.length > 0;
        for (int result : grantResults) {
            if (result != PackageManager.PERMISSION_GRANTED) ok = false;
        }
        if (!ok) {
            toast("Calen els permisos de càmera, micròfon i notificacions per retransmetre.");
            return;
        }
        proceed();
    }

    private void proceed() {
        if (modeScreen.isChecked()) {
            MediaProjectionManager mpm = getSystemService(MediaProjectionManager.class);
            if (mpm == null) {
                toast("Aquest Android no permet capturar la pantalla.");
                return;
            }
            startActivityForResult(mpm.createScreenCaptureIntent(), REQ_PROJECTION);
        } else {
            startCameraService();
        }
    }

    private int bandwidth() {
        int kbps = parseInt(bitrateField.getText().toString(), 6000);
        return kbps * 1000;
    }

    private int frameRate() {
        return parseInt(fpsField.getText().toString(), 60);
    }

    /** Màxim de fotogrames que la càmera del darrere pot donar de debò. */
    private int supportedFps(int requested) {
        try {
            CameraManager cm = getSystemService(CameraManager.class);
            if (cm == null) return requested;
            String cameraId = null;
            for (String id : cm.getCameraIdList()) {
                Integer facing = cm.getCameraCharacteristics(id)
                        .get(CameraCharacteristics.LENS_FACING);
                if (facing != null && facing == CameraCharacteristics.LENS_FACING_BACK) {
                    cameraId = id;
                    break;
                }
                if (cameraId == null) cameraId = id;
            }
            if (cameraId == null) return requested;
            Range<Integer>[] ranges = cm.getCameraCharacteristics(cameraId)
                    .get(CameraCharacteristics.CONTROL_AE_AVAILABLE_TARGET_FPS_RANGES);
            int max = 0;
            if (ranges != null) {
                for (Range<Integer> r : ranges) {
                    if (r.getUpper() != null && r.getUpper() > max) max = r.getUpper();
                }
            }
            if (max > 0) return Math.min(requested, max);
        } catch (Exception ignored) {
        }
        return requested;
    }

    private boolean isPortrait() {
        return getResources().getConfiguration().orientation == Configuration.ORIENTATION_PORTRAIT;
    }

    private boolean verticalNow() {
        return autoVertical != null && autoVertical.isChecked() && isPortrait();
    }

    private void applyProfile(int kbps, int fps) {
        bitrateField.setText(String.valueOf(kbps));
        fpsField.setText(String.valueOf(fps));
        savePrefs();
        int actualFps = modeCamera.isChecked() ? supportedFps(fps) : fps;
        if (modeCamera.isChecked() && Engine.get().isPrepared() && Engine.get().isActive()) {
            status("Aplicant el perfil al directe…", true);
            restartCamera(kbps, actualFps);
        }
        toast(actualFps < fps
                ? "Perfil aplicat: " + kbps + " kb/s · " + actualFps
                    + " fps (màxim del mòbil)"
                : "Perfil aplicat: " + kbps + " kb/s · " + fps + " fps");
    }

    private void restartCamera(int kbps, int fps) {
        boolean vertical = isPortrait() && autoVertical.isChecked();
        int width = vertical ? 720 : 1280;
        int height = vertical ? 1280 : 720;
        Engine.get().restartCamera(this, width, height, kbps * 1000, fps,
                dualCamera.isChecked(), preview);
    }

    private Intent baseServiceIntent(String action) {
        boolean vertical = modeCamera.isChecked() && verticalNow();
        int width = vertical ? 720 : 1280;
        int height = vertical ? 1280 : 720;
        int fps = modeCamera.isChecked() ? supportedFps(frameRate()) : frameRate();
        lastPortrait = isPortrait();
        return new Intent(this, StreamService.class)
                .setAction(action)
                .putExtra(StreamService.EXTRA_URL, urlField.getText().toString().trim())
                .putExtra(StreamService.EXTRA_WIDTH, width)
                .putExtra(StreamService.EXTRA_HEIGHT, height)
                .putExtra(StreamService.EXTRA_BITRATE, bandwidth())
                .putExtra(StreamService.EXTRA_FPS, fps)
                .putExtra(StreamService.EXTRA_DUAL_CAMERA,
                        modeCamera.isChecked() && dualCamera.isChecked());
    }

    @Override
    public void onConfigurationChanged(Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        boolean portrait = newConfig.orientation == Configuration.ORIENTATION_PORTRAIT;
        boolean changed = portrait != lastPortrait;
        lastPortrait = portrait;
        if (!changed || modeCamera == null || !modeCamera.isChecked()
                || autoVertical == null || !autoVertical.isChecked()) {
            return;
        }
        Engine engine = Engine.get();
        if (!engine.isPrepared()) return;
        savePrefs();
        boolean live = engine.isActive();
        updateOrientationLayout();
        status(portrait ? "Canviant el directe a vertical (720×1280)…" : "Canviant el directe a apaïsat (1280×720)…", live);
        restartCamera(bandwidth() / 1000, supportedFps(frameRate()));
    }

    private void startCameraService() {
        startStreamService(baseServiceIntent(StreamService.ACTION_START_CAMERA));
        status("Preparant la càmera…", true);
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != REQ_PROJECTION) return;
        if (resultCode != RESULT_OK || data == null) {
            status("Captura de pantalla denegada.", false);
            return;
        }
        Intent i = baseServiceIntent(StreamService.ACTION_START_SCREEN)
                .putExtra(StreamService.EXTRA_RESULT_CODE, resultCode)
                .putExtra(StreamService.EXTRA_DATA, data)
                .putExtra(StreamService.EXTRA_SYSTEM_AUDIO, systemAudio.isChecked());
        startStreamService(i);
        status("Preparant la captura de pantalla…", true);
    }

    private void startStreamService(Intent i) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            startForegroundService(i);
        } else {
            startService(i);
        }
    }

    private void toast(String text) {
        Toast.makeText(this, text, Toast.LENGTH_LONG).show();
    }

    @Override
    protected void onResume() {
        super.onResume();
        Engine.get().setListener(this);
        if (Engine.get().isPrepared() && modeCamera.isChecked()) {
            Engine.get().attachPreview(preview);
        }
        status(streaming() ? (Engine.get().isStreaming() ? "En directe" : "A punt.") : "A punt.", streaming());
    }

    @Override
    protected void onPause() {
        Engine.get().detachPreview();
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        Engine.get().setListener(null);
        wantConnected = false;
        cancelRetry();
        retryHandler.removeCallbacksAndMessages(null);
        obs.disconnect();
        poll.removeCallbacks(pollTask);
        super.onDestroy();
    }
}
