//! The character backends: a spec in, a drawing out.
//!
//! Two glyph sets. `block` is safe in a code block — block elements and box
//! drawing only, all of them the same width. `emoji` is for table cells, where
//! the table does the aligning and emoji may be a different width from one
//! font to the next.

use crate::line::{self, LineOptions};
use crate::{Cell, Labeled, Row, Spec, Task};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Block,
    Emoji,
}

impl Mode {
    fn parse(s: &str) -> Mode {
        match s {
            "emoji" | "table" => Mode::Emoji,
            _ => Mode::Block,
        }
    }
}

const BLOCK_CATEGORIES: &[&str] = &["█", "▓", "▒", "░", "▉", "▊", "▋", "▌", "▍", "▎", "▏"];
const EMOJI_CATEGORIES: &[&str] = &["🟦", "🟩", "🟨", "🟧", "🟥", "🟪", "🟫", "⬜"];
const SPARK: &[&str] = &["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];

pub struct Options {
    pub mode: Mode,
    pub width: usize,
    pub legend: bool,
    /// Output only the bar glyphs, for a table cell that has its own columns
    /// for the label and the numbers.
    pub cell: bool,
    /// Output the shape only: no value columns, no legend. For an index of
    /// forms, where the numbers live in the section below.
    pub mini: bool,
    /// How many rows a line chart takes. Zero means "as many as it needs".
    pub height: usize,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            mode: Mode::Block,
            width: 24,
            legend: true,
            cell: false,
            mini: false,
            height: 0,
        }
    }
}

// ---------------------------------------------------------------- helpers

pub fn display_width(s: &str) -> usize {
    s.width()
}

pub fn pad_right(s: &str, width: usize) -> String {
    let w = display_width(s);
    if w >= width {
        s.to_string()
    } else {
        format!("{s}{}", " ".repeat(width - w))
    }
}

pub fn pad_left(s: &str, width: usize) -> String {
    let w = display_width(s);
    if w >= width {
        s.to_string()
    } else {
        format!("{}{s}", " ".repeat(width - w))
    }
}

/// A number with thousands separators and no trailing zeros.
pub fn fmt_num(v: f64) -> String {
    let rounded = (v * 100.0).round() / 100.0;
    if rounded == rounded.trunc() {
        let n = rounded.abs() as u64;
        let mut out = String::new();
        for (i, c) in n.to_string().chars().enumerate() {
            if i > 0 && (n.to_string().len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(c);
        }
        if rounded < 0.0 {
            format!("-{out}")
        } else {
            out
        }
    } else {
        let s = format!("{rounded:.2}");
        let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
        s
    }
}

fn pct(part: f64, whole: f64) -> String {
    if whole == 0.0 {
        return "0%".into();
    }
    let p = part / whole * 100.0;
    if (p - p.round()).abs() < 0.05 {
        format!("{}%", p.round() as i64)
    } else {
        format!("{p:.1}%")
    }
}

fn category_glyph(mode: Mode, i: usize) -> &'static str {
    let set = match mode {
        Mode::Block => BLOCK_CATEGORIES,
        Mode::Emoji => EMOJI_CATEGORIES,
    };
    set[i % set.len()]
}

fn filled(mode: Mode) -> &'static str {
    match mode {
        Mode::Block => "█",
        Mode::Emoji => "🟦",
    }
}

fn empty(mode: Mode) -> &'static str {
    match mode {
        Mode::Block => "░",
        Mode::Emoji => "⬜",
    }
}

/// Share of a total, as a bar of `width` cells. A non-zero value always gets
/// at least one cell — a share too small to see is still a share.
fn bar_cells(value: f64, max: f64, width: usize) -> usize {
    if value <= 0.0 || max <= 0.0 {
        return 0;
    }
    let raw = (value / max * width as f64).round() as usize;
    raw.clamp(1, width)
}

/// How wide the drawn area is, in glyphs.
///
/// An emoji takes two cells, so in emoji mode the area is half as many glyphs
/// — the same visual width — and the shape is printed last, where its width
/// cannot push any column out of alignment.
fn shape_width(opts: &Options) -> usize {
    match opts.mode {
        Mode::Block => opts.width,
        Mode::Emoji => (opts.width / 2).max(4),
    }
}

fn spark_glyph(v: f64, min: f64, max: f64) -> &'static str {
    if max <= min {
        return SPARK[0];
    }
    let idx = ((v - min) / (max - min) * (SPARK.len() - 1) as f64).round() as usize;
    SPARK[idx.min(SPARK.len() - 1)]
}

// ---------------------------------------------------------------- entry point

pub fn render(spec: &Spec, opts: &Options) -> String {
    match spec.kind.as_str() {
        "bar" => render_bar(spec, opts),
        "stacked" => render_stacked(spec, opts),
        "sparkline" => render_sparkline(spec, opts),
        "dot" => render_dot(spec, opts),
        "heatmap" => render_heatmap(spec, opts),
        "pictogram" => render_pictogram(spec, opts),
        "matrix" => render_matrix(spec, opts),
        "gantt" => render_gantt(spec, opts),
        "bullet" => render_bullet(spec, opts),
        "diverging" => render_diverging(spec, opts),
        "funnel" => render_funnel(spec, opts),
        "boxplot" => render_boxplot(spec, opts),
        "line" => render_line(spec, opts),
        "quadrant" => render_quadrant(spec, opts),
        other => format!("unknown type {other:?}"),
    }
}

