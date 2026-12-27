package com.liteplay.player;

import android.Manifest;
import android.app.Activity;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ContentUris;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.DocumentsContract;
import android.provider.MediaStore;
import android.provider.OpenableColumns;
import android.text.Editable;
import android.text.InputType;
import android.text.TextUtils;
import android.text.TextWatcher;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Comparator;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * Next Player-inspired clean, fast media library:
 * - Folders / Videos / Recent tabs
 * - Live search filter & sort (Name / Date / Duration)
 * - Automatic MediaStore video scan + SAF file/folder picker + Stream URL
 * - 5 live themes + Ahmed / Made with Love in Pakistan / GitHub link
 */
public class MainActivity extends Activity {
    private static final int REQ_OPEN_FILES = 101;
    private static final int REQ_OPEN_FOLDER = 102;
    private static final int REQ_MEDIA_PERM = 103;

    private static final int TAB_FOLDERS = 0;
    private static final int TAB_VIDEOS = 1;
    private static final int TAB_RECENT = 2;

    private static final Set<String> MEDIA_EXTS = new HashSet<>(Arrays.asList(
            "mp4", "mkv", "webm", "avi", "mov", "wmv", "flv", "m4v", "mpg", "mpeg", "ts", "3gp",
            "mp3", "flac", "wav", "ogg", "opus", "m4a", "aac", "wma", "amr"
    ));

    private static final class MediaItem {
        final String uri;
        final String title;
        final String folder;
        final long durationMs;
        final long sizeBytes;
        final long dateAdded;

        MediaItem(String uri, String title, String folder, long durationMs, long sizeBytes, long dateAdded) {
            this.uri = uri;
            this.title = title;
            this.folder = folder;
            this.durationMs = durationMs;
            this.sizeBytes = sizeBytes;
            this.dateAdded = dateAdded;
        }
    }

    private ThemeStore.Palette palette;
    private LinearLayout listContainer;
    private TextView tabFolders, tabVideos, tabRecent, sortBtn;
    private EditText searchBox;
    private int activeTab = TAB_FOLDERS;
    private int sortMode = 0; // 0=Name, 1=Date, 2=Duration
    private String selectedFolder = null;
    private String searchQuery = "";
    private List<MediaItem> deviceVideos = new ArrayList<>();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        palette = ThemeStore.current(this);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(palette.bg);
        root.setPadding(dp(16), dp(18), dp(16), dp(10));

        // Top header bar
        LinearLayout brandRow = new LinearLayout(this);
        brandRow.setOrientation(LinearLayout.HORIZONTAL);
        brandRow.setGravity(Gravity.CENTER_VERTICAL);

        ImageView icon = new ImageView(this);
        icon.setImageResource(R.drawable.ic_launcher);
        LinearLayout.LayoutParams ip = new LinearLayout.LayoutParams(dp(38), dp(38));
        ip.rightMargin = dp(10);
        brandRow.addView(icon, ip);

