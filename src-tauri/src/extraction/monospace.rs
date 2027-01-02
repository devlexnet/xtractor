//! Telling monospaced type, as code is set in, from ordinary type. The engine gives no indentation,
//! and putting it back is only right where every character is equally wide: elsewhere the spaces
//! would be a guess, as before a centred heading (ADR 0002).
//!
//! In monospaced type the gaps between characters are evenly spaced, so a grid can be laid over the
//! lines that meets almost no ink. In ordinary type any such grid cuts through letters. The widths
//! of the lines alone don't tell: a centred heading over a line of text often looks like code.

use std::ops::Range;

use super::layout::Fragment;
use super::symbols::SYMBOLS;

/// The most ink the grid may meet, as a part of the ink it would meet by chance. Of 972 generated
/// Screenshots, code met under 0.2 nearly always and ordinary type 0.27 at the least.
const LEAST_CHANCE: f64 = 0.22;

/// Fewer characters than this are not enough to tell.
const ENOUGH: usize = 10;

/// Pieces shorter than this say too little about the width of a character.
const TELLING: usize = 3;

/// How many pieces are looked at, spread over the Screenshot: more would not tell more, and would
/// make a large Region slow.
const LOOKED_AT: usize = 16;

/// A cell wider than this part of its line's height is two cells: a character is about half as wide
/// as its line is high.
const WIDEST: f64 = 0.9;

/// A pixel that differs more than this from its ground, all colours added up, is ink.
pub const INKED: u16 = 60;

/// How strongly each pixel differs from the background, row by row.
pub struct Ink {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u16>,
}

/// A piece of text in pixels: how much ink each column of its line holds, and where it lies.
struct Strip {
    columns: Vec<f64>,
    left: f64,
    width: f64,
    characters: usize,
}