// ---------------------------------------------------------------- line

/// The ASCII line chart. The algorithm is ported from asciigraph; the numbers
/// live in the source document, so the y axis is the scale and the values
/// come with `--with-source`.
fn render_line(spec: &Spec, opts: &Options) -> String {
    let series = spec.series.as_ref().unwrap();
    let data: Vec<Vec<f64>> = series.iter().map(|s| s.values.clone()).collect();
    let lopts = LineOptions {
        width: opts.width,
        height: opts.height,
        offset: 3,
        precision: None,
        caption: spec.title.clone(),
    };
    line::plot(&data, &lopts)
}

// ---------------------------------------------------------------- bar

fn render_bar(spec: &Spec, opts: &Options) -> String {
    let data = spec.data.as_ref().unwrap();
    let total: f64 = data.iter().map(|d| d.value).sum();
    // a bar can be measured against the largest value (a ranking) or against
    // the total (a share) — the number beside it has to mean the same thing
    let max = spec.max.unwrap_or_else(|| {
        if spec.basis.as_deref() == Some("total") {
            total
        } else {
            data.iter()
                .map(|d| d.value.abs())
                .fold(0.0f64, |a, b| if b > a { b } else { a })
        }
    });
    let label_w = data.iter().map(|d| display_width(&d.label)).max().unwrap_or(0);
    let mut out = String::new();

    let width = shape_width(opts);
    for d in data.iter() {
        let cells = bar_cells(d.value, max, width);
        // one colour for the whole chart: the label says which row this is, so
        // a colour per row would only be decoration nobody can decode
        let mark = filled(opts.mode);
        let bar = format!(
            "{}{}",
            mark.repeat(cells),
            empty(opts.mode).repeat(width - cells)
        );
        if opts.cell {
            out.push_str(&bar);
            out.push('\n');
            continue;
        }
        let share = if data.len() > 1 { total } else { max };
        if opts.mini {
            out.push_str(&format!("{} {}\n", pad_right(&d.label, label_w), bar));
            continue;
        }
        if opts.mode == Mode::Emoji {
            out.push_str(&format!(
                "{} {} {} {}\n",
                pad_right(&d.label, label_w),
                pad_left(&fmt_num(d.value), 10),
                pad_left(&pct(d.value, share), 7),
                bar
            ));
            continue;
        }
        out.push_str(&format!(
            "{} {} {} {}\n",
            pad_right(&d.label, label_w),
            bar,
            pad_left(&fmt_num(d.value), 10),
            pad_left(&pct(d.value, share), 7)
        ));
    }
    out.trim_end().to_string()
}

// ---------------------------------------------------------------- stacked

fn render_stacked(spec: &Spec, opts: &Options) -> String {
    let data = spec.data.as_ref().unwrap();
    let total: f64 = data.iter().map(|d| d.value).sum();
    let width = shape_width(opts).max(data.len());
    let mut bar = String::new();
    for (i, d) in data.iter().enumerate() {
        let cells = bar_cells(d.value, total, width);
        bar.push_str(&category_glyph(opts.mode, i).repeat(cells));
    }
    let mut out = String::new();
    out.push_str(&format!("{bar}\n"));
    if opts.legend && !opts.mini {
        let legend: Vec<String> = data
            .iter()
            .enumerate()
            .map(|(i, d)| {
                format!(
                    "{} {} {} {}",
                    category_glyph(opts.mode, i),
                    d.label,
                    pct(d.value, total),
                    fmt_num(d.value)
                )
            })
            .collect();
        out.push_str(&format!("legend: {}\n", legend.join(" · ")));
    }
    out.trim_end().to_string()
}

// ---------------------------------------------------------------- sparkline

fn render_sparkline(spec: &Spec, opts: &Options) -> String {
    let series = spec.series.as_ref().unwrap();
    let label_w = series
        .iter()
        .map(|s| display_width(s.name.as_deref().unwrap_or("")))
        .max()
        .unwrap_or(0);
    let mut out = String::new();
    for s in series {
        let (min, max) = extent(&s.values);
        let spark: String = s.values.iter().map(|v| spark_glyph(*v, min, max)).collect();
        if opts.mini {
            out.push_str(&format!(
                "{} {}\n",
                pad_right(s.name.as_deref().unwrap_or(""), label_w),
                spark
            ));
            continue;
        }
        let last = s.values.last().copied().unwrap_or(0.0);
        out.push_str(&format!(
            "{} {} {}  [{} – {}]\n",
            pad_right(s.name.as_deref().unwrap_or(""), label_w),
            spark,
            pad_left(&fmt_num(last), 10),
            fmt_num(min),
            fmt_num(max)
        ));
    }
    out.trim_end().to_string()
}

