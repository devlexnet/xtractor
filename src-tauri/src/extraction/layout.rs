//! Putting what the engine found back the way it looked: the engine gives pieces of text with
//! their places, not always from the top down, and sometimes two pieces for one line.

/// A piece of text the engine found and where it sits in the Screenshot, in pixels
/// measured from its top left corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Fragment {
    pub text: String,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Fragment {
    pub fn characters(&self) -> usize {
        self.text.chars().count()
    }

    fn middle(&self) -> f64 {
        self.top + self.height / 2.0
    }

    /// Whether the two sit on one line: their middles are closer than half the lower one's height.
    pub fn beside(&self, other: &Fragment) -> bool {
        (self.middle() - other.middle()).abs() < self.height.min(other.height) / 2.0
    }
}

/// The lines as seen on screen: from the top down, pieces on one line joined left to right with a
/// space. `cell` is the width of a character when the text is monospaced (see `monospace`), whose
/// lines are then indented as they were.
pub fn lines(mut fragments: Vec<Fragment>, cell: Option<f64>) -> Vec<String> {
    fragments.sort_by(|a, b| a.middle().total_cmp(&b.middle()));
    let mut rows: Vec<Vec<Fragment>> = Vec::new();
    for fragment in fragments {
        match rows.last_mut() {
            Some(row) if row[0].beside(&fragment) => row.push(fragment),
            _ => rows.push(vec![fragment]),
        }
    }
    for row in &mut rows {
        row.sort_by(|a, b| a.left.total_cmp(&b.left));
    }
    let indents = cell.map_or_else(|| vec![0; rows.len()], |cell| indents(&rows, cell));
    rows.iter()
        .zip(indents)
        .map(|(row, indent)| {
            let pieces: Vec<&str> = row.iter().map(|piece| piece.text.as_str()).collect();
            " ".repeat(indent) + &narrow(&pieces.join(" "))
        })
        .collect()
}

/// How many spaces each row starts with, counted from the leftmost one, in type where every
/// character is `cell` wide. The engine leaves them out, and code means something else without them.
fn indents(rows: &[Vec<Fragment>], cell: f64) -> Vec<usize> {
    let starts: Vec<f64> = rows.iter().map(|row| start(&row[0], cell) / cell).collect();
    // A letter does not fill its cell, so all starts are off by the same part of a character: the
    // part that brings them closest to whole numbers is taken away.
    let off = |by: f64| -> f64 {
        starts
            .iter()
            .map(|start| ((start - by) - (start - by).round()).abs())
            .sum()
    };
    let shift = (0..20)
        .map(|step| f64::from(step) / 20.0)
        .min_by(|a, b| off(*a).total_cmp(&off(*b)))
        .unwrap_or_default();
    let spaces: Vec<f64> = starts.iter().map(|start| (start - shift).round()).collect();
    let least = spaces.iter().copied().fold(f64::INFINITY, f64::min);
    spaces.iter().map(|spaces| (spaces - least) as usize).collect()
}

/// Where a row starts. A sign standing alone, like a brace, sits in the middle of its cell.
fn start(first: &Fragment, cell: f64) -> f64 {
    if first.characters() == 1 {
        first.left + first.width / 2.0 - cell * 0.4
    } else {
        first.left
    }
}

/// The engine sometimes gives a sign standing alone, a closing brace for one, in its East Asian
/// full-width form. In a line with no East Asian writing in it, such signs are made plain again.
pub fn narrow(line: &str) -> String {
    let east_asian = |c: char| matches!(c, '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7AF}' | '\u{FF66}'..='\u{FFDC}');
    if line.chars().any(east_asian) {
        return line.to_string();
    }
    line.chars()
        .map(|c| match c {
            '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(text: &str, left: f64, top: f64) -> Fragment {
        Fragment {
            text: text.into(),
            left,
            top,
            width: 0.02 * text.chars().count() as f64,
            height: 0.1,
        }
    }

    /// Lines of monospaced type, each character 0.02 wide, starting `spaces` in.
    fn monospaced(lines: &[(&str, f64)]) -> Vec<Fragment> {
        lines
            .iter()
            .enumerate()
            .map(|(at, (text, spaces))| piece(text, 0.1 + 0.02 * spaces, 0.15 * at as f64))
            .collect()
    }

    #[test]
    fn monospaced_lines_keep_their_indentation() {
        let found = || {
            monospaced(&[
                ("if ready:", 0.0),
                ("for x in y:", 4.1),
                ("go(x)", 7.8),
                ("stop()", 4.0),
            ])
        };
        assert_eq!(
            lines(found(), Some(0.02)),
            ["if ready:", "    for x in y:", "        go(x)", "    stop()"]
        );
        assert_eq!(lines(found(), None), ["if ready:", "for x in y:", "go(x)", "stop()"]);
    }

    #[test]
    fn a_brace_in_the_middle_of_its_cell_is_not_pushed_in() {
        let mut found = monospaced(&[("{", 0.35), ("\"a\": 1", 2.1), ("}", 0.35)]);
        found[0].width = 0.006;
        found[2].width = 0.006;
        assert_eq!(lines(found, Some(0.02)), ["{", "  \"a\": 1", "}"]);
    }

    #[test]
    fn lines_come_out_from_the_top_down() {
        let found = vec![piece("}", 0.1, 0.7), piece("{", 0.1, 0.1), piece("\"a\": 1", 0.1, 0.4)];
        assert_eq!(lines(found, None), ["{", "\"a\": 1", "}"]);
    }

    #[test]
    fn pieces_on_one_line_are_joined_left_to_right() {
        let found = vec![piece("true", 0.6, 0.41), piece("\"set_up\":", 0.1, 0.4)];
        assert_eq!(lines(found, None), ["\"set_up\": true"]);
    }

    #[test]
    fn a_small_piece_beside_a_tall_one_is_on_its_line() {
        let tall = Fragment {
            text: "Total".into(),
            left: 0.1,
            top: 0.2,
            width: 0.5,
            height: 0.3,
        };
        let small = Fragment {
            text: "kr".into(),
            left: 0.7,
            top: 0.32,
            width: 0.05,
            height: 0.08,
        };
        assert_eq!(lines(vec![small, tall], None), ["Total kr"]);
    }

    #[test]
    fn lines_close_together_stay_apart() {
        // Boxes of neighbouring lines can overlap a little; their middles are a line apart.
        let found = vec![piece("one", 0.1, 0.10), piece("two", 0.1, 0.19)];
        assert_eq!(lines(found, None), ["one", "two"]);
    }

    #[test]
    fn a_full_width_sign_in_a_western_line_is_made_plain() {
        assert_eq!(lines(vec![piece("\u{FF5D}", 0.1, 0.1)], None), ["}"]);
        assert_eq!(narrow("a\u{FF1A} 1"), "a: 1");
    }

    #[test]
    fn east_asian_lines_keep_their_full_width_signs() {
        assert_eq!(narrow("日本語\u{FF01}"), "日本語\u{FF01}");
        assert_eq!(narrow("한국어\u{FF1F}"), "한국어\u{FF1F}");
    }

    #[test]
    fn nothing_found_is_no_lines() {
        assert!(lines(Vec::new(), None).is_empty());
    }
}
