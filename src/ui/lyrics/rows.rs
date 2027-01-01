//! A row is a line, or a long pause between two.

use crate::{
    spotify::LyricLine,
    ui::{motion::Spring, soft_text::SoftText},
};

/// Pauses this long get a row with dots.
const BREAK_MS: u64 = 5000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowKind {
    /// Index
    Line(usize),
    Break {
        start: u64,
        end: u64,
    },
}

pub struct Row {
    pub kind: RowKind,
    /// Top edge, from the sheet's top
    pub y: Spring,
    /// Target, and when to start moving there. Lower rows start a moment later.
    pub goal: f32,
    pub hold: f64,
    /// 1 while it's sung
    pub act: Spring,
    /// 0..1
    pub hover: f32,
    /// Blurred voices, made when needed
    pub soft: [Option<SoftText>; 2],
}

impl Row {
    fn new(kind: RowKind) -> Self {
        Row { kind, y: Spring::default(), goal: 0.0, hold: 0.0, act: Spring::default(), hover: 0.0, soft: [None, None] }
    }
}

pub fn rows_of(lines: &[LyricLine]) -> Vec<Row> {
    let mut out = Vec::new();
    let mut end = Some(0);
    for (i, l) in lines.iter().enumerate() {
        if let Some(e) = end.filter(|e| l.start >= e + BREAK_MS) {
            out.push(Row::new(RowKind::Break { start: e, end: l.start }));
        }
        out.push(Row::new(RowKind::Line(i)));
        // without an end we can't tell if there's a pause
        end = (l.end > l.start).then_some(l.end);
    }
    out
}

/// The last one that has started
pub fn row_at(rows: &[Row], lines: &[LyricLine], pos: u64) -> usize {
    let start = |r: &Row| match r.kind {
        RowKind::Line(i) => lines[i].start,
        RowKind::Break { start, .. } => start,
    };
    rows.iter().rposition(|r| start(r) <= pos).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(start: u64, end: u64) -> LyricLine {
        LyricLine { start, end, ..Default::default() }
    }

    #[test]
    fn pause_rows() {
        let lines = [line(9000, 11_000), line(12_000, 13_000), line(30_000, 0), line(60_000, 61_000)];
        let kinds: Vec<RowKind> = rows_of(&lines).iter().map(|r| r.kind).collect();
        assert_eq!(
            kinds,
            [
                RowKind::Break { start: 0, end: 9000 },
                RowKind::Line(0),
                RowKind::Line(1),
                RowKind::Break { start: 13_000, end: 30_000 },
                RowKind::Line(2),
                // the third line has no end, so there's no pause after it
                RowKind::Line(3),
            ]
        );
    }

    #[test]
    fn current_row() {
        let lines = [line(9000, 11_000), line(12_000, 13_000), line(30_000, 31_000)];
        let rows = rows_of(&lines);
        for (pos, row) in [(0, 0), (8999, 0), (9000, 1), (11_500, 1), (12_000, 2), (13_000, 3), (99_000, 4)] {
            assert_eq!(row_at(&rows, &lines, pos), row, "at {pos}");
        }
    }
}