fn extent(values: &[f64]) -> (f64, f64) {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for v in values {
        if *v < min {
            min = *v;
        }
        if *v > max {
            max = *v;
        }
    }
    if values.is_empty() {
        (0.0, 0.0)
    } else {
        (min, max)
    }
}

// ---------------------------------------------------------------- dot plot

/// A scatter plot of discrete points. Nothing is connected: the points are
/// measurements, and a line between them would be a claim the data does not
/// make.
fn render_dot(spec: &Spec, opts: &Options) -> String {
    let points = spec.points.as_ref().unwrap();
    let height = 8usize;
    let width = opts.width.max(20);
    let xs: Vec<f64> = points.iter().map(|p| p[0]).collect();
    let ys: Vec<f64> = points.iter().map(|p| p[1]).collect();
    let (x_min, x_max) = extent(&xs);
    let (y_min, y_max) = extent(&ys);
    let mut grid = vec![vec![' '; width]; height];

    for p in points {
        let fx = if x_max > x_min {
            (p[0] - x_min) / (x_max - x_min)
        } else {
            0.5
        };
        let fy = if y_max > y_min {
            (p[1] - y_min) / (y_max - y_min)
        } else {
            0.5
        };
        let col = ((fx * (width - 1) as f64).round() as usize).min(width - 1);
        let row = (((1.0 - fy) * (height - 1) as f64).round() as usize).min(height - 1);
        grid[row][col] = '●';
    }

    let gutter = 8;
    let mut out = String::new();
    for (r, row) in grid.iter().enumerate() {
        let frac = 1.0 - r as f64 / (height - 1) as f64;
        let value = y_min + frac * (y_max - y_min);
        let label = if r == 0 || r == height - 1 {
            pad_left(&fmt_num(value), gutter)
        } else {
            " ".repeat(gutter)
        };
        out.push_str(&format!("{label}│{}\n", row.iter().collect::<String>()));
    }
    let axis = format!("{}└{}", " ".repeat(gutter), "─".repeat(width));
    out.push_str(&axis);
    out.push('\n');
    out.push_str(&format!(
        "{} {}",
        " ".repeat(gutter),
        format!("{:<w$}{}", fmt_num(x_min), fmt_num(x_max), w = width / 2)
    ));
    out.trim_end().to_string()
}

// ---------------------------------------------------------------- heatmap

fn render_heatmap(spec: &Spec, opts: &Options) -> String {
    let rows = spec.rows.as_ref().unwrap();
    let levels = spec.levels.unwrap_or(4).max(1);
    let label_w = rows.iter().map(|r| display_width(&r.label)).max().unwrap_or(0);
    let mut out = String::new();
    for r in rows {
        let values = r.values.clone().unwrap_or_default();
        let cells: String = values
            .iter()
            .map(|v| match opts.mode {
                Mode::Block => heat_glyph(*v, levels).to_string(),
                Mode::Emoji => heat_emoji(*v, levels).to_string(),
            })
            .collect();
        out.push_str(&format!("{} {}\n", pad_right(&r.label, label_w), cells));
    }
    if opts.legend {
        let mut legend = Vec::new();
        for l in 1..=levels {
            legend.push(format!(
                "{} {}",
                match opts.mode {
                    Mode::Block => heat_glyph(l as f64, levels),
                    Mode::Emoji => heat_emoji(l as f64, levels),
                },
                l
            ));
        }
        out.push_str(&format!("legend: {}\n", legend.join(" · ")));
    }
    out.trim_end().to_string()
}

/// The shade of one heatmap cell.
///
/// Always the block shades, in both modes: a heat scale has to be monotone,
/// and the only emoji ramp available is a rainbow. The block shades are one
/// hue, light to dark, and one cell wide everywhere.
fn heat_glyph(level: f64, levels: usize) -> &'static str {
    const SHADES: [&str; 5] = ["\u{b7}", "\u{2591}", "\u{2592}", "\u{2593}", "\u{2588}"];
    let l = level.round().max(0.0) as usize;
    if l == 0 {
        return SHADES[0];
    }
    // one shade per level, so two levels never collapse into one glyph
    let idx = ((l as f64 / levels as f64) * (SHADES.len() - 1) as f64).ceil() as usize;
    SHADES[idx.clamp(1, SHADES.len() - 1)]
}

/// The emoji version of a heat cell. Emoji has no ramp of one hue, so this is
/// a rainbow — which is exactly the cost the emoji version carries.
fn heat_emoji(level: f64, levels: usize) -> &'static str {
    const RAMP: [&str; 5] = ["\u{2b1c}", "\u{1f7e6}", "\u{1f7e9}", "\u{1f7e8}", "\u{1f7e7}"];
    let l = level.round().max(0.0) as usize;
    if l == 0 {
        return RAMP[0];
    }
    let idx = ((l as f64 / levels as f64) * (RAMP.len() - 1) as f64).ceil() as usize;
    RAMP[idx.clamp(1, RAMP.len() - 1)]
}

// ---------------------------------------------------------------- pictogram

