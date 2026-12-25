//! `textchart` — render a data spec as characters.
//!
//! ```text
//! textchart apply <spec.json>       the document says what to draw
//! textchart <form> [options]        the flags say what to draw
//! textchart validate <spec.json>
//! textchart kinds
//! ```
//!
//! Two paths, one renderer. `apply` reads a document; a form subcommand takes
//! the data as flags, which is what a script wants — no file, no temporary
//! directory. Every form has its own data flags, because every form has its
//! own shape:
//!
//! ```text
//! textchart bar      --item dev=10192 --item test=12841
//! textchart heatmap --row "12-17=0,1,2" --row "18-24=3,2,1"
//! ```

use std::io::Read;
use std::process::ExitCode;

use textchart::cli;
use textchart::render::{self, Options};
use textchart::Spec;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{}", usage());
        return ExitCode::FAILURE;
    }
    match args[0].as_str() {
        "apply" => apply_cmd(&args[1..]),
        "validate" => validate_cmd(&args[1..]),
        "kinds" => {
            println!("{}", textchart::KINDS.join("\n"));
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        form if FORMS.contains(&form) => form_cmd(form, &args[1..]),
        other => {
            eprintln!("unknown command {other:?}\n\n{}", usage());
            ExitCode::FAILURE
        }
    }
}

/// Every form the backend can draw, as a subcommand.
const FORMS: &[&str] = &[
    "bar",
    "stacked",
    "sparkline",
    "line",
    "dot",
    "heatmap",
    "pictogram",
    "matrix",
    "gantt",
    "bullet",
    "diverging",
    "funnel",
    "boxplot",
    "quadrant",
];

fn usage() -> String {
    "textchart — draw data as characters

USAGE
    textchart apply <spec.json>       draw the document (its \"type\" says which shape)
    textchart <form> [options]        draw with flags — the data on the command line
    textchart validate <spec.json>
    textchart kinds

FORMS AND THEIR DATA FLAGS
    bar        --item LABEL=VALUE
    stacked    --item LABEL=VALUE
    diverging  --item LABEL=VALUE
    funnel     --item LABEL=VALUE
    pictogram  --item LABEL=VALUE             --unit N
    bullet     --item LABEL=VALUE,TARGET
    sparkline  --series NAME=V1,V2,…
    line       --series NAME=V1,V2,…           --label NAME
    dot        --point X,Y
    heatmap    --row LABEL=V1,V2,…             --levels N
    matrix     --col NAME --row LABEL=STATE,STATE,…
    gantt      --task LABEL=START,LEN          --scale NAME
    boxplot    --row LABEL=MIN,Q1,MED,Q3,MAX
    quadrant   --item NAME=X,Y,VALUE           --group NAME

OPTIONS (every form)
    --mode block|emoji   block glyphs (safe in code blocks) or emoji (table cells)
    --width N            width of the drawn area, in cells
    --height N           height of a line chart, in rows
    --title TEXT         the caption
    --max N              the upper bound of the value axis
    --no-legend          leave the legend out
    --with-source        append the document, so the data is never lost
    --cell               the bar glyphs only, for a table cell that has
                        its own columns for the label and the numbers
    --mini               the shape only: no value columns, no legend

    textchart <form> --help  lists that form's flags"
        .to_string()
}

/// Read a document from a file, or from stdin when the path is `-`.
fn read_source(path: &str) -> Result<String, String> {
    if path == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| format!("cannot read stdin: {e}"))?;
        return Ok(text);
    }
    std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))
}

