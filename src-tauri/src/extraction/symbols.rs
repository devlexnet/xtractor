//! Key symbols (⌘ ⌥ ⇧ ⏎ …) and a few other signs the engine has no letters for. It never gives them,
//! not even as an alternative, so they are recognised by their shape: each part of the Screenshot
//! is compared with the symbols as this Mac's fonts draw them, and is taken for one only when it is
//! clearly closer to it than to any ordinary sign (ADR 0005).
//!
//! The engine then reads a picture with a plain letter standing in for each symbol, which keeps the
//! rest of the line readable, and the symbols are put back where the letters came out.

use super::layout::Fragment;

/// The symbols looked for. ↑ is not among them: it is too close to the Chinese 个. Nor is ±, which
/// small type makes a +.
pub const SYMBOLS: &str = "⌘⌥⌃⇧⇪⏎↩⌫⌦⎋⇥←↓✓≠";

/// What a symbol must be told from.
pub const SIGNS: &str =
    "!\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\
    ÆØÅæøåÄÖÜäöüßéèêñç€•→↑±™°×·–—…“”‘’«»ΔΛΞΠΣλжЖФДЛ\
    ↖↗↘↙↔↕⇐⇒⇑⇓⇔÷√∨∧∞≈≤≥▲△▼▽▶◀▷◁●○■□◆◇★☆♥♪✗✕➜";

/// The same, from East Asian writing.
pub const EAST_ASIAN_SIGNS: &str =
    "个人入八仑合含令小士土卜十千口日目田国回不木本米大太天丁下上工王干于午牛生主玉亡企介会今金全余舍个术ㅅㅈㅊ스소トくへ";

/// The letter that stands in for a symbol, and what the engine may make of it.
pub const STAND_IN: &str = "D";
const STAND_INS_READ: &str = "D0O";

/// The sides of the grid a shape is laid on.
const GRID: usize = 24;
/// What a shape's numbers, which squared add up to one, are multiplied by to fit in a byte.
const SCALE: f32 = 500.0;

/// How alike a part and a symbol must be, where 1 is the same.
const ALIKE: f32 = 0.90;
/// How much more alike than the nearest ordinary sign.
const CLEARLY: f32 = 0.13;
/// A part this much like a symbol is nearly the same, and then a smaller lead is clear too: in small
/// type ⌘ and × are close.
const NEARLY_THE_SAME: f32 = 0.95;
const LEADING: f32 = 0.06;

/// Neighbouring pixels that differ no more than this, in any colour, belong to one ground.
const STEP: u8 = 5;
/// A smooth area smaller than this many pixels is part of a letter, not a ground.
const GROUND: usize = 400;
/// The least a part must differ from its ground, all colours added up.
const CONTRAST: i32 = 90;
/// Parts larger than this are no letters.
const LARGEST: usize = 160;
/// The smallest symbol that can be told.
const SMALLEST: usize = 4;

/// Gaps as a part of a capital's height: up to the first there is no space, from the second there is
/// one, and between them the engine's reading decides.
const NO_SPACE: f64 = 0.24;
const SPACE: f64 = 0.30;
/// The same between two symbols, as keys are often spaced out a little.
const SPACE_BETWEEN_KEYS: f64 = 0.40;

/// A picture as rows of red, green and blue.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[u8; 3]>,
}

/// A rectangle in pixels; the right and bottom are just outside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}

impl Place {
    fn width(&self) -> usize {
        self.right - self.left
    }

    fn height(&self) -> usize {
        self.bottom - self.top
    }

    fn with(&self, other: &Place) -> Place {
        Place {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    fn holds(&self, other: &Place) -> bool {
        self.with(other) == *self
    }

    /// Whether the two share some height, as on one line.
    fn beside(&self, other: &Place) -> bool {
        self.top < other.bottom && other.top < self.bottom
    }

    /// The pixels between the two from side to side; none when one is over the other.
    fn gap(&self, other: &Place) -> usize {
        let apart = self.left.max(other.left);
        apart.saturating_sub(self.right.min(other.right))
    }
}

/// A connected part of the picture that is not ground: a letter, or a piece of one.
#[derive(Clone, Copy)]
struct Part {
    place: Place,
    /// Which ground it lies on.
    ground: u32,
}

/// How a sign looks: a shape as `Look::of` makes it, and the size it was drawn at.
#[derive(Clone, PartialEq)]
struct Look {
    shape: [i8; GRID * GRID],
    height: f32,
    /// The logarithm of its width over its height.
    ratio: f32,
}

/// The signs to compare with, as drawn by this Mac's fonts.
#[derive(Default)]
pub struct Looks {
    symbols: Vec<(char, Look)>,
    signs: Vec<(char, Look)>,
}

/// Whether there is a space between a symbol and its neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Space {
    Yes,
    No,
    Unclear,
}

/// A symbol found in a picture.
#[derive(Clone, Debug)]
pub struct Symbol {
    pub sign: char,
    pub place: Place,
    /// The top and the foot of the capitals on its line.
    pub top: usize,
    pub foot: usize,
    pub ground: [u8; 3],
    pub ink: [u8; 3],
    /// The space before and after it; none at the end of a line.
    before: Option<Space>,
    after: Option<Space>,
}

impl Symbol {
    fn middle(&self) -> f64 {
        (self.place.left + self.place.right) as f64 / 2.0
    }

