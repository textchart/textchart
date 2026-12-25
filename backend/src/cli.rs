//! Build a spec from command-line flags.
//!
//! The CLI has two paths:
//!
//! ```text
//! textchart apply <file>       the document says what to draw
//! textchart <form> [flags]      the flags say what to draw
//! ```
//!
//! The second path is the one scripts use: no file, no temporary directory,
//! just the data on the command line. Every form has its own data flags,
//! because every form has its own shape:
//!
//! ```text
//! textchart bar      --item dev=10192 --item test=12841
//! textchart heatmap --row "12-17=0,1,2" --row "18-24=3,2,1"
//! textchart gantt    --task "design=0,1" --scale W1 --scale W2
//! ```
//! A value is split at the first `=`; what is left of it is split on commas.
//! So a label may contain commas, and a value may contain them too — as long
//! as the label comes first.

use crate::render::{Mode, Options};
use crate::{Cell, Labeled, QuadItem, Row, Series, Spec, Task};

/// What one command line asks for.
pub struct Cli {
    pub spec: Spec,
    pub opts: Options,
    pub with_source: bool,
}

/// The data flags a form takes, for its help text.
pub fn usage_for(kind: &str) -> String {
    let data = match kind {
        "bar" | "stacked" | "diverging" | "funnel" => "--item LABEL=VALUE",
        "pictogram" => "--item LABEL=VALUE",
        "bullet" => "--item LABEL=VALUE,TARGET",
        "sparkline" | "line" => "--series NAME=V1,V2,…",
        "dot" => "--point X,Y",
        "heatmap" => "--row LABEL=V1,V2,…",
        "matrix" => "--row LABEL=STATE,STATE,…",
        "gantt" => "--task LABEL=START,LEN",
        "boxplot" => "--row LABEL=MIN,Q1,MED,Q3,MAX",
        "quadrant" => "--item NAME=X,Y,VALUE",
        _ => "",
    };
    let mut extra = Vec::new();
    if kind == "pictogram" {
        extra.push("--unit N          what one glyph is worth");
    }
    if kind == "heatmap" {
        extra.push("--levels N        how many shades (1..=4)");
    }
    if kind == "sparkline" || kind == "line" {
        extra.push("--label NAME      an x-axis label (repeatable)");
    }
    if kind == "matrix" {
        extra.push("--col NAME        a column (repeatable)");
    }
    if kind == "gantt" {
        extra.push("--scale NAME      a scale unit (repeatable)");
    }
    if kind == "quadrant" {
        extra.push("--group NAME      a quadrant name (repeatable)");
    }
    let mut out = format!(
        "textchart {kind} — draw {kind}\n\nUSAGE\n    textchart {kind} [options] {data}\n"
    );
    if !extra.is_empty() {
        out.push_str("\nDATA\n");
        for line in extra {
            out.push_str(&format!("    {line}\n"));
        }
    }
    out.push_str(
        "\nOPTIONS\n    --mode block|emoji   block glyphs (code blocks) or emoji (table cells)\n    --width N            width of the drawn area, in cells\n    --height N           height of a line chart, in rows\n    --title TEXT          the caption\n    --max N              the upper bound of the value axis\n    --no-legend          leave the legend out\n    --with-source        append the document, so the data is never lost\n    --cell               the bar glyphs only, for a table cell\n    --mini               the shape only: no value columns, no legend\n",
    );
    out
}

