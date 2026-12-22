//! The ASCII line chart.
//!
//! Ported from [guptarohit/asciigraph](https://github.com/guptarohit/asciigraph)
//! (MIT), which is itself a port of the original JavaScript `asciichart`.
//! We did not write this from scratch: a hand-rolled line chart is uglier
//! than the algorithm and its numbers are off — that was the lesson.
//!
//! The port keeps the algorithm (interpolation, the grid, the box-drawing
//! transitions) and drops what we do not need: colours, gradients, legends,
//! the x axis.

/// The box-drawing characters a line is drawn with.
pub struct CharSet {
    pub horizontal: &'static str,
    pub vertical: &'static str,
    pub arc_down_right: &'static str,
    pub arc_down_left: &'static str,
    pub arc_up_right: &'static str,
    pub arc_up_left: &'static str,
    pub end_cap: &'static str,
    pub start_cap: &'static str,
}

pub const DEFAULT_CHARSET: CharSet = CharSet {
    horizontal: "─",
    vertical: "│",
    arc_down_right: "╭",
    arc_down_left: "╮",
    arc_up_right: "╰",
    arc_up_left: "╯",
    end_cap: "╴",
    start_cap: "╶",
};

pub struct LineOptions {
    /// How many columns the plot itself takes.
    pub width: usize,
    /// How many rows the plot takes. Zero means "as many as the range needs".
    pub height: usize,
    /// How many columns the y axis labels are given.
    pub offset: usize,
    /// Digits after the decimal point on the y axis. None means "work it out".
    pub precision: Option<usize>,
    pub caption: Option<String>,
}

impl Default for LineOptions {
    fn default() -> Self {
        LineOptions {
            width: 40,
            height: 0,
            offset: 3,
            precision: None,
            caption: None,
        }
    }
}

/// Round half away from zero, like the original.
fn round(input: f64) -> f64 {
    if input.is_nan() {
        return f64::NAN;
    }
    let sign = if input < 0.0 { -1.0 } else { 1.0 };
    let input = input.abs();
    let rounded = if input - input.floor() >= 0.5 {
        input.ceil()
    } else {
        input.floor()
    };
    rounded * sign
}

/// How many rows a range of this size wants.
fn calculate_height(interval: f64) -> usize {
    if interval >= 1.0 {
        return interval as usize;
    }
    let scale_factor = 10f64.powf(interval.log10().floor());
    let scaled_delta = interval / scale_factor;
    if scaled_delta < 2.0 {
        scaled_delta.ceil() as usize
    } else {
        scaled_delta.floor() as usize
    }
}

/// Stretch the data to `fit_count` columns by interpolating between the
/// points, the way the original does.
fn interpolate_array(data: &[f64], fit_count: usize) -> Vec<f64> {
    if fit_count <= 1 || data.is_empty() {
        return data.to_vec();
    }
    let mut out = Vec::with_capacity(fit_count);
    out.push(data[0]);
    let spring_factor = (data.len() - 1) as f64 / (fit_count - 1) as f64;
    for i in 1..fit_count.saturating_sub(1) {
        let spring = i as f64 * spring_factor;
        let before = spring.floor();
        let after = spring.ceil();
        let at_point = spring - before;
        let b = data[before as usize];
        let a = data[(after as usize).min(data.len() - 1)];
        out.push(b + (a - b) * at_point);
    }
    out.push(data[data.len() - 1]);
    out
}

fn min_max(values: &[f64]) -> (f64, f64) {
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
    (min, max)
}