fn render_pictogram(spec: &Spec, opts: &Options) -> String {
    let rows = spec.rows.as_ref().unwrap();
    let max = rows
        .iter()
        .map(|r| r.value.unwrap_or(0.0))
        .fold(0.0f64, |a, b| if b > a { b } else { a });
    let unit = spec.unit.unwrap_or_else(|| nice_unit(max / 8.0));
    let glyph = match opts.mode {
        Mode::Block => "█",
        Mode::Emoji => "🟩",
    };
    let label_w = rows.iter().map(|r| display_width(&r.label)).max().unwrap_or(0);
    let mut out = String::new();
    for r in rows {
        let value = r.value.unwrap_or(0.0);
        let n = if unit > 0.0 {
            (value / unit).round() as usize
        } else {
            0
        };
        if opts.mini {
            out.push_str(&format!(
                "{} {}\n",
                pad_right(&r.label, label_w),
                glyph.repeat(n.min(24))
            ));
            continue;
        }
        if opts.mode == Mode::Emoji {
            out.push_str(&format!(
                "{} {} {}\n",
                pad_right(&r.label, label_w),
                pad_left(&fmt_num(value), 10),
                glyph.repeat(n.min(24))
            ));
            continue;
        }
        out.push_str(&format!(
            "{} {} {}\n",
            pad_right(&r.label, label_w),
            glyph.repeat(n.min(24)),
            pad_left(&fmt_num(value), 10)
        ));
    }
    if opts.legend && !opts.mini {
        out.push_str(&format!("legend: 1 {glyph} = {}\n", fmt_num(unit)));
    }
    out.trim_end().to_string()
}

/// Round up to the next 1, 2, 5 or 10 times a power of ten.
fn nice_unit(v: f64) -> f64 {
    if v <= 0.0 {
        return 1.0;
    }
    let mag = 10f64.powf(v.log10().floor());
    for m in [1.0, 2.0, 5.0, 10.0] {
        if v <= m * mag {
            return m * mag;
        }
    }
    10.0 * mag
}

// ---------------------------------------------------------------- matrix

fn render_matrix(spec: &Spec, opts: &Options) -> String {
    let rows = spec.rows.as_ref().unwrap();
    let cols = spec.cols.as_ref().unwrap();
    let cells = spec.cells.as_ref().unwrap();
    let glyph = |c: &Cell| match (opts.mode, c.state()) {
        (Mode::Emoji, 2) => "\u{2705}",
        (Mode::Emoji, 1) => "\u{26a0}\u{fe0f}",
        (Mode::Emoji, 0) => "\u{274c}",
        (Mode::Emoji, _) => "\u{2754}",
        (_, 2) => "✓",
        (_, 1) => "▲",
        (_, 0) => "✗",
        (_, _) => "?",
    };
    let label_w = rows.iter().map(|r| display_width(&r.label)).max().unwrap_or(0);
    let col_w = cols.iter().map(|c| display_width(c)).max().unwrap_or(0).max(1);

    let mut out = String::new();
    out.push_str(&format!(
        "{} {}\n",
        pad_right("", label_w),
        cols.iter()
            .map(|c| pad_left(c, col_w))
            .collect::<Vec<_>>()
            .join(" ")
    ));
    for (r, row) in rows.iter().enumerate() {
        let cells = cells.get(r).cloned().unwrap_or_default();
        let line: Vec<String> = cols
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let c = cells.get(i).cloned().unwrap_or(Cell::Text("?".into()));
                pad_left(&glyph(&c), col_w)
            })
            .collect();
        out.push_str(&format!("{} {}\n", pad_right(&row.label, label_w), line.join(" ")));
    }
    if opts.legend {
        out.push_str(match opts.mode {
            Mode::Emoji => "legend: \u{2705} ok · \u{26a0}\u{fe0f} warn · \u{274c} no\n",
            Mode::Block => "legend: ✓ ok · ▲ warn · ✗ no\n",
        });
    }
    out.trim_end().to_string()
}

// ---------------------------------------------------------------- gantt