/// Draw a document: its own `type` says which shape to draw.
fn apply_cmd(args: &[String]) -> ExitCode {
    let mut path: Option<String> = None;
    let mut opts = Options::default();
    let mut with_source = false;
    let mut width_given = false;
    let mut title: Option<String> = None;
    let mut kind: Option<String> = None;
    let mut max: Option<f64> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" => {
                i += 1;
                opts.mode = match args.get(i).map(|s| s.as_str()) {
                    Some("emoji") | Some("table") => render::Mode::Emoji,
                    Some("block") | None => render::Mode::Block,
                    Some(other) => {
                        eprintln!("unknown mode {other:?} (block or emoji)");
                        return ExitCode::FAILURE;
                    }
                };
            }
            "--width" => {
                i += 1;
                match args.get(i).and_then(|s| s.parse::<usize>().ok()) {
                    Some(w) => {
                        opts.width = w;
                        width_given = true;
                    }
                    None => {
                        eprintln!("--width needs a number");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--height" => {
                i += 1;
                match args.get(i).and_then(|s| s.parse::<usize>().ok()) {
                    Some(h) => opts.height = h,
                    None => {
                        eprintln!("--height needs a number");
                        return ExitCode::FAILURE;
                    }
                };
            }
            "--title" => {
                i += 1;
                title = args.get(i).cloned();
            }
            "--type" => {
                i += 1;
                kind = args.get(i).cloned();
            }
            "--max" => {
                i += 1;
                let v = args.get(i).cloned().unwrap_or_default();
                match v.parse::<f64>() {
                    Ok(n) => max = Some(n),
                    Err(_) => {
                        eprintln!("--max needs a number, got {v:?}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--no-legend" => opts.legend = false,
            "--cell" => opts.cell = true,
            "--mini" => opts.mini = true,
            "--with-source" => with_source = true,
            "--help" | "-h" => {
                println!("{}", apply_usage());
                return ExitCode::SUCCESS;
            }
            other => {
                if other.starts_with("--") {
                    eprintln!("unknown option {other:?}\n\n{}", apply_usage());
                    return ExitCode::FAILURE;
                }
                path = Some(other.to_string());
            }
        }
        i += 1;
    }

    let path = match path {
        Some(p) => p,
        None => {
            eprintln!("apply needs a document\n\n{}", apply_usage());
            return ExitCode::FAILURE;
        }
    };

    let text = match read_source(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut spec = match Spec::parse(&text) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(t) = title {
        spec.title = Some(t);
    }
    if let Some(m) = max {
        spec.max = Some(m);
    }
    if let Some(k) = kind {
        if !textchart::KINDS.contains(&k.as_str()) {
            eprintln!(
                "unknown type {k:?} — this backend draws: {}",
                textchart::KINDS.join(", ")
            );
            return ExitCode::FAILURE;
        }
        spec.kind = k;
    }
    if let Err(e) = spec.validate() {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }

    if let Some(w) = spec.width {
        opts.width = w;
        width_given = true;
    }
    if !width_given && spec.kind == "line" {
        // a line needs room to be a line
        opts.width = 40;
    }
    if opts.cell && spec.width.is_none() {
        // a table cell is narrow, but eight emoji (sixteen cells) still reads
        opts.width = 16;
    }
    if let Some(legend) = spec.legend {
        opts.legend = legend;
    }
    opts.mode = render::mode_of(&spec, &opts);

    let out = render::render(&spec, &opts);
    println!("{out}");
    if with_source {
        println!("data: {}", serde_json::to_string(&spec).unwrap_or_default());
    }
    ExitCode::SUCCESS
}

/// Draw with flags: the data is on the command line.
fn form_cmd(kind: &str, args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", cli::usage_for(kind));
        return ExitCode::SUCCESS;
    }

    let cli = match cli::parse_form(kind, args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let spec = cli.spec;
    let mut opts = cli.opts;
    if let Err(e) = spec.validate() {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }

    if let Some(w) = spec.width {
        opts.width = w;
    } else if spec.kind == "line" {
        opts.width = 40;
    }
    if opts.cell && spec.width.is_none() {
        opts.width = 16;
    }
    if let Some(legend) = spec.legend {
        opts.legend = legend;
    }
    opts.mode = render::mode_of(&spec, &opts);

    let out = render::render(&spec, &opts);
    println!("{out}");
    if cli.with_source {
        println!("data: {}", serde_json::to_string(&spec).unwrap_or_default());
    }
    ExitCode::SUCCESS
}

fn validate_cmd(args: &[String]) -> ExitCode {
    let path = match args.first() {
        Some(p) => p,
        None => {
            eprintln!("validate needs a document");
            return ExitCode::FAILURE;
        }
    };
    let text = match read_source(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    match Spec::parse(&text).and_then(|s| {
        s.validate()?;
        Ok(s)
    }) {
        Ok(spec) => {
            println!("ok: {path} is a valid {} ({})", textchart::SPEC_VERSION, spec.kind);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{path}: {e}");
            ExitCode::FAILURE
        }
    }
}

fn apply_usage() -> String {
    "textchart apply — draw the document

USAGE
    textchart apply [options] <spec.json|->

    The document's \"type\" says which shape to draw. `-` reads stdin.

OPTIONS
    --mode block|emoji   block glyphs (safe in code blocks) or emoji (table cells)
    --width N            width of the drawn area, in cells
    --height N           height of a line chart, in rows
    --type FORM          draw this shape instead of the document's own
    --title TEXT         the caption
    --no-legend          leave the legend out
    --with-source        append the document, so the data is never lost
    --cell               the bar glyphs only, for a table cell
    --mini               the shape only: no value columns, no legend"
        .to_string()
}
