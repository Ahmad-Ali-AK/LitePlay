package com.liteplay.player;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.PictureInPictureParams;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.res.Configuration;
import android.database.Cursor;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.media.AudioManager;
import android.media.MediaPlayer;
import android.media.PlaybackParams;
import android.media.audiofx.LoudnessEnhancer;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.provider.OpenableColumns;
import android.text.TextUtils;
import android.util.Rational;
import android.util.TypedValue;
import android.view.GestureDetector;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.ScaleGestureDetector;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.ImageButton;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.SeekBar;
import android.widget.TextView;
import android.widget.Toast;

import java.io.InputStream;
import java.util.ArrayList;
import java.util.Locale;
import java.util.Random;

/**
 * Next Player-inspired distraction-free video player:
 * - Pinch-to-zoom (1.0x - 3.0x)
 * - Long-press 2.0x speed boost
 * - Vertical edge gesture bars (Brightness left / Volume + 150% Boost right)
 * - Horizontal swipe seek with live preview pill
 * - Double-tap left/right edges for -10s / +10s
 * - Centered floating transport controls + clean bottom seek bar
 * - Subtitle delay tuning, font size, background box toggle
 * - MX Player-compatible VIEW intent extras (position, title, return_result)
 * - Picture-in-Picture, background play toggle, A-B loop, screen lock
 */
public class PlayerActivity extends Activity implements SurfaceHolder.Callback {
    public static final String EXTRA_URIS = "uris";
    public static final String EXTRA_TITLES = "titles";
    public static final String EXTRA_INDEX = "index";
    private static final int REQ_SUBTITLE = 201;

    private static final int ASPECT_FIT = 0;
    private static final int ASPECT_FILL = 1;
    private static final int ASPECT_16_9 = 2;
    private static final int ASPECT_4_3 = 3;
    private static final int ASPECT_STRETCH = 4;
    private static final String[] ASPECT_LABELS = {"Fit", "Fill", "16:9", "4:3", "Stretch"};
    private static final float[] SPEEDS = {0.25f, 0.5f, 0.75f, 1.0f, 1.25f, 1.5f, 1.75f, 2.0f, 2.5f, 3.0f};

    private ThemeStore.Palette palette;
    private FrameLayout root;
    private SurfaceView surfaceView;
    private TextView subtitleView;
    private TextView hudPill;
    private LinearLayout sideBarCard;
    private TextView sideBarLabel;
    private ProgressBar sideBarProgress;
    private LinearLayout topBar;
    private LinearLayout centerControls;
    private LinearLayout bottomBar;
    private LinearLayout resumeBanner;
    private TextView resumeText;
    private TextView titleView;
    private TextView elapsedView;
    private TextView totalView;
    private SeekBar seekBar;
    private ImageButton playBtn;
    private ImageButton lockBtn;
    private TextView speedBtn;
    private TextView abBtn;
    private TextView aspectBtn;

    private MediaPlayer player;
    private LoudnessEnhancer loudnessEnhancer;
    private SurfaceHolder surfaceHolder;
    private AudioManager audioManager;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final Random rng = new Random();

    private ArrayList<String> uris = new ArrayList<>();
    private ArrayList<String> titles = new ArrayList<>();
    private int currentIndex = 0;
    private int videoW = 0, videoH = 0;
    private int aspectMode = ASPECT_FIT;
    private int repeatMode = 0; // 0=Off, 1=All, 2=One
    private boolean shuffle = false;
    private boolean locked = false;
    private boolean controlsVisible = true;
    private boolean showRemaining = false;
    private boolean backgroundPlay = false;
    private boolean prepared = false;
    private float speed = 1.0f;
    private float preBoostSpeed = 1.0f;
    private boolean longPressBoosting = false;
    private float zoomScale = 1.0f;
    private int volumeBoostPercent = 0; // 0..50 extra above 100%
    private long abA = -1, abB = -1;
    private long pendingResumeMs = 0;
    private int intentStartPositionMs = -1;
    private boolean returnResult = false;
    private SubtitleParser subtitles;
    private boolean subtitlesEnabled = true;
    private long subtitleDelayMs = 0;
    private float subtitleSizeSp = 17f;
    private boolean subtitleBgBox = false;

    // Gestures
    private GestureDetector gestureDetector;
    private ScaleGestureDetector scaleDetector;
    private boolean isScaling = false;
    private boolean gestureActive = false;
    private int gestureMode = 0; // 0=none, 1=brightness, 2=volume, 3=seek
    private float startX, startY;
    private float startBrightness = 0.5f;
    private int startVolume = 0;
    private long startSeekMs = 0;
    private long targetSeekMs = 0;
    private int touchSlop;

    private final Runnable hideControlsTask = this::hideControls;
    private final Runnable hideHudTask = () -> {
        hudPill.setVisibility(View.GONE);
        sideBarCard.setVisibility(View.GONE);
    };
    private final Runnable hideResumeTask = () -> {
        resumeBanner.setVisibility(View.GONE);
        pendingResumeMs = 0;
    };
    private final Runnable tickTask = new Runnable() {
        @Override
        public void run() {
            updateProgress();
            handler.postDelayed(this, 250);
        }
    };

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        audioManager = (AudioManager) getSystemService(Context.AUDIO_SERVICE);
        palette = ThemeStore.current(this);
        touchSlop = dp(14);