/// The width of a character in pixels, when the text is monospaced. The fragments' places are in
/// pixels of `ink`.
pub fn character_width(ink: &Ink, fragments: &[Fragment]) -> Option<f64> {
    let telling: Vec<&Fragment> = fragments.iter().filter(|piece| piece.characters() >= TELLING).collect();
    let strips: Vec<Strip> = telling
        .iter()
        .step_by(telling.len().div_ceil(LOOKED_AT).max(1))
        .filter_map(|piece| strip(ink, piece))
        .collect();
    if strips.iter().map(|strip| strip.characters).sum::<usize>() < ENOUGH {
        return None;
    }
    let mut widths: Vec<f64> = strips
        .iter()
        .map(|strip| strip.width / strip.characters as f64)
        .collect();
    widths.sort_by(f64::total_cmp);
    let about = widths[widths.len() / 2];
    // The engine's boxes leave out the space round the first and last letter, and its text can hold
    // spaces that are not there, so the true width is near the middle one and often above it.
    (0..40)
        .map(|step| about * (0.94 + 0.004 * f64::from(step)))
        .map(|cell| (cell, met(&strips, cell)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|(_, met)| *met < LEAST_CHANCE)
        .map(|(cell, _)| cell)
}

/// Moves each piece's sides to where its ink is. The engine's boxes are up to half a character off,
/// which is enough to count a space too many or too few.
pub fn tighten(ink: &Ink, fragments: &mut [Fragment], cell: f64) {
    for piece in fragments {
        let Some(strip) = strip(ink, piece) else { continue };
        let from = (piece.left - cell * 0.6).max(0.0) as usize;
        let to = ((piece.left + piece.width + cell * 0.6).max(0.0) as usize).min(strip.columns.len());
        let columns = &strip.columns[from.min(to)..to];
        let most = columns.iter().copied().fold(0.0, f64::max);
        let inked = |column: &f64| *column > most * 0.1;
        if let (Some(first), Some(last)) = (columns.iter().position(inked), columns.iter().rposition(inked)) {
            piece.left = (from + first) as f64;
            piece.width = (last + 1 - first) as f64;
        }
    }
}

/// Puts the spaces within each piece where its cells are empty. The engine adds some, as in
/// `main ()`, and leaves some out. `ink` is as `on_its_ground` gives it, and the pieces are
/// tightened.
pub fn respace(ink: &Ink, fragments: &mut Vec<Fragment>, cell: f64) {
    // Single letters with a space between each fit a grid of every other cell as well.
    let mut heights: Vec<f64> = fragments.iter().map(|piece| piece.height).collect();
    heights.sort_by(f64::total_cmp);
    if heights
        .get(heights.len() / 2)
        .is_none_or(|height| cell > height * WIDEST)
    {
        return;
    }
    for piece in fragments.iter_mut() {
        if let Some(text) = respaced(ink, piece, cell) {
            piece.text = text;
        }
    }
    join(ink, fragments, cell);
}

/// Makes one piece of two beside each other, as the engine sometimes gives `main` and `()` apart.
/// Only done where the two together have as many signs as cells with ink, which then tell whether
/// there is a space between them.
fn join(ink: &Ink, fragments: &mut Vec<Fragment>, cell: f64) {
    /// Pieces farther apart than this many cells are columns.
    const APART: f64 = 3.0;
    fragments.sort_by(|a, b| a.left.total_cmp(&b.left));
    let mut joined: Vec<Fragment> = Vec::with_capacity(fragments.len());
    for piece in fragments.drain(..) {
        let before = joined
            .iter_mut()
            .rev()
            .find(|before| before.beside(&piece) && (piece.left - before.left - before.width).abs() < cell * APART);
        let both = before.and_then(|before| {
            let (top, left) = (before.top.min(piece.top), before.left);
            let right = (left + before.width).max(piece.left + piece.width);
            let bottom = (before.top + before.height).max(piece.top + piece.height);
            let mut both = Fragment {
                text: format!("{} {}", before.text, piece.text),
                left,
                top,
                width: right - left,
                height: bottom - top,
            };
            both.text = respaced(ink, &both, cell)?;
            *before = both;
            Some(())
        });
        if both.is_none() {
            joined.push(piece);
        }
    }
    *fragments = joined;
}

/// None unless there are as many cells with ink as signs, so that each sign has a cell of its own.
fn respaced(ink: &Ink, piece: &Fragment, cell: f64) -> Option<String> {
    let signs: Vec<char> = piece.text.chars().filter(|sign| !sign.is_whitespace()).collect();
    // Key symbols reach into the cells beside theirs, and have had their spaces told already.
    if signs.iter().any(|sign| SYMBOLS.contains(*sign)) {
        return None;
    }
    let strip = line(ink, piece, cell);
    let cells = |from: f64, cell: f64| ((piece.left + piece.width - from) / cell).ceil() as usize;
    // The grid that meets the least ink. Over a long line a small error in the width adds up.
    let met = |(from, cell): (f64, f64)| -> f64 {
        (0..=cells(from, cell))
            .map(|gap| strip.at(from + gap as f64 * cell))
            .sum()
    };
    let (from, cell) = (-4..=4)
        .map(|step| cell * (1.0 + 0.001 * f64::from(step)))
        .flat_map(|cell| (0..25).map(move |step| (piece.left + cell * (0.2 - f64::from(step) / 25.0), cell)))
        .min_by(|a, b| met(*a).total_cmp(&met(*b)))?;
    let filled: Vec<bool> = (0..cells(from, cell))
        .map(|place| {
            // A wide letter may reach a little into the next cell.
            let side =
                |part: f64| ((from + (place as f64 + part) * cell).round().max(0.0) as usize).min(strip.columns.len());
            strip.columns[side(0.15)..side(0.85)].iter().any(|ink| *ink > 0.0)
        })
        .collect();
    if filled.iter().filter(|filled| **filled).count() != signs.len() {
        return None;
    }
    let mut signs = signs.into_iter();
    let mut text = String::new();
    for filled in filled {
        if filled {
            text.extend(signs.next());
        } else if !text.is_empty() && !text.ends_with(' ') {
            text.push(' ');
        }
    }
    Some(text.trim_end().to_string())
}

/// A piece's line without what reaches into it from the lines above and below.
fn line(ink: &Ink, piece: &Fragment, cell: f64) -> Strip {
    let rows = rows(ink, piece, cell);
    let mut columns = vec![0.0; ink.width];
    for row in rows {
        for (column, pixel) in columns.iter_mut().zip(&ink.pixels[row * ink.width..]) {
            if *pixel > INKED {
                *column += f64::from(*pixel);
            }
        }
    }
    Strip {
        columns,
        left: piece.left,
        width: piece.width,
        characters: piece.characters(),
    }
}

/// The rows a piece's ink is in. The engine's box can be half a character too high or too low, so
/// they are counted from its middle to the first clear row each way. Where lines touch there is none,
/// and the box has to do.
fn rows(ink: &Ink, piece: &Fragment, cell: f64) -> Range<usize> {
    /// The highest a line's ink is, in widths of a character.
    const HIGHEST: f64 = 2.2;
    let middle = piece.top + piece.height / 2.0;
    let row = |y: f64| (y.max(0.0) as usize).min(ink.height);
    let (left, right) = (
        piece.left.max(0.0) as usize,
        (piece.left + piece.width).max(0.0) as usize,
    );
    let clear = |y: &usize| {
        let pixels = &ink.pixels[y * ink.width..(y + 1) * ink.width];
        pixels[left.min(ink.width)..right.min(ink.width)]
            .iter()
            .all(|pixel| *pixel <= INKED)
    };
    let top = (0..row(middle)).rev().find(clear).map_or(0, |y| y + 1);
    let bottom = (row(middle)..ink.height).find(clear).unwrap_or(ink.height);
    if top < bottom && (bottom - top) as f64 <= cell * HIGHEST {
        return top..bottom;
    }
    let half = (piece.height / 2.0).min(cell * 0.85);
    row(middle - half)..row((middle + half).ceil())
}

impl Ink {
    /// The same, with each pixel measured from the ground of its own row, as a line can lie on a
    /// colour of its own. The ground is what most of the row is.
    pub fn on_its_ground(&self) -> Ink {
        let pixels = self.pixels.chunks_exact(self.width).flat_map(|row| {
            let mut counts = [0_u32; 3 * 255 + 1];
            for pixel in row {
                counts[usize::from(*pixel)] += 1;
            }
            let ground = (0..)
                .zip(counts)
                .max_by_key(|(_, count)| *count)
                .map_or(0, |(ground, _)| ground);
            row.iter().map(move |pixel| pixel.abs_diff(ground))
        });
        Ink {
            pixels: pixels.collect(),
            ..*self
        }
    }
}

fn strip(ink: &Ink, piece: &Fragment) -> Option<Strip> {
    let rows = (piece.top.max(0.0) as usize)..((piece.top + piece.height).ceil().max(0.0) as usize).min(ink.height);
    let mut columns = vec![0.0; ink.width];
    for row in rows {
        for (column, pixel) in columns.iter_mut().zip(&ink.pixels[row * ink.width..]) {
            *column += f64::from(*pixel);
        }
    }
    // A line on a colour of its own, as where the cursor is: that colour is not ink.
    let (from, to) = (
        piece.left.max(0.0) as usize,
        ((piece.left + piece.width).ceil().max(0.0) as usize).min(ink.width),
    );
    let ground = columns.get(from..to)?.iter().copied().fold(f64::INFINITY, f64::min);
    for column in &mut columns {
        *column = (*column - ground).max(0.0);
    }
    Some(Strip {
        columns,
        left: piece.left,
        width: piece.width,
        characters: piece.characters(),
    })
}

/// The ink that grids of `cell` meet, one laid over each strip where it meets least, as a part of
/// what they would meet by chance.
fn met(strips: &[Strip], cell: f64) -> f64 {
    let (mut met, mut chance) = (0.0, 0.0);
    for strip in strips {
        let from = strip.left.max(0.0) as usize;
        let to = ((strip.left + strip.width).ceil() as usize).min(strip.columns.len());
        let mean = strip.columns[from..to].iter().sum::<f64>() / strip.width;
        let gaps = ((strip.width / cell).round() as usize).max(2);
        met += (0..20)
            .map(|step| strip.left + cell * (f64::from(step) / 20.0 - 0.6))
            .map(|first| (0..gaps).map(|gap| strip.at(first + gap as f64 * cell)).sum::<f64>())
            .fold(f64::INFINITY, f64::min);
        chance += mean * gaps as f64;
    }
    if chance > 0.0 {
        met / chance
    } else {
        1.0
    }
}

impl Strip {
    /// The ink at a place between two columns' middles.
    fn at(&self, x: f64) -> f64 {
        let place = x - 0.5;
        if place < 0.0 {
            return 0.0;
        }
        let (column, part) = (place as usize, place.fract());
        let ink = |column: usize| self.columns.get(column).copied().unwrap_or_default();
        ink(column) * (1.0 - part) + ink(column + 1) * part
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One line of letters as bars, each with the width it takes and one clear pixel on each side.
    fn line(letters: &[usize]) -> (Ink, Vec<Fragment>) {
        let width = letters.iter().sum::<usize>() + 20;
        let mut row = vec![0; width];
        let mut x = 10;
        for letter in letters {
            row[x + 1..x + letter - 1].fill(200);
            x += letter;
        }
        let ink = Ink {
            width,
            height: 10,
            pixels: row.repeat(10),
        };
        let piece = Fragment {
            text: "x".repeat(letters.len()),
            left: 11.0,
            top: 0.0,
            width: (x - 12) as f64,
            height: 10.0,
        };
        (ink, vec![piece])
    }

    #[test]
    fn equally_wide_letters_are_monospaced() {
        let (ink, found) = line(&[8; 20]);
        let cell = character_width(&ink, &found).expect("monospaced");
        assert!((cell - 8.0).abs() < 0.15, "{cell}");
    }

    #[test]
    fn letters_of_different_widths_are_not() {
        let (ink, found) = line(&[8, 4, 11, 7, 5, 12, 8, 4, 9, 6, 11, 5, 8, 10, 4, 7, 12, 6, 9, 5]);
        assert_eq!(character_width(&ink, &found), None);
    }

    #[test]
    fn a_few_letters_are_not_enough_to_tell() {
        let (ink, found) = line(&[8; 5]);
        assert_eq!(character_width(&ink, &found), None);
    }

    #[test]
    fn a_box_that_is_off_is_moved_to_the_ink() {
        let (ink, mut found) = line(&[8; 20]);
        found[0].left += 3.0;
        tighten(&ink, &mut found, 8.0);
        assert_eq!((found[0].left, found[0].width), (11.0, 158.0));
    }

    /// The bars of `line` with a cell left empty after each of the `spaces`.
    fn spaced(text: &str, signs: usize, spaces: &[usize]) -> (Ink, Vec<Fragment>) {
        let (mut ink, mut found) = line(&vec![8; signs + spaces.len()]);
        for row in 0..ink.height {
            for space in spaces {
                let left = row * ink.width + 10 + space * 8;
                ink.pixels[left..left + 8].fill(0);
            }
        }
        found[0].text = text.into();
        (ink, found)
    }

    #[test]
    fn spaces_are_where_the_cells_are_empty() {
        let (ink, mut found) = spaced("fn main () {", 9, &[2, 9]);
        respace(&ink, &mut found, 8.0);
        assert_eq!(found[0].text, "fn main() {");
    }

    /// On macOS 15 the box of `fn main () {` was off, and the line kept its space.
    #[test]
    fn a_box_too_high_or_too_low_does_not_matter() {
        let (one, found) = spaced("fn main () {", 9, &[2, 9]);
        // Another line, with no spaces, four rows below.
        let (other, _) = line(&[8; 11]);
        let ink = Ink {
            width: one.width,
            height: 24,
            pixels: [one.pixels, vec![0; 4 * one.width], other.pixels].concat(),
        };
        for shift in [-4.0, -2.0, 0.0, 2.0, 4.0] {
            let mut found = found.clone();
            found[0].top += shift;
            found[0].height += 1.0;
            respace(&ink, &mut found, 8.0);
            assert_eq!(found[0].text, "fn main() {", "{shift}");
        }
    }

    #[test]
    fn two_pieces_of_a_word_are_joined() {
        let (ink, found) = spaced("", 9, &[2, 9]);
        let cut = |text: &str, from: f64, cells: f64| Fragment {
            text: text.into(),
            left: 11.0 + from * 8.0,
            width: cells * 8.0 - 2.0,
            ..found[0].clone()
        };
        let mut apart = vec![cut("() {", 7.0, 4.0), cut("fn main", 0.0, 7.0)];
        respace(&ink, &mut apart, 8.0);
        let texts: Vec<&str> = apart.iter().map(|piece| piece.text.as_str()).collect();
        assert_eq!(texts, ["fn main() {"]);
    }

    #[test]
    fn a_line_with_a_sign_too_few_keeps_its_spaces() {
        let (ink, mut found) = spaced("fn man () {", 9, &[2, 9]);
        respace(&ink, &mut found, 8.0);
        assert_eq!(found[0].text, "fn man () {");
    }

    #[test]
    fn a_line_on_its_own_colour_is_still_monospaced() {
        let (mut ink, found) = line(&[8; 20]);
        for pixel in &mut ink.pixels {
            *pixel += 60;
        }
        assert!(character_width(&ink, &found).is_some());
    }
}
