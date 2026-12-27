package com.liteplay.player;

import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Color;

public final class ThemeStore {
    public static final String GITHUB_URL = "https://github.com/Ahmad-Ali-AK/LitePlay-/";
    public static final String RELEASES_URL = "https://github.com/Ahmad-Ali-AK/LitePlay-/releases";
    private static final String PREF = "liteplay_prefs";
    private static final String KEY_THEME = "theme_index";

    public static final class Palette {
        public final String name;
        public final int bg;
        public final int surface;
        public final int surfaceAlt;
        public final int border;
        public final int text;
        public final int textMuted;
        public final int accent;
        public final int accentLight;

        Palette(String name, String bg, String surface, String surfaceAlt, String border,
                String text, String textMuted, String accent, String accentLight) {
            this.name = name;
            this.bg = Color.parseColor(bg);
            this.surface = Color.parseColor(surface);
            this.surfaceAlt = Color.parseColor(surfaceAlt);
            this.border = Color.parseColor(border);
            this.text = Color.parseColor(text);
            this.textMuted = Color.parseColor(textMuted);
            this.accent = Color.parseColor(accent);
            this.accentLight = Color.parseColor(accentLight);
        }
    }

    public static final Palette[] THEMES = {
            new Palette("Pure Black (OLED)", "#000000", "#050507", "#0E0E12", "#1C1C22",
                    "#F0F2F7", "#8A8F98", "#FF7A1A", "#FF9A47"),
            new Palette("Midnight (Default)", "#0F1014", "#171820", "#20222C", "#262936",
                    "#F0F2F7", "#8E96A8", "#FF7A1A", "#FF9A47"),
            new Palette("Pakistan Emerald", "#08120C", "#0D1C13", "#152B1D", "#1D3826",
                    "#E8F5EC", "#8DB89D", "#0F9D58", "#4ADE80"),
            new Palette("Ocean Blue", "#0B1017", "#121923", "#1B2533", "#223042",
                    "#E6EEF8", "#8DA2BC", "#2F9EFF", "#66B8FF"),
            new Palette("Daylight", "#F3F4F7", "#FFFFFF", "#E8EBF1", "#D5DAE3",
                    "#1D222C", "#5B6475", "#E66400", "#CC5600"),
    };

    private ThemeStore() {}

    public static int getIndex(Context ctx) {
        SharedPreferences sp = ctx.getSharedPreferences(PREF, Context.MODE_PRIVATE);
        int idx = sp.getInt(KEY_THEME, 0);
        return (idx >= 0 && idx < THEMES.length) ? idx : 0;
    }

    public static void setIndex(Context ctx, int idx) {
        if (idx < 0 || idx >= THEMES.length) idx = 0;
        ctx.getSharedPreferences(PREF, Context.MODE_PRIVATE).edit().putInt(KEY_THEME, idx).apply();
    }

    public static Palette current(Context ctx) {
        return THEMES[getIndex(ctx)];
    }

    public static String[] names() {
        String[] out = new String[THEMES.length];
        for (int i = 0; i < THEMES.length; i++) out[i] = THEMES[i].name;
        return out;
    }
}