        LinearLayout titleCol = new LinearLayout(this);
        titleCol.setOrientation(LinearLayout.VERTICAL);
        TextView title = new TextView(this);
        title.setText("LitePlay");
        title.setTextColor(palette.text);
        title.setTextSize(TypedValue.COMPLEX_UNIT_SP, 20);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        TextView sub = new TextView(this);
        sub.setText("Fast • Zero bloat • Hardware decoded");
        sub.setTextColor(palette.textMuted);
        sub.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
        titleCol.addView(title);
        titleCol.addView(sub);
        brandRow.addView(titleCol, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        TextView themeBtn = makeHeaderChip("Theme", palette.accentLight);
        themeBtn.setOnClickListener(v -> showThemeDialog());
        brandRow.addView(themeBtn);

        TextView aboutBtn = makeHeaderChip("About", palette.text);
        LinearLayout.LayoutParams abp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        abp.leftMargin = dp(6);
        aboutBtn.setOnClickListener(v -> showAboutDialog());
        brandRow.addView(aboutBtn, abp);

        root.addView(brandRow);

        // Quick action row
        LinearLayout actions = new LinearLayout(this);
        actions.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams ap = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        ap.topMargin = dp(14);
        actions.setLayoutParams(ap);

        Button openBtn = makeActionButton("Open File", true);
        openBtn.setOnClickListener(v -> pickFiles());
        Button folderBtn = makeActionButton("Folder", false);
        folderBtn.setOnClickListener(v -> pickFolder());
        Button streamBtn = makeActionButton("Stream", false);
        streamBtn.setOnClickListener(v -> showStreamDialog());

        LinearLayout.LayoutParams bp1 = new LinearLayout.LayoutParams(0, dp(40), 1.15f);
        bp1.rightMargin = dp(6);
        LinearLayout.LayoutParams bp2 = new LinearLayout.LayoutParams(0, dp(40), 0.9f);
        bp2.rightMargin = dp(6);
        LinearLayout.LayoutParams bp3 = new LinearLayout.LayoutParams(0, dp(40), 0.95f);
        actions.addView(openBtn, bp1);
        actions.addView(folderBtn, bp2);
        actions.addView(streamBtn, bp3);
        root.addView(actions);

        // Search + sort bar
        LinearLayout searchRow = new LinearLayout(this);
        searchRow.setOrientation(LinearLayout.HORIZONTAL);
        searchRow.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout.LayoutParams srp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        srp.topMargin = dp(12);
        searchRow.setLayoutParams(srp);

        searchBox = new EditText(this);
        searchBox.setHint("Search videos or folders…");
        searchBox.setHintTextColor(palette.textMuted);
        searchBox.setTextColor(palette.text);
        searchBox.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        searchBox.setSingleLine(true);
        searchBox.setBackground(roundRect(palette.surface, palette.border, 10));
        searchBox.setPadding(dp(12), dp(8), dp(12), dp(8));
        searchBox.addTextChangedListener(new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence s, int start, int count, int after) {}
            @Override public void onTextChanged(CharSequence s, int start, int before, int count) {
                searchQuery = s == null ? "" : s.toString().trim().toLowerCase(Locale.US);
                renderContent();
            }
            @Override public void afterTextChanged(Editable s) {}
        });
        searchRow.addView(searchBox, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        sortBtn = makeHeaderChip("A–Z", palette.text);
        sortBtn.setOnClickListener(v -> cycleSort());
        LinearLayout.LayoutParams sbp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        sbp.leftMargin = dp(8);
        searchRow.addView(sortBtn, sbp);
        root.addView(searchRow);

        // Next Player style tabs (Folders / Videos / Recent)
        LinearLayout tabBar = new LinearLayout(this);
        tabBar.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams tbp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        tbp.topMargin = dp(12);
        tbp.bottomMargin = dp(8);
        tabBar.setLayoutParams(tbp);

        tabFolders = makeTabChip("Folders");
        tabVideos = makeTabChip("Videos");
        tabRecent = makeTabChip("Recent");
        tabFolders.setOnClickListener(v -> { selectedFolder = null; switchTab(TAB_FOLDERS); });
        tabVideos.setOnClickListener(v -> { selectedFolder = null; switchTab(TAB_VIDEOS); });
        tabRecent.setOnClickListener(v -> { selectedFolder = null; switchTab(TAB_RECENT); });

        LinearLayout.LayoutParams tp1 = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        tp1.rightMargin = dp(6);
        LinearLayout.LayoutParams tp2 = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        tp2.rightMargin = dp(6);
        LinearLayout.LayoutParams tp3 = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        tabBar.addView(tabFolders, tp1);
        tabBar.addView(tabVideos, tp2);
        tabBar.addView(tabRecent, tp3);
        root.addView(tabBar);

        // Scrollable list area
        ScrollView scroll = new ScrollView(this);
        listContainer = new LinearLayout(this);
        listContainer.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(listContainer);
        root.addView(scroll, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        // Credits footer
        TextView credit = new TextView(this);
        credit.setText("Made with ❤️ in 🇵🇰 Pakistan by Ahmed");
        credit.setTextColor(palette.textMuted);
        credit.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
        credit.setTypeface(Typeface.DEFAULT_BOLD);
        credit.setGravity(Gravity.CENTER);
        credit.setPadding(0, dp(8), 0, dp(1));
        root.addView(credit);

        TextView ghLink = new TextView(this);
        ghLink.setText("github.com/Ahmad-Ali-AK/LitePlay-");
        ghLink.setTextColor(palette.accentLight);
        ghLink.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
        ghLink.setPaintFlags(ghLink.getPaintFlags() | Paint.UNDERLINE_TEXT_FLAG);
        ghLink.setGravity(Gravity.CENTER);
        ghLink.setPadding(0, dp(1), 0, dp(2));
        ghLink.setOnClickListener(v -> openGitHub());
        root.addView(ghLink);

        setContentView(root);
        updateTabStyles();
        ensureMediaPermissionAndLoad();
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (hasMediaPermission()) {
            loadDeviceVideos();
        }
        renderContent();
    }

    private boolean hasMediaPermission() {
        if (Build.VERSION.SDK_INT >= 33) {
            return checkSelfPermission(Manifest.permission.READ_MEDIA_VIDEO) == PackageManager.PERMISSION_GRANTED;
        }
        return checkSelfPermission(Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED;
    }

    private void ensureMediaPermissionAndLoad() {
        if (hasMediaPermission()) {
            loadDeviceVideos();
            renderContent();
        } else {
            String perm = Build.VERSION.SDK_INT >= 33
                    ? Manifest.permission.READ_MEDIA_VIDEO
                    : Manifest.permission.READ_EXTERNAL_STORAGE;
            requestPermissions(new String[]{perm}, REQ_MEDIA_PERM);
            renderContent();
        }
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode == REQ_MEDIA_PERM) {
            if (grantResults.length > 0 && grantResults[0] == PackageManager.PERMISSION_GRANTED) {
                loadDeviceVideos();
            } else {
                activeTab = TAB_RECENT;
                updateTabStyles();
            }
            renderContent();
        }
    }

    private void loadDeviceVideos() {
        List<MediaItem> found = new ArrayList<>();
        String[] proj = {
                MediaStore.Video.Media._ID,
                MediaStore.Video.Media.DISPLAY_NAME,
                MediaStore.Video.Media.BUCKET_DISPLAY_NAME,
                MediaStore.Video.Media.DURATION,
                MediaStore.Video.Media.SIZE,
                MediaStore.Video.Media.DATE_ADDED
        };
        try (Cursor c = getContentResolver().query(
                MediaStore.Video.Media.EXTERNAL_CONTENT_URI, proj, null, null,
                MediaStore.Video.Media.DATE_ADDED + " DESC")) {
            if (c != null) {
                while (c.moveToNext()) {
                    long id = c.getLong(0);
                    String name = c.getString(1);
                    String bucket = c.getString(2);
                    long dur = c.getLong(3);
                    long size = c.getLong(4);
                    long date = c.getLong(5);
                    if (name == null) continue;
                    if (bucket == null || bucket.isEmpty()) bucket = "Internal Storage";
                    Uri uri = ContentUris.withAppendedId(MediaStore.Video.Media.EXTERNAL_CONTENT_URI, id);
                    found.add(new MediaItem(uri.toString(), name, bucket, dur, size, date));
                }
            }
        } catch (Exception ignored) {}
        deviceVideos = found;
    }

    private void switchTab(int tab) {
        activeTab = tab;
        updateTabStyles();
        renderContent();
    }

    private void updateTabStyles() {
        styleTab(tabFolders, activeTab == TAB_FOLDERS);
        styleTab(tabVideos, activeTab == TAB_VIDEOS);
        styleTab(tabRecent, activeTab == TAB_RECENT);
    }

    private void styleTab(TextView tv, boolean active) {
        tv.setTextColor(active ? Color.WHITE : palette.textMuted);
        tv.setBackground(roundRect(active ? palette.accent : palette.surface,
                active ? palette.accentLight : palette.border, 10));
    }

    private void cycleSort() {
        sortMode = (sortMode + 1) % 3;
        sortBtn.setText(sortMode == 0 ? "A–Z" : (sortMode == 1 ? "New" : "Long"));
        renderContent();
    }

    private List<MediaItem> sortedFiltered(List<MediaItem> source) {
        List<MediaItem> out = new ArrayList<>();
        for (MediaItem m : source) {
            if (searchQuery.isEmpty()
                    || m.title.toLowerCase(Locale.US).contains(searchQuery)
                    || m.folder.toLowerCase(Locale.US).contains(searchQuery)) {
                out.add(m);
            }
        }
        if (sortMode == 0) {
            Collections.sort(out, Comparator.comparing(m -> m.title.toLowerCase(Locale.US)));
        } else if (sortMode == 1) {
            Collections.sort(out, (a, b) -> Long.compare(b.dateAdded, a.dateAdded));
        } else {
            Collections.sort(out, (a, b) -> Long.compare(b.durationMs, a.durationMs));
        }
        return out;
    }

    private void renderContent() {
        listContainer.removeAllViews();

        if (activeTab == TAB_RECENT) {
            renderRecent();
            return;
        }

        if (!hasMediaPermission()) {
            LinearLayout permCard = new LinearLayout(this);
            permCard.setOrientation(LinearLayout.VERTICAL);
            permCard.setGravity(Gravity.CENTER);
            permCard.setBackground(roundRect(palette.surface, palette.border, 12));
            permCard.setPadding(dp(18), dp(22), dp(18), dp(22));
            TextView msg = new TextView(this);
            msg.setText("Allow media access to browse folders & videos automatically, or use Open File / Folder / Stream above.");
            msg.setTextColor(palette.textMuted);
            msg.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
            msg.setGravity(Gravity.CENTER);
            permCard.addView(msg);
            Button grant = makeActionButton("Grant Media Access", true);
            LinearLayout.LayoutParams gp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT, dp(40));
            gp.topMargin = dp(12);
            grant.setOnClickListener(v -> ensureMediaPermissionAndLoad());
            permCard.addView(grant, gp);
            listContainer.addView(permCard);
            return;
        }

        if (activeTab == TAB_FOLDERS && selectedFolder == null) {
            Map<String, List<MediaItem>> map = new LinkedHashMap<>();
            for (MediaItem m : deviceVideos) {
                if (!searchQuery.isEmpty()
                        && !m.folder.toLowerCase(Locale.US).contains(searchQuery)
                        && !m.title.toLowerCase(Locale.US).contains(searchQuery)) {
                    continue;
                }
                map.computeIfAbsent(m.folder, k -> new ArrayList<>()).add(m);
            }
            if (map.isEmpty()) {
                addEmptyText("No video folders found.");
                return;
            }
            for (Map.Entry<String, List<MediaItem>> e : map.entrySet()) {
                int count = e.getValue().size();
                LinearLayout card = makeCard();
                TextView t = new TextView(this);
                t.setText("📁  " + e.getKey());
                t.setTextColor(palette.text);
                t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
                t.setTypeface(Typeface.DEFAULT_BOLD);
                card.addView(t);

                TextView sub = new TextView(this);
                sub.setText(count + (count == 1 ? " video" : " videos"));
                sub.setTextColor(palette.textMuted);
                sub.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
                card.addView(sub);

                String fname = e.getKey();
                card.setOnClickListener(v -> {
                    selectedFolder = fname;
                    renderContent();
                });
                listContainer.addView(card);
            }
            return;
        }

        // Videos inside a selected folder or flat Videos tab
        List<MediaItem> pool = new ArrayList<>();
        if (selectedFolder != null) {
            TextView back = new TextView(this);
            back.setText("← Back to Folders  •  " + selectedFolder);
            back.setTextColor(palette.accentLight);
            back.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
            back.setTypeface(Typeface.DEFAULT_BOLD);
            back.setPadding(dp(4), dp(2), dp(4), dp(10));
            back.setOnClickListener(v -> { selectedFolder = null; renderContent(); });
            listContainer.addView(back);
            for (MediaItem m : deviceVideos) {
                if (selectedFolder.equals(m.folder)) pool.add(m);
            }
        } else {
            pool = deviceVideos;
        }

        List<MediaItem> items = sortedFiltered(pool);
        if (items.isEmpty()) {
            addEmptyText("No matching videos.");
            return;
        }

        ArrayList<String> queueUris = new ArrayList<>();
        ArrayList<String> queueTitles = new ArrayList<>();
        for (MediaItem m : items) {
            queueUris.add(m.uri);
            queueTitles.add(m.title);
        }

        for (int i = 0; i < items.size(); i++) {
            MediaItem m = items.get(i);
            long resume = HistoryStore.getResumePosition(this, m.uri);
            LinearLayout card = makeCard();

            TextView t = new TextView(this);
            t.setText(m.title);
            t.setTextColor(palette.text);
            t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14);
            t.setTypeface(Typeface.DEFAULT_BOLD);
            t.setSingleLine(true);
            t.setEllipsize(TextUtils.TruncateAt.MIDDLE);
            card.addView(t);

            String meta = HistoryStore.formatTime(m.durationMs)
                    + "  •  " + formatSize(m.sizeBytes)
                    + (resume >= 10_000 ? "  •  Resume " + HistoryStore.formatTime(resume) : "");
            TextView sub = new TextView(this);
            sub.setText(meta);
            sub.setTextColor(resume >= 10_000 ? palette.accentLight : palette.textMuted);
            sub.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
            sub.setPadding(0, dp(2), 0, resume >= 10_000 ? dp(6) : 0);
            card.addView(sub);

            if (m.durationMs > 0 && resume >= 10_000) {
                ProgressBar pb = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
                pb.setMax(1000);
                pb.setProgress((int) Math.min(1000, (resume * 1000L) / m.durationMs));
                pb.getProgressDrawable().setColorFilter(palette.accent, android.graphics.PorterDuff.Mode.SRC_IN);
                card.addView(pb, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(4)));
            }

            final int index = i;
            card.setOnClickListener(v -> launchPlayer(queueUris, queueTitles, index));
            listContainer.addView(card);
        }
    }

    private void renderRecent() {
        List<HistoryStore.Entry> entries = HistoryStore.load(this);
        if (!entries.isEmpty()) {
            LinearLayout hdr = new LinearLayout(this);
            hdr.setOrientation(LinearLayout.HORIZONTAL);
            hdr.setGravity(Gravity.CENTER_VERTICAL);
            hdr.setPadding(dp(2), 0, dp(2), dp(6));
            TextView info = new TextView(this);
            info.setText(entries.size() + " recent item(s)");
            info.setTextColor(palette.textMuted);
            info.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
            hdr.addView(info, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            TextView clr = new TextView(this);
            clr.setText("Clear History");
            clr.setTextColor(palette.accentLight);
            clr.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
            clr.setOnClickListener(v -> {
                HistoryStore.clear(this);
                renderContent();
            });
            hdr.addView(clr);
            listContainer.addView(hdr);
        }

        int shown = 0;
        for (HistoryStore.Entry e : entries) {
            if (!searchQuery.isEmpty() && !e.title.toLowerCase(Locale.US).contains(searchQuery)) continue;
            shown++;
            LinearLayout card = makeCard();

            TextView t = new TextView(this);
            t.setText(e.title);
            t.setTextColor(palette.text);
            t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14);
            t.setTypeface(Typeface.DEFAULT_BOLD);
            t.setSingleLine(true);
            t.setEllipsize(TextUtils.TruncateAt.MIDDLE);
            card.addView(t);

            String meta = e.durationMs > 0
                    ? (e.positionMs >= 10_000
                        ? "Resume " + HistoryStore.formatTime(e.positionMs) + " / " + HistoryStore.formatTime(e.durationMs)
                        : HistoryStore.formatTime(e.durationMs))
                    : (e.uri.startsWith("http") || e.uri.startsWith("rtsp") ? "Network stream" : "Local media");
            TextView m = new TextView(this);
            m.setText(meta);
            m.setTextColor(e.positionMs >= 10_000 ? palette.accentLight : palette.textMuted);
            m.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
            m.setPadding(0, dp(2), 0, e.positionMs >= 10_000 ? dp(6) : 0);
            card.addView(m);

            if (e.durationMs > 0 && e.positionMs >= 10_000) {
                ProgressBar pb = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
                pb.setMax(1000);
                pb.setProgress((int) Math.min(1000, (e.positionMs * 1000L) / e.durationMs));
                pb.getProgressDrawable().setColorFilter(palette.accent, android.graphics.PorterDuff.Mode.SRC_IN);
                card.addView(pb, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(4)));
            }

            card.setOnClickListener(v -> {
                ArrayList<String> uris = new ArrayList<>();
                uris.add(e.uri);
                ArrayList<String> titles = new ArrayList<>();
                titles.add(e.title);
                launchPlayer(uris, titles, 0);
            });
            listContainer.addView(card);
        }

        if (shown == 0) {
            addEmptyText("No recent media yet.\nTap Open File, Folder, or Stream to start.");
        }
    }

    private void addEmptyText(String msg) {
        TextView empty = new TextView(this);
        empty.setText(msg);
        empty.setTextColor(palette.textMuted);
        empty.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        empty.setGravity(Gravity.CENTER);
        empty.setPadding(dp(16), dp(36), dp(16), dp(36));
        listContainer.addView(empty);
    }

    private LinearLayout makeCard() {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setBackground(roundRect(palette.surface, palette.border, 12));
        card.setPadding(dp(14), dp(11), dp(14), dp(10));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        lp.bottomMargin = dp(8);
        card.setLayoutParams(lp);
        return card;
    }

    private void pickFiles() {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        intent.addCategory(Intent.CATEGORY_OPENABLE);
        intent.setType("*/*");
        intent.putExtra(Intent.EXTRA_MIME_TYPES, new String[]{"video/*", "audio/*"});
        intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
        try {
            startActivityForResult(intent, REQ_OPEN_FILES);
        } catch (Exception e) {
            Toast.makeText(this, "No file picker available", Toast.LENGTH_SHORT).show();
        }
    }

    private void pickFolder() {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
        try {
            startActivityForResult(intent, REQ_OPEN_FOLDER);
        } catch (Exception e) {
            Toast.makeText(this, "Folder picker unavailable", Toast.LENGTH_SHORT).show();
        }
    }

    private void showStreamDialog() {
        EditText input = new EditText(this);
        input.setHint("https://example.com/stream.m3u8");
        input.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        input.setTextColor(Color.WHITE);
        input.setHintTextColor(Color.parseColor("#7D8598"));
        input.setPadding(dp(16), dp(14), dp(16), dp(14));

        new AlertDialog.Builder(this, android.R.style.Theme_Material_Dialog_Alert)
                .setTitle("Open Network Stream")
                .setView(input)
                .setNegativeButton("Cancel", null)
                .setPositiveButton("Play", (d, w) -> {
                    String url = input.getText().toString().trim();
                    if (!url.isEmpty()) {
                        ArrayList<String> uris = new ArrayList<>();
                        uris.add(url);
                        ArrayList<String> titles = new ArrayList<>();
                        titles.add(guessStreamTitle(url));
                        launchPlayer(uris, titles, 0);
                    }
                })
                .show();
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (resultCode != RESULT_OK || data == null) return;

        if (requestCode == REQ_OPEN_FILES) {
            ArrayList<String> uris = new ArrayList<>();
            ArrayList<String> titles = new ArrayList<>();
            ClipData clip = data.getClipData();
            if (clip != null) {
                for (int i = 0; i < clip.getItemCount(); i++) {
                    Uri u = clip.getItemAt(i).getUri();
                    persistRead(u);
                    uris.add(u.toString());
                    titles.add(queryDisplayName(u));
                }
            } else if (data.getData() != null) {
                Uri u = data.getData();
                persistRead(u);
                uris.add(u.toString());
                titles.add(queryDisplayName(u));
            }
            if (!uris.isEmpty()) launchPlayer(uris, titles, 0);
        } else if (requestCode == REQ_OPEN_FOLDER && data.getData() != null) {
            Uri tree = data.getData();
            persistRead(tree);
            ArrayList<String> uris = new ArrayList<>();
            ArrayList<String> titles = new ArrayList<>();
            scanTree(tree, uris, titles);
            if (uris.isEmpty()) {
                Toast.makeText(this, "No playable media found in folder", Toast.LENGTH_SHORT).show();
            } else {
                launchPlayer(uris, titles, 0);
            }
        }
    }

    private void scanTree(Uri treeUri, List<String> uris, List<String> titles) {
        try {
            String docId = DocumentsContract.getTreeDocumentId(treeUri);
            Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, docId);
            String[] proj = {
                    DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                    DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                    DocumentsContract.Document.COLUMN_MIME_TYPE
            };
            try (Cursor c = getContentResolver().query(children, proj, null, null, null)) {
                if (c == null) return;
                while (c.moveToNext()) {
                    String id = c.getString(0);
                    String name = c.getString(1);
                    String mime = c.getString(2);
                    if (name == null) continue;
                    if (mime != null && (mime.startsWith("video/") || mime.startsWith("audio/")) || hasMediaExt(name)) {
                        Uri fileUri = DocumentsContract.buildDocumentUriUsingTree(treeUri, id);
                        uris.add(fileUri.toString());
                        titles.add(name);
                    }
                }
            }
        } catch (Exception ignored) {}
    }

    private boolean hasMediaExt(String name) {
        int dot = name.lastIndexOf('.');
        if (dot < 0 || dot == name.length() - 1) return false;
        return MEDIA_EXTS.contains(name.substring(dot + 1).toLowerCase(Locale.US));
    }

    private void persistRead(Uri uri) {
        try {
            getContentResolver().takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION);
        } catch (Exception ignored) {}
    }

    private String queryDisplayName(Uri uri) {
        try (Cursor c = getContentResolver().query(uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                String s = c.getString(0);
                if (s != null && !s.isEmpty()) return s;
            }
        } catch (Exception ignored) {}
        return guessStreamTitle(uri.toString());
    }

    private String guessStreamTitle(String uri) {
        String clean = uri.split("\\?")[0];
        int slash = clean.lastIndexOf('/');
        return (slash >= 0 && slash < clean.length() - 1) ? clean.substring(slash + 1) : uri;
    }

    private String formatSize(long bytes) {
        if (bytes >= 1024L * 1024 * 1024) {
            return String.format(Locale.US, "%.1f GB", bytes / (1024.0 * 1024.0 * 1024.0));
        } else if (bytes >= 1024L * 1024) {
            return String.format(Locale.US, "%.0f MB", bytes / (1024.0 * 1024.0));
        } else if (bytes >= 1024L) {
            return String.format(Locale.US, "%.0f KB", bytes / 1024.0);
        }
        return bytes > 0 ? bytes + " B" : "—";
    }

    private void launchPlayer(ArrayList<String> uris, ArrayList<String> titles, int index) {
        Intent i = new Intent(this, PlayerActivity.class);
        i.putStringArrayListExtra(PlayerActivity.EXTRA_URIS, uris);
        i.putStringArrayListExtra(PlayerActivity.EXTRA_TITLES, titles);
        i.putExtra(PlayerActivity.EXTRA_INDEX, index);
        startActivity(i);
    }

    private void showThemeDialog() {
        int cur = ThemeStore.getIndex(this);
        new AlertDialog.Builder(this, android.R.style.Theme_Material_Dialog_Alert)
                .setTitle("Choose Theme")
                .setSingleChoiceItems(ThemeStore.names(), cur, (d, which) -> {
                    ThemeStore.setIndex(this, which);
                    d.dismiss();
                    recreate();
                })
                .setNegativeButton("Cancel", null)
                .show();
    }

    private void showAboutDialog() {
        new AlertDialog.Builder(this, android.R.style.Theme_Material_Dialog_Alert)
                .setTitle("About LitePlay v1.3.0")
                .setMessage("Fast, battery-friendly, bloat-free media player.\nInspired by Next Player.\n\nCreated by Ahmed\nMade with ❤️ in 🇵🇰 Pakistan\n\nGitHub:\n" + ThemeStore.GITHUB_URL)
                .setPositiveButton("Open GitHub", (d, w) -> openGitHub())
                .setNeutralButton("Check Updates", (d, w) -> openUrl(ThemeStore.RELEASES_URL))
                .setNegativeButton("Close", null)
                .show();
    }

    private void openUrl(String url) {
        try {
            startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
        } catch (Exception e) {
            Toast.makeText(this, url, Toast.LENGTH_LONG).show();
        }
    }

    private void openGitHub() {
        openUrl(ThemeStore.GITHUB_URL);
    }

    private TextView makeHeaderChip(String text, int color) {
        TextView tv = new TextView(this);
        tv.setText(text);
        tv.setTextColor(color);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        tv.setTypeface(Typeface.DEFAULT_BOLD);
        tv.setBackground(roundRect(palette.surfaceAlt, palette.border, 8));
        tv.setPadding(dp(10), dp(6), dp(10), dp(6));
        return tv;
    }

    private TextView makeTabChip(String text) {
        TextView tv = new TextView(this);
        tv.setText(text);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        tv.setTypeface(Typeface.DEFAULT_BOLD);
        tv.setGravity(Gravity.CENTER);
        tv.setPadding(dp(8), dp(7), dp(8), dp(7));
        return tv;
    }

    private Button makeActionButton(String text, boolean accent) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextColor(accent ? Color.WHITE : palette.text);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setBackground(roundRect(accent ? palette.accent : palette.surfaceAlt, accent ? palette.accentLight : palette.border, 10));
        return b;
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
