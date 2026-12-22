//! `textchart` — render a data spec as characters.
//!
//!     textchart render spec.json [--mode block|emoji] [--width N] [--cell] [--with-source]
//!     textchart validate spec.json
//!     textchart kinds

use std::process::ExitCode;

use textchart::render::{self, Options};
use textchart::Spec;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{}", usage());
        return ExitCode::FAILURE;
    }
    match args[0].as_str() {
        "render" => render_cmd(&args[1..]),
        "validate" => validate_cmd(&args[1..]),
        "kinds" => {
            println!("{}", textchart::KINDS.join("\n"));
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown command {other:?}\n\n{}", usage());
            ExitCode::FAILURE
        }
    }
}

fn usage() -> String {
    "textchart — render a data spec as characters

USAGE
    textchart render <spec.json> [options]
    textchart validate <spec.json>
    textchart kinds

OPTIONS
    --mode block|emoji   glyph set: block (safe in code blocks) or emoji (table cells)
    --width N            width of the drawn area, in cells
    --no-legend          leave the legend out
    --with-source        append the source document, so the data is never lost
    --cell               print the bar glyphs only, for a table cell that has
                         its own columns for the label and the numbers
    --mini               print the shape only: no value columns, no legend"
        .to_string()
}

fn read_spec(path: &str) -> Result<(Spec, String), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let spec = Spec::parse(&text)?;
    Ok((spec, text))
}

fn render_cmd(args: &[String]) -> ExitCode {
    let mut path: Option<&str> = None;
    let mut opts = Options::default();
    let mut with_source = false;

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
                    Some(w) => opts.width = w,
                    None => {
                        eprintln!("--width needs a number");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--no-legend" => opts.legend = false,
            "--cell" => opts.cell = true,
            "--mini" => opts.mini = true,
            "--with-source" => with_source = true,
            other => {
                if other.starts_with("--") {
                    eprintln!("unknown option {other:?}");
                    return ExitCode::FAILURE;
                }
                path = Some(other);
            }
        }
        i += 1;
    }

    let path = match path {
        Some(p) => p,
        None => {
            eprintln!("render needs a spec file\n\n{}", usage());
            return ExitCode::FAILURE;
        }
    };

    let (spec, source) = match read_spec(path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    if let Some(w) = spec.width {
        opts.width = w;
    }
    if opts.cell && spec.width.is_none() {
        // a table cell is narrow, but eight emoji (sixteen cells) still reads
        opts.width = 16;
    }
    if let Some(legend) = spec.legend {
        opts.legend = legend;
    }
    opts.mode = render::mode_of(&spec, &opts);

    let mut out = render::render(&spec, &opts);
    if with_source {
        let compact: serde_json::Value =
            serde_json::from_str(&source).unwrap_or(serde_json::Value::Null);
        out.push_str("\ndata: ");
        out.push_str(&serde_json::to_string(&compact).unwrap_or_default());
    }
    println!("{out}");
    ExitCode::SUCCESS
}

fn validate_cmd(args: &[String]) -> ExitCode {
    let path = match args.first() {
        Some(p) => p,
        None => {
            eprintln!("validate needs a spec file");
            return ExitCode::FAILURE;
        }
    };
    match read_spec(path) {
        Ok((spec, _)) => {
            println!("ok: {path} is a valid {} ({})", textchart::SPEC_VERSION, spec.kind);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{path}: {e}");
            ExitCode::FAILURE
        }
    }
}
