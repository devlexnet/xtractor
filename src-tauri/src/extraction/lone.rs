//! Brackets alone on a line, as `{` and `});` in code. The engine leaves most of them out, though it
//! reads the same sign after a word. So where there is ink that none of its text accounts for, that
//! piece is read again after a word (see `vision`), and kept only if it is such a sign.

use super::layout::{self, Fragment};
use super::monospace::{Ink, INKED};
use super::symbols::Place;

/// What a piece is read after.
pub const WORD: &str = "if (a)";

/// How high a bracket is, in widths of a character.
const LOWEST: f64 = 1.0;
const HIGHEST: f64 = 2.8;
/// The longest piece looked at, in the same measure.
const LONGEST: f64 = 4.0;
/// How wide a round bracket is at most, as a part of its height.
const ROUND: f64 = 0.4;
/// More pieces than this are a drawing, not code.
const MOST: usize = 60;

/// The pieces of ink that may be brackets the engine left out. `ink` is as `on_its_ground` gives it,
/// and `cell` is the width of a character.
pub fn missed(ink: &Ink, fragments: &[Fragment], cell: f64) -> Vec<Place> {
    let mut parts = parts(ink);
    parts.retain(|part| !fragments.iter().any(|piece| accounts_for(piece, part, cell)));
    parts.sort_unstable_by_key(|part| part.left);
    let high = |place: &Place| place.height() as f64 / cell;
    let mut found: Vec<Place> = Vec::new();
    for part in parts.iter().filter(|part| (LOWEST..HIGHEST).contains(&high(part))) {
        match found.iter_mut().find(|piece| piece.beside(part)) {
            Some(piece) => *piece = piece.with(part),
            None => found.push(*part),
        }
    }
    // The small signs after one, as in `},`.
    for piece in &mut found {
        for part in &parts {
            let follows = part.left >= piece.right && ((part.left - piece.right) as f64) < cell * 1.2;
            let low = part.top < piece.bottom + (cell * 0.3) as usize && part.bottom > piece.top;
            if follows && low {
                *piece = piece.with(part);
            }
        }
    }
    found.retain(|piece| (piece.width() as f64) < cell * LONGEST && high(piece) < HIGHEST);
    if found.len() > MOST {
        found.clear();
    }
    found
}

/// Whether a part is of a piece's text, or so close to it that it may be.
fn accounts_for(piece: &Fragment, part: &Place, cell: f64) -> bool {
    let middle = piece.top + piece.height / 2.0;
    (part.top as f64) < middle + cell * 0.6
        && part.bottom as f64 > middle - cell * 0.6
        && part.right as f64 > piece.left - cell * 1.5
        && (part.left as f64) < piece.left + piece.width + cell * 1.5
}

/// The brackets in a place, given what the engine read there after the word.
pub fn bracket(ink: &Ink, place: Place, read: &str) -> Option<Fragment> {
    let signs: String = read.strip_prefix(WORD)?.split_whitespace().collect();
    let text = layout::narrow(&signs);
    let first = text.chars().next()?;
    (text.chars().all(|sign| "{}()[];,".contains(sign)) && bends_as(ink, place, first)).then(|| Fragment {
        text,
        left: place.left as f64,
        top: place.top as f64,
        width: place.width() as f64,
        height: place.height() as f64,
    })
}