    /// Whether it is on the line of a piece of text.
    fn on(&self, piece: &Fragment) -> bool {
        let line = (self.top + self.foot) as f64 / 2.0;
        line > piece.top && line < piece.top + piece.height
    }
}

/// A word the engine read: where its characters are in the text, and its sides in pixels.
pub struct Word {
    pub first: usize,
    pub count: usize,
    pub left: f64,
    pub right: f64,
}

impl Looks {
    /// Adds a sign drawn in black on white in its own part of a picture.
    pub fn add(&mut self, sign: char, sheet: &Picture, cell: Place) {
        let white = [255; 3];
        let mut inked: Option<Place> = None;
        for y in cell.top..cell.bottom {
            for x in cell.left..cell.right {
                if difference(sheet.pixels[y * sheet.width + x], white) > CONTRAST / 2 {
                    let pixel = Place {
                        left: x,
                        top: y,
                        right: x + 1,
                        bottom: y + 1,
                    };
                    inked = Some(inked.map_or(pixel, |place| place.with(&pixel)));
                }
            }
        }
        let Some(look) = inked.and_then(|place| Look::of(sheet, place, white)) else {
            return;
        };
        let known = if SYMBOLS.contains(sign) {
            &mut self.symbols
        } else {
            &mut self.signs
        };
        // Many fonts borrow a sign they lack from the same other font.
        if !known.iter().any(|(other, drawn)| *other == sign && *drawn == look) {
            known.push((sign, look));
        }
    }
}

impl Look {
    /// The ink in a place, stretched to a square grid without changing its proportions, softened a
    /// little so half a pixel matters less, and evened out so only the shape counts. None when
    /// there is too little ink to tell.
    fn of(picture: &Picture, place: Place, ground: [u8; 3]) -> Option<Look> {
        /// Samples to a side of a square of the grid.
        const FINE: usize = 3;
        let (width, height) = (place.width(), place.height());
        let ink: Vec<f32> = (place.top..place.bottom)
            .flat_map(|y| &picture.pixels[y * picture.width + place.left..y * picture.width + place.right])
            .map(|pixel| difference(*pixel, ground) as f32)
            .collect();
        let most = ink.iter().copied().fold(0.0, f32::max);
        if most < CONTRAST as f32 {
            return None;
        }
        let side = width.max(height) as f32;
        let (left, top) = ((side - width as f32) / 2.0, (side - height as f32) / 2.0);
        let at = |x: isize, y: isize| {
            let inside = x >= 0 && y >= 0 && x < width as isize && y < height as isize;
            if inside {
                ink[y as usize * width + x as usize]
            } else {
                0.0
            }
        };
        let mut grid = [0.0_f32; GRID * GRID];
        for row in 0..GRID * FINE {
            let y = (row as f32 + 0.5) / (GRID * FINE) as f32 * side - top - 0.5;
            let (above, down) = (y.floor() as isize, y - y.floor());
            for column in 0..GRID * FINE {
                let x = (column as f32 + 0.5) / (GRID * FINE) as f32 * side - left - 0.5;
                let (before, along) = (x.floor() as isize, x - x.floor());
                grid[row / FINE * GRID + column / FINE] +=
                    (at(before, above) * (1.0 - along) + at(before + 1, above) * along) * (1.0 - down)
                        + (at(before, above + 1) * (1.0 - along) + at(before + 1, above + 1) * along) * down;
            }
        }
        let mut soft = [0.0_f32; GRID * GRID];
        for (index, value) in soft.iter_mut().enumerate() {
            let (x, y) = (index % GRID, index / GRID);
            let (mut sum, mut weights) = (0.0, 0.0);
            for row in y.saturating_sub(1)..(y + 2).min(GRID) {
                for column in x.saturating_sub(1)..(x + 2).min(GRID) {
                    let weight = if (column, row) == (x, y) { 2.0 } else { 1.0 };
                    sum += grid[row * GRID + column] * weight;
                    weights += weight;
                }
            }
            *value = sum / weights;
        }
        let mean = soft.iter().sum::<f32>() / soft.len() as f32;
        let length = soft.iter().map(|value| (value - mean).powi(2)).sum::<f32>().sqrt();
        Some(Look {
            shape: soft.map(|value| ((value - mean) / length * SCALE).round() as i8),
            height: height as f32,
            ratio: (width as f32 / height as f32).ln(),
        })
    }

