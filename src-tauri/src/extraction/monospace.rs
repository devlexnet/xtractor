//! Telling monospaced type, as code is set in, from ordinary type. The engine gives no indentation,
//! and putting it back is only right where every character is equally wide: elsewhere the spaces
//! would be a guess, as before a centred heading (ADR 0002).
//!
//! In monospaced type the gaps between characters are evenly spaced, so a grid can be laid over the
//! lines that meets almost no ink. In ordinary type any such grid cuts through letters. The widths
//! of the lines alone don't tell: a centred heading over a line of text often looks like code.

use super::layout::Fragment;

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

    #[test]
    fn a_line_on_its_own_colour_is_still_monospaced() {
        let (mut ink, found) = line(&[8; 20]);
        for pixel in &mut ink.pixels {
            *pixel += 60;
        }
        assert!(character_width(&ink, &found).is_some());
    }
}
