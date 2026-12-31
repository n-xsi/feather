//! The rows of a song's lyrics: its lines, and the long pauses between them.

use crate::{
    spotify::LyricLine,
    ui::{motion::Spring, soft_text::SoftText},
};

/// A pause this long (ms) gets its own row, with dots counting it down.
const BREAK_MS: u64 = 5000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowKind {
    /// A line, by its place among the lines.
    Line(usize),
    Break {
        start: u64,
        end: u64,
    },
}

pub struct Row {
    pub kind: RowKind,
    /// Top edge, in points from the sheet's top.
    pub y: Spring,
    /// Where it's heading, and when it may set off: lower rows follow a moment later.
    pub goal: f32,
    pub hold: f64,
    /// 0 = waiting or done, 1 = being sung.
    pub act: Spring,
    /// 0..1 while the pointer is on it.
    pub hover: f32,
    /// Its voices out of focus, once they're needed.
    pub soft: [Option<SoftText>; 2],
}

impl Row {
    fn new(kind: RowKind) -> Self {
        Row { kind, y: Spring::default(), goal: 0.0, hold: 0.0, act: Spring::default(), hover: 0.0, soft: [None, None] }
    }
}

/// The rows of a song: its lines, and the long pauses before them.
pub fn rows_of(lines: &[LyricLine]) -> Vec<Row> {
    let mut out = Vec::new();
    let mut end = Some(0);
    for (i, l) in lines.iter().enumerate() {
        if let Some(e) = end.filter(|e| l.start >= e + BREAK_MS) {
            out.push(Row::new(RowKind::Break { start: e, end: l.start }));
        }
        out.push(Row::new(RowKind::Line(i)));
        // Without its end, there's no telling whether a pause follows.
        end = (l.end > l.start).then_some(l.end);
    }
    out
}

/// The row at `pos`: the last that has started.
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
    fn long_pauses_get_a_row() {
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
                // The third line's end isn't known, so neither is a pause after it.
                RowKind::Line(3),
            ]
        );
    }

    #[test]
    fn the_current_row_follows_the_song() {
        let lines = [line(9000, 11_000), line(12_000, 13_000), line(30_000, 31_000)];
        let rows = rows_of(&lines);
        for (pos, row) in [(0, 0), (8999, 0), (9000, 1), (11_500, 1), (12_000, 2), (13_000, 3), (99_000, 4)] {
            assert_eq!(row_at(&rows, &lines, pos), row, "at {pos}");
        }
    }
}