    /// The sign it is most like, and how alike they are.
    fn nearest<'a>(&self, looks: impl Iterator<Item = &'a (char, Look)>) -> Option<(char, f32)> {
        /// Signs drawn larger than this all look the same.
        const LARGE: f32 = 32.0;
        looks
            .filter(|(_, other)| {
                let size = (self.height.min(LARGE) / other.height.min(LARGE)).ln();
                size.abs() < 0.3 && (self.ratio - other.ratio).abs() < 0.3
            })
            .map(|(sign, other)| (*sign, self.alike(other)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }

    fn alike(&self, other: &Look) -> f32 {
        let sum: i32 = self
            .shape
            .iter()
            .zip(&other.shape)
            .map(|(a, b)| i32::from(*a) * i32::from(*b))
            .sum();
        sum as f32 / (SCALE * SCALE)
    }
}

/// The symbols in a picture, from left to right.
pub fn find(picture: &Picture, looks: &Looks) -> Vec<Symbol> {
    let grounds = grounds(picture);
    let parts = joined(split(parts(picture, &grounds), picture, &grounds), picture);
    let mut found: Vec<(char, Part, [u8; 3])> = Vec::new();
    for part in &parts {
        let ground = colour_round(picture, &grounds, part);
        if let Some(sign) = recognised(picture, part.place, ground, looks) {
            found.push((sign, *part, ground));
        } else if let Some(bar) = parts.iter().find(|bar| is_bar_of(bar, part)) {
            // In large type the bar of ⇥ stands clear of its arrow.
            let place = part.place.with(&bar.place);
            let arrow = Look::of(picture, part.place, ground).and_then(|look| look.nearest(looks.signs.iter()));
            if arrow.is_some_and(|(sign, _)| sign == '→') && recognised(picture, place, ground, looks) == Some('⇥')
            {
                found.push(('⇥', Part { place, ..*part }, ground));
            }
        }
    }
    found.sort_by_key(|(_, part, _)| part.place.left);
    let modifiers: Vec<Place> = found
        .iter()
        .filter(|(sign, ..)| "⌘⌥⇧".contains(*sign))
        .map(|(_, part, _)| part.place)
        .collect();
    found.retain(|(sign, part, _)| {
        *sign != '⌃'
            || modifiers
                .iter()
                .any(|other| other.beside(&part.place) && other.gap(&part.place) < 3 * other.width())
    });
    let places: Vec<Place> = found.iter().map(|(_, part, _)| part.place).collect();
    found
        .into_iter()
        .map(|(sign, part, ground)| symbol(picture, &parts, &places, sign, &part, ground))
        .collect()
}

/// The symbol in a place, if one is there. ⌃ may still be a ^, which has the same shape.
fn recognised(picture: &Picture, place: Place, ground: [u8; 3], looks: &Looks) -> Option<char> {
    let (width, height) = (place.width(), place.height());
    if width < SMALLEST || height < SMALLEST || width > 4 * height {
        return None;
    }
    let look = Look::of(picture, place, ground)?;
    let (sign, alike) = look.nearest(looks.symbols.iter()).filter(|(_, alike)| *alike > ALIKE)?;
    let others = looks.signs.iter().filter(|(other, _)| !(sign == '⌃' && *other == '^'));
    let lead = alike - look.nearest(others).map_or(0.0, |(_, alike)| alike);
    let clear = if sign == '⌃' {
        0.0
    } else if alike > NEARLY_THE_SAME {
        LEADING
    } else {
        CLEARLY
    };
    (lead > clear).then_some(sign)
}

/// Whether a part is a thin upright line just right of the other, and about as high.
fn is_bar_of(bar: &Part, part: &Part) -> bool {
    let (line, arrow) = (bar.place, part.place);
    line.left >= arrow.right
        && line.beside(&arrow)
        && line.left - arrow.right <= arrow.height() / 2
        && line.width() * 3 <= line.height()
        && line.height() * 2 >= arrow.height()
        && line.height() <= arrow.height() * 2
}

/// A symbol with what its line says about it.
fn symbol(picture: &Picture, parts: &[Part], symbols: &[Place], sign: char, part: &Part, ground: [u8; 3]) -> Symbol {
    let place = part.place;
    let size = place.width().max(place.height());
    // The letters beside it say how high a capital is; symbols are often a little higher.
    let near: Vec<Place> = parts
        .iter()
        .map(|other| other.place)
        .filter(|other| !symbols.iter().any(|symbol| symbol.holds(other)))
        .filter(|other| other.beside(&place) && other.gap(&place) < 6 * size && other.height() < 3 * size)
        .collect();
    let top = near.iter().map(|other| other.top).min().unwrap_or(place.top);
    let mut feet: Vec<usize> = near.iter().map(|other| other.bottom).collect();
    feet.sort_unstable();
    let foot = feet.get(feet.len() / 2).copied().unwrap_or(place.bottom).max(top + 1);
    let line = Place {
        top,
        bottom: foot,
        ..place
    };
    let capital = (foot - top) as f64;
    let gaps = |after: bool| {
        parts
            .iter()
            .map(|other| other.place)
            .filter(|other| other.beside(&line) && other.height() < 3 * size)
            .filter(|other| {
                if after {
                    other.left >= place.right
                } else {
                    other.right <= place.left
                }
            })
            .min_by_key(|other| other.gap(&place))
            .map(|other| {
                let key = symbols.iter().any(|symbol| symbol.holds(&other));
                let space = if key { SPACE_BETWEEN_KEYS } else { SPACE };
                match other.gap(&place) as f64 / capital {
                    gap if gap <= NO_SPACE => Space::No,
                    gap if gap >= space => Space::Yes,
                    _ => Space::Unclear,
                }
            })
    };
    let ink = (place.top..place.bottom)
        .flat_map(|y| &picture.pixels[y * picture.width + place.left..y * picture.width + place.right])
        .max_by_key(|pixel| difference(**pixel, ground));
    Symbol {
        sign,
        place,
        top,
        foot,
        ground,
        ink: ink.copied().unwrap_or_default(),
        before: gaps(false),
        after: gaps(true),
    }
}

fn difference(a: [u8; 3], b: [u8; 3]) -> i32 {
    a.iter().zip(b).map(|(a, b)| i32::from(a.abs_diff(b))).sum()
}

fn close(a: [u8; 3], b: [u8; 3], step: u8) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= step)
}