/// Parse the flags of one form into a spec.
pub fn parse_form(kind: &str, args: &[String]) -> Result<Cli, String> {
    let mut spec = Spec {
        kind: kind.to_string(),
        ..Default::default()
    };
    let mut opts = Options::default();
    let mut with_source = false;

    let mut items: Vec<String> = Vec::new();
    let mut rows: Vec<String> = Vec::new();
    let mut series: Vec<String> = Vec::new();
    let mut points: Vec<String> = Vec::new();
    let mut tasks: Vec<String> = Vec::new();
    let mut cols: Vec<String> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let mut groups: Vec<String> = Vec::new();
    let mut scale: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].clone();
        macro_rules! value {
            ($flag:expr) => {{
                i += 1;
                match args.get(i) {
                    Some(v) => v.clone(),
                    None => return Err(format!("{} needs a value", $flag)),
                }
            }};
        }
        match arg.as_str() {
            "--item" => items.push(value!("--item")),
            "--row" => rows.push(value!("--row")),
            "--series" => series.push(value!("--series")),
            "--point" => points.push(value!("--point")),
            "--task" => tasks.push(value!("--task")),
            "--col" => cols.push(value!("--col")),
            "--label" => labels.push(value!("--label")),
            "--group" => groups.push(value!("--group")),
            "--scale" => scale.push(value!("--scale")),
            "--levels" => {
                let v = value!("--levels");
                spec.levels = Some(
                    v.parse::<usize>()
                        .map_err(|_| format!("--levels needs a number, got {v:?}"))?,
                );
            }
            "--unit" => {
                let v = value!("--unit");
                spec.unit = Some(
                    v.parse::<f64>()
                        .map_err(|_| format!("--unit needs a number, got {v:?}"))?,
                );
            }
            "--max" => {
                let v = value!("--max");
                spec.max = Some(
                    v.parse::<f64>()
                        .map_err(|_| format!("--max needs a number, got {v:?}"))?,
                );
            }
            "--title" => spec.title = Some(value!("--title")),
            "--mode" => {
                let v = value!("--mode");
                opts.mode = match v.as_str() {
                    "emoji" | "table" => Mode::Emoji,
                    "block" => Mode::Block,
                    other => return Err(format!("unknown mode {other:?} (block or emoji)")),
                };
            }
            "--width" => {
                let v = value!("--width");
                opts.width = v
                    .parse::<usize>()
                    .map_err(|_| format!("--width needs a number, got {v:?}"))?;
            }
            "--height" => {
                let v = value!("--height");
                opts.height = v
                    .parse::<usize>()
                    .map_err(|_| format!("--height needs a number, got {v:?}"))?;
            }
            "--no-legend" => opts.legend = false,
            "--cell" => opts.cell = true,
            "--mini" => opts.mini = true,
            "--with-source" => with_source = true,
            other if other.starts_with("--") => {
                return Err(format!(
                    "unknown option {other:?}\n\n{}",
                    usage_for(kind)
                ));
            }
            other => {
                return Err(format!(
                    "unexpected argument {other:?} — files go through `textchart apply <file>`\n\n{}",
                    usage_for(kind)
                ));
            }
        }
        i += 1;
    }

    match kind {
        "bar" | "stacked" | "diverging" | "funnel" => {
            spec.data = Some(items.iter().map(|s| labeled(s)).collect::<Result<_, _>>()?);
        }
        "pictogram" => {
            spec.rows = Some(
                items
                    .iter()
                    .map(|s| {
                        let item = labeled(s)?;
                        Ok(Row {
                            label: item.label,
                            value: Some(item.value),
                            values: None,
                            target: None,
                            min: None,
                            q1: None,
                            med: None,
                            q3: None,
                            max: None,
                        })
                    })
                    .collect::<Result<Vec<Row>, String>>()?,
            );
        }
        "bullet" => {
            spec.rows = Some(
                items
                    .iter()
                    .map(|s| {
                        let (label, rest) = split(s)?;
                        let mut parts = rest.split(',');
                        let value = number(parts.next().unwrap_or(""), "value")?;
                        let target = match parts.next() {
                            Some(t) => number(t, "target")?,
                            None => {
                                return Err(format!(
                                    "--item {s:?} needs a value and a target (LABEL=VALUE,TARGET)"
                                ))
                            }
                        };
                        Ok(Row {
                            label,
                            value: Some(value),
                            values: None,
                            target: Some(target),
                            min: None,
                            q1: None,
                            med: None,
                            q3: None,
                            max: None,
                        })
                    })
                    .collect::<Result<Vec<Row>, String>>()?,
            );
        }
        "sparkline" | "line" => {
            spec.series = Some(
                series
                    .iter()
                    .map(|s| {
                        let (name, rest) = split(s)?;
                        let values = numbers(&rest)?;
                        Ok(Series {
                            name: Some(name),
                            values,
                        })
                    })
                    .collect::<Result<Vec<Series>, String>>()?,
            );
            if !labels.is_empty() {
                spec.labels = Some(labels);
            }
        }
        "dot" => {
            spec.points = Some(
                points
                    .iter()
                    .map(|s| {
                        let mut parts = s.split(',');
                        let x = number(parts.next().unwrap_or(""), "x")?;
                        let y = number(parts.next().unwrap_or(""), "y")?;
                        Ok(vec![x, y])
                    })
                    .collect::<Result<Vec<Vec<f64>>, String>>()?,
            );
        }
        "heatmap" => {
            spec.rows = Some(
                rows
                    .iter()
                    .map(|s| {
                        let (label, rest) = split(s)?;
                        Ok(Row {
                            label,
                            value: None,
                            values: Some(numbers(&rest)?),
                            target: None,
                            min: None,
                            q1: None,
                            med: None,
                            q3: None,
                            max: None,
                        })
                    })
                    .collect::<Result<Vec<Row>, String>>()?,
            );
        }
        "matrix" => {
            if cols.is_empty() {
                return Err("matrix needs at least one --col".to_string());
            }
            let mut cells: Vec<Vec<Cell>> = Vec::new();
            let mut row_labels: Vec<String> = Vec::new();
            for r in &rows {
                let (label, rest) = split(r)?;
                row_labels.push(label.clone());
                let states: Vec<Cell> = rest.split(',').map(|s| Cell::Text(s.trim().to_string())).collect();
                if states.len() != cols.len() {
                    return Err(format!(
                        "row {label:?} has {} states but there are {} columns",
                        states.len(),
                        cols.len()
                    ));
                }
                cells.push(states);
            }
            spec.cols = Some(cols);
            spec.rows = Some(
                row_labels
                    .into_iter()
                    .map(|label| Row {
                        label,
                        value: None,
                        values: None,
                        target: None,
                        min: None,
                        q1: None,
                        med: None,
                        q3: None,
                        max: None,
                    })
                    .collect(),
            );
            spec.cells = Some(cells);
        }
        "gantt" => {
            spec.tasks = Some(
                tasks
                    .iter()
                    .map(|s| {
                        let (label, rest) = split(s)?;
                        let mut parts = rest.split(',');
                        let start = number(parts.next().unwrap_or(""), "start")? as usize;
                        let len = number(parts.next().unwrap_or(""), "len")? as usize;
                        Ok(Task {
                            label,
                            start,
                            len,
                            tentative: false,
                        })
                    })
                    .collect::<Result<Vec<Task>, String>>()?,
            );
            if scale.is_empty() {
                return Err("gantt needs at least one --scale".to_string());
            }
            spec.scale = Some(scale);
        }
        "boxplot" => {
            spec.rows = Some(
                rows
                    .iter()
                    .map(|s| {
                        let (label, rest) = split(s)?;
                        let mut parts = rest.split(',');
                        let mut next = |what: &str| -> Result<f64, String> {
                            match parts.next() {
                                Some(v) => number(v, what),
                                None => Err(format!(
                                    "--row {s:?} needs five numbers (LABEL=MIN,Q1,MED,Q3,MAX)"
                                )),
                            }
                        };
                        Ok(Row {
                            label,
                            value: None,
                            values: None,
                            target: None,
                            min: Some(next("min")?),
                            q1: Some(next("q1")?),
                            med: Some(next("med")?),
                            q3: Some(next("q3")?),
                            max: Some(next("max")?),
                        })
                    })
                    .collect::<Result<Vec<Row>, String>>()?,
            );
        }
        "quadrant" => {
            spec.items = Some(
                items
                    .iter()
                    .map(|s| {
                        let (name, rest) = split(s)?;
                        let mut parts = rest.split(',');
                        let x = number(parts.next().unwrap_or(""), "x")?;
                        let y = number(parts.next().unwrap_or(""), "y")?;
                        let value = match parts.next() {
                            Some(v) => Some(number(v, "value")?),
                            None => None,
                        };
                        Ok(QuadItem { name, x, y, value })
                    })
                    .collect::<Result<Vec<QuadItem>, String>>()?,
            );
            if !groups.is_empty() {
                spec.groups = Some(
                    groups
                        .into_iter()
                        .map(|name| crate::Group { name })
                        .collect(),
                );
            }
        }
        other => return Err(format!("unknown form {other:?}")),
    }

    Ok(Cli {
        spec,
        opts,
        with_source,
    })
}

/// Split "LABEL=REST" at the first `=`.
fn split(s: &str) -> Result<(String, String), String> {
    match s.split_once('=') {
        Some((label, rest)) => Ok((label.trim().to_string(), rest.trim().to_string())),
        None => Err(format!("{s:?} needs an `=` — LABEL=VALUE")),
    }
}

fn labeled(s: &str) -> Result<Labeled, String> {
    let (label, rest) = split(s)?;
    let value = number(&rest, "value")?;
    Ok(Labeled { label, value })
}

fn number(s: &str, what: &str) -> Result<f64, String> {
    let t = s.trim();
    t.parse::<f64>()
        .map_err(|_| format!("{what} must be a number, got {t:?}"))
}

fn numbers(s: &str) -> Result<Vec<f64>, String> {
    s.split(',')
        .map(|v| number(v, "value"))
        .collect::<Result<Vec<f64>, String>>()
}