fn render_gantt(spec: &Spec, opts: &Options) -> String {
    let tasks = spec.tasks.as_ref().unwrap();
    let scale = spec.scale.as_ref().unwrap();
    let unit = 3usize; // cells per scale unit
    let label_w = tasks.iter().map(|t| display_width(&t.label)).max().unwrap_or(0);
    let span = scale.len();

    // a task without a fixed date does not get drawn: putting an undecided
    // date on a chart makes it look decided
    let (fixed, tentative): (Vec<&Task>, Vec<&Task>) = tasks.iter().partition(|t| !t.tentative);

    let mut out = String::new();
    if opts.mode == Mode::Emoji {
        // one emoji is two cells, so a slot is two cells wide and the scale
        // label has to fit in two of them
        let header: Vec<String> = scale
            .iter()
            .map(|s| {
                let mut head = String::new();
                for c in s.chars() {
                    if display_width(&head) + c.width().unwrap_or(1) > 2 {
                        break;
                    }
                    head.push(c);
                }
                format!("{head:<2}")
            })
            .collect();
        out.push_str(&format!("{} {}\n", pad_right("", label_w), header.join(" ")));
        for t in &fixed {
            let mut line = String::new();
            for u in 0..span {
                let covered = u >= t.start && u < t.start + t.len;
                line.push_str(if covered { "🟦" } else { "⬜" });
                line.push(' ');
            }
            out.push_str(&format!("{} {}\n", pad_right(&t.label, label_w), line.trim_end()));
        }
    } else {
        // the header and the bars share one slot width, or the ticks drift off
        let slot = unit + 1;
        let header: Vec<String> = scale
            .iter()
            .map(|s| {
                let head: String = s.chars().take(unit).collect();
                format!("{head:<slot$}")
            })
            .collect();
        out.push_str(&format!("{} {}\n", pad_right("", label_w), header.join("")));

        for t in &fixed {
            let mut line = String::new();
            for u in 0..span {
                let covered = u >= t.start && u < t.start + t.len;
                line.push_str(if covered { "███" } else { "   " });
                line.push(' ');
            }
            out.push_str(&format!("{} {}\n", pad_right(&t.label, label_w), line.trim_end()));
        }
    }
    if !tentative.is_empty() {
        out.push_str(&format!(
            "skipped {} entr{} without a fixed date\n",
            tentative.len(),
            if tentative.len() == 1 { "y" } else { "ies" }
        ));
    }
    let _ = opts;
    out.trim_end().to_string()
}

// ---------------------------------------------------------------- bullet

fn render_bullet(spec: &Spec, opts: &Options) -> String {
    let rows = spec.rows.as_ref().unwrap();
    let max = spec.max.unwrap_or_else(|| {
        rows.iter()
            .map(|r| r.value.unwrap_or(0.0).max(r.target.unwrap_or(0.0)))
            .fold(0.0f64, |a, b| if b > a { b } else { a })
    });
    let label_w = rows.iter().map(|r| display_width(&r.label)).max().unwrap_or(0);
    let mut out = String::new();
    let width = shape_width(opts);
    for r in rows {
        let value = r.value.unwrap_or(0.0);
        let target = r.target.unwrap_or(0.0);
        let cells = bar_cells(value, max, width);
        let target_at = bar_cells(target, max, width).saturating_sub(1);
        let full = if opts.mode == Mode::Emoji { "🟦" } else { "█" };
        let rest = if opts.mode == Mode::Emoji { "⬜" } else { "░" };
        let mut bar: Vec<String> = vec![full.to_string(); cells];
        if target_at < bar.len() {
            bar[target_at] = "▏".to_string();
        } else if target_at < width {
            bar.push("▏".to_string());
        }
        while bar.len() < width {
            bar.push(rest.to_string());
        }
        let bar = bar.join("");
        if opts.mini {
            out.push_str(&format!("{} {}\n", pad_right(&r.label, label_w), bar));
            continue;
        }
        if opts.mode == Mode::Emoji {
            out.push_str(&format!(
                "{} {}  target {}  max {} {}\n",
                pad_right(&r.label, label_w),
                pad_left(&fmt_num(value), 8),
                fmt_num(target),
                fmt_num(max),
                bar
            ));
            continue;
        }
        out.push_str(&format!(
            "{} {} {}  target {}  max {}\n",
            pad_right(&r.label, label_w),
            bar,
            pad_left(&fmt_num(value), 8),
            fmt_num(target),
            fmt_num(max)
        ));
    }
    out.trim_end().to_string()
}

// ---------------------------------------------------------------- diverging

fn render_diverging(spec: &Spec, opts: &Options) -> String {
    let data = spec.data.as_ref().unwrap();
    let max = spec
        .max
        .unwrap_or_else(|| data.iter().map(|d| d.value.abs()).fold(0.0f64, |a, b| if b > a { b } else { a }));
    let half = (shape_width(opts) / 2).max(4);
    let label_w = data.iter().map(|d| display_width(&d.label)).max().unwrap_or(0);
    let mut out = String::new();
    for d in data {
        let cells = bar_cells(d.value.abs(), max, half);
        // both bars grow away from the zero line in the middle: a negative
        // bar ends at the line, it does not start at the left edge
        let bar = match opts.mode {
            Mode::Emoji => {
                // the empty side is an empty square, not a space: an emoji is
                // two cells wide, so spaces would move the zero line
                let left = if d.value < 0.0 {
                    format!("{}{}", "⬜".repeat(half - cells), "🟥".repeat(cells))
                } else {
                    "⬜".repeat(half)
                };
                let right = if d.value >= 0.0 {
                    format!("{}{}", "🟦".repeat(cells), "⬜".repeat(half - cells))
                } else {
                    "⬜".repeat(half)
                };
                format!("{left}│{right}")
            }
            Mode::Block => format!(
                "{}│{}",
                if cells > 0 && d.value < 0.0 {
                    format!(
                        "{}◀{}",
                        " ".repeat(half - cells),
                        "█".repeat(cells.saturating_sub(1))
                    )
                } else {
                    " ".repeat(half)
                },
                if cells > 0 && d.value >= 0.0 {
                    format!("{}{}", "█".repeat(cells), "░".repeat(half - cells))
                } else {
                    " ".repeat(half)
                }
            ),
        };
        if opts.mini {
            out.push_str(&format!("{} {}\n", pad_right(&d.label, label_w), bar));
            continue;
        }
        if opts.mode == Mode::Emoji {
            out.push_str(&format!(
                "{} {} {}\n",
                pad_right(&d.label, label_w),
                pad_left(&fmt_num(d.value), 8),
                bar
            ));
            continue;
        }
        out.push_str(&format!(
            "{} {} {}\n",
            pad_right(&d.label, label_w),
            bar,
            pad_left(&fmt_num(d.value), 8)
        ));
    }
    out.trim_end().to_string()
}