/// For each pixel the ground it belongs to, or 0. A ground is a large area whose colour changes
/// only little by little, so a wash is one ground, and a button or a key cap is one of its own.
fn grounds(picture: &Picture) -> Vec<u32> {
    let (width, pixels) = (picture.width, &picture.pixels);
    let mut grounds = vec![0_u32; pixels.len()];
    let mut large = vec![false];
    let mut next = Vec::new();
    for start in 0..pixels.len() {
        if grounds[start] != 0 {
            continue;
        }
        let ground = large.len() as u32;
        let mut size = 0;
        grounds[start] = ground;
        next.push(start);
        while let Some(at) = next.pop() {
            size += 1;
            let x = at % width;
            let around = [
                (x > 0).then(|| at - 1),
                (x + 1 < width).then(|| at + 1),
                at.checked_sub(width),
                Some(at + width).filter(|below| *below < pixels.len()),
            ];
            for other in around.into_iter().flatten() {
                if grounds[other] == 0 && close(pixels[at], pixels[other], STEP) {
                    grounds[other] = ground;
                    next.push(other);
                }
            }
        }
        large.push(size >= GROUND);
    }
    for ground in &mut grounds {
        if !large[*ground as usize] {
            *ground = 0;
        }
    }
    grounds
}

/// The connected parts that are not ground and no larger than a letter.
fn parts(picture: &Picture, grounds: &[u32]) -> Vec<Part> {
    let width = picture.width;
    let mut seen = vec![false; grounds.len()];
    let mut next = Vec::new();
    let mut parts = Vec::new();
    // The first pixel met of a part is in its top row, so what is above it is its ground.
    for start in width..grounds.len() {
        if seen[start] || grounds[start] != 0 {
            continue;
        }
        let pixel = |at: usize| {
            let (left, top) = (at % width, at / width);
            Place {
                left,
                top,
                right: left + 1,
                bottom: top + 1,
            }
        };
        let mut place = pixel(start);
        seen[start] = true;
        next.push(start);
        while let Some(at) = next.pop() {
            place = place.with(&pixel(at));
            let (x, y) = (at % width, at / width);
            for row in y.saturating_sub(1)..(y + 2).min(picture.height) {
                for other in row * width + x.saturating_sub(1)..row * width + (x + 2).min(width) {
                    if !seen[other] && grounds[other] == 0 {
                        seen[other] = true;
                        next.push(other);
                    }
                }
            }
        }
        if place.width().max(place.height()) <= LARGEST {
            parts.push(Part {
                place,
                ground: grounds[start - width],
            });
        }
    }
    parts
}

