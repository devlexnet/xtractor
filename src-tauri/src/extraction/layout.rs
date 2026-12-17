//! Putting what the engine found back the way it looked: the engine gives pieces of text with
//! their places, not always from the top down, and sometimes two pieces for one line.

/// A piece of text the engine found and where it sits in the Screenshot, as fractions of the
/// picture's width and height measured from its top left corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Fragment {
    pub text: String,
    pub left: f64,
    pub top: f64,
    pub height: f64,
}

impl Fragment {
    fn middle(&self) -> f64 {
        self.top + self.height / 2.0
    }

    /// Whether the two sit on one line: their middles are closer than half the lower one's height.
    fn beside(&self, other: &Fragment) -> bool {
        (self.middle() - other.middle()).abs() < self.height.min(other.height) / 2.0
    }
}

/// The lines as seen on screen: from the top down, and pieces on one line joined left to right
/// with a space.
pub fn lines(mut fragments: Vec<Fragment>) -> Vec<String> {
    fragments.sort_by(|a, b| a.middle().total_cmp(&b.middle()));
    let mut rows: Vec<Vec<Fragment>> = Vec::new();
    for fragment in fragments {
        match rows.last_mut() {
            Some(row) if row[0].beside(&fragment) => row.push(fragment),
            _ => rows.push(vec![fragment]),
        }
    }
    rows.into_iter()
        .map(|mut row| {
            row.sort_by(|a, b| a.left.total_cmp(&b.left));
            let pieces: Vec<&str> = row.iter().map(|piece| piece.text.as_str()).collect();
            narrow(&pieces.join(" "))
        })
        .collect()
}

/// The engine sometimes gives a sign standing alone, a closing brace for one, in its East Asian
/// full-width form. In a line with no East Asian writing in it, such signs are made plain again.
fn narrow(line: &str) -> String {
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
            height: 0.1,
        }
    }

    #[test]
    fn lines_come_out_from_the_top_down() {
        let found = vec![piece("}", 0.1, 0.7), piece("{", 0.1, 0.1), piece("\"a\": 1", 0.1, 0.4)];
        assert_eq!(lines(found), ["{", "\"a\": 1", "}"]);
    }

    #[test]
    fn pieces_on_one_line_are_joined_left_to_right() {
        let found = vec![piece("true", 0.6, 0.41), piece("\"set_up\":", 0.1, 0.4)];
        assert_eq!(lines(found), ["\"set_up\": true"]);
    }

    #[test]
    fn a_small_piece_beside_a_tall_one_is_on_its_line() {
        let tall = Fragment {
            text: "Total".into(),
            left: 0.1,
            top: 0.2,
            height: 0.3,
        };
        let small = Fragment {
            text: "kr".into(),
            left: 0.7,
            top: 0.32,
            height: 0.08,
        };
        assert_eq!(lines(vec![small, tall]), ["Total kr"]);
    }

    #[test]
    fn lines_close_together_stay_apart() {
        // Boxes of neighbouring lines can overlap a little; their middles are a line apart.
        let found = vec![piece("one", 0.1, 0.10), piece("two", 0.1, 0.19)];
        assert_eq!(lines(found), ["one", "two"]);
    }

    #[test]
    fn a_full_width_sign_in_a_western_line_is_made_plain() {
        assert_eq!(lines(vec![piece("\u{FF5D}", 0.1, 0.1)]), ["}"]);
        assert_eq!(narrow("a\u{FF1A} 1"), "a: 1");
    }

    #[test]
    fn east_asian_lines_keep_their_full_width_signs() {
        assert_eq!(narrow("日本語\u{FF01}"), "日本語\u{FF01}");
        assert_eq!(narrow("한국어\u{FF1F}"), "한국어\u{FF1F}");
    }

    #[test]
    fn nothing_found_is_no_lines() {
        assert!(lines(Vec::new()).is_empty());
    }
}
