package com.liteplay.player;

import java.io.BufferedReader;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;

/**
 * Fast, zero-dependency SRT and WebVTT subtitle parser with binary-search lookup.
 */
public final class SubtitleParser {
    public static final class Cue {
        public final long startMs;
        public final long endMs;
        public final String text;

        public Cue(long startMs, long endMs, String text) {
            this.startMs = startMs;
            this.endMs = endMs;
            this.text = text;
        }
    }

    private final List<Cue> cues = new ArrayList<>();

    public static SubtitleParser parse(InputStream in) {
        SubtitleParser parser = new SubtitleParser();
        try (BufferedReader br = new BufferedReader(new InputStreamReader(in, StandardCharsets.UTF_8))) {
            String line;
            long start = -1, end = -1;
            StringBuilder text = new StringBuilder();
            while ((line = br.readLine()) != null) {
                line = line.replace("\uFEFF", "").trim();
                if (line.isEmpty()) {
                    if (start >= 0 && text.length() > 0) {
                        parser.cues.add(new Cue(start, end, stripTags(text.toString().trim())));
                    }
                    start = -1;
                    end = -1;
                    text.setLength(0);
                    continue;
                }
                if (line.equalsIgnoreCase("WEBVTT") || line.startsWith("NOTE")) {
                    continue;
                }
                if (line.contains("-->")) {
                    String[] parts = line.split("-->");
                    if (parts.length == 2) {
                        start = parseTimestamp(parts[0].trim());
                        String rhs = parts[1].trim().split("\\s+")[0];
                        end = parseTimestamp(rhs);
                        text.setLength(0);
                    }
                } else if (start >= 0) {
                    if (text.length() > 0) text.append('\n');
                    text.append(line);
                }
            }
            if (start >= 0 && text.length() > 0) {
                parser.cues.add(new Cue(start, end, stripTags(text.toString().trim())));
            }
        } catch (Exception ignored) {}

        Collections.sort(parser.cues, Comparator.comparingLong(c -> c.startMs));
        return parser;
    }

    public int size() {
        return cues.size();
    }

    public String cueAt(long posMs) {
        if (cues.isEmpty()) return "";
        int lo = 0, hi = cues.size() - 1;
        int best = -1;
        while (lo <= hi) {
            int mid = (lo + hi) >>> 1;
            if (cues.get(mid).startMs <= posMs) {
                best = mid;
                lo = mid + 1;
            } else {
                hi = mid - 1;
            }
        }
        if (best >= 0) {
            Cue c = cues.get(best);
            if (posMs >= c.startMs && posMs <= c.endMs) {
                return c.text;
            }
        }
        return "";
    }

    private static long parseTimestamp(String s) {
        try {
            s = s.replace(',', '.');
            String[] parts = s.split(":");
            long h = 0, m = 0;
            double sec;
            if (parts.length == 3) {
                h = Long.parseLong(parts[0]);
                m = Long.parseLong(parts[1]);
                sec = Double.parseDouble(parts[2]);
            } else if (parts.length == 2) {
                m = Long.parseLong(parts[0]);
                sec = Double.parseDouble(parts[1]);
            } else {
                return 0;
            }
            return (h * 3600 + m * 60) * 1000 + Math.round(sec * 1000.0);
        } catch (Exception e) {
            return 0;
        }
    }

    private static String stripTags(String s) {
        return s.replaceAll("<[^>]+>", "").replaceAll("\\{[^}]+\\}", "");
    }
}