// ---------------------------------------------------------------- funnel

fn render_funnel(spec: &Spec, opts: &Options) -> String {
    let data = spec.data.as_ref().unwrap();
    let top = data.first().map(|d| d.value).unwrap_or(0.0);
    let label_w = data.iter().map(|d| display_width(&d.label)).max().unwrap_or(0);
    let mut out = String::new();
    for d in data {
        let cells = bar_cells(d.value, top, opts.width);
        if opts.mini {
            out.push_str(&format!(
                "{} {}\n",
                pad_right(&d.label, label_w),
                "█".repeat(cells)
            ));
            continue;
        }
        if opts.mode == Mode::Emoji {
            out.push_str(&format!(
                "{} {} {}\n",
                pad_right(&d.label, label_w),
                pad_left(&pct(d.value, top), 7),
                "🟦".repeat(cells)
            ));
            continue;
        }
        out.push_str(&format!(
            "{} {} {}\n",
            pad_right(&d.label, label_w),
            "█".repeat(cells),
            pad_left(&pct(d.value, top), 7)
        ));
    }
    out.trim_end().to_string()
}

// ---------------------------------------------------------------- box plot

fn render_boxplot(spec: &Spec, opts: &Options) -> String {
    let rows = spec.rows.as_ref().unwrap();
    let label_w = rows.iter().map(|r| display_width(&r.label)).max().unwrap_or(0);
    let mut out = String::new();
    for r in rows {
        let min = r.min.unwrap_or(0.0);
        let q1 = r.q1.unwrap_or(min);
        let med = r.med.unwrap_or((q1 + r.q3.unwrap_or(q1)) / 2.0);
        let q3 = r.q3.unwrap_or(q1);
        let max = r.max.unwrap_or(q3);
        let span = if max > min { max - min } else { 1.0 };
        let at = |v: f64| (((v - min) / span) * (opts.width - 1) as f64).round() as usize;
        let (i_min, i_q1, i_med, i_q3, i_max) = (
            at(min),
            at(q1),
            at(med),
            at(q3),
            at(max),
        );
        let mut cells: Vec<char> = vec!['─'; opts.width];
        for c in cells.iter_mut().take(i_q3.max(i_q1) + 1).skip(i_q1) {
            *c = '█';
        }
        if i_med < cells.len() {
            cells[i_med] = '▮';
        }
        if i_min < cells.len() {
            cells[i_min] = '├';
        }
        if i_max < cells.len() {
            cells[i_max] = '┤';
        }
        out.push_str(&format!(
            "{} {}  min {}  q1 {}  med {}  q3 {}  max {}\n",
            pad_right(&r.label, label_w),
            cells.into_iter().collect::<String>(),
            fmt_num(min),
            fmt_num(q1),
            fmt_num(med),
            fmt_num(q3),
            fmt_num(max)
        ));
    }
    out.trim_end().to_string()
}

// ---------------------------------------------------------------- helpers used by tests

pub fn render_labeled(data: &[Labeled], opts: &Options) -> String {
    let spec = Spec {
        spec: None,
        kind: "bar".into(),
        title: None,
        data: Some(data.to_vec()),
        labels: None,
        series: None,
        points: None,
        rows: None,
        cols: None,
        cells: None,
        tasks: None,
        items: None,
        groups: None,
        scale: None,
        max: None,
        basis: None,
        height: None,
        unit: None,
        levels: None,
        width: None,
        mode: None,
        legend: None,
    };
    render(&spec, opts)
}

pub fn render_tasks(tasks: &[Task], scale: &[String], opts: &Options) -> String {
    let spec = Spec {
        spec: None,
        kind: "gantt".into(),
        title: None,
        data: None,
        labels: None,
        series: None,
        points: None,
        rows: None,
        cols: None,
        cells: None,
        tasks: Some(tasks.to_vec()),
        items: None,
        groups: None,
        scale: Some(scale.to_vec()),
        max: None,
        basis: None,
        height: None,
        unit: None,
        levels: None,
        width: None,
        mode: None,
        legend: None,
    };
    render(&spec, opts)
}