/// Whether the first sign in a place bends the way a bracket does, as the engine sometimes turns a
/// small one round: the middle of an opening one lies left of its ends.
fn bends_as(ink: &Ink, place: Place, bracket: char) -> bool {
    let row = |y: usize| &ink.pixels[y * ink.width + place.left..y * ink.width + place.right];
    let inked = |x: &usize| (place.top..place.bottom).any(|y| row(y)[*x] > INKED);
    let wide = (0..place.width()).find(|x| !inked(x)).unwrap_or(place.width());
    let centre = |from: usize, rows: usize| {
        let (mut sum, mut all) = (0.0, 0.0);
        for y in from..from + rows {
            for (x, ink) in row(y)[..wide].iter().enumerate() {
                sum += f64::from(*ink) * x as f64;
                all += f64::from(*ink);
            }
        }
        sum / f64::max(all, 1.0)
    };
    let part = (place.height() / 5).max(1);
    let ends = (centre(place.top, part) + centre(place.bottom - part, part)) / 2.0;
    let middle = centre(place.top + (place.height() - part) / 2, part);
    // ❯ and a small { are read as round brackets, which are narrower.
    if "()".contains(bracket) && wide as f64 > place.height() as f64 * ROUND {
        return false;
    }
    match bracket {
        '{' | '[' | '(' => middle < ends,
        '}' | ']' | ')' => middle > ends,
        _ => false,
    }
}

/// The connected parts of the ink.
fn parts(ink: &Ink) -> Vec<Place> {
    let mut left: Vec<bool> = ink.pixels.iter().map(|pixel| *pixel > INKED).collect();
    let mut parts = Vec::new();
    let mut next = Vec::new();
    let pixel = |at: usize| Place {
        left: at % ink.width,
        top: at / ink.width,
        right: at % ink.width + 1,
        bottom: at / ink.width + 1,
    };
    for start in 0..left.len() {
        if !std::mem::take(&mut left[start]) {
            continue;
        }
        let mut part = pixel(start);
        next.push(start);
        while let Some(at) = next.pop() {
            let here = pixel(at);
            part = part.with(&here);
            for row in here.top.saturating_sub(1)..(here.bottom + 1).min(ink.height) {
                for column in here.left.saturating_sub(1)..(here.right + 1).min(ink.width) {
                    let other = row * ink.width + column;
                    if std::mem::take(&mut left[other]) {
                        next.push(other);
                    }
                }
            }
        }
        parts.push(part);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ink drawn with `#`, each ten pixels wide being a character.
    fn drawn(rows: &[&str]) -> Ink {
        Ink {
            width: rows[0].len(),
            height: rows.len(),
            pixels: rows
                .iter()
                .flat_map(|row| row.bytes().map(|dot| if dot == b'#' { 200 } else { 0 }))
                .collect(),
        }
    }

    fn place(left: usize, top: usize, right: usize, bottom: usize) -> Place {
        Place {
            left,
            top,
            right,
            bottom,
        }
    }

    const OPENING: [&str; 7] = [
        "............",
        "....##......",
        "...#........",
        "..#.........",
        "...#........",
        "....##......",
        "............",
    ];

    #[test]
    fn ink_without_text_is_missed() {
        assert_eq!(missed(&drawn(&OPENING), &[], 4.0), [place(2, 1, 6, 6)]);
    }

    #[test]
    fn ink_with_text_is_not() {
        let text = Fragment {
            text: "{".into(),
            left: 2.0,
            top: 1.0,
            width: 4.0,
            height: 5.0,
        };
        assert!(missed(&drawn(&OPENING), &[text], 4.0).is_empty());
    }

    #[test]
    fn a_long_upright_line_is_no_bracket() {
        assert!(missed(&drawn(&["..#........."; 20]), &[], 4.0).is_empty());
    }

    #[test]
    fn a_bracket_must_bend_its_way() {
        let (ink, place) = (drawn(&OPENING), place(2, 1, 6, 6));
        assert_eq!(
            bracket(&ink, place, "if (a) {").map(|piece| piece.text),
            Some("{".into())
        );
        assert_eq!(bracket(&ink, place, "if (a) }"), None);
    }

    #[test]
    fn only_brackets_are_kept() {
        let (ink, place) = (drawn(&OPENING), place(2, 1, 6, 6));
        for read in ["if (a)", "if (a) C", "if (a) {x", "{", ""] {
            assert_eq!(bracket(&ink, place, read), None, "{read}");
        }
    }
}
