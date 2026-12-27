package com.liteplay.player;

import android.content.Context;
import android.content.SharedPreferences;
import java.util.ArrayList;
import java.util.List;

/**
 * Lightweight SharedPreferences-backed resume position & recent files store.
 * Zero database overhead, instant read/write.
 */
public final class HistoryStore {
    private static final String PREF = "liteplay_history";
    private static final String KEY_ITEMS = "items_tsv";
    private static final int MAX_ITEMS = 30;

    public static final class Entry {
        public final String uri;
        public final String title;
        public final long positionMs;
        public final long durationMs;

        public Entry(String uri, String title, long positionMs, long durationMs) {
            this.uri = uri;
            this.title = title;
            this.positionMs = positionMs;
            this.durationMs = durationMs;
        }
    }

    private HistoryStore() {}

    public static List<Entry> load(Context ctx) {
        SharedPreferences sp = ctx.getSharedPreferences(PREF, Context.MODE_PRIVATE);
        String raw = sp.getString(KEY_ITEMS, "");
        List<Entry> list = new ArrayList<>();
        if (raw == null || raw.isEmpty()) return list;
        for (String line : raw.split("\n")) {
            String[] parts = line.split("\t", 4);
            if (parts.length < 4) continue;
            try {
                long pos = Long.parseLong(parts[1]);
                long dur = Long.parseLong(parts[2]);
                list.add(new Entry(parts[0], parts[3], Math.max(0, pos), Math.max(0, dur)));
            } catch (NumberFormatException ignored) {}
        }
        return list;
    }

    public static void record(Context ctx, String uri, String title, long posMs, long durMs) {
        if (uri == null || uri.isEmpty()) return;
        List<Entry> list = load(ctx);
        String cleanUri = sanitize(uri);
        String cleanTitle = sanitize(title == null || title.isEmpty() ? "Media" : title);
        long cleanPos = (durMs > 0 && posMs >= (long) (durMs * 0.95)) ? 0 : Math.max(0, posMs);

        for (int i = list.size() - 1; i >= 0; i--) {
            if (list.get(i).uri.equals(cleanUri)) list.remove(i);
        }
        list.add(0, new Entry(cleanUri, cleanTitle, cleanPos, Math.max(0, durMs)));
        while (list.size() > MAX_ITEMS) {
            list.remove(list.size() - 1);
        }
        save(ctx, list);
    }

    public static void clear(Context ctx) {
        ctx.getSharedPreferences(PREF, Context.MODE_PRIVATE).edit().remove(KEY_ITEMS).apply();
    }

    public static long getResumePosition(Context ctx, String uri) {
        if (uri == null) return 0;
        for (Entry e : load(ctx)) {
            if (e.uri.equals(uri)) {
                if (e.positionMs >= 10_000 && (e.durationMs <= 0 || e.positionMs < (long) (e.durationMs * 0.95))) {
                    return e.positionMs;
                }
                return 0;
            }
        }
        return 0;
    }

    private static void save(Context ctx, List<Entry> list) {
        StringBuilder sb = new StringBuilder();
        for (Entry e : list) {
            sb.append(sanitize(e.uri)).append('\t')
              .append(e.positionMs).append('\t')
              .append(e.durationMs).append('\t')
              .append(sanitize(e.title)).append('\n');
        }
        ctx.getSharedPreferences(PREF, Context.MODE_PRIVATE)
           .edit().putString(KEY_ITEMS, sb.toString()).apply();
    }

    private static String sanitize(String s) {
        return s.replace('\t', ' ').replace('\n', ' ').replace('\r', ' ');
    }

    public static String formatTime(long ms) {
        if (ms < 0) ms = 0;
        long total = ms / 1000;
        long h = total / 3600;
        long m = (total % 3600) / 60;
        long s = total % 60;
        if (h > 0) return String.format(java.util.Locale.US, "%d:%02d:%02d", h, m, s);
        return String.format(java.util.Locale.US, "%02d:%02d", m, s);
    }
}
