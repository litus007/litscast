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
import android.hardware.camera2.CameraCharacteristics;
import android.hardware.camera2.CameraManager;
import android.media.projection.MediaProjectionManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.text.method.HideReturnsTransformationMethod;
import android.text.method.PasswordTransformationMethod;
import android.util.Range;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.TextureView;
import android.view.View;
import android.view.Window;
import android.webkit.WebSettings;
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

/**
 * Two jobs, one screen each:
 *  - "Directe IRL": emit from this phone (camera or screen) straight to an
 *    RTMP destination. Preview first, state always visible, one big button.
 *  - "Control del PC": remote control of the desktop app over obs-websocket.
 */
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
    private Button settingsButton;
    private Button chatButton;
    private FrameLayout previewBox;
    private LinearLayout emitTop;
    private LinearLayout emitActions;
    private LinearLayout settingsPanel;
    private LinearLayout chatPanel;
    private EditText chatField;
    private WebView chatView;
    private TextView chatEmpty;
    private String chatLoaded = "";
    // Live state, always on screen (not a tiny overlay note)
    private TextView liveBadge;
    private TextView sourceBadge;
    private LinearLayout previewPlaceholder;
    private TextView placeholderTitle;
    private TextView placeholderSub;
    private View stateDot;
    private TextView stateTitle;
    private TextView stateSub;
    private TextView metricTime;
    private TextView metricBitrate;
    private TextView metricTarget;
    private TextView summaryText;
    private LinearLayout setupCard;
    private Button urlToggle;
    private TextView urlWarn;
    private final List<Button> profileButtons = new ArrayList<>();
    private final List<int[]> profileValues = new ArrayList<>();
    private boolean starting;
    private final Handler tick = new Handler(Looper.getMainLooper());
    private final Runnable tickTask = new Runnable() {
        @Override
        public void run() {
            refreshMetrics();
            tick.postDelayed(this, 1000);
        }
    };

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
    private TextView assistSub;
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
    private final Handler retryHandler = new Handler(Looper.getMainLooper());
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
    private final Handler poll = new Handler(Looper.getMainLooper());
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
        prefs = getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        Engine.get().setListener(this);
        obs.setListener(this);
        setContentView(buildUi());
        loadPrefs();
        updateOrientationLayout();
        status(Engine.get().lastStatusMessage(), Engine.get().lastStatusLive());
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

    /** Small pill with a coloured meaning (EN DIRECTE, font, estat…). */
    private TextView badge(String text, int fill, int textColor) {
        TextView t = title(text, 11f, textColor, true);
        t.setLetterSpacing(0.06f);
        t.setBackground(Theme.bordered(this, fill, 0, 999));
        t.setPadding(dp(10), dp(5), dp(10), dp(5));
        return t;
    }

    private View buildUi() {
        LinearLayout root = column();
        root.setBackgroundColor(Theme.PANEL);
        root.setFitsSystemWindows(true);

        // Header: who this is, nothing else competing with the preview.
        LinearLayout header = row();
        header.setBackgroundColor(Theme.HEADER);
        header.setPadding(dp(16), dp(10), dp(16), dp(10));
        ImageView logo = new ImageView(this);
        logo.setImageResource(R.drawable.litscast_logo);
        logo.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        int size = dp(34);
        header.addView(logo, new LinearLayout.LayoutParams(size, size));
        LinearLayout titles = column();
        titles.setPadding(dp(10), 0, 0, 0);
        titles.addView(title("Litscast", 19f, Theme.INK, true));
        titles.addView(title("Emissió des del mòbil i control del PC", 11.5f, Theme.DIM2, false));
        header.addView(titles);
        root.addView(header, Theme.matchWrap());

        // Segmented tabs: one choice, two big targets.
        LinearLayout tabs = row();
        tabs.setBackground(Theme.bordered(this, Theme.CHROME, Theme.LINE, 14));
        LinearLayout.LayoutParams tabsLp = Theme.matchWrap();
        tabsLp.setMargins(dp(12), dp(10), dp(12), dp(4));
        tabs.setPadding(dp(4), dp(4), dp(4), dp(4));
        tabEmit = tab("Directe IRL");
        tabAssist = tab("Control del PC");
        tabEmit.setContentDescription("Directe IRL: emetre des del mòbil");
        tabAssist.setContentDescription("Control del PC: controlar el directe de l'ordinador");
        LinearLayout.LayoutParams tabLp = new LinearLayout.LayoutParams(0, dp(48), 1f);
        tabs.addView(tabEmit, tabLp);
        LinearLayout.LayoutParams tabLp2 = new LinearLayout.LayoutParams(0, dp(48), 1f);
        tabLp2.setMargins(dp(4), 0, 0, 0);
        tabs.addView(tabAssist, tabLp2);
        root.addView(tabs, tabsLp);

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

        tabEmit.setOnClickListener(v -> showTab(true));
        tabAssist.setOnClickListener(v -> showTab(false));
        showTab(true);
        return root;
    }

    private TextView tab(String text) {
        TextView t = new TextView(this);
        t.setText(text);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f);
        t.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
        t.setGravity(Gravity.CENTER);
        t.setFocusable(true);
        return t;
    }

    private void showTab(boolean emit) {
        emitScroll.setVisibility(emit ? View.VISIBLE : View.GONE);
        assistScroll.setVisibility(emit ? View.GONE : View.VISIBLE);
        tabEmit.setBackground(emit
                ? Theme.bordered(this, Theme.ACCENT, 0, 10)
                : Theme.states(Theme.bordered(this, 0x00000000, 0, 10),
                        Theme.bordered(this, Theme.CONTROL, 0, 10)));
        tabEmit.setTextColor(emit ? Theme.ON_ACCENT : Theme.DIM);
        tabEmit.setSelected(emit);
        tabAssist.setBackground(!emit
                ? Theme.bordered(this, Theme.ACCENT, 0, 10)
                : Theme.states(Theme.bordered(this, 0x00000000, 0, 10),
                        Theme.bordered(this, Theme.CONTROL, 0, 10)));
        tabAssist.setTextColor(!emit ? Theme.ON_ACCENT : Theme.DIM);
        tabAssist.setSelected(!emit);
    }

    // ---------------------------------------------------------------- Emit tab

    private View buildEmitTab() {
        LinearLayout root = column();
        root.setPadding(dp(12), dp(8), dp(12), dp(24));

        // Preview card. The picture is the product; badges sit on it.
        previewBox = new FrameLayout(this);
        previewBox.setBackground(Theme.bordered(this, Theme.STAGE, Theme.LINE, Theme.RADIUS_CARD));
        previewBox.setClipToOutline(true);
        preview = new TextureView(this);
        preview.setContentDescription("Previsualització de la càmera");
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

        // Empty state instead of a mute black rectangle.
        previewPlaceholder = column();
        previewPlaceholder.setGravity(Gravity.CENTER);
        previewPlaceholder.setPadding(dp(24), dp(16), dp(24), dp(16));
        placeholderTitle = title("La càmera es mostrarà aquí", 15f, Theme.INK, true);
        placeholderTitle.setGravity(Gravity.CENTER);
        previewPlaceholder.addView(placeholderTitle);
        placeholderSub = title("En iniciar el directe veuràs exactament el que emets.",
                12.5f, Theme.DIM2, false);
        placeholderSub.setGravity(Gravity.CENTER);
        placeholderSub.setLineSpacing(0, 1.2f);
        placeholderSub.setPadding(0, dp(6), 0, 0);
        previewPlaceholder.addView(placeholderSub);
        previewBox.addView(previewPlaceholder, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));

        liveBadge = badge("● EN DIRECTE", Theme.DANGER, Color.WHITE);
        liveBadge.setVisibility(View.GONE);
        FrameLayout.LayoutParams liveLp = new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.WRAP_CONTENT, FrameLayout.LayoutParams.WRAP_CONTENT,
                Gravity.TOP | Gravity.START);
        liveLp.setMargins(dp(10), dp(10), 0, 0);
        previewBox.addView(liveBadge, liveLp);

        sourceBadge = badge("Càmera", 0xB30B0D10, Theme.INK);
        FrameLayout.LayoutParams sourceLp = new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.WRAP_CONTENT, FrameLayout.LayoutParams.WRAP_CONTENT,
                Gravity.TOP | Gravity.END);
        sourceLp.setMargins(0, dp(10), dp(10), 0);
        previewBox.addView(sourceBadge, sourceLp);

        // Kept for the raw engine message; the readable state is the card below.
        statusText = title("", 11f, Theme.DIM, false);
        statusText.setVisibility(View.GONE);
        previewBox.addView(statusText);

        emitTop = column();
        emitTop.addView(previewBox);
        emitActions = column();

        // State card: what is happening, in plain words, with real numbers.
        LinearLayout stateCard = column();
        stateCard.setBackground(Theme.card(this));
        stateCard.setPadding(dp(14), dp(12), dp(14), dp(12));
        LinearLayout stateRow = row();
        stateDot = new View(this);
        stateDot.setBackground(Theme.shape(Theme.DIM2, 0, dp(6)));
        stateDot.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        LinearLayout.LayoutParams dotLp = new LinearLayout.LayoutParams(dp(12), dp(12));
        dotLp.setMargins(0, 0, dp(10), 0);
        stateRow.addView(stateDot, dotLp);
        LinearLayout stateTexts = column();
        stateTitle = title("A punt per emetre", 16f, Theme.INK, true);
        stateTexts.addView(stateTitle);
        stateSub = title("Configura el destí i prem el botó gran.", 12.5f, Theme.DIM, false);
        stateSub.setLineSpacing(0, 1.2f);
        stateTexts.addView(stateSub);
        stateRow.addView(stateTexts, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        stateCard.addView(stateRow);

        LinearLayout metrics = row();
        metrics.setPadding(0, dp(12), 0, 0);
        metricTime = metric(metrics, "Temps");
        metricBitrate = metric(metrics, "Sortida real");
        metricTarget = metric(metrics, "Objectiu");
        stateCard.addView(metrics);
        LinearLayout.LayoutParams stateLp = Theme.matchWrap();
        stateLp.topMargin = dp(10);
        emitActions.addView(stateCard, stateLp);

        // First run: the one missing piece, with the button that fixes it.
        setupCard = column();
        setupCard.setBackground(Theme.bordered(this, Theme.SELECTED, Theme.ACCENT, Theme.RADIUS_CARD));
        setupCard.setPadding(dp(14), dp(12), dp(14), dp(14));
        setupCard.addView(title("Falta el destí del directe", 15f, Theme.INK, true));
        TextView setupSub = title("Enganxa l'adreça RTMP del teu canal (Twitch, YouTube o el teu servidor). "
                + "La trobaràs a l'apartat de directe de la plataforma, junt amb la clau.",
                12.5f, Theme.DIM, false);
        setupSub.setLineSpacing(0, 1.2f);
        setupSub.setPadding(0, dp(4), 0, dp(10));
        setupCard.addView(setupSub);
        Button setupButton = Theme.primary(this, "Configura el destí");
        setupButton.setOnClickListener(v -> openSettings(true));
        setupCard.addView(setupButton, Theme.matchWrap());
        LinearLayout.LayoutParams setupLp = Theme.matchWrap();
        setupLp.topMargin = dp(10);
        emitActions.addView(setupCard, setupLp);

        startButton = Theme.primary(this, "●  Inicia el directe");
        startButton.setMinHeight(dp(64));
        startButton.setMinimumHeight(dp(64));
        startButton.setTextSize(TypedValue.COMPLEX_UNIT_SP, 17f);
        startButton.setContentDescription("Inicia la retransmissió");
        startButton.setOnClickListener(v -> onStartStop());
        LinearLayout.LayoutParams startLp = Theme.matchWrap();
        startLp.topMargin = dp(12);
        emitActions.addView(startButton, startLp);

        summaryText = title("", 12f, Theme.DIM2, false);
        summaryText.setGravity(Gravity.CENTER);
        summaryText.setPadding(dp(4), dp(8), dp(4), 0);
        emitActions.addView(summaryText, Theme.matchWrap());

        LinearLayout tools = row();
        tools.setPadding(0, dp(10), 0, 0);
        flipButton = Theme.secondary(this, "Gira càmera");
        flipButton.setContentDescription("Gira la càmera entre selfie i del darrere");
        flipButton.setOnClickListener(v -> flipCamera());
        tools.addView(flipButton, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        chatButton = Theme.secondary(this, "Xat");
        chatButton.setOnClickListener(v -> toggleChat());
        LinearLayout.LayoutParams tool2 = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        tool2.setMargins(dp(8), 0, 0, 0);
        tools.addView(chatButton, tool2);
        settingsButton = Theme.secondary(this, "Ajustos");
        settingsButton.setOnClickListener(v -> toggleSettings());
        LinearLayout.LayoutParams tool3 = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        tool3.setMargins(dp(8), 0, 0, 0);
        tools.addView(settingsButton, tool3);
        emitActions.addView(tools);
        emitTop.addView(emitActions);
        root.addView(emitTop);

        root.addView(buildChatPanel());
        root.addView(buildSettingsPanel());

        modeCamera.setChecked(true);
        return root;
    }

    private TextView metric(LinearLayout parent, String label) {
        LinearLayout box = column();
        TextView value = title("—", 16f, Theme.INK, true);
        value.setTypeface(Typeface.create("monospace", Typeface.BOLD));
        box.addView(value);
        TextView name = title(label.toUpperCase(), 10f, Theme.DIM2, true);
        name.setLetterSpacing(0.07f);
        box.addView(name);
        parent.addView(box, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        return value;
    }

    private View buildChatPanel() {
        chatPanel = column();
        chatPanel.setVisibility(View.GONE);
        chatPanel.setBackground(Theme.card(this));
        chatPanel.setPadding(dp(14), dp(6), dp(14), dp(14));
        LinearLayout.LayoutParams panelLp = Theme.matchWrap();
        panelLp.topMargin = dp(12);
        chatPanel.setLayoutParams(panelLp);
        chatPanel.addView(Theme.section(this, "Xat del directe"));
        TextView chatLabel = Theme.label(this, "Canal de Twitch o adreça https del xat");
        chatPanel.addView(chatLabel);
        LinearLayout chatRow = row();
        chatField = Theme.field(this, "el_teu_canal");
        chatField.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        chatLabel.setLabelFor(chatFieldId());
        chatRow.addView(chatField, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        Button chatGo = Theme.secondary(this, "Carrega");
        chatGo.setOnClickListener(v -> loadChat());
        LinearLayout.LayoutParams chatGoLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        chatGoLp.setMargins(dp(8), 0, 0, 0);
        chatRow.addView(chatGo, chatGoLp);
        chatPanel.addView(chatRow);
        chatEmpty = Theme.helper(this,
                "Aquí veuràs el xat mentre emets. Escriu el teu canal i prem «Carrega».");
        chatPanel.addView(chatEmpty);
        chatView = new WebView(this);
        chatView.setBackgroundColor(Theme.STAGE);
        chatView.getSettings().setJavaScriptEnabled(true);
        chatView.getSettings().setDomStorageEnabled(true);
        // A chat page never needs local files or cleartext content.
        chatView.getSettings().setAllowFileAccess(false);
        chatView.getSettings().setAllowContentAccess(false);
        chatView.getSettings().setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        chatView.setWebViewClient(new WebViewClient());
        chatView.setOnTouchListener((v, event) -> {
            v.getParent().requestDisallowInterceptTouchEvent(true);
            return false;
        });
        LinearLayout.LayoutParams chatLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, dp(300));
        chatLp.topMargin = dp(10);
        chatPanel.addView(chatView, chatLp);
        return chatPanel;
    }

    private int chatFieldId() {
        if (chatField.getId() == View.NO_ID) chatField.setId(View.generateViewId());
        return chatField.getId();
    }

    private View buildSettingsPanel() {
        settingsPanel = column();
        settingsPanel.setVisibility(View.GONE);
        settingsPanel.setBackground(Theme.card(this));
        settingsPanel.setPadding(dp(14), dp(2), dp(14), dp(16));
        LinearLayout.LayoutParams panelLp = Theme.matchWrap();
        panelLp.topMargin = dp(12);
        settingsPanel.setLayoutParams(panelLp);

        settingsPanel.addView(Theme.section(this, "1 · Què vols emetre"));
        RadioGroup modes = new RadioGroup(this);
        modeScreen = radio("Pantalla del mòbil");
        modeCamera = radio("Càmera (selfie o del darrere)");
        modes.addView(modeScreen);
        modes.addView(modeCamera);
        modes.setOnCheckedChangeListener((group, checkedId) -> {
            updateVisibility();
            refreshSummary();
        });
        settingsPanel.addView(modes);

        dualCamera = check("Càmera dual: darrere gran i selfie petita a dalt a la dreta");
        settingsPanel.addView(dualCamera, Theme.matchWrap());
        settingsPanel.addView(Theme.helper(this,
                "Depèn del mòbil: si no pot obrir les dues càmeres, el directe continua amb la principal."));

        autoVertical = check("Vertical automàtic en tombar el mòbil (9:16)");
        autoVertical.setOnCheckedChangeListener((b, c) -> {
            updateOrientationLayout();
            refreshSummary();
        });
        settingsPanel.addView(autoVertical, Theme.matchWrap());

        systemAudio = check("So del sistema en lloc del micròfon (només pantalla)");
        settingsPanel.addView(systemAudio, Theme.matchWrap());

        settingsPanel.addView(Theme.section(this, "2 · Destí"));
        TextView urlLabel = Theme.label(this, "Adreça del servidor, amb la clau (RTMP o RTMPS)");
        settingsPanel.addView(urlLabel);
        LinearLayout urlRow = row();
        urlField = Theme.field(this, "rtmps://…/clau");
        urlField.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        // The address carries the stream key: masked until asked otherwise.
        urlField.setTransformationMethod(PasswordTransformationMethod.getInstance());
        if (urlField.getId() == View.NO_ID) urlField.setId(View.generateViewId());
        urlLabel.setLabelFor(urlField.getId());
        urlRow.addView(urlField, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        urlToggle = Theme.secondary(this, "Mostra");
        urlToggle.setContentDescription("Mostra o amaga l'adreça amb la clau");
        urlToggle.setOnClickListener(v -> toggleMask(urlField, urlToggle));
        LinearLayout.LayoutParams toggleLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        toggleLp.setMargins(dp(8), 0, 0, 0);
        urlRow.addView(urlToggle, toggleLp);
        settingsPanel.addView(urlRow);
        urlWarn = Theme.helper(this, "");
        urlWarn.setTextColor(Theme.ACCENT);
        urlWarn.setVisibility(View.GONE);
        settingsPanel.addView(urlWarn);
        settingsPanel.addView(Theme.helper(this,
                "La clau va dins l'adreça: no la comparteixis amb ningú. Es desa xifrada al mòbil."));

        settingsPanel.addView(Theme.section(this, "3 · Qualitat"));
        LinearLayout profileRow1 = row();
        addProfile(profileRow1, "Senzill", "4500 kb/s · 60 fps", 4500, 60, false);
        addProfile(profileRow1, "Alta 60", "8000 kb/s · 60 fps", 8000, 60, true);
        settingsPanel.addView(profileRow1, Theme.matchWrap());
        LinearLayout profileRow2 = row();
        LinearLayout.LayoutParams row2Lp = Theme.matchWrap();
        row2Lp.topMargin = dp(8);
        addProfile(profileRow2, "Vertical", "6000 kb/s · 60 fps · 9:16", 6000, 60, false);
        addProfile(profileRow2, "Estalvi", "1800 kb/s · 24 fps", 1800, 24, true);
        settingsPanel.addView(profileRow2, row2Lp);
        settingsPanel.addView(Theme.helper(this,
                "Si la connexió és feble, «Estalvi» manté el directe amb menys dades. "
                        + "En càmera, el perfil es pot canviar amb el directe en marxa."));

        LinearLayout quality = row();
        LinearLayout bitrateBox = column();
        bitrateBox.setLayoutParams(new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        TextView bitrateLabel = Theme.label(this, "Bits per segon (kb/s)");
        bitrateBox.addView(bitrateLabel);
        bitrateField = Theme.field(this, "6000");
        bitrateField.setInputType(InputType.TYPE_CLASS_NUMBER);
        if (bitrateField.getId() == View.NO_ID) bitrateField.setId(View.generateViewId());
        bitrateLabel.setLabelFor(bitrateField.getId());
        bitrateBox.addView(bitrateField);
        quality.addView(bitrateBox);

        LinearLayout fpsBox = column();
        fpsBox.setPadding(dp(8), 0, 0, 0);
        fpsBox.setLayoutParams(new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        TextView fpsLabel = Theme.label(this, "Fotogrames per segon");
        fpsBox.addView(fpsLabel);
        fpsField = Theme.field(this, "60");
        fpsField.setInputType(InputType.TYPE_CLASS_NUMBER);
        if (fpsField.getId() == View.NO_ID) fpsField.setId(View.generateViewId());
        fpsLabel.setLabelFor(fpsField.getId());
        fpsBox.addView(fpsField);
        quality.addView(fpsBox);
        settingsPanel.addView(quality, Theme.matchWrap());
        settingsPanel.addView(Theme.helper(this,
                "El mòbil limita els fps al màxim real de la càmera activa i t'ho diu si baixa."));

        TextWatcher summaryWatcher = new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {
            }

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {
            }

            @Override
            public void afterTextChanged(Editable s) {
                refreshSummary();
            }
        };
        urlField.addTextChangedListener(summaryWatcher);
        bitrateField.addTextChangedListener(summaryWatcher);
        fpsField.addTextChangedListener(summaryWatcher);
        return settingsPanel;
    }

    private void addProfile(LinearLayout parent, String name, String detail,
                            int kbps, int fps, boolean margin) {
        Button b = Theme.secondary(this, name + "\n" + detail);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        b.setMinHeight(dp(56));
        b.setMinimumHeight(dp(56));
        b.setContentDescription("Perfil " + name + ", " + detail);
        b.setOnClickListener(v -> {
            if (name.equals("Vertical")) autoVertical.setChecked(true);
            applyProfile(kbps, fps);
        });
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        if (margin) lp.setMargins(dp(8), 0, 0, 0);
        parent.addView(b, lp);
        profileButtons.add(b);
        profileValues.add(new int[]{kbps, fps});
    }

    private void toggleMask(EditText field, Button toggle) {
        boolean masked = field.getTransformationMethod() instanceof PasswordTransformationMethod;
        field.setTransformationMethod(masked
                ? HideReturnsTransformationMethod.getInstance()
                : PasswordTransformationMethod.getInstance());
        toggle.setText(masked ? "Amaga" : "Mostra");
        field.setSelection(field.getText().length());
    }

    private void openSettings(boolean focusUrl) {
        settingsPanel.setVisibility(View.VISIBLE);
        settingsButton.setText("Tanca ajustos");
        Theme.markSelected(settingsButton, true);
        if (focusUrl) urlField.requestFocus();
    }

    private void toggleSettings() {
        boolean show = settingsPanel.getVisibility() != View.VISIBLE;
        if (show) {
            openSettings(false);
        } else {
            settingsPanel.setVisibility(View.GONE);
            settingsButton.setText("Ajustos");
            Theme.markSelected(settingsButton, false);
            savePrefs();
            refreshSummary();
        }
    }

    private void toggleChat() {
        boolean show = chatPanel.getVisibility() != View.VISIBLE;
        chatPanel.setVisibility(show ? View.VISIBLE : View.GONE);
        chatButton.setText(show ? "Tanca xat" : "Xat");
        Theme.markSelected(chatButton, show);
        if (show && !chatField.getText().toString().trim().isEmpty()) loadChat();
    }

    private void loadChat() {
        String value = chatField.getText().toString().trim();
        if (value.isEmpty()) {
            toast("Escriu un canal de Twitch o una adreça https de xat");
            chatField.requestFocus();
            return;
        }
        String url;
        if (value.startsWith("https://")) {
            url = value;
        } else if (value.startsWith("http://")) {
            toast("El xat ha de ser https, no http.");
            return;
        } else {
            String channel = value.replace("@", "").replace("#", "");
            if (!channel.matches("[A-Za-z0-9_]+")) {
                toast("Aquest canal no sembla vàlid: lletres, números i guió baix.");
                return;
            }
            url = "https://www.twitch.tv/popout/" + channel + "/chat?popout=";
        }
        prefs.edit().putString("chatSource", value).apply();
        chatEmpty.setVisibility(View.GONE);
        if (url.equals(chatLoaded)) return;
        chatLoaded = url;
        chatView.loadUrl(url);
    }

    private RadioButton radio(String text) {
        RadioButton r = new RadioButton(this);
        r.setText(text);
        r.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f);
        r.setTextColor(Theme.INK);
        r.setMinHeight(dp(48));
        r.setButtonTintList(new ColorStateList(
                new int[][]{
                        new int[]{android.R.attr.state_checked},
                        new int[]{}
                },
                new int[]{Theme.ACCENT, Theme.DIM2}));
        r.setPadding(0, dp(6), 0, dp(6));
        return r;
    }

    private CheckBox check(String text) {
        CheckBox c = new CheckBox(this);
        c.setText(text);
        c.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13.5f);
        c.setTextColor(Theme.DIM);
        c.setMinHeight(dp(48));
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
        root.setPadding(dp(12), dp(8), dp(12), dp(24));

        TextView intro = title("Controla el directe del teu PC des del mòbil, a la mateixa xarxa: "
                + "escenes, directe, gravació, so i mode estudi.", 13.5f, Theme.DIM, false);
        intro.setLineSpacing(0, 1.25f);
        root.addView(intro);

        // Connection card
        LinearLayout connectCard = column();
        connectCard.setBackground(Theme.card(this));
        connectCard.setPadding(dp(14), dp(4), dp(14), dp(14));
        LinearLayout.LayoutParams connectLp = Theme.matchWrap();
        connectLp.topMargin = dp(12);
        connectCard.addView(Theme.section(this, "Ordinador"));
        LinearLayout addr = row();
        LinearLayout hostBox = column();
        hostBox.setLayoutParams(new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 2f));
        TextView hostLabel = Theme.label(this, "Adreça o nom");
        hostBox.addView(hostLabel);
        hostField = Theme.field(this, "192.168.1.50");
        hostField.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        if (hostField.getId() == View.NO_ID) hostField.setId(View.generateViewId());
        hostLabel.setLabelFor(hostField.getId());
        hostBox.addView(hostField);
        addr.addView(hostBox);

        LinearLayout portBox = column();
        portBox.setPadding(dp(8), 0, 0, 0);
        portBox.setLayoutParams(new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        TextView portLabel = Theme.label(this, "Port");
        portBox.addView(portLabel);
        portField = Theme.field(this, "4455");
        portField.setInputType(InputType.TYPE_CLASS_NUMBER);
        if (portField.getId() == View.NO_ID) portField.setId(View.generateViewId());
        portLabel.setLabelFor(portField.getId());
        portBox.addView(portField);
        addr.addView(portBox);
        connectCard.addView(addr);

        TextView passLabel = Theme.label(this, "Contrasenya");
        connectCard.addView(passLabel);
        LinearLayout passRow = row();
        passField = Theme.field(this, "La que va mostrar el PC");
        passField.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
        if (passField.getId() == View.NO_ID) passField.setId(View.generateViewId());
        passLabel.setLabelFor(passField.getId());
        passRow.addView(passField, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        Button passToggle = Theme.secondary(this, "Mostra");
        passToggle.setContentDescription("Mostra o amaga la contrasenya");
        passToggle.setOnClickListener(v -> toggleMask(passField, passToggle));
        LinearLayout.LayoutParams passToggleLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        passToggleLp.setMargins(dp(8), 0, 0, 0);
        passRow.addView(passToggle, passToggleLp);
        connectCard.addView(passRow);
        connectCard.addView(Theme.helper(this,
                "Es desa xifrada al mòbil. Fes servir només la xarxa local de confiança."));

        connectButton = Theme.primary(this, "Connecta amb el PC");
        connectButton.setOnClickListener(v -> onConnectClick());
        LinearLayout.LayoutParams cbLp = Theme.matchWrap();
        cbLp.topMargin = dp(14);
        connectCard.addView(connectButton, cbLp);
        root.addView(connectCard, connectLp);

        // Connection state, with the next step in plain words.
        LinearLayout stateCard = column();
        stateCard.setBackground(Theme.card(this));
        stateCard.setPadding(dp(14), dp(12), dp(14), dp(12));
        LinearLayout stateRow = row();
        assistDot = new View(this);
        assistDot.setBackground(Theme.shape(Theme.DIM2, 0, dp(6)));
        assistDot.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        LinearLayout.LayoutParams dotLp = new LinearLayout.LayoutParams(dp(12), dp(12));
        dotLp.setMargins(0, 0, dp(10), 0);
        stateRow.addView(assistDot, dotLp);
        LinearLayout stateTexts = column();
        assistState = title("Desconnectat", 15f, Theme.INK, true);
        stateTexts.addView(assistState);
        assistSub = title("Segueix els passos de sota per enllaçar el PC.", 12.5f, Theme.DIM, false);
        assistSub.setLineSpacing(0, 1.2f);
        stateTexts.addView(assistSub);
        stateRow.addView(stateTexts, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        stateCard.addView(stateRow);
        retryButton = Theme.secondary(this, "Reintenta ara");
        retryButton.setOnClickListener(v -> {
            cancelRetry();
            startConnect(true);
        });
        retryButton.setVisibility(View.GONE);
        LinearLayout.LayoutParams retryLp = Theme.matchWrap();
        retryLp.topMargin = dp(10);
        stateCard.addView(retryButton, retryLp);
        LinearLayout.LayoutParams stateLp = Theme.matchWrap();
        stateLp.topMargin = dp(10);
        root.addView(stateCard, stateLp);

        // Empty state: the three steps, numbered, no wall of text.
        emptyAssist = column();
        emptyAssist.setBackground(Theme.bordered(this, Theme.SELECTED, Theme.ACCENT, Theme.RADIUS_CARD));
        emptyAssist.setPadding(dp(14), dp(12), dp(14), dp(14));
        emptyAssist.addView(title("Com enllaçar el PC", 15f, Theme.INK, true));
        emptyAssist.addView(step("1", "Al PC, executa  litscast websocket enable --bind 0.0.0.0"));
        emptyAssist.addView(step("2", "Anota l'adreça i la contrasenya que surten una sola vegada."));
        emptyAssist.addView(step("3", "Escriu-les aquí dalt, amb el mòbil a la mateixa xarxa, i prem «Connecta»."));
        LinearLayout.LayoutParams emptyLp = Theme.matchWrap();
        emptyLp.topMargin = dp(10);
        root.addView(emptyAssist, emptyLp);

        assistControls = column();
        assistControls.setVisibility(View.GONE);

        // Directe + gravació del PC, side by side with their real state.
        LinearLayout outputs = row();
        LinearLayout streamCard = column();
        streamCard.setBackground(Theme.card(this));
        streamCard.setPadding(dp(12), dp(10), dp(12), dp(12));
        streamCard.addView(title("DIRECTE DEL PC", 10.5f, Theme.DIM2, true));
        streamState = title("Aturat", 17f, Theme.DIM2, true);
        streamState.setTypeface(Typeface.create("monospace", Typeface.BOLD));
        streamState.setPadding(0, dp(4), 0, dp(10));
        streamCard.addView(streamState);
        streamButton = Theme.primary(this, "Inicia el directe");
        streamButton.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f);
        streamButton.setOnClickListener(v -> toggleStream());
        streamCard.addView(streamButton, Theme.matchWrap());
        outputs.addView(streamCard, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

        LinearLayout recordCard = column();
        recordCard.setBackground(Theme.card(this));
        recordCard.setPadding(dp(12), dp(10), dp(12), dp(12));
        recordCard.addView(title("GRAVACIÓ DEL PC", 10.5f, Theme.DIM2, true));
        recordState = title("Aturada", 17f, Theme.DIM2, true);
        recordState.setTypeface(Typeface.create("monospace", Typeface.BOLD));
        recordState.setPadding(0, dp(4), 0, dp(10));
        recordCard.addView(recordState);
        recordButton = Theme.secondary(this, "Inicia la gravació");
        recordButton.setMinHeight(dp(56));
        recordButton.setMinimumHeight(dp(56));
        recordButton.setOnClickListener(v -> toggleRecord());
        recordCard.addView(recordButton, Theme.matchWrap());
        LinearLayout.LayoutParams recordLp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        recordLp.setMargins(dp(10), 0, 0, 0);
        outputs.addView(recordCard, recordLp);
        LinearLayout.LayoutParams outputsLp = Theme.matchWrap();
        outputsLp.topMargin = dp(14);
        assistControls.addView(outputs, outputsLp);

        assistControls.addView(Theme.section(this, "Escenes"));
        scenesBox = column();
        assistControls.addView(scenesBox);

        assistControls.addView(Theme.section(this, "So"));
        audioBox = column();
        assistControls.addView(audioBox);
        assistControls.addView(Theme.helper(this,
                "Prem una entrada per silenciar-la o tornar-la a activar."));

        assistControls.addView(Theme.section(this, "Estudi"));
        studioButton = Theme.secondary(this, "Activa el mode estudi");
        studioButton.setOnClickListener(v -> toggleStudio());
        assistControls.addView(studioButton, Theme.matchWrap());
        studioOffButton = Theme.secondary(this, "Desactiva el mode estudi");
        studioOffButton.setOnClickListener(v -> setStudio(false));
        studioOffButton.setVisibility(View.GONE);
        LinearLayout.LayoutParams offLp = Theme.matchWrap();
        offLp.topMargin = dp(8);
        assistControls.addView(studioOffButton, offLp);

        root.addView(assistControls);
        return root;
    }

    private View step(String number, String text) {
        LinearLayout r = row();
        r.setGravity(Gravity.TOP);
        r.setPadding(0, dp(10), 0, 0);
        TextView n = badge(number, Theme.ACCENT, Theme.ON_ACCENT);
        r.addView(n);
        TextView t = title(text, 13f, Theme.DIM, false);
        t.setLineSpacing(0, 1.25f);
        t.setPadding(dp(10), dp(2), 0, 0);
        r.addView(t, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        return r;
    }

    private void saveAssistantPrefs() {
        SharedPreferences.Editor editor = prefs.edit()
                .putString("pcHost", hostField.getText().toString().trim())
                .putString("pcPort", portField.getText().toString().trim());
        putSecret(editor, "pcPass", passField.getText().toString());
        editor.apply();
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
        if (!host.matches("[A-Za-z0-9._:\\-]+")) {
            if (!autoRetry) {
                toast("Aquesta adreça no sembla vàlida: només l'adreça o el nom, sense http:// ni port.");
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
        setAssistState(autoRetry ? "Reintentant la connexió…" : "Connectant…", Theme.INFO, false);
        obs.connect(host, port, passField.getText().toString(), this);
    }

    private void scheduleRetry() {
        cancelRetry();
        int delay = retryDelayMs;
        retryDelayMs = Math.min(retryDelayMs * 2, 15000);
        setAssistState(assistState.getText() + " (en " + (delay / 1000) + " s)", Theme.INFO, false);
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
                streamState.setTextColor(reconnecting ? Theme.INFO : Theme.ONAIR);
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
                recordState.setText("Aturada");
                recordState.setTextColor(Theme.DIM2);
            }
            updateRecordButton();
        });
        obs.request("GetStudioModeEnabled", null, (ok, comment, data) -> {
            if (!ok || data == null) return;
            pcStudio = data.optBoolean("studioModeEnabled", false);
            studioButton.setText(pcStudio ? "Fes la transició" : "Activa el mode estudi");
            Theme.markSelected(studioButton, pcStudio);
            studioOffButton.setVisibility(pcStudio ? View.VISIBLE : View.GONE);
        });
        obs.request("GetInputList", null, (ok, comment, data) -> {
            if (!ok || data == null) return;
            JSONArray arr = data.optJSONArray("inputs");
            List<String> names = new ArrayList<>();
            if (arr != null) {
                for (int i = 0; i < arr.length(); i++) {
                    JSONObject input = arr.optJSONObject(i);
                    if (input == null) continue;
                    String kind = input.optString("inputKind", "");
                    if (kind.contains("input_capture") || kind.contains("audio") || kind.equals("litscast_tone")) {
                        names.add(input.optString("inputName", ""));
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
            TextView none = title("Aquest ordinador encara no té escenes. Crea'n una al PC i apareixerà aquí.",
                    12.5f, Theme.DIM2, false);
            none.setLineSpacing(0, 1.2f);
            none.setPadding(0, dp(4), 0, dp(4));
            scenesBox.addView(none);
            return;
        }
        // Two big targets per row: readable and tappable with one thumb.
        for (int i = 0; i < scenes.size(); i += 2) {
            LinearLayout r = row();
            for (int j = i; j < Math.min(i + 2, scenes.size()); j++) {
                String name = scenes.get(j);
                Button b = Theme.secondary(this, name);
                b.setMinHeight(dp(56));
                b.setMinimumHeight(dp(56));
                b.setOnClickListener(v -> switchScene(name));
                LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                        0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
                if (j > i) lp.setMargins(dp(8), 0, 0, 0);
                r.addView(b, lp);
                sceneButtons.put(name, b);
            }
            if (scenes.size() % 2 == 1 && i == scenes.size() - 1) {
                View spacer = new View(this);
                LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                        0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
                lp.setMargins(dp(8), 0, 0, 0);
                r.addView(spacer, lp);
            }
            LinearLayout.LayoutParams rowLp = Theme.matchWrap();
            rowLp.topMargin = dp(8);
            scenesBox.addView(r, rowLp);
        }
        markScene();
    }

    private void markScene() {
        for (Map.Entry<String, Button> e : sceneButtons.entrySet()) {
            boolean on = e.getKey().equals(pcScene);
            Button b = e.getValue();
            Theme.markSelected(b, on);
            b.setMinHeight(dp(56));
            b.setMinimumHeight(dp(56));
            b.setText((on ? "● " : "") + e.getKey());
            b.setContentDescription("Escena " + e.getKey() + (on ? ", activa" : ""));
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
                if (comment != null && !comment.isEmpty()) {
                    toast("No s'ha pogut canviar d'escena: " + comment);
                }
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
            TextView none = title("Aquest ordinador no té entrades de so.", 12.5f, Theme.DIM2, false);
            none.setPadding(0, dp(4), 0, dp(4));
            audioBox.addView(none);
            return;
        }
        for (String name : audioNames) {
            Button b = Theme.secondary(this, name);
            b.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
            b.setMinHeight(dp(56));
            b.setMinimumHeight(dp(56));
            b.setOnClickListener(v -> toggleMute(name));
            LinearLayout.LayoutParams lp = Theme.matchWrap();
            lp.topMargin = dp(8);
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
        b.setText(name + (muted ? "\nSilenciat" : "\nActiu"));
        b.setTextColor(muted ? Theme.DANGER : Theme.INK);
        b.setBackground(muted
                ? Theme.bordered(this, Theme.DANGER_SOFT, Theme.DANGER, Theme.RADIUS_BUTTON)
                : Theme.states(Theme.bordered(this, Theme.CONTROL, Theme.LINE, Theme.RADIUS_BUTTON),
                        Theme.bordered(this, Theme.CONTROL_PRESS, Theme.LINE, Theme.RADIUS_BUTTON)));
        b.setContentDescription(name + (muted ? ", silenciat. Prem per activar-lo."
                : ", actiu. Prem per silenciar-lo."));
    }

    private void toggleMute(String name) {
        JSONObject toggle = new JSONObject();
        try {
            toggle.put("inputName", name);
        } catch (Exception ignored) {
        }
        obs.request("ToggleInputMute", toggle, (ok, comment, data) -> {
            if (!ok && comment != null && !comment.isEmpty()) {
                toast("No s'ha pogut canviar el so: " + comment);
            }
            refreshAssistant();
        });
    }

    private void toggleStream() {
        String type = pcStreaming ? "StopStream" : "StartStream";
        obs.request(type, null, (ok, comment, data) -> {
            if (!ok && comment != null && !comment.isEmpty()) {
                toast("No s'ha pogut canviar el directe: " + comment);
            }
            refreshAssistant();
        });
    }

    private void toggleRecord() {
        String type = pcRecording ? "StopRecord" : "StartRecord";
        obs.request(type, null, (ok, comment, data) -> {
            if (!ok && comment != null && !comment.isEmpty()) {
                toast("No s'ha pogut canviar la gravació: " + comment);
            }
            refreshAssistant();
        });
    }

    private void toggleStudio() {
        if (pcStudio) {
            obs.request("TriggerStudioModeTransition", null, (ok, comment, data) -> {
                if (!ok && comment != null && !comment.isEmpty()) {
                    toast("No s'ha pogut fer la transició: " + comment);
                }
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
            if (!ok && comment != null && !comment.isEmpty()) {
                toast("No s'ha pogut canviar el mode estudi: " + comment);
            }
            refreshAssistant();
        });
    }

    private void updateStreamButton() {
        if (pcStreaming) {
            Theme.styleButton(streamButton, Theme.DANGER, Theme.DANGER_PRESS, 0, Color.WHITE);
            streamButton.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
            streamButton.setText("Atura el directe");
        } else {
            Theme.styleButton(streamButton, Theme.ACCENT, Theme.ACCENT_PRESS, 0, Theme.ON_ACCENT);
            streamButton.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
            streamButton.setText("Inicia el directe");
        }
        streamButton.setMinHeight(dp(56));
        streamButton.setMinimumHeight(dp(56));
    }

    private void updateRecordButton() {
        if (pcRecording) {
            Theme.styleButton(recordButton, Theme.DANGER, Theme.DANGER_PRESS, 0, Color.WHITE);
            recordButton.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
            recordButton.setText("Atura la gravació");
        } else {
            Theme.styleButton(recordButton, Theme.CONTROL, Theme.CONTROL_PRESS, Theme.LINE, Theme.INK);
            recordButton.setText("Inicia la gravació");
        }
        recordButton.setMinHeight(dp(56));
        recordButton.setMinimumHeight(dp(56));
    }

    private void setAssistState(String text, int color, boolean connected) {
        assistState.setText(text);
        assistState.setTextColor(connected ? Theme.ONAIR : Theme.INK);
        assistDot.setBackground(Theme.shape(color, 0, dp(6)));
        if (connected) {
            assistSub.setText("Pots controlar escenes, directe, gravació i so des d'aquí.");
        } else if (text.contains("contrasenya")) {
            assistSub.setText("Escriu la contrasenya que va mostrar el PC i torna-ho a provar.");
        } else if (text.contains("no respon") || text.contains("perdut")
                || text.contains("No s'ha pogut connectar") || text.contains("Reintentant")) {
            assistSub.setText("Comprova que el PC i el mòbil són a la mateixa xarxa "
                    + "i que Litscast hi és obert. Es reintenta tot sol.");
        } else if (text.contains("Connectant")) {
            assistSub.setText("Un moment…");
        } else {
            assistSub.setText("Segueix els passos de sota per enllaçar el PC.");
        }
    }

    private void updateAssistant() {
        assistControls.setVisibility(pcConnected ? View.VISIBLE : View.GONE);
        emptyAssist.setVisibility(pcConnected ? View.GONE : View.VISIBLE);
        if (wantConnected) {
            Theme.styleButton(connectButton, Theme.CONTROL, Theme.CONTROL_PRESS, Theme.LINE, Theme.INK);
            connectButton.setText("Desconnecta");
        } else {
            Theme.styleButton(connectButton, Theme.ACCENT, Theme.ACCENT_PRESS, 0, Theme.ON_ACCENT);
            connectButton.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
            connectButton.setText("Connecta amb el PC");
        }
        connectButton.setMinHeight(dp(56));
        connectButton.setMinimumHeight(dp(56));
        retryButton.setVisibility(wantConnected && !pcConnected ? View.VISIBLE : View.GONE);
        if (!pcConnected) {
            streamState.setText("Aturat");
            streamState.setTextColor(Theme.DIM2);
            recordState.setText("Aturada");
            recordState.setTextColor(Theme.DIM2);
            pcStreaming = false;
            pcRecording = false;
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
            setAssistState(state, retryable ? Theme.INFO : Theme.DIM2, false);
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

    /** Reads a secret, migrating a legacy plain-text value to encrypted. */
    private String loadSecret(String key) {
        String encrypted = prefs.getString(key + "_enc", null);
        if (encrypted != null) {
            String plain = SecretStore.decrypt(encrypted);
            if (plain != null) return plain;
        }
        String legacy = prefs.getString(key, "");
        if (legacy != null && !legacy.isEmpty()) {
            SharedPreferences.Editor editor = prefs.edit();
            putSecret(editor, key, legacy);
            editor.apply();
            return legacy;
        }
        return "";
    }

    /** Stores only ciphertext; never falls back to plain text. */
    private void putSecret(SharedPreferences.Editor editor, String key, String value) {
        editor.remove(key);
        if (value == null || value.isEmpty()) {
            editor.remove(key + "_enc");
            return;
        }
        String encrypted = SecretStore.encrypt(value);
        if (encrypted != null) {
            editor.putString(key + "_enc", encrypted);
        } else {
            editor.remove(key + "_enc");
        }
    }

    private void loadPrefs() {
        urlField.setText(loadSecret("url"));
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
        passField.setText(loadSecret("pcPass"));
        updateVisibility();
        refreshSummary();
    }

    private void savePrefs() {
        SharedPreferences.Editor editor = prefs.edit();
        putSecret(editor, "url", urlField.getText().toString().trim());
        editor.putInt("bitrate", parseInt(bitrateField.getText().toString(), 6000))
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

    /** Destination name for humans; never shows the key part of the URL. */
    private String destinationName(String url) {
        String rest = url;
        int scheme = rest.indexOf("://");
        if (scheme >= 0) rest = rest.substring(scheme + 3);
        int slash = rest.indexOf('/');
        String host = slash >= 0 ? rest.substring(0, slash) : rest;
        int colon = host.indexOf(':');
        if (colon >= 0) host = host.substring(0, colon);
        String lower = host.toLowerCase();
        if (lower.contains("twitch")) return "Twitch";
        if (lower.contains("youtube") || lower.contains("google")) return "YouTube";
        if (lower.contains("facebook")) return "Facebook";
        return host;
    }

    private void refreshSummary() {
        if (summaryText == null || urlField == null) return;
        String url = urlField.getText().toString().trim();
        boolean hasDestination = url.startsWith("rtmp://") || url.startsWith("rtmps://");
        setupCard.setVisibility(hasDestination ? View.GONE : View.VISIBLE);
        String source = modeScreen.isChecked() ? "Pantalla" : "Càmera";
        String shape = modeCamera.isChecked() && verticalNow() ? "vertical 9:16" : "apaïsat 16:9";
        summaryText.setText(hasDestination
                ? "Destí: " + destinationName(url) + " · " + source + " " + shape
                    + " · " + parseInt(bitrateField.getText().toString(), 6000) + " kb/s · "
                    + parseInt(fpsField.getText().toString(), 60) + " fps"
                : "Sense destí encara: configura'l per poder emetre.");
        sourceBadge.setText(source + (modeCamera.isChecked() && dualCamera.isChecked() ? " dual" : ""));
        metricTarget.setText(parseInt(bitrateField.getText().toString(), 6000) + " kb/s");
        if (url.startsWith("rtmp://")) {
            urlWarn.setText("Aquesta adreça va sense xifrar (rtmp://). Si la plataforma ofereix rtmps://, fes servir aquella.");
            urlWarn.setVisibility(View.VISIBLE);
        } else {
            urlWarn.setVisibility(View.GONE);
        }
        int kbps = parseInt(bitrateField.getText().toString(), 6000);
        int fps = parseInt(fpsField.getText().toString(), 60);
        for (int i = 0; i < profileButtons.size(); i++) {
            int[] v = profileValues.get(i);
            Button b = profileButtons.get(i);
            Theme.markSelected(b, v[0] == kbps && v[1] == fps);
            b.setMinHeight(dp(56));
            b.setMinimumHeight(dp(56));
        }
        refreshPlaceholder();
    }

    private void refreshPlaceholder() {
        if (previewPlaceholder == null) return;
        boolean active = Engine.get().isActive() || starting;
        previewPlaceholder.setVisibility(active ? View.GONE : View.VISIBLE);
        if (modeScreen.isChecked()) {
            placeholderTitle.setText("Emetràs la pantalla del mòbil");
            placeholderSub.setText("En iniciar, Android et demanarà permís de captura. "
                    + "El que es vegi a la pantalla és el que veurà tothom.");
        } else {
            placeholderTitle.setText("La càmera es mostrarà aquí");
            placeholderSub.setText("En iniciar el directe veuràs exactament el que emets.");
        }
    }

    private String formatElapsed(long ms) {
        long total = ms / 1000;
        long h = total / 3600;
        long m = (total % 3600) / 60;
        long s = total % 60;
        return h > 0
                ? String.format("%d:%02d:%02d", h, m, s)
                : String.format("%02d:%02d", m, s);
    }

    /** Real numbers only: session clock and encoder-reported bitrate. */
    private void refreshMetrics() {
        if (metricTime == null) return;
        Engine engine = Engine.get();
        boolean active = engine.isActive() || starting;
        metricTime.setText(active ? formatElapsed(engine.sessionElapsedMs()) : "—");
        long bps = engine.lastBitrateBps();
        boolean fresh = bps > 0
                && SystemClock.elapsedRealtime() - engine.lastBitrateAtMs() < 5000;
        if (engine.isOnAir() && fresh) {
            metricBitrate.setText((bps / 1000) + " kb/s");
            int target = Math.max(1, parseInt(bitrateField.getText().toString(), 6000));
            double ratio = (bps / 1000.0) / target;
            metricBitrate.setTextColor(ratio >= 0.7 ? Theme.ONAIR
                    : ratio >= 0.35 ? Theme.ACCENT : Theme.DANGER);
        } else {
            metricBitrate.setText("—");
            metricBitrate.setTextColor(Theme.INK);
        }
    }

    private void updateVisibility() {
        boolean screen = modeScreen.isChecked();
        preview.setVisibility(screen ? View.GONE : View.VISIBLE);
        flipButton.setVisibility(screen ? View.GONE : View.VISIBLE);
        systemAudio.setVisibility(screen ? View.VISIBLE : View.GONE);
        dualCamera.setVisibility(screen ? View.GONE : View.VISIBLE);
        updateOrientationLayout();
        refreshPlaceholder();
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
        } else {
            emitTop.setOrientation(LinearLayout.HORIZONTAL);
            int available = Math.max(dp(240), screenW - dp(24));
            boxWpx = Math.min(dp(360), Math.round(available * 0.44f));
            boxHpx = Math.round(boxWpx * 9f / 16f);
            LinearLayout.LayoutParams pLp = new LinearLayout.LayoutParams(boxWpx, boxHpx);
            pLp.rightMargin = dp(12);
            previewBox.setLayoutParams(pLp);
            emitActions.setLayoutParams(new LinearLayout.LayoutParams(
                    0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
            emitActions.setGravity(Gravity.TOP);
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

    @Override
    public void status(String message, boolean live) {
        runOnUiThread(() -> {
            statusText.setText(message);
            Engine engine = Engine.get();
            boolean active = engine.isActive() || starting;
            if (!live && !engine.isActive()) starting = false;
            active = engine.isActive() || starting;

            if (engine.isOnAir()) {
                stateTitle.setText("En directe");
                stateTitle.setTextColor(Theme.ONAIR);
                stateDot.setBackground(Theme.shape(Theme.ONAIR, 0, dp(6)));
                stateSub.setText("Estàs emetent a " + destinationName(urlField.getText().toString().trim())
                        + ". La sortida real és a sota.");
            } else if (active) {
                boolean reconnecting = message.contains("reintent")
                        || message.contains("Reconnectant") || message.contains("perdut")
                        || message.contains("ha fallat");
                stateTitle.setText(reconnecting ? "Reconnectant…" : "Connectant…");
                stateTitle.setTextColor(Theme.INFO);
                stateDot.setBackground(Theme.shape(Theme.INFO, 0, dp(6)));
                stateSub.setText(message + " No cal que facis res: ho torna a provar tot sol.");
            } else if (message.startsWith("A punt") || message.startsWith("Retransmissió aturada")
                    || message.startsWith("Càmera dual")) {
                stateTitle.setText("A punt per emetre");
                stateTitle.setTextColor(Theme.INK);
                stateDot.setBackground(Theme.shape(Theme.DIM2, 0, dp(6)));
                stateSub.setText(setupCard.getVisibility() == View.VISIBLE
                        ? "Configura el destí i prem el botó gran."
                        : "Prem el botó gran quan vulguis començar.");
            } else {
                stateTitle.setText("Hi ha un problema");
                stateTitle.setTextColor(Theme.DANGER);
                stateDot.setBackground(Theme.shape(Theme.DANGER, 0, dp(6)));
                String next = message.contains("Clau")
                        ? " Revisa l'adreça i la clau a Ajustos · Destí."
                        : " Revisa-ho i torna-ho a provar.";
                stateSub.setText(message + next);
            }
            liveBadge.setVisibility(engine.isOnAir() ? View.VISIBLE : View.GONE);
            if (message.startsWith("No s'ha pogut obrir la segona càmera")) toast(message);
            if (engine.isPrepared() && modeCamera.isChecked() && preview.isAvailable()) {
                engine.attachPreview(preview);
            }
            if (active) {
                Theme.styleButton(startButton, Theme.DANGER, Theme.DANGER_PRESS, 0, Color.WHITE);
                startButton.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
                startButton.setText("■  Atura el directe");
                startButton.setContentDescription("Atura la retransmissió");
            } else {
                Theme.styleButton(startButton, Theme.ACCENT, Theme.ACCENT_PRESS, 0, Theme.ON_ACCENT);
                startButton.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
                startButton.setText("●  Inicia el directe");
                startButton.setContentDescription("Inicia la retransmissió");
                updateVisibility();
            }
            startButton.setMinHeight(dp(64));
            startButton.setMinimumHeight(dp(64));
            startButton.setTextSize(TypedValue.COMPLEX_UNIT_SP, 17f);
            refreshPlaceholder();
            refreshMetrics();
        });
    }

    @Override
    public void bitrate(long bitsPerSecond) {
        runOnUiThread(this::refreshMetrics);
    }

    private void onStartStop() {
        if (Engine.get().isActive() || starting) {
            starting = false;
            savePrefs();
            Intent stop = new Intent(this, StreamService.class).setAction(StreamService.ACTION_STOP);
            startService(stop);
            status("Retransmissió aturada.", false);
            return;
        }
        String url = urlField.getText().toString().trim();
        if (!(url.startsWith("rtmp://") || url.startsWith("rtmps://"))) {
            openSettings(true);
            toast("Falta el destí: enganxa l'adreça RTMP amb la clau.");
            status("Falta el destí del directe.", false);
            return;
        }
        int bitrate = parseInt(bitrateField.getText().toString(), 6000);
        int fps = parseInt(fpsField.getText().toString(), 60);
        if (bitrate < 300 || bitrate > 20000) {
            openSettings(false);
            toast("Els kb/s han d'estar entre 300 i 20000.");
            bitrateField.requestFocus();
            return;
        }
        if (fps < 10 || fps > 60) {
            openSettings(false);
            toast("Els fotogrames per segon han d'estar entre 10 i 60.");
            fpsField.requestFocus();
            return;
        }
        int actualFps = modeCamera.isChecked() ? supportedFps(fps, false) : fps;
        if (actualFps < fps) {
            toast("Aquest mòbil arriba a " + actualFps + " fps; el directe va a " + actualFps + " fps.");
        }
        savePrefs();
        if (settingsPanel.getVisibility() == View.VISIBLE) {
            settingsPanel.setVisibility(View.GONE);
            settingsButton.setText("Ajustos");
            Theme.markSelected(settingsButton, false);
        }
        starting = true;
        refreshPlaceholder();
        if (!hasRequiredPermissions() || wantsNotificationPermission()) {
            requestPermissions(neededPermissions(), REQ_PERMISSIONS);
            return;
        }
        proceed();
    }

    /** Camera/microphone are required; notifications are not. */
    private String[] requiredPermissions() {
        List<String> list = new ArrayList<>();
        if (modeCamera.isChecked()) list.add(Manifest.permission.CAMERA);
        list.add(Manifest.permission.RECORD_AUDIO);
        return list.toArray(new String[0]);
    }

    private boolean wantsNotificationPermission() {
        return Build.VERSION.SDK_INT >= 33
                && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS)
                        != PackageManager.PERMISSION_GRANTED
                && !prefs.getBoolean("askedNotifications", false);
    }

    private String[] neededPermissions() {
        List<String> list = new ArrayList<>();
        for (String p : requiredPermissions()) list.add(p);
        if (wantsNotificationPermission()) {
            list.add(Manifest.permission.POST_NOTIFICATIONS);
            prefs.edit().putBoolean("askedNotifications", true).apply();
        }
        return list.toArray(new String[0]);
    }

    private boolean hasRequiredPermissions() {
        for (String p : requiredPermissions()) {
            if (checkSelfPermission(p) != PackageManager.PERMISSION_GRANTED) return false;
        }
        return true;
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode != REQ_PERMISSIONS) return;
        if (!hasRequiredPermissions()) {
            starting = false;
            String what = modeCamera.isChecked() ? "càmera i micròfon" : "micròfon";
            status("Calen els permisos de " + what + " per emetre. "
                    + "Activa'ls a Ajustos del mòbil · Aplicacions · Litscast · Permisos.", false);
            toast("Sense permís de " + what + " no es pot emetre.");
            return;
        }
        // A refused notification permission only hides the notification;
        // it must never block the stream itself.
        proceed();
    }

    private void proceed() {
        if (modeScreen.isChecked()) {
            MediaProjectionManager mpm = getSystemService(MediaProjectionManager.class);
            if (mpm == null) {
                starting = false;
                status("Aquest Android no permet capturar la pantalla.", false);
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

    private void flipCamera() {
        Engine engine = Engine.get();
        if (!engine.isPrepared() || !modeCamera.isChecked()) {
            toast("La càmera es gira quan el directe és en marxa.");
            return;
        }
        boolean nextFront = !engine.isFrontCamera();
        int requested = frameRate();
        int actualFps = supportedFps(requested, nextFront);
        if (actualFps != engine.cameraFps()) {
            if (actualFps < requested) {
                toast("La càmera " + (nextFront ? "frontal" : "del darrere")
                        + " arriba a " + actualFps + " fps; el directe va a "
                        + actualFps + " fps.");
            }
            status("Canviant de càmera…", engine.isActive());
            restartCamera(bandwidth() / 1000, actualFps, nextFront);
        } else {
            engine.switchCamera();
        }
    }

    private int supportedFps(int requested) {
        Engine engine = Engine.get();
        return supportedFps(requested, engine.isPrepared() && engine.isFrontCamera());
    }

    /** Màxim de fotogrames que la càmera triada (darrere o frontal) pot donar de debò. */
    private int supportedFps(int requested, boolean front) {
        try {
            CameraManager cm = getSystemService(CameraManager.class);
            if (cm == null) return requested;
            int wanted = front ? CameraCharacteristics.LENS_FACING_FRONT
                    : CameraCharacteristics.LENS_FACING_BACK;
            String cameraId = null;
            for (String id : cm.getCameraIdList()) {
                Integer facing = cm.getCameraCharacteristics(id)
                        .get(CameraCharacteristics.LENS_FACING);
                if (facing != null && facing == wanted) {
                    cameraId = id;
                    break;
                }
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
        refreshSummary();
        int actualFps = modeCamera.isChecked() ? supportedFps(fps) : fps;
        if (modeCamera.isChecked() && Engine.get().isPrepared() && Engine.get().isActive()) {
            status("Aplicant el perfil al directe…", true);
            restartCamera(kbps, actualFps);
        }
        toast(actualFps < fps
                ? "Perfil aplicat: " + kbps + " kb/s · " + actualFps
                    + " fps (màxim de la càmera)"
                : "Perfil aplicat: " + kbps + " kb/s · " + fps + " fps");
    }

    private void restartCamera(int kbps, int fps) {
        restartCamera(kbps, fps, Engine.get().isFrontCamera());
    }

    private void restartCamera(int kbps, int fps, boolean front) {
        boolean vertical = isPortrait() && autoVertical.isChecked();
        int width = vertical ? 720 : 1280;
        int height = vertical ? 1280 : 720;
        Engine.get().restartCamera(this, width, height, kbps * 1000, fps,
                dualCamera.isChecked(), preview, front);
    }

    private Intent baseServiceIntent(String action) {
        boolean vertical = modeCamera.isChecked() && verticalNow();
        int width = vertical ? 720 : 1280;
        int height = vertical ? 1280 : 720;
        int fps = modeCamera.isChecked() ? supportedFps(frameRate(), false) : frameRate();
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
        updateOrientationLayout();
        refreshSummary();
        if (!changed || modeCamera == null || !modeCamera.isChecked()
                || autoVertical == null || !autoVertical.isChecked()) {
            return;
        }
        Engine engine = Engine.get();
        if (!engine.isPrepared()) return;
        savePrefs();
        boolean live = engine.isActive();
        status(portrait ? "Canviant el directe a vertical (720×1280)…"
                : "Canviant el directe a apaïsat (1280×720)…", live);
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
            starting = false;
            status("Captura de pantalla denegada. Torna-ho a provar i accepta el permís d'Android.", false);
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
        // Replay the real engine state (on air / reconnecting), not a guess.
        status(Engine.get().lastStatusMessage(), Engine.get().lastStatusLive());
        tick.removeCallbacks(tickTask);
        tick.post(tickTask);
    }

    @Override
    protected void onPause() {
        tick.removeCallbacks(tickTask);
        savePrefs();
        Engine.get().detachPreview();
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        Engine.get().setListener(null);
        wantConnected = false;
        cancelRetry();
        retryHandler.removeCallbacksAndMessages(null);
        obs.close();
        poll.removeCallbacks(pollTask);
        tick.removeCallbacksAndMessages(null);
        if (chatView != null) {
            if (chatPanel != null) chatPanel.removeView(chatView);
            chatView.destroy();
        }
        super.onDestroy();
    }
}
