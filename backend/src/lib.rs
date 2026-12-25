//! The textchart spec — `textchart/v1`.
//!
//! One JSON document, several backends. The data half is a restricted profile
//! of [draw](https://x-cmd.com/draw)'s `?d=` payload, so the same document
//! renders as SVG there and as characters here. The extension half covers the
//! shapes draw has no type for: heatmaps, pictograms, matrices, gantt charts,
//! box plots, funnels, diverging bars and bullet graphs.
//!
//! Two rules hold for every form:
//!
//! - **the numbers stay.** A bar has no scale, so the exact value always
//!   travels with it, and the source document is echoed at the end of the
//!   output.
//! - **color is never the only encoding.** Every glyph set comes with a
//!   legend, and state shapes carry a symbol as well as a shade.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub mod cli;
pub mod line;
pub mod render;

pub const SPEC_VERSION: &str = "textchart/v1";

/// The kinds this backend knows how to draw.
pub const KINDS: &[&str] = &[
    "bar",
    "stacked",
    "sparkline",
    "dot",
    "heatmap",
    "pictogram",
    "matrix",
    "gantt",
    "bullet",
    "diverging",
    "funnel",
    "boxplot",
    "line",
    "quadrant",
];

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Spec {
    /// The spec version. Defaults to `textchart/v1` when absent.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spec: Option<String>,
    /// The shape. Same name draw uses for the charts it shares with us.
    /// It may be left out when the subcommand says which shape to draw.
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    // --- single-series data: bar, stacked, bullet, diverging, funnel ---
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Vec<Labeled>>,
    /// Series names for the multi-series forms; also the x axis of a line.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<Vec<Series>>,
    /// Scatter points as `[x, y]` pairs.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<Vec<Vec<f64>>>,
    /// Row-shaped forms: heatmap, pictogram, boxplot, bullet.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<Vec<Row>>,
    /// Column headers of a matrix.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cols: Option<Vec<String>>,
    /// Matrix cells, row-major.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cells: Option<Vec<Vec<Cell>>>,
    /// Gantt tasks.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasks: Option<Vec<Task>>,
    /// Quadrant items: where they sit and how big they are.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<QuadItem>>,
    /// The names of the four quadrants.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<Group>>,
    /// Gantt scale header.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<Vec<String>>,

    // --- options ---
    /// Upper bound of the value axis. Defaults to the largest value.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// What the bars are measured against: "max" (the largest value, the
    /// default) or "total" (the sum, so a bar is the share of the whole).
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    /// How much one pictogram glyph stands for.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<f64>,
    /// How many shades a heatmap has.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub levels: Option<usize>,
    /// Width of the drawn area, in cells. For a quadrant it is the number of
    /// columns of the grid.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<usize>,
    /// Height of the drawn area, in rows. For a quadrant it is the number of
    /// rows of the grid.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<usize>,
    /// Which glyph set to draw with.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Whether to print the legend.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legend: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Labeled {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Series {
    #[serde(default)]
    pub name: Option<String>,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Row {
    pub label: String,
    #[serde(default)]
    pub value: Option<f64>,
    /// A series of values (heatmap cells, sparkline points).
    #[serde(default)]
    pub values: Option<Vec<f64>>,
    /// Box plot and bullet markers.
    #[serde(default)]
    pub target: Option<f64>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub q1: Option<f64>,
    #[serde(default)]
    pub med: Option<f64>,
    #[serde(default)]
    pub q3: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
}

/// One item on a quadrant chart.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct QuadItem {
    /// What the item is called.
    #[serde(alias = "label")]
    pub name: String,
    /// Where it sits, 0 at the left edge and 1 at the right.
    pub x: f64,
    /// Where it sits, 0 at the bottom and 1 at the top.
    pub y: f64,
    /// How big it is — this is what the colour block shows.
    #[serde(default)]
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Group {
    #[serde(alias = "label")]
    pub name: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Task {
    pub label: String,
    /// Where the task starts, counted in scale units.
    pub start: usize,
    /// How long it runs, in scale units.
    pub len: usize,
    /// The date is not decided yet. Such a task is not drawn: putting an
    /// undecided date on a chart makes it look decided.
    #[serde(default)]
    pub tentative: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Cell {
    Text(String),
    Num(f64),
}

impl Default for Cell {
    fn default() -> Self {
        Cell::Text(String::new())
    }
}

impl Cell {
    /// The state a cell stands for: 0 bad, 1 warn, 2 ok, 3 unknown.
    pub fn state(&self) -> u8 {
        match self {
            Cell::Text(s) => match s.trim().to_ascii_lowercase().as_str() {
                "ok" | "yes" | "pass" | "✓" | "✅" => 2,
                "warn" | "maybe" | "partial" | "⚠" | "⚠️" => 1,
                "no" | "bad" | "fail" | "✗" | "❌" => 0,
                _ => 3,
            },
            Cell::Num(n) => {
                if *n >= 2.0 {
                    2
                } else if *n >= 1.0 {
                    1
                } else {
                    0
                }
            }
        }
    }
}

impl Spec {
    /// Read a document. The shape is not checked here: it may still be empty,
    /// because a subcommand can say which shape to draw.
    pub fn parse(text: &str) -> Result<Spec, String> {
        let value: Value = serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))?;
        let spec: Spec = serde_json::from_value(value).map_err(|e| format!("invalid spec: {e}"))?;
        if let Some(v) = &spec.spec {
            if v != SPEC_VERSION {
                return Err(format!("unknown spec version {v:?} (this backend speaks {SPEC_VERSION})"));
            }
        }
        Ok(spec)
    }

    pub fn validate(&self) -> Result<(), String> {
        if let Some(v) = &self.spec {
            if v != SPEC_VERSION {
                return Err(format!("unknown spec version {v:?} (this backend speaks {SPEC_VERSION})").to_string());
            }
        }
        if self.kind.is_empty() {
            return Err("the document has no \"type\" — name the shape (\"type\": \"bar\") or use a subcommand".to_string());
        }
        if !KINDS.contains(&self.kind.as_str()) {
            return Err(format!(
                "unknown type {:?} — this backend draws: {}",
                self.kind,
                KINDS.join(", ")
            ).to_string());
        }
        match self.kind.as_str() {
            "bar" | "stacked" | "diverging" | "funnel" => {
                if self.data.as_ref().map(|d| d.is_empty()).unwrap_or(true) {
                    return Err(format!("{} needs \"data\": [{{\"label\":…,\"value\":…}}]", self.kind).to_string());
                }
            }
            "quadrant" => {
                if self.items.as_ref().map(|i| i.is_empty()).unwrap_or(true) {
                    return Err("quadrant needs \"items\": [{\"name\":…,\"x\":0.2,\"y\":0.8}]".to_string());
                }
            }
            "sparkline" | "line" => {
                if self.series.as_ref().map(|s| s.is_empty()).unwrap_or(true) {
                    return Err(format!("{} needs \"series\": [{{\"name\":…,\"values\":[…]}}]", self.kind).to_string());
                }
            }
            "dot" => {
                if self.points.as_ref().map(|p| p.is_empty()).unwrap_or(true) {
                    return Err("dot needs \"points\": [[x, y], …]".to_string());
                }
            }
            "heatmap" => {
                if let Some(levels) = self.levels {
                    if levels > 4 {
                        return Err(format!(
                            "heatmap levels must be 1..=4 — the glyph set has four shades, and two levels sharing a glyph is a lie"
                        ));
                    }
                }
            }
            "pictogram" | "boxplot" => {
                if self.rows.as_ref().map(|r| r.is_empty()).unwrap_or(true) {
                    return Err(format!("{} needs \"rows\": [{{\"label\":…}}]", self.kind).to_string());
                }
            }
            "matrix" => {
                if self.rows.is_none() || self.cols.is_none() || self.cells.is_none() {
                    return Err("matrix needs \"rows\", \"cols\" and \"cells\"".to_string());
                }
            }
            "gantt" => {
                if self.tasks.as_ref().map(|t| t.is_empty()).unwrap_or(true) {
                    return Err("gantt needs \"tasks\": [{\"label\":…,\"start\":0,\"len\":2}]".to_string());
                }
                if self.scale.is_none() {
                    return Err("gantt needs \"scale\": [\"W1\",\"W2\",…]".to_string());
                }
            }
            "bullet" => {
                if self.rows.as_ref().map(|r| r.is_empty()).unwrap_or(true) {
                    return Err("bullet needs \"rows\": [{\"label\":…,\"value\":…,\"target\":…}]".to_string());
                }
            }
            _ => {}
        }
        Ok(())
    }
}