/// Takes apart signs that touch, as in small type, where hardly any ink joins them.
fn split(parts: Vec<Part>, picture: &Picture, grounds: &[u32]) -> Vec<Part> {
    /// A column with less than this part of the strongest ink is between two signs.
    const FAINT: f32 = 0.25;
    let mut out = Vec::new();
    for part in parts {
        let place = part.place;
        if place.width() * 10 <= place.height() * 11 {
            out.push(part);
            continue;
        }
        let ground = colour_round(picture, grounds, &part);
        let ink = |x: usize, y: usize| difference(picture.pixels[y * picture.width + x], ground);
        let columns: Vec<i32> = (place.left..place.right)
            .map(|x| (place.top..place.bottom).map(|y| ink(x, y)).max().unwrap_or(0))
            .collect();
        let least = (columns.iter().copied().max().unwrap_or(0) as f32 * FAINT) as i32;
        let mut left = place.left;
        for signs in columns.split(|column| *column < least) {
            let right = left + signs.len();
            let inked = |y: &usize| (left..right).any(|x| ink(x, *y) >= least);
            let rows = (place.top..place.bottom)
                .find(inked)
                .zip((place.top..place.bottom).rfind(inked));
            if let Some((top, bottom)) = rows {
                let place = Place {
                    left,
                    top,
                    right,
                    bottom: bottom + 1,
                };
                out.push(Part { place, ..part });
            }
            left = right + 1;
        }
    }
    out
}

/// Puts parts that are over each other together: the two strokes of ⌥, the cross in ⌫.
fn joined(mut parts: Vec<Part>, picture: &Picture) -> Vec<Part> {
    parts.sort_by_key(|part| part.place.left);
    let mut gone = vec![false; parts.len()];
    for at in 0..parts.len() {
        if gone[at] {
            continue;
        }
        loop {
            let one = parts[at];
            let more = (at + 1..parts.len())
                .take_while(|other| parts[*other].place.left < one.place.right)
                .find(|other| !gone[*other] && together(&one, &parts[*other], picture));
            let Some(more) = more else { break };
            gone[more] = true;
            parts[at].place = one.place.with(&parts[more].place);
        }
    }
    let mut gone = gone.into_iter();
    parts.retain(|_| !gone.next().unwrap_or_default());
    parts
}

fn together(one: &Part, other: &Part, picture: &Picture) -> bool {
    let (a, b) = (one.place, other.place);
    if one.ground != other.ground {
        // The inside of a large ⌫ is a ground of its own, of the same colour as the one outside.
        let above = |place: Place| picture.pixels[(place.top.max(1) - 1) * picture.width + place.left];
        return a.holds(&b) && close(above(a), above(b), 3);
    }
    let over = a.right.min(b.right).saturating_sub(a.left.max(b.left));
    let height = a.height().max(b.height());
    let between = a.top.max(b.top).saturating_sub(a.bottom.min(b.bottom));
    over * 100 >= 35 * a.width().min(b.width())
        && over > 0
        && between < (height / 3).max(2)
        && a.with(&b).height() * 4 < height * 7
}

/// The colour of the ground just round a part, which on a wash is not the same everywhere.
fn colour_round(picture: &Picture, grounds: &[u32], part: &Part) -> [u8; 3] {
    let Place {
        left,
        top,
        right,
        bottom,
    } = part.place;
    let (left, top) = (left.saturating_sub(1), top.saturating_sub(1));
    let (right, bottom) = (right.min(picture.width - 1), bottom.min(picture.height - 1));
    let across = (left..=right).flat_map(|x| [(x, top), (x, bottom)]);
    let down = (top..=bottom).flat_map(|y| [(left, y), (right, y)]);
    let (mut sum, mut count) = ([0_u32; 3], 0);
    for (x, y) in across.chain(down) {
        let at = y * picture.width + x;
        if grounds[at] == part.ground && part.ground != 0 {
            for (sum, colour) in sum.iter_mut().zip(picture.pixels[at]) {
                *sum += u32::from(colour);
            }
            count += 1;
        }
    }
    if count == 0 {
        return picture.pixels[top * picture.width + left];
    }
    sum.map(|sum| (sum / count) as u8)
}