        loadIntent(getIntent());
        buildUi();
        enterImmersive();
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        saveCurrentProgress();
        loadIntent(intent);
        if (surfaceHolder != null) startCurrent();
    }

    private void loadIntent(Intent intent) {
        if (intent == null) return;
        intentStartPositionMs = intent.getIntExtra("position", -1);
        returnResult = intent.getBooleanExtra("return_result", false);

        ArrayList<String> extraUris = intent.getStringArrayListExtra(EXTRA_URIS);
        ArrayList<String> extraTitles = intent.getStringArrayListExtra(EXTRA_TITLES);
        if (extraUris != null && !extraUris.isEmpty()) {
            uris = extraUris;
            titles = extraTitles != null && extraTitles.size() == uris.size() ? extraTitles : new ArrayList<>(uris);
            currentIndex = Math.max(0, Math.min(intent.getIntExtra(EXTRA_INDEX, 0), uris.size() - 1));
        } else if (intent.getData() != null) {
            Uri u = intent.getData();
            String mxTitle = intent.getStringExtra("title");
            uris = new ArrayList<>();
            titles = new ArrayList<>();
            uris.add(u.toString());
            titles.add((mxTitle != null && !mxTitle.isEmpty()) ? mxTitle : queryDisplayName(u));
            currentIndex = 0;
        }
    }

    private void buildUi() {
        root = new FrameLayout(this);
        root.setBackgroundColor(Color.BLACK);

        // Video surface
        surfaceView = new SurfaceView(this);
        surfaceHolder = surfaceView.getHolder();
        surfaceHolder.addCallback(this);
        root.addView(surfaceView, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT, Gravity.CENTER));

        // Subtitle overlay
        subtitleView = new TextView(this);
        subtitleView.setTextColor(Color.WHITE);
        subtitleView.setTextSize(TypedValue.COMPLEX_UNIT_SP, subtitleSizeSp);
        subtitleView.setTypeface(Typeface.DEFAULT_BOLD);
        subtitleView.setGravity(Gravity.CENTER);
        subtitleView.setShadowLayer(6f, 0f, 2f, Color.BLACK);
        subtitleView.setPadding(dp(16), dp(5), dp(16), dp(5));
        FrameLayout.LayoutParams subP = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL);
        subP.bottomMargin = dp(92);
        root.addView(subtitleView, subP);

        // Centered HUD pill (seek, speed boost, zoom, etc.)
        hudPill = new TextView(this);
        hudPill.setTextColor(Color.WHITE);
        hudPill.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14);
        hudPill.setTypeface(Typeface.DEFAULT_BOLD);
        hudPill.setBackground(roundRect(Color.parseColor("#D914161D"), Color.parseColor("#44FFFFFF"), 99));
        hudPill.setPadding(dp(18), dp(9), dp(18), dp(9));
        hudPill.setVisibility(View.GONE);
        root.addView(hudPill, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER));

        // Visual Brightness/Volume bar card
        sideBarCard = new LinearLayout(this);
        sideBarCard.setOrientation(LinearLayout.VERTICAL);
        sideBarCard.setGravity(Gravity.CENTER_HORIZONTAL);
        sideBarCard.setBackground(roundRect(Color.parseColor("#CC14161D"), Color.parseColor("#33FFFFFF"), 14));
        sideBarCard.setPadding(dp(16), dp(12), dp(16), dp(12));
        sideBarCard.setVisibility(View.GONE);

        sideBarLabel = new TextView(this);
        sideBarLabel.setTextColor(Color.WHITE);
        sideBarLabel.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        sideBarLabel.setTypeface(Typeface.DEFAULT_BOLD);
        sideBarCard.addView(sideBarLabel);

        sideBarProgress = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
        sideBarProgress.setMax(150);
        sideBarProgress.getProgressDrawable().setColorFilter(palette.accent, android.graphics.PorterDuff.Mode.SRC_IN);
        LinearLayout.LayoutParams sbp = new LinearLayout.LayoutParams(dp(140), dp(6));
        sbp.topMargin = dp(8);
        sideBarCard.addView(sideBarProgress, sbp);

        FrameLayout.LayoutParams sbc = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.TOP | Gravity.CENTER_HORIZONTAL);
        sbc.topMargin = dp(76);
        root.addView(sideBarCard, sbc);

        // Resume banner
        resumeBanner = new LinearLayout(this);
        resumeBanner.setOrientation(LinearLayout.HORIZONTAL);
        resumeBanner.setGravity(Gravity.CENTER_VERTICAL);
        resumeBanner.setBackground(roundRect(Color.parseColor("#E6161820"), palette.accent, 12));
        resumeBanner.setPadding(dp(12), dp(8), dp(10), dp(8));
        resumeBanner.setVisibility(View.GONE);

        resumeText = new TextView(this);
        resumeText.setTextColor(Color.WHITE);
        resumeText.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        resumeText.setTypeface(Typeface.DEFAULT_BOLD);
        resumeBanner.addView(resumeText);

        TextView resYes = makeChip("Resume", true);
        resYes.setOnClickListener(v -> {
            if (player != null && prepared && pendingResumeMs > 0) {
                player.seekTo((int) pendingResumeMs);
                showHud("Resumed " + HistoryStore.formatTime(pendingResumeMs));
            }
            resumeBanner.setVisibility(View.GONE);
            pendingResumeMs = 0;
        });
        LinearLayout.LayoutParams ryp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        ryp.leftMargin = dp(10);
        resumeBanner.addView(resYes, ryp);

        TextView resNo = makeChip("Start Over", false);
        resNo.setOnClickListener(v -> {
            resumeBanner.setVisibility(View.GONE);
            pendingResumeMs = 0;
        });
        LinearLayout.LayoutParams rnp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        rnp.leftMargin = dp(6);
        resumeBanner.addView(resNo, rnp);

        FrameLayout.LayoutParams rbp = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.TOP | Gravity.CENTER_HORIZONTAL);
        rbp.topMargin = dp(64);
        root.addView(resumeBanner, rbp);

        // Top bar (Next Player style translucent gradient)
        topBar = new LinearLayout(this);
        topBar.setOrientation(LinearLayout.HORIZONTAL);
        topBar.setGravity(Gravity.CENTER_VERTICAL);
        GradientDrawable topGrad = new GradientDrawable(
                GradientDrawable.Orientation.TOP_BOTTOM,
                new int[]{Color.parseColor("#CC000000"), Color.parseColor("#00000000")});
        topBar.setBackground(topGrad);
        topBar.setPadding(dp(8), dp(10), dp(8), dp(18));

        topBar.addView(makeIconBtn(R.drawable.ic_back, v -> finishWithResult()), new LinearLayout.LayoutParams(dp(42), dp(42)));

        titleView = new TextView(this);
        titleView.setTextColor(Color.WHITE);
        titleView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        titleView.setTypeface(Typeface.DEFAULT_BOLD);
        titleView.setSingleLine(true);
        titleView.setEllipsize(TextUtils.TruncateAt.END);
        topBar.addView(titleView, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        topBar.addView(makeIconBtn(R.drawable.ic_audio, v -> showAudioTrackDialog()), new LinearLayout.LayoutParams(dp(40), dp(40)));
        topBar.addView(makeIconBtn(R.drawable.ic_sub, v -> showSubtitleMenu()), new LinearLayout.LayoutParams(dp(40), dp(40)));
        topBar.addView(makeIconBtn(R.drawable.ic_list, v -> showQueueDialog()), new LinearLayout.LayoutParams(dp(40), dp(40)));
        topBar.addView(makeIconBtn(R.drawable.ic_pip, v -> enterPip()), new LinearLayout.LayoutParams(dp(40), dp(40)));
        topBar.addView(makeIconBtn(R.drawable.ic_rotate, v -> toggleOrientation()), new LinearLayout.LayoutParams(dp(40), dp(40)));

        root.addView(topBar, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP));

        // Centered floating transport controls (Prev / Play-Pause / Next)
        centerControls = new LinearLayout(this);
        centerControls.setOrientation(LinearLayout.HORIZONTAL);
        centerControls.setGravity(Gravity.CENTER);

        ImageButton prevBtn = makeIconBtn(R.drawable.ic_prev, v -> playPrev());
        prevBtn.setBackground(roundRect(Color.parseColor("#88000000"), Color.parseColor("#33FFFFFF"), 99));
        centerControls.addView(prevBtn, new LinearLayout.LayoutParams(dp(50), dp(50)));

        playBtn = new ImageButton(this);
        playBtn.setImageResource(R.drawable.ic_pause);
        GradientDrawable pbBg = new GradientDrawable();
        pbBg.setShape(GradientDrawable.OVAL);
        pbBg.setColor(palette.accent);
        playBtn.setBackground(pbBg);
        playBtn.setOnClickListener(v -> togglePlayPause());
        LinearLayout.LayoutParams pbp = new LinearLayout.LayoutParams(dp(64), dp(64));
        pbp.leftMargin = dp(22);
        pbp.rightMargin = dp(22);
        centerControls.addView(playBtn, pbp);

        ImageButton nextBtn = makeIconBtn(R.drawable.ic_next, v -> playNext(true));
        nextBtn.setBackground(roundRect(Color.parseColor("#88000000"), Color.parseColor("#33FFFFFF"), 99));
        centerControls.addView(nextBtn, new LinearLayout.LayoutParams(dp(50), dp(50)));

        root.addView(centerControls, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER));

        // Bottom bar (clean scrub bar + quick pills)
        bottomBar = new LinearLayout(this);
        bottomBar.setOrientation(LinearLayout.VERTICAL);
        GradientDrawable botGrad = new GradientDrawable(
                GradientDrawable.Orientation.BOTTOM_TOP,
                new int[]{Color.parseColor("#D9000000"), Color.parseColor("#00000000")});
        bottomBar.setBackground(botGrad);
        bottomBar.setPadding(dp(12), dp(18), dp(12), dp(12));

        LinearLayout seekRow = new LinearLayout(this);
        seekRow.setOrientation(LinearLayout.HORIZONTAL);
        seekRow.setGravity(Gravity.CENTER_VERTICAL);

        elapsedView = new TextView(this);
        elapsedView.setText("00:00");
        elapsedView.setTextColor(Color.WHITE);
        elapsedView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        elapsedView.setTypeface(Typeface.MONOSPACE);

        seekBar = new SeekBar(this);
        seekBar.getProgressDrawable().setColorFilter(palette.accent, android.graphics.PorterDuff.Mode.SRC_IN);
        seekBar.getThumb().setColorFilter(palette.accent, android.graphics.PorterDuff.Mode.SRC_IN);
        seekBar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override
            public void onProgressChanged(SeekBar sb, int progress, boolean fromUser) {
                if (fromUser && prepared) {
                    elapsedView.setText(HistoryStore.formatTime(progress));
                }
            }
            @Override
            public void onStartTrackingTouch(SeekBar sb) {
                handler.removeCallbacks(hideControlsTask);
            }
            @Override
            public void onStopTrackingTouch(SeekBar sb) {
                if (player != null && prepared) {
                    player.seekTo(sb.getProgress());
                    if (subtitles != null) updateSubtitleText(sb.getProgress());
                }
                scheduleHideControls();
            }
        });

        totalView = new TextView(this);
        totalView.setText("00:00");
        totalView.setTextColor(Color.parseColor("#DDE2EE"));
        totalView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        totalView.setTypeface(Typeface.MONOSPACE);
        totalView.setOnClickListener(v -> {
            showRemaining = !showRemaining;
            updateProgress();
        });

        seekRow.addView(elapsedView);
        seekRow.addView(seekBar, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        seekRow.addView(totalView);
        bottomBar.addView(seekRow);

        // Quick action pills row
        LinearLayout pillRow = new LinearLayout(this);
        pillRow.setOrientation(LinearLayout.HORIZONTAL);
        pillRow.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout.LayoutParams prp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        prp.topMargin = dp(8);
        pillRow.setLayoutParams(prp);

        lockBtn = makeIconBtn(R.drawable.ic_lock, v -> toggleLock());
        pillRow.addView(lockBtn, new LinearLayout.LayoutParams(dp(38), dp(38)));

        TextView bgPlayBtn = makeChip("BG Play", false);
        bgPlayBtn.setOnClickListener(v -> {
            backgroundPlay = !backgroundPlay;
            bgPlayBtn.setBackground(roundRect(backgroundPlay ? palette.accent : Color.parseColor("#881E2028"),
                    backgroundPlay ? palette.accentLight : Color.parseColor("#44FFFFFF"), 8));
            showHud(backgroundPlay ? "Background audio: On" : "Background audio: Off");
        });
        LinearLayout.LayoutParams bgp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        bgp.leftMargin = dp(6);
        pillRow.addView(bgPlayBtn, bgp);

        View spacer = new View(this);
        pillRow.addView(spacer, new LinearLayout.LayoutParams(0, 1, 1f));

        speedBtn = makeChip(formatSpeed(speed), false);
        speedBtn.setOnClickListener(v -> showSpeedDialog());
        pillRow.addView(speedBtn);

        abBtn = makeChip("A-B", false);
        abBtn.setOnClickListener(v -> toggleAbLoop());
        LinearLayout.LayoutParams abp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        abp.leftMargin = dp(6);
        pillRow.addView(abBtn, abp);

        aspectBtn = makeChip(ASPECT_LABELS[aspectMode], false);
        aspectBtn.setOnClickListener(v -> cycleAspect());
        LinearLayout.LayoutParams asp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        asp.leftMargin = dp(6);
        pillRow.addView(aspectBtn, asp);

        bottomBar.addView(pillRow);
        root.addView(bottomBar, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM));

        // Pinch-to-zoom detector
        scaleDetector = new ScaleGestureDetector(this, new ScaleGestureDetector.SimpleOnScaleGestureListener() {
            @Override
            public boolean onScaleBegin(ScaleGestureDetector detector) {
                isScaling = true;
                return true;
            }
            @Override
            public boolean onScale(ScaleGestureDetector detector) {
                if (locked) return false;
                zoomScale = Math.max(1.0f, Math.min(3.0f, zoomScale * detector.getScaleFactor()));
                surfaceView.setScaleX(zoomScale);
                surfaceView.setScaleY(zoomScale);
                showHud(String.format(Locale.US, "Zoom %.1f×", zoomScale));
                return true;
            }
            @Override
            public void onScaleEnd(ScaleGestureDetector detector) {
                isScaling = false;
            }
        });

        // Tap / Double-Tap / Long-Press 2x speed boost
        gestureDetector = new GestureDetector(this, new GestureDetector.SimpleOnGestureListener() {
            @Override
            public boolean onSingleTapConfirmed(MotionEvent e) {
                if (locked) {
                    lockBtn.setVisibility(View.VISIBLE);
                    bottomBar.setVisibility(View.VISIBLE);
                    showHud("Locked — tap unlock icon");
                    return true;
                }
                toggleControls();
                return true;
            }

            @Override
            public boolean onDoubleTap(MotionEvent e) {
                if (locked || player == null || !prepared) return true;
                int w = root.getWidth();
                if (e.getX() < w * 0.42f) {
                    seekRelative(-10_000);
                    showHud("−10s");
                } else if (e.getX() > w * 0.58f) {
                    seekRelative(10_000);
                    showHud("+10s");
                } else {
                    togglePlayPause();
                }
                return true;
            }

            @Override
            public void onLongPress(MotionEvent e) {
                if (locked || isScaling || player == null || !prepared || !player.isPlaying()) return;
                longPressBoosting = true;
                preBoostSpeed = speed;
                applySpeed(2.0f);
                showHud("2.0× ▸▸");
            }
        });

        root.setOnTouchListener(this::handleTouch);
        setContentView(root);
    }

    private boolean handleTouch(View v, MotionEvent e) {
        scaleDetector.onTouchEvent(e);
        gestureDetector.onTouchEvent(e);
        if (locked) return true;

        int action = e.getActionMasked();
        if (action == MotionEvent.ACTION_DOWN) {
            startX = e.getX();
            startY = e.getY();
            gestureActive = false;
            gestureMode = 0;
            WindowManager.LayoutParams lp = getWindow().getAttributes();
            startBrightness = lp.screenBrightness < 0 ? 0.5f : lp.screenBrightness;
            startVolume = audioManager.getStreamVolume(AudioManager.STREAM_MUSIC);
            startSeekMs = (player != null && prepared) ? player.getCurrentPosition() : 0;
            targetSeekMs = startSeekMs;
            return true;
        } else if (action == MotionEvent.ACTION_MOVE) {
            if (isScaling || longPressBoosting || e.getPointerCount() > 1) return true;
            float dx = e.getX() - startX;
            float dy = startY - e.getY();
            if (!gestureActive) {
                if (Math.abs(dx) > touchSlop || Math.abs(dy) > touchSlop) {
                    gestureActive = true;
                    if (Math.abs(dx) > Math.abs(dy)) {
                        gestureMode = 3; // seek
                    } else if (startX < root.getWidth() / 2f) {
                        gestureMode = 1; // brightness
                    } else {
                        gestureMode = 2; // volume + boost
                    }
                } else {
                    return true;
                }
            }

            if (gestureMode == 1) {
                float delta = dy / (root.getHeight() * 0.65f);
                float next = Math.max(0.05f, Math.min(1.0f, startBrightness + delta));
                WindowManager.LayoutParams lp = getWindow().getAttributes();
                lp.screenBrightness = next;
                getWindow().setAttributes(lp);
                showSideBar("Brightness", Math.round(next * 100), 100);
            } else if (gestureMode == 2) {
                int max = Math.max(1, audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC));
                int startPct = Math.round((startVolume * 100f) / max) + volumeBoostPercent;
                int deltaPct = Math.round((dy / (root.getHeight() * 0.65f)) * 150f);
                int targetPct = Math.max(0, Math.min(150, startPct + deltaPct));
                int sysVol = Math.min(max, Math.round((Math.min(100, targetPct) * max) / 100f));
                audioManager.setStreamVolume(AudioManager.STREAM_MUSIC, sysVol, 0);
                volumeBoostPercent = Math.max(0, targetPct - 100);
                applyLoudnessBoost();
                showSideBar(volumeBoostPercent > 0 ? "Volume Boost" : "Volume", targetPct, 150);
            } else if (gestureMode == 3 && player != null && prepared) {
                long dur = Math.max(1, player.getDuration());
                long deltaMs = (long) ((dx / Math.max(1, root.getWidth())) * 120_000f);
                targetSeekMs = Math.max(0, Math.min(dur, startSeekMs + deltaMs));
                String sign = deltaMs >= 0 ? "+" : "−";
                showHud(sign + HistoryStore.formatTime(Math.abs(deltaMs)) + "  →  " + HistoryStore.formatTime(targetSeekMs));
            }
            return true;
        } else if (action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_CANCEL) {
            if (longPressBoosting) {
                longPressBoosting = false;
                applySpeed(preBoostSpeed);
                showHud(formatSpeed(preBoostSpeed));
            } else if (gestureActive && gestureMode == 3 && player != null && prepared) {
                player.seekTo((int) targetSeekMs);
                if (subtitles != null) updateSubtitleText(targetSeekMs);
            }
            gestureActive = false;
            gestureMode = 0;
            return true;
        }
        return false;
    }

    private void applyLoudnessBoost() {
        try {
            if (loudnessEnhancer == null && player != null) {
                loudnessEnhancer = new LoudnessEnhancer(player.getAudioSessionId());
            }
            if (loudnessEnhancer != null) {
                if (volumeBoostPercent > 0) {
                    loudnessEnhancer.setTargetGain(volumeBoostPercent * 20); // up to +10 dB
                    loudnessEnhancer.setEnabled(true);
                } else {
                    loudnessEnhancer.setEnabled(false);
                }
            }
        } catch (Exception ignored) {}
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        surfaceHolder = holder;
        if (player == null) {
            startCurrent();
        } else {
            player.setDisplay(holder);
        }
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        applyAspectRatio();
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        surfaceHolder = null;
        if (player != null) player.setDisplay(null);
    }

    private void startCurrent() {
        if (uris.isEmpty()) {
            finish();
            return;
        }
        releasePlayer();
        prepared = false;
        abA = -1;
        abB = -1;
        zoomScale = 1.0f;
        surfaceView.setScaleX(1.0f);
        surfaceView.setScaleY(1.0f);
        abBtn.setText("A-B");
        abBtn.setBackground(roundRect(Color.parseColor("#881E2028"), Color.parseColor("#44FFFFFF"), 8));
        subtitleView.setText("");

        String uriStr = uris.get(currentIndex);
        String title = titles.get(currentIndex);
        titleView.setText(title);
        showHud("Loading…");

        player = new MediaPlayer();
        player.setAudioStreamType(AudioManager.STREAM_MUSIC);
        player.setOnPreparedListener(mp -> {
            prepared = true;
            videoW = mp.getVideoWidth();
            videoH = mp.getVideoHeight();
            applyAspectRatio();
            seekBar.setMax(Math.max(1, mp.getDuration()));
            applySpeed(speed);
            if (volumeBoostPercent > 0) applyLoudnessBoost();
            mp.start();
            playBtn.setImageResource(R.drawable.ic_pause);
            hudPill.setVisibility(View.GONE);
            scheduleHideControls();
            handler.removeCallbacks(tickTask);
            handler.post(tickTask);

            if (intentStartPositionMs > 0 && intentStartPositionMs < mp.getDuration()) {
                mp.seekTo(intentStartPositionMs);
                intentStartPositionMs = -1;
            } else {
                long resume = HistoryStore.getResumePosition(this, uriStr);
                if (resume >= 10_000 && resume < mp.getDuration() - 5000) {
                    pendingResumeMs = resume;
                    resumeText.setText("Resume " + HistoryStore.formatTime(resume) + "?");
                    resumeBanner.setVisibility(View.VISIBLE);
                    handler.removeCallbacks(hideResumeTask);
                    handler.postDelayed(hideResumeTask, 12_000);
                }
            }
        });
        player.setOnVideoSizeChangedListener((mp, w, h) -> {
            videoW = w;
            videoH = h;
            applyAspectRatio();
        });
        player.setOnCompletionListener(mp -> {
            saveCurrentProgress();
            if (repeatMode == 2) {
                mp.seekTo(0);
                mp.start();
            } else {
                playNext(false);
            }
        });
        player.setOnErrorListener((mp, what, extra) -> {
            showHud("Cannot play this media (" + what + ")");
            Toast.makeText(this, "Unsupported format or stream error", Toast.LENGTH_LONG).show();
            return true;
        });

        try {
            if (surfaceHolder != null) player.setDisplay(surfaceHolder);
            player.setDataSource(this, Uri.parse(uriStr));
            player.prepareAsync();
        } catch (Exception e) {
            showHud("Failed to open: " + e.getMessage());
        }
    }

    private void releasePlayer() {
        handler.removeCallbacks(tickTask);
        if (loudnessEnhancer != null) {
            try { loudnessEnhancer.release(); } catch (Exception ignored) {}
            loudnessEnhancer = null;
        }
        if (player != null) {
            try { player.stop(); } catch (Exception ignored) {}
            try { player.release(); } catch (Exception ignored) {}
            player = null;
        }
        prepared = false;
    }

    private void togglePlayPause() {
        if (player == null || !prepared) return;
        if (player.isPlaying()) {
            player.pause();
            playBtn.setImageResource(R.drawable.ic_play);
            saveCurrentProgress();
            handler.removeCallbacks(hideControlsTask);
            showControls();
        } else {
            player.start();
            playBtn.setImageResource(R.drawable.ic_pause);
            scheduleHideControls();
        }
    }

    private void seekRelative(long deltaMs) {
        if (player == null || !prepared) return;
        long next = Math.max(0, Math.min(player.getDuration(), player.getCurrentPosition() + deltaMs));
        player.seekTo((int) next);
        updateProgress();
    }

    private void playPrev() {
        if (uris.isEmpty()) return;
        saveCurrentProgress();
        currentIndex = (currentIndex - 1 + uris.size()) % uris.size();
        startCurrent();
    }

    private void playNext(boolean manual) {
        if (uris.isEmpty()) return;
        saveCurrentProgress();
        if (shuffle && uris.size() > 1) {
            int next = rng.nextInt(uris.size());
            if (next == currentIndex) next = (next + 1) % uris.size();
            currentIndex = next;
        } else if (currentIndex + 1 < uris.size()) {
            currentIndex++;
        } else if (manual || repeatMode == 1) {
            currentIndex = 0;
        } else {
            playBtn.setImageResource(R.drawable.ic_play);
            showControls();
            return;
        }
        startCurrent();
    }

    private void toggleAbLoop() {
        if (player == null || !prepared) return;
        long pos = player.getCurrentPosition();
        if (abA < 0) {
            abA = pos;
            abB = -1;
            abBtn.setText("A-…");
            abBtn.setBackground(roundRect(palette.accent, palette.accentLight, 8));
            showHud("A set at " + HistoryStore.formatTime(abA));
        } else if (abB < 0 && pos > abA + 500) {
            abB = pos;
            abBtn.setText("A-B ●");
            abBtn.setBackground(roundRect(palette.accent, palette.accentLight, 8));
            showHud("Loop " + HistoryStore.formatTime(abA) + " → " + HistoryStore.formatTime(abB));
        } else {
            abA = -1;
            abB = -1;
            abBtn.setText("A-B");
            abBtn.setBackground(roundRect(Color.parseColor("#881E2028"), Color.parseColor("#44FFFFFF"), 8));
            showHud("A-B Loop cleared");
        }
    }

    private void applySpeed(float spd) {
        speed = spd;
        speedBtn.setText(formatSpeed(spd));
        if (player != null && prepared) {
            try {
                PlaybackParams pp = player.getPlaybackParams();
                pp.setSpeed(spd);
                player.setPlaybackParams(pp);
                if (!player.isPlaying()) player.pause();
            } catch (Exception ignored) {}
        }
    }

    private void showSpeedDialog() {
        String[] labels = new String[SPEEDS.length];
        int checked = 3;
        for (int i = 0; i < SPEEDS.length; i++) {
            labels[i] = formatSpeed(SPEEDS[i]);
            if (Math.abs(SPEEDS[i] - speed) < 0.02f) checked = i;
        }
        new AlertDialog.Builder(this, android.R.style.Theme_Material_Dialog_Alert)
                .setTitle("Playback Speed")
                .setSingleChoiceItems(labels, checked, (d, which) -> {
                    applySpeed(SPEEDS[which]);
                    showHud("Speed " + labels[which]);
                    d.dismiss();
                })
                .show();
    }

    private void cycleAspect() {
        aspectMode = (aspectMode + 1) % ASPECT_LABELS.length;
        aspectBtn.setText(ASPECT_LABELS[aspectMode]);
        zoomScale = 1.0f;
        surfaceView.setScaleX(1.0f);
        surfaceView.setScaleY(1.0f);
        applyAspectRatio();
        showHud("Aspect: " + ASPECT_LABELS[aspectMode]);
    }

    private void applyAspectRatio() {
        int rw = root.getWidth();
        int rh = root.getHeight();
        if (rw <= 0 || rh <= 0 || videoW <= 0 || videoH <= 0) return;

        float videoAr = (float) videoW / videoH;
        float screenAr = (float) rw / rh;
        int w = rw, h = rh;

        switch (aspectMode) {
            case ASPECT_FIT:
                if (videoAr > screenAr) h = Math.round(rw / videoAr);
                else w = Math.round(rh * videoAr);
                break;
            case ASPECT_FILL:
                if (videoAr > screenAr) w = Math.round(rh * videoAr);
                else h = Math.round(rw / videoAr);
                break;
            case ASPECT_16_9:
                float ar16 = 16f / 9f;
                if (ar16 > screenAr) h = Math.round(rw / ar16);
                else w = Math.round(rh * ar16);
                break;
            case ASPECT_4_3:
                float ar43 = 4f / 3f;
                if (ar43 > screenAr) h = Math.round(rw / ar43);
                else w = Math.round(rh * ar43);
                break;
            default:
                break;
        }
        surfaceView.setLayoutParams(new FrameLayout.LayoutParams(w, h, Gravity.CENTER));
    }

    private void showAudioTrackDialog() {
        if (player == null || !prepared) return;
        MediaPlayer.TrackInfo[] tracks = player.getTrackInfo();
        ArrayList<Integer> indices = new ArrayList<>();
        ArrayList<String> names = new ArrayList<>();
        for (int i = 0; i < tracks.length; i++) {
            if (tracks[i].getTrackType() == MediaPlayer.TrackInfo.MEDIA_TRACK_TYPE_AUDIO) {
                indices.add(i);
                String lang = tracks[i].getLanguage();
                names.add("Track #" + indices.size() + (lang != null && !lang.isEmpty() ? " [" + lang + "]" : ""));
            }
        }
        if (names.isEmpty()) {
            showHud("No switchable audio tracks");
            return;
        }
        new AlertDialog.Builder(this, android.R.style.Theme_Material_Dialog_Alert)
                .setTitle("Audio Track")
                .setItems(names.toArray(new String[0]), (d, which) -> {
                    try {
                        player.selectTrack(indices.get(which));
                        showHud("Audio: " + names.get(which));
                    } catch (Exception e) {
                        showHud("Track switch failed");
                    }
                })
                .show();
    }

    private void showSubtitleMenu() {
        String[] items = {
                subtitlesEnabled ? "Hide Subtitles" : "Show Subtitles",
                "Load External (.srt / .vtt)…",
                "Delay: " + (subtitleDelayMs >= 0 ? "+" : "") + (subtitleDelayMs / 1000f) + "s",
                "Size: " + Math.round(subtitleSizeSp) + "sp (tap to cycle)",
                "Background Box: " + (subtitleBgBox ? "On" : "Off"),
                "Clear Subtitles"
        };
        new AlertDialog.Builder(this, android.R.style.Theme_Material_Dialog_Alert)
                .setTitle("Subtitles")
                .setItems(items, (d, which) -> {
                    if (which == 0) {
                        subtitlesEnabled = !subtitlesEnabled;
                        if (!subtitlesEnabled) subtitleView.setText("");
                        showHud(subtitlesEnabled ? "Subtitles On" : "Subtitles Off");
                    } else if (which == 1) {
                        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                        intent.addCategory(Intent.CATEGORY_OPENABLE);
                        intent.setType("*/*");
                        startActivityForResult(intent, REQ_SUBTITLE);
                    } else if (which == 2) {
                        showSubDelayDialog();
                    } else if (which == 3) {
                        subtitleSizeSp = subtitleSizeSp >= 26f ? 14f : subtitleSizeSp + 3f;
                        subtitleView.setTextSize(TypedValue.COMPLEX_UNIT_SP, subtitleSizeSp);
                        showHud("Subtitle size " + Math.round(subtitleSizeSp) + "sp");
                    } else if (which == 4) {
                        subtitleBgBox = !subtitleBgBox;
                        subtitleView.setBackgroundColor(subtitleBgBox ? Color.parseColor("#99000000") : Color.TRANSPARENT);
                        showHud("Subtitle box: " + (subtitleBgBox ? "On" : "Off"));
                    } else {
                        subtitles = null;
                        subtitleDelayMs = 0;
                        subtitleView.setText("");
                        showHud("Subtitles cleared");
                    }
                })
                .show();
    }

    private void showSubDelayDialog() {
        String[] opts = {"−0.5s", "−0.1s", "Reset (0.0s)", "+0.1s", "+0.5s"};
        long[] deltas = {-500, -100, 0, 100, 500};
        new AlertDialog.Builder(this, android.R.style.Theme_Material_Dialog_Alert)
                .setTitle("Subtitle Delay")
                .setItems(opts, (d, which) -> {
                    subtitleDelayMs = deltas[which] == 0 ? 0 : subtitleDelayMs + deltas[which];
                    showHud(String.format(Locale.US, "Sub delay: %+.1fs", subtitleDelayMs / 1000f));
                })
                .show();
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == REQ_SUBTITLE && resultCode == RESULT_OK && data != null && data.getData() != null) {
            try (InputStream in = getContentResolver().openInputStream(data.getData())) {
                if (in != null) {
                    subtitles = SubtitleParser.parse(in);
                    subtitlesEnabled = true;
                    showHud("Loaded " + subtitles.size() + " subtitle cues");
                }
            } catch (Exception e) {
                showHud("Failed to load subtitle");
            }
        }
    }

    private void showQueueDialog() {
        String[] items = new String[titles.size() + 2];
        for (int i = 0; i < titles.size(); i++) {
            items[i] = (i == currentIndex ? "▶ " : "") + (i + 1) + ". " + titles.get(i);
        }
        String[] repNames = {"Off", "All", "One"};
        items[titles.size()] = "Repeat: " + repNames[repeatMode] + " (tap to cycle)";
        items[titles.size() + 1] = "Shuffle: " + (shuffle ? "On" : "Off");

        new AlertDialog.Builder(this, android.R.style.Theme_Material_Dialog_Alert)
                .setTitle("Queue (" + titles.size() + ")")
                .setItems(items, (d, which) -> {
                    if (which < titles.size()) {
                        saveCurrentProgress();
                        currentIndex = which;
                        startCurrent();
                    } else if (which == titles.size()) {
                        repeatMode = (repeatMode + 1) % 3;
                        showHud("Repeat: " + repNames[repeatMode]);
                    } else {
                        shuffle = !shuffle;
                        showHud("Shuffle: " + (shuffle ? "On" : "Off"));
                    }
                })
                .show();
    }

    private void toggleLock() {
        locked = !locked;
        lockBtn.setImageResource(locked ? R.drawable.ic_unlock : R.drawable.ic_lock);
        topBar.setVisibility(locked ? View.GONE : View.VISIBLE);
        centerControls.setVisibility(locked ? View.GONE : View.VISIBLE);
        if (locked) {
            showHud("Touch locked");
        } else {
            showControls();
            scheduleHideControls();
        }
    }

    private void toggleOrientation() {
        int cur = getResources().getConfiguration().orientation;
        if (cur == Configuration.ORIENTATION_LANDSCAPE) {
            setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT);
        } else {
            setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE);
        }
    }

    private void enterPip() {
        try {
            Rational aspect = (videoW > 0 && videoH > 0)
                    ? new Rational(Math.max(1, videoW), Math.max(1, videoH))
                    : new Rational(16, 9);
            float f = aspect.floatValue();
            if (f < 0.42f) aspect = new Rational(42, 100);
            if (f > 2.38f) aspect = new Rational(238, 100);
            enterPictureInPictureMode(new PictureInPictureParams.Builder().setAspectRatio(aspect).build());
        } catch (Exception e) {
            showHud("PiP unavailable");
        }
    }

    @Override
    protected void onUserLeaveHint() {
        super.onUserLeaveHint();
        if (!backgroundPlay && player != null && prepared && player.isPlaying()) {
            enterPip();
        }
    }

    @Override
    public void onPictureInPictureModeChanged(boolean isInPip, Configuration newConfig) {
        super.onPictureInPictureModeChanged(isInPip, newConfig);
        if (isInPip) {
            topBar.setVisibility(View.GONE);
            centerControls.setVisibility(View.GONE);
            bottomBar.setVisibility(View.GONE);
            resumeBanner.setVisibility(View.GONE);
        } else {
            showControls();
            scheduleHideControls();
        }
    }

    private void updateProgress() {
        if (player == null || !prepared) return;
        int pos = player.getCurrentPosition();
        int dur = player.getDuration();
        seekBar.setProgress(pos);
        elapsedView.setText(HistoryStore.formatTime(pos));
        if (showRemaining && dur > 0) {
            totalView.setText("−" + HistoryStore.formatTime(Math.max(0, dur - pos)));
        } else {
            totalView.setText(HistoryStore.formatTime(dur));
        }

        if (abA >= 0 && abB > abA && pos >= abB) {
            player.seekTo((int) abA);
        }
        updateSubtitleText(pos);
    }

    private void updateSubtitleText(long posMs) {
        if (subtitlesEnabled && subtitles != null) {
            subtitleView.setText(subtitles.cueAt(posMs + subtitleDelayMs));
        }
    }

    private void toggleControls() {
        if (controlsVisible) hideControls();
        else {
            showControls();
            scheduleHideControls();
        }
    }

    private void showControls() {
        controlsVisible = true;
        if (!locked) {
            topBar.setVisibility(View.VISIBLE);
            centerControls.setVisibility(View.VISIBLE);
        }
        bottomBar.setVisibility(View.VISIBLE);
    }

    private void hideControls() {
        if (player != null && player.isPlaying()) {
            controlsVisible = false;
            topBar.setVisibility(View.GONE);
            centerControls.setVisibility(View.GONE);
            bottomBar.setVisibility(View.GONE);
        }
    }

    private void scheduleHideControls() {
        handler.removeCallbacks(hideControlsTask);
        handler.postDelayed(hideControlsTask, 3200);
    }

    private void showHud(String msg) {
        sideBarCard.setVisibility(View.GONE);
        hudPill.setText(msg);
        hudPill.setVisibility(View.VISIBLE);
        handler.removeCallbacks(hideHudTask);
        handler.postDelayed(hideHudTask, 1400);
    }

    private void showSideBar(String label, int value, int max) {
        hudPill.setVisibility(View.GONE);
        sideBarLabel.setText(label + "  " + value + "%");
        sideBarProgress.setMax(max);
        sideBarProgress.setProgress(value);
        sideBarCard.setVisibility(View.VISIBLE);
        handler.removeCallbacks(hideHudTask);
        handler.postDelayed(hideHudTask, 1100);
    }

    private void enterImmersive() {
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController wc = getWindow().getInsetsController();
            if (wc != null) {
                wc.hide(WindowInsets.Type.statusBars() | WindowInsets.Type.navigationBars());
                wc.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
        }
    }

    private void saveCurrentProgress() {
        if (player == null || !prepared || uris.isEmpty()) return;
        try {
            HistoryStore.record(this, uris.get(currentIndex), titles.get(currentIndex),
                    player.getCurrentPosition(), player.getDuration());
        } catch (Exception ignored) {}
    }

    private void finishWithResult() {
        if (returnResult && player != null && prepared) {
            Intent res = new Intent();
            res.setData(Uri.parse(uris.get(currentIndex)));
            res.putExtra("position", player.getCurrentPosition());
            res.putExtra("duration", player.getDuration());
            res.putExtra("end_by", "user");
            setResult(RESULT_OK, res);
        }
        finish();
    }

    @Override
    protected void onPause() {
        super.onPause();
        saveCurrentProgress();
        if (!backgroundPlay && !isInPictureInPictureMode() && player != null && prepared && player.isPlaying()) {
            player.pause();
            playBtn.setImageResource(R.drawable.ic_play);
        }
    }

    @Override
    protected void onDestroy() {
        saveCurrentProgress();
        handler.removeCallbacksAndMessages(null);
        releasePlayer();
        super.onDestroy();
    }

    private String queryDisplayName(Uri uri) {
        try (Cursor c = getContentResolver().query(uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                String s = c.getString(0);
                if (s != null && !s.isEmpty()) return s;
            }
        } catch (Exception ignored) {}
        String clean = uri.toString().split("\\?")[0];
        int slash = clean.lastIndexOf('/');
        return (slash >= 0 && slash < clean.length() - 1) ? clean.substring(slash + 1) : clean;
    }

    private ImageButton makeIconBtn(int res, View.OnClickListener l) {
        ImageButton b = new ImageButton(this);
        b.setImageResource(res);
        b.setBackgroundColor(Color.TRANSPARENT);
        b.setOnClickListener(l);
        return b;
    }

    private TextView makeChip(String text, boolean accent) {
        TextView tv = new TextView(this);
        tv.setText(text);
        tv.setTextColor(Color.WHITE);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
        tv.setTypeface(Typeface.DEFAULT_BOLD);
        tv.setBackground(roundRect(accent ? palette.accent : Color.parseColor("#881E2028"),
                accent ? palette.accentLight : Color.parseColor("#44FFFFFF"), 8));
        tv.setPadding(dp(10), dp(5), dp(10), dp(5));
        return tv;
    }

    private String formatSpeed(float s) {
        if (Math.abs(s - Math.round(s)) < 0.01f) {
            return String.format(Locale.US, "%.1f×", s);
        }
        return String.format(Locale.US, "%.2f×", s).replaceAll("0×$", "×");
    }

    private GradientDrawable roundRect(int fill, int stroke, int radiusDp) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(fill);
        d.setStroke(dp(1), stroke);
        d.setCornerRadius(dp(radiusDp));
        return d;
    }

    private int dp(int v) {
        return Math.round(TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics()));
    }
}