pub fn render_row_rows(rows: &[Row], opts: &Options) -> String {
    let spec = Spec {
        spec: None,
        kind: "pictogram".into(),
        title: None,
        data: None,
        labels: None,
        series: None,
        points: None,
        rows: Some(rows.to_vec()),
        cols: None,
        cells: None,
        tasks: None,
        items: None,
        groups: None,
        scale: None,
        max: None,
        basis: None,
        height: None,
        unit: None,
        levels: None,
        width: None,
        mode: None,
        legend: None,
    };
    render(&spec, opts)
}

pub fn mode_of(spec: &Spec, opts: &Options) -> Mode {
    match &spec.mode {
        Some(m) => Mode::parse(m),
        None => opts.mode,
    }
}

pub fn char_width(c: char) -> usize {
    c.width().unwrap_or(0)
}

// ---------------------------------------------------------------- quadrant

/// The symbols an item can be marked with, so two items in the same cell are
/// still told apart.
const QUAD_SYMBOLS: &[&str] = &["●", "◆", "▲", "■", "★", "◉"];

/// How wide a quadrant chart is allowed to get before the labels all move
/// below it.
fn quadrant_width_limit() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|c| c.parse::<usize>().ok())
        .filter(|c| *c >= 40)
        .unwrap_or(100)
}

/// The colour block for an item: one shade per rank of its value.
fn quad_block(rank: usize, total: usize, mode: Mode) -> String {
    const BLOCK: [&str; 4] = ["░", "▒", "▓", "█"];
    const EMOJI: [&str; 4] = ["🟦", "🟩", "🟨", "🟧"];
    if total <= 1 {
        return match mode {
            Mode::Block => BLOCK[2].to_string(),
            Mode::Emoji => EMOJI[2].to_string(),
        };
    }
    let idx = (((rank + 1) * BLOCK.len()) / total).clamp(1, BLOCK.len()) - 1;
    match mode {
        Mode::Block => BLOCK[idx].to_string(),
        Mode::Emoji => EMOJI[idx].to_string(),
    }
}