/// Puts the symbols where the letters standing in for them came out. `read` holds what the engine
/// gave, each piece with its words.
pub fn put_back(read: Vec<(Fragment, Vec<Word>)>, symbols: &[Symbol]) -> Vec<Fragment> {
    let mut used: Vec<Vec<(usize, &Symbol)>> = read.iter().map(|_| Vec::new()).collect();
    let mut alone = Vec::new();
    for symbol in symbols {
        let spot = read.iter().enumerate().find_map(|(at, (piece, words))| {
            let taken = |index: usize| used[at].iter().any(|(other, _)| *other == index);
            Some((at, stand_in(piece, words, symbol, symbols, taken)?))
        });
        match spot {
            Some((at, index)) => used[at].push((index, symbol)),
            None => alone.push(symbol),
        }
    }
    let mut pieces: Vec<Fragment> = read
        .into_iter()
        .zip(&used)
        .map(|((piece, _), symbols)| match symbols.as_slice() {
            [] => piece,
            symbols => Fragment {
                text: replaced(&piece.text, symbols),
                ..piece
            },
        })
        .collect();
    pieces.extend(alone.iter().map(|symbol| Fragment {
        text: symbol.sign.to_string(),
        left: symbol.place.left as f64,
        top: symbol.top as f64,
        width: symbol.place.width() as f64,
        height: (symbol.foot - symbol.top) as f64,
    }));
    for symbol in symbols {
        attach(&mut pieces, symbol);
    }
    pieces
}

/// Which character of a piece stands in for the symbol, if the piece lies there.
fn stand_in(
    piece: &Fragment,
    words: &[Word],
    symbol: &Symbol,
    symbols: &[Symbol],
    taken: impl Fn(usize) -> bool,
) -> Option<usize> {
    if !symbol.on(piece) {
        return None;
    }
    let letters: Vec<char> = piece.text.chars().collect();
    let over = |word: &Word, symbol: &Symbol| {
        symbol.on(piece) && symbol.middle() > word.left - 2.0 && symbol.middle() < word.right + 2.0
    };
    words.iter().filter(|word| over(word, symbol)).find_map(|word| {
        let along = (symbol.middle() - word.left) / (word.right - word.left).max(1.0) * word.count as f64 - 0.5;
        let off = |index: &usize| ((index - word.first) as f64 - along).abs();
        // A word of nothing but symbols: whatever the engine read there stands in for them.
        let all = symbols.iter().filter(|symbol| over(word, symbol)).count() == word.count;
        (word.first..word.first + word.count)
            .filter(|index| (all || STAND_INS_READ.contains(letters[*index])) && !taken(*index))
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .filter(|index| off(index) < 2.0)
    })
}

/// The text with its stand-ins replaced, and spaces beside them as the picture has them.
fn replaced(text: &str, symbols: &[(usize, &Symbol)]) -> String {
    let mut out = String::new();
    // The symbol just before, and whether the engine gave a space since.
    let mut last: Option<&Symbol> = None;
    let mut spaced = false;
    for (index, letter) in text.chars().enumerate() {
        if letter == ' ' {
            spaced = true;
            continue;
        }
        let symbol = symbols.iter().find(|(at, _)| *at == index).map(|(_, symbol)| *symbol);
        let space = match (
            last.and_then(|last| last.after),
            symbol.and_then(|symbol| symbol.before),
        ) {
            (Some(Space::Yes), _) | (_, Some(Space::Yes)) => true,
            (Some(Space::No), _) | (_, Some(Space::No)) => false,
            // Keys pressed together are written together.
            (Some(Space::Unclear), Some(Space::Unclear)) => false,
            _ => spaced,
        };
        if space && !out.is_empty() {
            out.push(' ');
        }
        out.push(symbol.map_or(letter, |symbol| symbol.sign));
        last = symbol;
        spaced = false;
    }
    out
}