/// Draw one or more series as an ASCII line chart.
pub fn plot(series: &[Vec<f64>], opts: &LineOptions) -> String {
    if series.is_empty() || series.iter().all(|s| s.is_empty()) {
        return String::new();
    }

    let mut data: Vec<Vec<f64>> = series.to_vec();
    let mut len_max = data.iter().map(|s| s.len()).max().unwrap_or(0);

    if opts.width > 0 {
        for s in data.iter_mut() {
            while s.len() < len_max {
                s.push(f64::NAN);
            }
            *s = interpolate_array(s, opts.width);
        }
        len_max = opts.width;
    }

    let mut minimum = f64::INFINITY;
    let mut maximum = f64::NEG_INFINITY;
    for s in &data {
        let (lo, hi) = min_max(s);
        if lo < minimum {
            minimum = lo;
        }
        if hi > maximum {
            maximum = hi;
        }
    }
    let interval = (maximum - minimum).abs();

    let mut height = opts.height;
    if height == 0 {
        height = calculate_height(interval);
    }
    let offset = if opts.offset == 0 { 3 } else { opts.offset };

    let ratio = if interval != 0.0 {
        height as f64 / interval
    } else {
        1.0
    };
    let min2 = round(minimum * ratio);
    let max2 = round(maximum * ratio);
    let int_min2 = min2 as i64;
    let int_max2 = max2 as i64;

    let rows = (int_max2 - int_min2).unsigned_abs() as usize;
    let width = len_max + offset;

    let mut plot: Vec<Vec<String>> = vec![vec![" ".to_string(); width]; rows + 1];

    // the y axis labels: how many digits they need
    let mut precision = opts.precision.unwrap_or(2);
    let mut log_maximum = maximum.abs().max(minimum.abs()).log10();
    if minimum == 0.0 && maximum == 0.0 {
        log_maximum = -1.0;
    }
    if log_maximum < 0.0 {
        if log_maximum.fract() != 0.0 {
            precision += log_maximum.abs() as usize;
        } else {
            precision += (log_maximum.abs() - 1.0) as usize;
        }
    } else if log_maximum > 2.0 && opts.precision.is_none() {
        precision = 0;
    }

    let max_num_length = format!("{:.*}", precision, maximum).chars().count();
    let min_num_length = format!("{:.*}", precision, minimum).chars().count();
    let max_width = max_num_length.max(min_num_length);

    // the value of each row
    let mut magnitudes: Vec<f64> = Vec::with_capacity(rows + 1);
    for y in int_min2..int_max2 + 1 {
        let magnitude = if rows > 0 && interval > 0.0 {
            maximum - ((y - int_min2) as f64) * interval / rows as f64
        } else if interval == 0.0 {
            minimum
        } else {
            y as f64
        };
        magnitudes.push(magnitude);
    }

    // the axis and its labels
    for (w, magnitude) in magnitudes.iter().enumerate() {
        let label = format!("{:>width$.prec$}", magnitude, width = max_width + 1, prec = precision);
        let h = offset.saturating_sub(label.chars().count());
        plot[w][h] = label;
        plot[w][offset - 1] = "┤".to_string();
    }

    // the series
    let charset = &DEFAULT_CHARSET;
    for s in &data {
        if s.is_empty() {
            continue;
        }
        let mut y0 = 0i64;
        if !s[0].is_nan() {
            y0 = round(s[0] * ratio) as i64 - int_min2;
            plot[(rows as i64 - y0) as usize][offset - 1] = "┼".to_string();
        }

        for x in 0..s.len().saturating_sub(1) {
            let d0 = s[x];
            let d1 = s[x + 1];

            if d0.is_nan() && d1.is_nan() {
                continue;
            }
            if d1.is_nan() {
                y0 = round(d0 * ratio) as i64 - int_min2;
                plot[(rows as i64 - y0) as usize][x + offset] = charset.end_cap.to_string();
                continue;
            }
            if d0.is_nan() {
                let y1 = round(d1 * ratio) as i64 - int_min2;
                plot[(rows as i64 - y1) as usize][x + offset] = charset.start_cap.to_string();
                continue;
            }

            y0 = round(d0 * ratio) as i64 - int_min2;
            let y1 = round(d1 * ratio) as i64 - int_min2;

            if y0 == y1 {
                plot[(rows as i64 - y0) as usize][x + offset] = charset.horizontal.to_string();
            } else if y0 > y1 {
                // the line goes down from here to the next point
                plot[(rows as i64 - y1) as usize][x + offset] = charset.arc_up_right.to_string();
                plot[(rows as i64 - y0) as usize][x + offset] = charset.arc_down_left.to_string();
                for y in (y1 + 1)..y0 {
                    plot[(rows as i64 - y) as usize][x + offset] = charset.vertical.to_string();
                }
            } else {
                // the line goes up from here to the next point
                plot[(rows as i64 - y1) as usize][x + offset] = charset.arc_down_right.to_string();
                plot[(rows as i64 - y0) as usize][x + offset] = charset.arc_up_left.to_string();
                for y in (y0 + 1)..y1 {
                    plot[(rows as i64 - y) as usize][x + offset] = charset.vertical.to_string();
                }
            }
        }
    }

    // join the rows, dropping the trailing spaces
    let mut out = String::new();
    for (h, row) in plot.iter().enumerate() {
        if h != 0 {
            out.push('\n');
        }
        let last = row.iter().rposition(|c| c != " ").unwrap_or(0);
        for cell in &row[..=last] {
            out.push_str(cell);
        }
    }

    // the caption, centred under the plot
    if let Some(caption) = &opts.caption {
        if !caption.is_empty() {
            let left_pad = offset + max_width;
            out.push('\n');
            out.push_str(&" ".repeat(left_pad));
            let width = crate::render::display_width(caption);
            if width < len_max {
                out.push_str(&" ".repeat((len_max - width) / 2));
            }
            out.push_str(caption);
        }
    }

    out
}
