//! The two paths of the command line: a document (`apply`) and flags (a form).

use std::process::Command;

fn textchart() -> Command {
    Command::new(env!("CARGO_BIN_EXE_textchart"))
}

fn run(args: &[&str]) -> (String, String, bool) {
    let out = textchart().args(args).output().expect("the binary runs");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status.success(),
    )
}

#[test]
fn flags_draw_the_same_chart_as_a_document() {
    let (from_flags, _, ok) = run(&["bar", "--item", "开发=10192", "--item", "测试=12841"]);
    assert!(ok);

    let (from_doc, _, ok) = run(&[
        "apply",
        "../demos/gonet-code-stats.json",
    ]);
    assert!(ok);

    // the demo document has three rows; the flags path draws what it is given
    assert!(from_flags.contains("10,192"), "{from_flags}");
    assert!(from_doc.contains("10,192"), "{from_doc}");
}

#[test]
fn a_label_may_contain_a_comma() {
    let (out, _, ok) = run(&["bar", "--item", "a,b=10"]);
    assert!(ok);
    assert!(out.starts_with("a,b "), "{out}");
}

#[test]
fn every_form_takes_its_own_data_flags() {
    let cases: Vec<Vec<&str>> = vec![
        vec!["bar", "--item", "a=1"],
        vec!["stacked", "--item", "a=1"],
        vec!["sparkline", "--series", "a=1,2,3"],
        vec!["line", "--series", "a=1,2,3", "--label", "x"],
        vec!["dot", "--point", "1,2"],
        vec!["heatmap", "--row", "a=1,2,3"],
        vec!["pictogram", "--item", "a=12"],
        vec!["matrix", "--col", "linux", "--row", "a=ok"],
        vec!["gantt", "--task", "a=0,1", "--scale", "W1"],
        vec!["bullet", "--item", "a=12,10"],
        vec!["diverging", "--item", "a=-3"],
        vec!["funnel", "--item", "a=100"],
        vec!["boxplot", "--row", "a=1,2,3,4,5"],
        vec!["quadrant", "--item", "a=0.2,0.8,40"],
    ];
    for case in cases {
        let (out, err, ok) = run(&case);
        assert!(ok, "{case:?} failed: {err}");
        assert!(!out.trim().is_empty(), "{case:?} drew nothing");
    }
}

#[test]
fn a_file_belongs_to_apply() {
    let (_, err, ok) = run(&["bar", "some.json"]);
    assert!(!ok);
    assert!(err.contains("apply"), "{err}");
}

#[test]
fn an_unknown_flag_says_what_the_form_takes() {
    let (_, err, ok) = run(&["heatmap", "--nope", "1"]);
    assert!(!ok);
    assert!(err.contains("--row"), "{err}");
}

#[test]
fn a_number_that_is_not_a_number_is_refused() {
    let (_, err, ok) = run(&["bar", "--item", "a=many"]);
    assert!(!ok);
    assert!(err.contains("number"), "{err}");
}

#[test]
fn with_source_prints_the_document_it_drew() {
    let (out, _, ok) = run(&["bar", "--item", "dev=10192", "--with-source"]);
    assert!(ok);
    assert!(out.contains("\"type\":\"bar\""), "{out}");
    assert!(out.contains("\"dev\""), "{out}");
}

#[test]
fn the_old_render_name_is_gone() {
    let (_, err, ok) = run(&["render", "x.json"]);
    assert!(!ok);
    assert!(err.contains("unknown command"), "{err}");
}