/// Joins a symbol at the end of a piece to the piece it touches: pieces on one line are otherwise
/// set apart by a space.
fn attach(pieces: &mut Vec<Fragment>, symbol: &Symbol) {
    let (left, right) = (symbol.place.left as f64, symbol.place.right as f64);
    let slack = symbol.place.width() as f64 / 2.0;
    if symbol.before == Some(Space::No) {
        let starts = |piece: &Fragment| piece.text.starts_with(symbol.sign) && (piece.left - left).abs() < slack;
        let ends = |piece: &Fragment| (piece.left + piece.width - left).abs() < slack && piece.left < left;
        join(
            pieces,
            |piece| symbol.on(piece) && ends(piece),
            |piece| symbol.on(piece) && starts(piece),
        );
    }
    if symbol.after == Some(Space::No) {
        let ends =
            |piece: &Fragment| piece.text.ends_with(symbol.sign) && (piece.left + piece.width - right).abs() < slack;
        let starts = |piece: &Fragment| (piece.left - right).abs() < slack;
        join(
            pieces,
            |piece| symbol.on(piece) && ends(piece),
            |piece| symbol.on(piece) && starts(piece),
        );
    }
}

fn join(pieces: &mut Vec<Fragment>, first: impl Fn(&Fragment) -> bool, second: impl Fn(&Fragment) -> bool) {
    let (Some(one), Some(two)) = (pieces.iter().position(first), pieces.iter().position(second)) else {
        return;
    };
    if one == two {
        return;
    }
    let other = pieces[two].clone();
    let piece = &mut pieces[one];
    let bottom = (piece.top + piece.height).max(other.top + other.height);
    piece.text.push_str(&other.text);
    piece.width = other.left + other.width - piece.left;
    piece.top = piece.top.min(other.top);
    piece.height = bottom - piece.top;
    pieces.remove(two);
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [u8; 3] = [255; 3];
    const BLACK: [u8; 3] = [0; 3];

    /// A box standing in for a capital.
    const CAPITAL: [&str; 10] = ["########"; 10];
    /// Three signs as unlike each other as a symbol and a letter.
    const CROSS: [&str; 10] = [
        "...##...", "...##...", "...##...", "...##...", "########", "########", "...##...", "...##...", "...##...",
        "...##...",
    ];
    const CORNER: [&str; 10] = [
        "##......", "##......", "##......", "##......", "##......", "##......", "##......", "##......", "########",
        "########",
    ];
    const ROOF: [&str; 10] = [
        "...##...", "...##...", "..####..", "..####..", ".##..##.", ".##..##.", "##....##", "##....##", "........",
        "........",
    ];

    fn blank(width: usize, height: usize, colour: [u8; 3]) -> Picture {
        Picture {
            width,
            height,
            pixels: vec![colour; width * height],
        }
    }

    fn fill(picture: &mut Picture, place: Place, colour: [u8; 3]) {
        for y in place.top..place.bottom {
            picture.pixels[y * picture.width + place.left..y * picture.width + place.right].fill(colour);
        }
    }

    /// Draws a sign at twice its size, 16 by 20 pixels.
    fn draw(picture: &mut Picture, sign: &[&str], left: usize, top: usize, colour: [u8; 3]) {
        for (y, row) in sign.iter().enumerate() {
            for (x, _) in row.chars().enumerate().filter(|(_, dot)| *dot == '#') {
                let (left, top) = (left + 2 * x, top + 2 * y);
                let place = Place {
                    left,
                    top,
                    right: left + 2,
                    bottom: top + 2,
                };
                fill(picture, place, colour);
            }
        }
    }

    /// Here ⌘ is a cross, ⌃ and ^ are both a roof, and L and O are ordinary letters.
    fn looks() -> Looks {
        let mut looks = Looks::default();
        for (sign, shape) in [('⌘', CROSS), ('⌃', ROOF), ('^', ROOF), ('L', CORNER), ('O', CAPITAL)] {
            let mut sheet = blank(40, 40, WHITE);
            draw(&mut sheet, &shape, 10, 10, BLACK);
            looks.add(
                sign,
                &sheet,
                Place {
                    left: 0,
                    top: 0,
                    right: 40,
                    bottom: 40,
                },
            );
        }
        looks
    }

    fn signs(picture: &Picture) -> String {
        find(picture, &looks()).iter().map(|symbol| symbol.sign).collect()
    }

    #[test]
    fn a_symbol_is_told_from_letters() {
        let mut picture = blank(120, 60, WHITE);
        draw(&mut picture, &CORNER, 20, 20, BLACK);
        draw(&mut picture, &CROSS, 50, 20, BLACK);
        draw(&mut picture, &CAPITAL, 80, 20, BLACK);
        assert_eq!(signs(&picture), "⌘");
    }

    #[test]
    fn light_on_dark_is_the_same() {
        let mut picture = blank(60, 60, [30; 3]);
        draw(&mut picture, &CROSS, 20, 20, [230; 3]);
        assert_eq!(signs(&picture), "⌘");
    }

    #[test]
    fn a_roof_is_control_only_beside_another_modifier() {
        let mut picture = blank(140, 60, WHITE);
        draw(&mut picture, &ROOF, 20, 20, BLACK);
        draw(&mut picture, &CORNER, 42, 20, BLACK);
        assert_eq!(signs(&picture), "");
        draw(&mut picture, &CROSS, 64, 20, BLACK);
        assert_eq!(signs(&picture), "⌃⌘");
    }

    #[test]
    fn symbols_are_found_on_a_key_cap_on_a_wash() {
        let mut picture = blank(200, 80, WHITE);
        for y in 0..80 {
            for x in 0..200 {
                picture.pixels[y * 200 + x] = [60 + x as u8 / 2, 80, 240 - x as u8 / 2];
            }
        }
        let cap = Place {
            left: 80,
            top: 15,
            right: 130,
            bottom: 65,
        };
        fill(&mut picture, cap, [150, 150, 250]);
        draw(&mut picture, &CROSS, 97, 30, WHITE);
        draw(&mut picture, &CROSS, 20, 30, WHITE);
        assert_eq!(signs(&picture), "⌘⌘");
    }

    #[test]
    fn nothing_is_found_in_an_empty_picture() {
        assert_eq!(signs(&blank(50, 50, WHITE)), "");
    }

    fn symbol(sign: char, left: usize, before: Option<Space>, after: Option<Space>) -> Symbol {
        Symbol {
            sign,
            place: Place {
                left,
                top: 10,
                right: left + 10,
                bottom: 20,
            },
            top: 10,
            foot: 20,
            ground: WHITE,
            ink: BLACK,
            before,
            after,
        }
    }

    /// A line of text with letters 10 pixels wide, as the engine gives it.
    fn read(text: &str, left: f64) -> (Fragment, Vec<Word>) {
        let mut words = Vec::new();
        let mut first = 0;
        for word in text.split(' ') {
            let count = word.chars().count();
            let from = left + 10.0 * first as f64;
            words.push(Word {
                first,
                count,
                left: from,
                right: from + 10.0 * count as f64,
            });
            first += count + 1;
        }
        let width = 10.0 * text.chars().count() as f64;
        let piece = Fragment {
            text: text.into(),
            left,
            top: 8.0,
            width,
            height: 14.0,
        };
        (piece, words)
    }

    fn texts(pieces: &[Fragment]) -> Vec<&str> {
        pieces.iter().map(|piece| piece.text.as_str()).collect()
    }

    #[test]
    fn a_symbol_takes_the_place_of_its_stand_in() {
        let command = symbol('⌘', 60, Some(Space::Yes), Some(Space::No));
        assert_eq!(
            texts(&put_back(vec![read("Press DD now", 0.0)], &[command])),
            ["Press ⌘D now"]
        );
    }

    #[test]
    fn spaces_beside_a_symbol_are_those_in_the_picture() {
        let command = symbol('⌘', 60, Some(Space::Yes), Some(Space::No));
        assert_eq!(texts(&put_back(vec![read("Press D K", 0.0)], &[command])), ["Press ⌘K"]);
        let command = symbol('⌘', 50, Some(Space::Yes), Some(Space::Yes));
        assert_eq!(texts(&put_back(vec![read("PressDK", 0.0)], &[command])), ["Press ⌘ K"]);
    }

    #[test]
    fn a_word_of_symbols_leaves_no_misread_stand_in() {
        let keys = [
            symbol('⌥', 0, None, Some(Space::No)),
            symbol('⎋', 10, Some(Space::No), None),
        ];
        assert_eq!(texts(&put_back(vec![read("DR", 0.0)], &keys)), ["⌥⎋"]);
    }

    #[test]
    fn a_symbol_the_engine_gave_nothing_for_joins_what_it_touches() {
        let command = symbol('⌘', 0, None, Some(Space::No));
        assert_eq!(texts(&put_back(vec![read("K", 11.0)], &[command])), ["⌘K"]);
        let arrow = symbol('←', 0, None, Some(Space::Yes));
        assert_eq!(texts(&put_back(vec![read("K", 20.0)], &[arrow])), ["K", "←"]);
    }

    #[test]
    fn without_symbols_the_reading_is_left_alone() {
        assert_eq!(texts(&put_back(vec![read("a  b", 0.0)], &[])), ["a  b"]);
    }
}