/// A quadrant chart: two axes, items placed by where they sit, and every
/// label on the side its quadrant faces — above for the top left, left for
/// the bottom left, below for the bottom right, right for the top right.
///
/// When the chart would not fit the width, every label moves below it.
fn render_quadrant(spec: &Spec, opts: &Options) -> String {
    let items = spec.items.as_ref().unwrap();
    let cols = spec.width.unwrap_or(15).max(4);
    let rows = spec.height.unwrap_or(9).max(3);
    let cell_w = match opts.mode {
        Mode::Block => 2,
        Mode::Emoji => 3,
    };
    let grid_w = cols * cell_w;

    // where every item sits, and how big it is
    let mut ranked: Vec<(usize, &crate::QuadItem)> = items.iter().enumerate().collect();
    ranked.sort_by(|a, b| {
        a.1.value
            .unwrap_or(0.0)
            .partial_cmp(&b.1.value.unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // the grid: one cell per position, holding the block and the symbol
    let mut cells: Vec<Vec<Option<(String, String)>>> = vec![vec![None; cols]; rows];
    let mut placed: Vec<Placed> = Vec::new();
    for (rank, (_, item)) in ranked.iter().enumerate() {
        let col = ((item.x.clamp(0.0, 1.0) * (cols - 1) as f64).round() as usize).min(cols - 1);
        let row = (((1.0 - item.y.clamp(0.0, 1.0)) * (rows - 1) as f64).round() as usize).min(rows - 1);
        let block = quad_block(rank, ranked.len(), opts.mode);
        let symbol = QUAD_SYMBOLS[rank % QUAD_SYMBOLS.len()].to_string();
        cells[row][col] = Some((block, symbol.clone()));
        placed.push(Placed {
            name: item.name.clone(),
            col,
            row,
            symbol,
            quadrant: quadrant_of(item.x, item.y),
        });
    }

    // the labels, by the side their quadrant faces
    let mut top: Vec<(usize, &str)> = Vec::new();
    let mut left: Vec<(usize, &str)> = Vec::new();
    let mut right: Vec<(usize, &str)> = Vec::new();
    let mut bottom: Vec<(usize, &str)> = Vec::new();
    for p in &placed {
        match p.quadrant {
            Quadrant::TopLeft => top.push((p.col, p.name.as_str())),
            Quadrant::BottomLeft => left.push((p.row, p.name.as_str())),
            Quadrant::BottomRight => bottom.push((p.col, p.name.as_str())),
            Quadrant::TopRight => right.push((p.row, p.name.as_str())),
        }
    }

    let left_w = left.iter().map(|(_, n)| display_width(n)).max().unwrap_or(0);
    let right_w = right.iter().map(|(_, n)| display_width(n)).max().unwrap_or(0);
    let total_w = left_w + 1 + grid_w + 1 + right_w;

    let mut out = String::new();

    // too wide for the screen: every label goes below the chart
    if total_w > quadrant_width_limit() {
        out.push_str(&quadrant_frame_top(&placed, &groups_at(spec), cols, grid_w, cell_w));
        for r in 0..rows {
            out.push('│');
            out.push_str(&quadrant_row(&cells[r], cols, cell_w, r, rows, &placed));
            out.push('│');
            out.push('\n');
        }
        out.push_str(&quadrant_frame_bottom(cols, grid_w));
        out.push('\n');
        for p in &placed {
            out.push_str(&format!("{} {}\n", p.symbol, p.name));
        }
        return out.trim_end().to_string();
    }

    // the labels above the chart
    if !top.is_empty() {
        let mut line = vec![vec![' '; grid_w]; top.len()];
        for (i, (col, name)) in top.iter().enumerate() {
            let start = col * cell_w;
            let text: Vec<char> = name.chars().collect();
            for (j, c) in text.iter().enumerate() {
                if start + j < grid_w {
                    line[i][start + j] = *c;
                }
            }
        }
        for l in &line {
            out.push_str(&format!("{}{}\n", " ".repeat(left_w + 1), l.iter().collect::<String>()));
        }
    }

    // the chart itself
    out.push_str(&format!(
        "{}{}\n",
        " ".repeat(left_w + 1),
        quadrant_border(cols, grid_w, '┌', '─', '┐')
    ));
    for r in 0..rows {
        let mut line = String::new();
        // the label on the left, at the row of its item
        if let Some((_, name)) = left.iter().find(|(row, _)| *row == r) {
            line.push_str(&pad_left(name, left_w));
        } else {
            line.push_str(&" ".repeat(left_w));
        }
        line.push('│');
        line.push_str(&quadrant_row(&cells[r], cols, cell_w, r, rows, &placed));
        line.push('│');
        // the label on the right, at the row of its item
        if let Some((_, name)) = right.iter().find(|(row, _)| *row == r) {
            line.push_str(&format!(" {}", name));
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out.push_str(&format!(
        "{}{}\n",
        " ".repeat(left_w + 1),
        quadrant_border(cols, grid_w, '└', '─', '┘')
    ));

    // the labels below the chart
    if !bottom.is_empty() {
        let mut line = vec![vec![' '; grid_w]; bottom.len()];
        for (i, (col, name)) in bottom.iter().enumerate() {
            let start = col * cell_w;
            let text: Vec<char> = name.chars().collect();
            for (j, c) in text.iter().enumerate() {
                if start + j < grid_w {
                    line[i][start + j] = *c;
                }
            }
        }
        for l in &line {
            out.push_str(&format!("{}{}\n", " ".repeat(left_w + 1), l.iter().collect::<String>()));
        }
    }

    out.trim_end().to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Quadrant {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

fn quadrant_of(x: f64, y: f64) -> Quadrant {
    match (x >= 0.5, y >= 0.5) {
        (false, true) => Quadrant::TopLeft,
        (true, true) => Quadrant::TopRight,
        (false, false) => Quadrant::BottomLeft,
        (true, false) => Quadrant::BottomRight,
    }
}

struct Placed {
    name: String,
    col: usize,
    row: usize,
    symbol: String,
    quadrant: Quadrant,
}

fn groups_at(spec: &Spec) -> Vec<String> {
    spec.groups
        .as_ref()
        .map(|g| g.iter().map(|x| x.name.clone()).collect())
        .unwrap_or_default()
}

/// One row of the grid: the cells, with the axes in the middle.
fn quadrant_row(
    row: &[Option<(String, String)>],
    cols: usize,
    cell_w: usize,
    r: usize,
    rows: usize,
    placed: &[Placed],
) -> String {
    let mid_col = cols / 2;
    let mid_row = rows / 2;
    let mut out = String::new();
    for c in 0..cols {
        // the axes: a vertical line in the middle, a horizontal one too.
        // every cell is exactly cell_w wide, axes included
        if c == mid_col && r != mid_row {
            out.push('│');
            for _ in 1..cell_w {
                out.push(' ');
            }
        } else if r == mid_row && c != mid_col {
            for _ in 0..cell_w {
                out.push('─');
            }
        } else if r == mid_row && c == mid_col {
            out.push('┼');
            for _ in 1..cell_w {
                out.push(' ');
            }
        } else if let Some((block, symbol)) = &row[c] {
            out.push_str(block);
            out.push_str(symbol);
            // pad the cell to its width
            let used = display_width(block) + display_width(symbol);
            for _ in used..cell_w {
                out.push(' ');
            }
        } else {
            for _ in 0..cell_w {
                out.push(' ');
            }
        }
    }
    let _ = placed;
    out
}

fn quadrant_border(cols: usize, grid_w: usize, left: char, mid: char, right: char) -> String {
    let mut out = String::new();
    out.push(left);
    let mid_at = (cols / 2) * 2;
    for i in 0..grid_w {
        out.push(if i == mid_at { mid } else { '─' });
    }
    out.push(right);
    out
}

fn quadrant_frame_top(
    _placed: &[Placed],
    _groups: &[String],
    cols: usize,
    grid_w: usize,
    _cell_w: usize,
) -> String {
    format!("{}\n", quadrant_border(cols, grid_w, '┌', '─', '┐'))
}

fn quadrant_frame_bottom(cols: usize, grid_w: usize) -> String {
    quadrant_border(cols, grid_w, '└', '─', '┘')
}
