use textchart::render::{display_width, render, Options};
use textchart::Spec;

/// Parse and check a document the way the CLI does.
fn parse(json: &str) -> Result<Spec, String> {
    let spec = Spec::parse(json)?;
    spec.validate()?;
    Ok(spec)
}

fn draw(json: &str) -> String {
    let spec = parse(json).expect("spec parses");
    render(&spec, &Options::default())
}

fn draw_emoji(json: &str) -> String {
    let spec = parse(json).expect("spec parses");
    let opts = Options {
        mode: textchart::render::Mode::Emoji,
        ..Options::default()
    };
    render(&spec, &opts)
}

#[test]
fn bar_carries_value_and_share() {
    let out = draw(
        r#"{"type":"bar","data":[{"label":"开发","value":10192},{"label":"测试","value":12841},{"label":"构建","value":697}]}"#,
    );
    assert!(out.contains("10,192"), "{out}");
    assert!(out.contains("42.9%"), "{out}");
    assert!(out.contains("2.9%"), "{out}");
}

#[test]
fn a_share_too_small_to_see_still_gets_a_cell() {
    let out = draw(r#"{"type":"bar","width":10,"data":[{"label":"a","value":1000},{"label":"b","value":1}]}"#);
    let b_line = out.lines().nth(1).unwrap();
    assert!(b_line.contains('█'), "{out}");
}

#[test]
fn columns_line_up_when_labels_are_wide() {
    // "开发" is two cells wide in a monospace font, "ab" is two as well;
    // the value column must start at the same place for both
    let out = draw(r#"{"type":"bar","data":[{"label":"开发","value":10},{"label":"ab","value":20}]}"#);
    let starts: Vec<usize> = out
        .lines()
        .map(|l| display_width(l.split_whitespace().nth(1).map(|_| l).unwrap_or(l)))
        .collect();
    assert_eq!(starts.len(), 2);
    let value_at = |line: &str| {
        let idx = line
            .char_indices()
            .find(|(_, c)| c.is_ascii_digit())
            .map(|(i, _)| i)
            .unwrap_or(0);
        display_width(&line[..idx])
    };
    assert_eq!(
        value_at(out.lines().next().unwrap()),
        value_at(out.lines().nth(1).unwrap())
    );
}

#[test]
fn sparkline_has_one_glyph_per_point() {
    let out = draw(r#"{"type":"sparkline","series":[{"name":"a","values":[1,2,3,4,5,6,7,8]}]}"#);
    let glyphs: String = out
        .lines()
        .next()
        .unwrap()
        .chars()
        .filter(|c| "▁▂▃▄▅▆▇█".contains(*c))
        .collect();
    assert_eq!(glyphs.chars().count(), 8, "{out}");
}

#[test]
fn heatmap_levels_do_not_collapse_into_one_glyph() {
    let out = draw(
        r#"{"type":"heatmap","levels":4,"rows":[{"label":"a","values":[0,1,2,3,4]}]}"#,
    );
    let legend = out.lines().last().unwrap();
    let glyphs: Vec<&str> = legend
        .split(" · ")
        .filter_map(|part| part.split(' ').next())
        .collect();
    let mut unique = glyphs.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), glyphs.len(), "legend repeats a glyph: {legend}");
}

#[test]
fn stacked_bar_legend_names_every_share() {
    let out = draw(
        r#"{"type":"stacked","data":[{"label":"a","value":1},{"label":"b","value":3}]}"#,
    );
    assert!(out.contains("legend:"), "{out}");
    assert!(out.contains("a 25%"), "{out}");
    assert!(out.contains("b 75%"), "{out}");
}

#[test]
fn discrete_points_are_not_connected() {
    let out = draw(r#"{"type":"dot","points":[[1,1],[2,4],[3,9]]}"#);
    // the axis is a rule, the plot area must not be
    for line in out.lines().filter(|l| !l.contains('└')) {
        assert!(!line.contains('─'), "a scatter plot must not draw lines:\n{out}");
    }
    assert!(out.contains('●'), "{out}");
}

#[test]
fn gantt_leaves_room_for_the_scale_header() {
    let out = draw(
        r#"{"type":"gantt","scale":["W1","W2"],"tasks":[{"label":"x","start":0,"len":1}]}"#,
    );
    assert!(out.lines().count() == 2, "{out}");
    assert!(out.lines().next().unwrap().contains("W1"), "{out}");
}

#[test]
fn emoji_mode_uses_one_colour_for_the_whole_chart() {
    // a colour per row would be decoration nobody can decode: the label says
    // which row this is
    let out = draw_emoji(r#"{"type":"bar","data":[{"label":"a","value":1},{"label":"b","value":2}]}"#);
    assert!(out.contains('🟦'), "{out}");
    for other in ['🟩', '🟨', '🟥'] {
        assert!(!out.contains(other), "one colour per chart: {out}");
    }
}

#[test]
fn a_gantt_with_a_wide_scale_label_does_not_panic() {
    let out = draw(r#"{"type":"gantt","scale":["开发","测试"],"tasks":[{"label":"x","start":0,"len":1}]}"#);
    assert!(out.contains("开发"), "{out}");
}

#[test]
fn a_task_without_a_fixed_date_is_not_drawn() {
    let out = draw(
        r#"{"type":"gantt","scale":["W1"],"tasks":[{"label":"定了","start":0,"len":1},{"label":"没定","start":0,"len":1,"tentative":true}]}"#,
    );
    assert!(out.contains("定了"), "{out}");
    assert!(!out.contains("没定"), "an undecided date must not be drawn:\n{out}");
    assert!(out.contains("skipped"), "{out}");
}

#[test]
fn a_heatmap_with_more_levels_than_shades_is_refused() {
    let err = parse(r#"{"type":"heatmap","levels":8,"rows":[{"label":"a","values":[1]}]}"#).unwrap_err();
    assert!(err.contains("levels"), "{err}");
}

#[test]
fn a_heatmap_scale_is_one_hue() {
    let out = draw(r#"{"type":"heatmap","levels":4,"rows":[{"label":"a","values":[0,1,2,3,4]}]}"#);
    for glyph in ["🟦", "🟩", "🟨", "🟧", "🟥"] {
        assert!(!out.contains(glyph), "a heat scale must not be a rainbow: {out}");
    }
}

#[test]
fn a_negative_bar_ends_at_the_zero_line() {
    let out = draw(r#"{"type":"diverging","width":20,"data":[{"label":"a","value":-10},{"label":"b","value":10}]}"#);
    let neg = out.lines().next().unwrap();
    let pos = out.lines().nth(1).unwrap();
    // the column the zero line sits in, counted in display cells
    let zero = |line: &str| {
        let idx = line.find('\u{2502}').unwrap();
        display_width(&line[..idx])
    };
    // the negative bar reaches the line, the positive one starts there
    assert_eq!(zero(neg), zero(pos), "{out}");
    assert!(neg.contains('\u{25c0}'), "{out}");
}

#[test]
fn a_cell_holds_the_bar_and_nothing_else() {
    let spec = parse(r#"{"type":"bar","data":[{"label":"a","value":1}]}"#).unwrap();
    let opts = Options {
        cell: true,
        ..Options::default()
    };
    let out = render(&spec, &opts);
    assert!(!out.contains('a'), "a cell is just the bar: {out}");
    assert!(out.contains('█'), "{out}");
}

#[test]
fn an_unknown_type_is_refused_by_name() {
    let err = parse(r#"{"type":"nope","data":[]}"#).unwrap_err();
    assert!(err.contains("nope"), "{err}");
    assert!(err.contains("bar"), "the error should list what it can draw: {err}");
}

#[test]
fn a_missing_field_is_refused_by_name() {
    let err = parse(r#"{"type":"bar"}"#).unwrap_err();
    assert!(err.contains("data"), "{err}");
}

#[test]
fn an_unknown_spec_version_is_refused() {
    let err = parse(r#"{"spec":"textchart/v9","type":"bar","data":[]}"#).unwrap_err();
    assert!(err.contains("textchart/v1"), "{err}");
}

#[test]
fn a_line_chart_matches_the_asciigraph_algorithm() {
    // the port is checked against the original: same data, same width, the
    // same characters in the same places
    let spec = Spec::parse(
        r#"{"type":"line","series":[{"name":"tun","values":[4.8,5.3,6.1,7.2,8.4,7.8,7.1,6.6]}]}"#,
    )
    .unwrap();
    let opts = Options {
        width: 40,
        ..Options::default()
    };
    let out = render(&spec, &opts);
    let expected = " 8.34 ┤                  ╭─────────╮\n 7.16 ┤             ╭────╯         ╰──────────\n 5.98 ┤     ╭───────╯\n 4.80 ┼─────╯";
    assert_eq!(out, expected);
}

#[test]
fn a_line_chart_carries_a_scale_and_the_data_can_be_asked_for() {
    let spec = Spec::parse(
        r#"{"type":"line","series":[{"name":"tun","values":[1.0,2.0,3.0]}]}"#,
    )
    .unwrap();
    let out = render(&spec, &Options::default());
    assert!(out.contains('┤'), "the y axis needs a scale: {out}");
    assert!(out.contains('┼'), "{out}");
}

#[test]
fn a_line_chart_wants_room() {
    // a line in ten columns is not a line
    let spec = parse(r#"{"type":"line","series":[{"name":"a","values":[1,2,3]}]}"#).unwrap();
    let narrow = render(&spec, &Options { width: 10, ..Options::default() });
    let wide = render(&spec, &Options { width: 40, ..Options::default() });
    assert!(wide.len() > narrow.len(), "a wider line is a longer line");
}

#[test]
fn a_quadrant_puts_the_labels_in_two_layers() {
    let spec = parse(
        r#"{"type":"quadrant","items":[
            {"name":"上左","x":0.2,"y":0.8},
            {"name":"上右","x":0.8,"y":0.8},
            {"name":"下左","x":0.2,"y":0.2},
            {"name":"下右","x":0.8,"y":0.2}
        ]}"#,
    )
    .unwrap();
    let out = render(&spec, &Options::default());
    let lines: Vec<&str> = out.lines().collect();
    let top = lines.iter().position(|l| l.contains('┌')).unwrap();
    let bottom = lines.iter().position(|l| l.contains('└')).unwrap();
    let at = |needle: &str| lines.iter().position(|l| l.contains(needle)).unwrap();
    // the upper half goes above the chart, the lower half below it
    assert!(at("上左") < top, "the upper labels belong above the chart:\n{out}");
    assert!(at("上右") < top, "the upper labels belong above the chart:\n{out}");
    assert!(at("下左") > bottom, "the lower labels belong below the chart:\n{out}");
    assert!(at("下右") > bottom, "the lower labels belong below the chart:\n{out}");
}

#[test]
fn a_wide_label_does_not_get_a_gap_in_the_middle() {
    let spec = parse(r#"{"type":"quadrant","items":[{"name":"热力网格","x":0.2,"y":0.8}]}"#).unwrap();
    let out = render(&spec, &Options::default());
    let label = out.lines().find(|l| l.contains("热力")).unwrap();
    assert!(label.contains("热力网格"), "a wide character takes two cells:\n{out}");
    assert!(!label.contains("热 力"), "no space inside a word:\n{out}");
}

#[test]
fn a_heatmap_legend_names_every_glyph_it_uses() {
    // a cell at level 0 draws the dimmest glyph, so the legend has to name it
    let out = draw(
        r#"{"type":"heatmap","levels":4,"rows":[{"label":"a","values":[0,1]},{"label":"b","values":[2,3]}]}"#,
    );
    assert!(out.contains("· 0"), "{out}");
    assert!(out.contains("░ 1"), "{out}");

    // and when nothing is at zero, the legend stays as it was
    let out = draw(
        r#"{"type":"heatmap","levels":4,"rows":[{"label":"a","values":[1,2]}]}"#,
    );
    assert!(!out.contains("· 0"), "{out}");
}
