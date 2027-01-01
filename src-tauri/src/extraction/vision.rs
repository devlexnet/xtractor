//! Extraction on macOS: Apple Vision at its accurate level, detecting the language itself, with
//! language correction off because it rewrote correct code (ADR 0002).

use std::ptr;
use std::sync::OnceLock;

use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::{AnyObject, NSObjectProtocol};
use objc2::AnyThread;
use objc2_app_kit::{
    NSAffineTransformNSAppKitAdditions, NSBitmapImageRep, NSColor, NSDeviceRGBColorSpace, NSFont, NSFontAttributeName,
    NSFontDescriptor, NSFontDescriptorSystemDesignRounded, NSFontWeight, NSFontWeightBold, NSFontWeightMedium,
    NSFontWeightRegular, NSFontWeightSemibold, NSForegroundColorAttributeName, NSGraphicsContext, NSImageInterpolation,
    NSRectFill, NSStringDrawing,
};
use objc2_foundation::{NSAffineTransform, NSArray, NSData, NSDictionary, NSPoint, NSRange, NSRect, NSSize, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRecognizedText, VNRequest, VNRequestTextRecognitionLevel,
};

use super::layout::Fragment;
use super::lone;
use super::monospace::{self, Ink};
use super::symbols::{self, Hand, Looks, Picture, Place, Symbol, Word};

/// What the engine found in a Screenshot.
pub struct Found {
    pub fragments: Vec<Fragment>,
    /// The width of a character, in the same measure as the fragments, when the text is monospaced.
    pub cell: Option<f64>,
}

/// How many pixels of the Screenshot's own background are added round it before it is read. The
/// engine reads text that touches the edge of a picture badly, and a Region is often marked close
/// round the text: in our measurements the border turned lost lines and empty results into text.
const BORDER: isize = 16;

/// Lines lower than this many pixels are small type: about 11 px and under, as menus and captions
/// are on a display that is not Retina. Type of 13 px gave lines 14 pixels high.
const SMALL: f64 = 13.0;

/// How many times its size small type is drawn for its second reading. Three times read 8 to 11 px
/// type better than twice did.
const ENLARGED: isize = 3;

/// No picture is enlarged past this many pixels on its longer side.
const LARGEST: isize = 8000;

/// The languages this Mac's Vision reads at its accurate level, as identifiers like `nb-NO`. They
/// grow with macOS: the Scandinavian languages are there on macOS 26 and not on macOS 15.
pub fn languages() -> Vec<String> {
    autoreleasepool(|_| {
        let request = VNRecognizeTextRequest::new();
        request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
        // SAFETY: the request is valid and the method only reads from it.
        match unsafe { request.supportedRecognitionLanguagesAndReturnError() } {
            Ok(languages) => languages.iter().map(|language| language.to_string()).collect(),
            Err(_) => Vec::new(),
        }
    })
}

/// The pieces of text Vision finds in an image, each with its place in pixels. Small type, as on a
/// display that is not Retina, is read a second time enlarged, which in our measurements read it
/// better.
pub fn read(image: &[u8]) -> Result<Found, String> {
    autoreleasepool(|_| {
        let picture = NSBitmapImageRep::imageRepWithData(&NSData::with_bytes(image))
            .ok_or("the Screenshot is not a picture that can be read")?;
        let canvas = bordered(&picture, 1).ok_or(UNPREPARED)?;
        let symbols = pixels(&canvas).map_or_else(Vec::new, |pixels| symbols::find(&pixels, looks()));
        let mut fragments = if symbols.is_empty() {
            fragments(&canvas, 1, &symbols)?
        } else {
            let drawn_over = bordered(&picture, 1).ok_or(UNPREPARED)?;
            fragments(&drawn_over, 1, &symbols)?
        };
        let fits = picture.pixelsWide().max(picture.pixelsHigh()) * ENLARGED <= LARGEST;
        if fits && small(&fragments) {
            let enlarged = bordered(&picture, ENLARGED).map(|canvas| self::fragments(&canvas, ENLARGED, &symbols));
            if let Some(Ok(enlarged)) = enlarged {
                if !enlarged.is_empty() {
                    fragments = enlarged;
                }
            }
        }
        // With one line there is nothing to indent.
        let ink = (fragments.len() > 1).then(|| ink(&canvas)).flatten();
        let cell = ink.and_then(|ink| {
            let cell = monospace::character_width(&ink, &fragments)?;
            let ink_on_ground = ink.on_its_ground();
            fragments.extend(lone_brackets(&ink_on_ground, &fragments, cell));
            monospace::tighten(&ink, &mut fragments, cell);
            monospace::respace(&ink_on_ground, &mut fragments, cell);
            Some(cell)
        });
        Ok(Found { fragments, cell })
    })
}

const UNPREPARED: &str = "the Screenshot could not be prepared for reading";

/// The brackets alone on a line that the engine left out, read again in one picture: each on a line
/// of its own, in black on white, after a word. Without them the rest still counts, so a reading that
/// fails finds none.
fn lone_brackets(ink: &Ink, fragments: &[Fragment], cell: f64) -> Vec<Fragment> {
    /// The width of a character that reads well, and the most a piece is enlarged to reach it.
    const WIDE: f64 = 18.0;
    const MOST: f64 = 4.0;
    /// The height of a line, in widths of a character.
    const LINE: f64 = 3.6;
    let places = lone::missed(ink, fragments, cell);
    if places.is_empty() {
        return Vec::new();
    }
    let times = (WIDE / cell).ceil().clamp(1.0, MOST);
    let cell = cell * times;
    let (border, line) = (BORDER as f64, cell * LINE);
    let wide = cell * (lone::WORD.len() + 6) as f64 + 2.0 * border;
    let high = line * places.len() as f64 + 2.0 * border;
    let Some(sheet) = blank(wide.ceil() as isize, high.ceil() as isize) else {
        return Vec::new();
    };
    let high = sheet.pixelsHigh() as f64;
    // SAFETY: the weight is a constant of the system's.
    let font = NSFont::monospacedSystemFontOfSize_weight(cell / 0.6, unsafe { NSFontWeightRegular });
    let attributes = attributes(&font, &NSColor::blackColor());
    let drawn = draw_on(&sheet, || {
        NSColor::whiteColor().setFill();
        NSRectFill(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(wide.ceil(), high)));
        for (at, place) in places.iter().enumerate() {
            let middle = high - border - line * (at as f64 + 0.5);
            let word = NSPoint::new(border, middle - cell * 0.6 + font.descender());
            // SAFETY: the attributes are a font and a colour under their own names.
            unsafe { NSString::from_str(lone::WORD).drawAtPoint_withAttributes(word, Some(&attributes)) };
            if let Some(piece) = black_on_white(ink, *place) {
                let size = NSSize::new(piece.pixelsWide() as f64 * times, piece.pixelsHigh() as f64 * times);
                let left = border + cell * (lone::WORD.len() + 1) as f64;
                piece.drawInRect(NSRect::new(NSPoint::new(left, middle - size.height / 2.0), size));
            }
        }
    });
    let Some(Ok(mut read)) = drawn.map(|()| self::fragments(&sheet, 1, &[])) else {
        return Vec::new();
    };
    read.sort_by(|a, b| a.left.total_cmp(&b.left));
    places
        .iter()
        .enumerate()
        .filter_map(|(at, place)| {
            let middle = border + line * (at as f64 + 0.5);
            let text: Vec<&str> = read
                .iter()
                .filter(|piece| (piece.top + piece.height / 2.0 - middle).abs() < line / 2.0)
                .map(|piece| piece.text.as_str())
                .collect();
            lone::bracket(ink, *place, &text.join(" "))
        })
        .collect()
}

/// The ink in a place in black on white, with a pixel of white round it.
fn black_on_white(ink: &Ink, place: Place) -> Option<Retained<NSBitmapImageRep>> {
    let (width, height) = (place.right - place.left, place.bottom - place.top);
    let canvas = blank(width as isize + 2, height as isize + 2)?;
    let (stride, data) = (canvas.bytesPerRow() as usize, canvas.bitmapData());
    if data.is_null() {
        return None;
    }
    // SAFETY: the canvas owns `stride` bytes to a row, four to a pixel, and outlives the slice.
    let bytes = unsafe { std::slice::from_raw_parts_mut(data, stride * (height + 2)) };
    bytes.fill(255);
    let row = |y: usize| &ink.pixels[y * ink.width + place.left..y * ink.width + place.right];
    let most = (place.top..place.bottom)
        .flat_map(row)
        .copied()
        .max()
        .unwrap_or_default()
        .max(1);
    for (y, out) in (place.top..place.bottom).zip(bytes.chunks_exact_mut(stride).skip(1)) {
        for (pixel, out) in row(y).iter().zip(out.as_chunks_mut::<4>().0.iter_mut().skip(1)) {
            out[..3].fill(255 - (u32::from(*pixel) * 255 / u32::from(most)) as u8);
        }
    }
    Some(canvas)
}

/// Whether what was found is small type, or nothing at all, which small type can also come to.
fn small(found: &[Fragment]) -> bool {
    let mut heights: Vec<f64> = found.iter().map(|piece| piece.height).collect();
    heights.sort_by(f64::total_cmp);
    heights.get(heights.len() / 2).is_none_or(|middle| *middle < SMALL)
}

/// One reading of a picture that was drawn `times` its size with a border round it. The places are
/// in pixels of the picture at its own size, with its border. The symbols in it are drawn over with
/// a letter, and put back in the text.
fn fragments(canvas: &NSBitmapImageRep, times: isize, symbols: &[Symbol]) -> Result<Vec<Fragment>, String> {
    if !symbols.is_empty() {
        draw_stand_ins(canvas, times, symbols).ok_or(UNPREPARED)?;
    }
    let prepared = canvas.CGImage().ok_or(UNPREPARED)?;

    let request = VNRecognizeTextRequest::new();
    request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
    request.setUsesLanguageCorrection(false);
    request.setAutomaticallyDetectsLanguage(true);

    let options = NSDictionary::<NSString, AnyObject>::new();
    // SAFETY: the image is valid for the call and the options are empty.
    let handler =
        unsafe { VNImageRequestHandler::initWithCGImage_options(VNImageRequestHandler::alloc(), &prepared, &options) };
    let as_request: &VNRequest = &request;
    handler
        .performRequests_error(&NSArray::from_slice(&[as_request]))
        .map_err(|err| err.localizedDescription().to_string())?;

    let Some(observations) = request.results() else {
        return Ok(Vec::new());
    };
    let (wide, high) = (canvas.pixelsWide() as f64, canvas.pixelsHigh() as f64);
    let (border, times) = (BORDER as f64, times as f64);
    let read = observations
        .iter()
        .filter_map(|line| {
            let found = line.topCandidates(1).firstObject()?;
            let text = found.string().to_string();
            let words = if symbols.is_empty() {
                Vec::new()
            } else {
                words(&found, &text, |x| (x * wide - border) / times + border)
            };
            // SAFETY: reading a property of a valid observation. Vision measures the box from the
            // picture's lower left corner.
            let place = unsafe { line.boundingBox() };
            let piece = Fragment {
                text,
                left: (place.origin.x * wide - border) / times + border,
                top: ((1.0 - place.origin.y - place.size.height) * high - border) / times + border,
                width: place.size.width * wide / times,
                height: place.size.height * high / times,
            };
            Some((piece, words))
        })
        .collect();
    Ok(symbols::put_back(read, symbols))
}

/// The words of a line with their sides, which `across` turns into pixels.
fn words(found: &VNRecognizedText, text: &str, across: impl Fn(f64) -> f64) -> Vec<Word> {
    let (mut words, mut first, mut units) = (Vec::new(), 0, 0);
    for word in text.split(' ') {
        let (count, length) = (word.chars().count(), word.encode_utf16().count());
        if count > 0 {
            // SAFETY: the range lies within the text, counted in UTF-16 as the engine does.
            if let Ok(box_) = unsafe { found.boundingBoxForRange_error(NSRange::new(units, length)) } {
                // SAFETY: reading a property of a valid observation.
                let place = unsafe { box_.boundingBox() };
                words.push(Word {
                    first,
                    count,
                    left: across(place.origin.x),
                    right: across(place.origin.x + place.size.width),
                });
            }
        }
        first += count + 1;
        units += length + 1;
    }
    words
}

/// Draws a letter over each symbol, in its colour and on its ground, as high as the capitals on its
/// line.
fn draw_stand_ins(canvas: &NSBitmapImageRep, times: isize, symbols: &[Symbol]) -> Option<()> {
    /// The height of a capital in the system's type, as a part of its size.
    const CAPITAL: f64 = 0.705;
    let scaled = |place: usize| ((place as isize - BORDER) * times + BORDER) as f64;
    let (high, times) = (canvas.pixelsHigh() as f64, times as f64);
    draw_on(canvas, || {
        for symbol in symbols {
            let Place {
                left,
                top,
                right,
                bottom,
            } = symbol.place;
            let (left, right) = (scaled(left), scaled(right));
            colour(symbol.ground).setFill();
            NSRectFill(NSRect::new(
                NSPoint::new(left - times, high - scaled(bottom) - times),
                NSSize::new(right - left + 2.0 * times, scaled(bottom) - scaled(top) + 2.0 * times),
            ));
            let capital =
                (scaled(symbol.foot) - scaled(symbol.top)).min((right - left).max(scaled(bottom) - scaled(top)) * 1.3);
            // SAFETY: the weight is a constant of the system's.
            let font = NSFont::systemFontOfSize_weight(capital / CAPITAL, unsafe { NSFontWeightMedium });
            let letter = NSString::from_str(symbols::STAND_IN);
            let attributes = attributes(&font, &colour(symbol.ink));
            // SAFETY: the attributes are a font and a colour under their own names.
            let width = unsafe { letter.sizeWithAttributes(Some(&attributes)) }.width;
            // As wide as the symbol, or the engine takes the gaps beside a narrower letter for spaces.
            let wider = ((right - left) / width).clamp(1.0, 1.5);
            let foot = high - scaled(symbol.foot) + font.descender();
            NSGraphicsContext::saveGraphicsState_class();
            let stretch = NSAffineTransform::new();
            stretch.translateXBy_yBy((left + right - width * wider) / 2.0, foot);
            stretch.scaleXBy_yBy(wider, 1.0);
            stretch.concat();
            // SAFETY: as above.
            unsafe { letter.drawAtPoint_withAttributes(NSPoint::new(0.0, 0.0), Some(&attributes)) };
            NSGraphicsContext::restoreGraphicsState_class();
        }
    })
}

fn colour(rgb: [u8; 3]) -> Retained<NSColor> {
    let [red, green, blue] = rgb.map(|part| f64::from(part) / 255.0);
    NSColor::colorWithDeviceRed_green_blue_alpha(red, green, blue, 1.0)
}

fn attributes(font: &NSFont, colour: &NSColor) -> Retained<NSDictionary<NSString, AnyObject>> {
    // SAFETY: the names are constants of the system's.
    let names = unsafe { [NSFontAttributeName, NSForegroundColorAttributeName] };
    NSDictionary::from_slices::<NSString>(&names, &[font as &AnyObject, colour as &AnyObject])
}

/// How the symbols, and the signs they must be told from, look in this Mac's fonts. Drawn once, when
/// the engine is warmed up, rather than shipped: the shapes are Apple's.
fn looks() -> &'static Looks {
    static LOOKS: OnceLock<Looks> = OnceLock::new();
    LOOKS.get_or_init(|| {
        let mut looks = Looks::default();
        for size in [12.0, 14.0, 17.0, 22.0, 30.0, 60.0] {
            let mac = fonts(size).into_iter().map(|font| (Hand::Mac, font));
            let terminal = terminal_fonts(size).into_iter().map(|font| (Hand::Terminal, font));
            for (hand, font) in mac.chain(terminal) {
                // Small type looks different from one half pixel to the next.
                let shifts: &[(f64, f64)] = if size < 20.0 {
                    &[(0.0, 0.0), (0.5, 0.0), (0.0, 0.5), (0.5, 0.5)]
                } else {
                    &[(0.0, 0.0)]
                };
                for shift in shifts {
                    draw_looks(&mut looks, hand, symbols::SYMBOLS, &font, *shift);
                }
                draw_looks(&mut looks, hand, symbols::SIGNS, &font, (0.0, 0.0));
                if hand == Hand::Terminal {
                    draw_overlaps(&mut looks, &font);
                }
            }
            for name in ["PingFangSC-Regular", "HiraginoSans-W3", "AppleSDGothicNeo-Regular"] {
                if let Some(font) = NSFont::fontWithName_size(&NSString::from_str(name), size) {
                    draw_looks(&mut looks, Hand::Mac, symbols::EAST_ASIAN_SIGNS, &font, (0.0, 0.0));
                }
            }
        }
        looks
    })
}

/// The fonts symbols are mostly seen in, and a few that draw them or the letters differently.
fn fonts(size: f64) -> Vec<Retained<NSFont>> {
    // SAFETY: the weights and the design are constants of the system's.
    let weights: [NSFontWeight; 4] = unsafe {
        [
            NSFontWeightRegular,
            NSFontWeightMedium,
            NSFontWeightSemibold,
            NSFontWeightBold,
        ]
    };
    let rounded = unsafe { NSFontDescriptorSystemDesignRounded };
    let mut fonts = Vec::new();
    for weight in weights {
        let font = NSFont::systemFontOfSize_weight(size, weight);
        let round = font.fontDescriptor().fontDescriptorWithDesign(rounded);
        fonts.extend(round.and_then(|round| NSFont::fontWithDescriptor_size(&round, size)));
        fonts.push(font);
    }
    fonts.push(NSFont::monospacedSystemFontOfSize_weight(size, weights[0]));
    for name in [
        "Menlo-Regular",
        "LucidaGrande",
        "AppleSymbols",
        "HelveticaNeue",
        "TimesNewRomanPSMT",
        "Georgia",
    ] {
        fonts.extend(NSFont::fontWithName_size(&NSString::from_str(name), size));
    }
    fonts
}

/// JetBrains Mono, which Ghostty carries and takes symbols from whatever font is chosen, and which
/// many editors are set in. It draws the key symbols its own way, and a Mac need not have it, so the
/// signs compared with are shipped (ADR 0005).
fn terminal_fonts(size: f64) -> Vec<Retained<NSFont>> {
    #[link(name = "CoreText", kind = "framework")]
    extern "C" {
        /// The font in the data, or null. The caller owns it.
        fn CTFontManagerCreateFontDescriptorFromData(data: *const NSData) -> *mut NSFontDescriptor;
    }
    let files: [&[u8]; 2] = [
        include_bytes!("fonts/JetBrainsMono-Regular.ttf"),
        include_bytes!("fonts/JetBrainsMono-Bold.ttf"),
    ];
    files
        .into_iter()
        .filter_map(|file| {
            let data = NSData::with_bytes(file);
            // SAFETY: NSData is CFData and NSFontDescriptor is CTFontDescriptor under other names, and
            // what a function with Create in its name returns is ours to release.
            let descriptor = unsafe { Retained::from_raw(CTFontManagerCreateFontDescriptorFromData(&*data)) }?;
            NSFont::fontWithDescriptor_size(&descriptor, size)
        })
        .collect()
}

/// Draws signs on a sheet, each in a square of its own, and keeps how they look.
fn draw_looks(looks: &mut Looks, hand: Hand, signs: &str, font: &NSFont, shift: (f64, f64)) {
    const ACROSS: usize = 16;
    let side = (font.pointSize() * 2.4).ceil() as usize;
    let signs: Vec<char> = signs.chars().filter(|sign| *sign != ' ').collect();
    let (width, height) = (ACROSS * side, signs.len().div_ceil(ACROSS) * side);
    let Some(sheet) = blank(width as isize, height as isize) else {
        return;
    };
    let attributes = attributes(font, &NSColor::blackColor());
    let drawn = draw_on(&sheet, || {
        NSColor::whiteColor().setFill();
        NSRectFill(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(width as f64, height as f64),
        ));
        for (at, sign) in signs.iter().enumerate() {
            let (x, y) = ((at % ACROSS * side) as f64, (height - (at / ACROSS + 1) * side) as f64);
            let margin = side as f64 / 4.0;
            let point = NSPoint::new((x + margin).floor() + shift.0, (y + margin).floor() + shift.1);
            // SAFETY: the attributes are a font and a colour under their own names.
            unsafe { NSString::from_str(&sign.to_string()).drawAtPoint_withAttributes(point, Some(&attributes)) };
        }
    });
    let Some(pixels) = drawn.and_then(|()| pixels(&sheet)) else {
        return;
    };
    for (at, sign) in signs.iter().enumerate() {
        let (left, top) = (at % ACROSS * side, at / ACROSS * side);
        looks.add(
            hand,
            *sign,
            &pixels,
            Place {
                left,
                top,
                right: left + side,
                bottom: top + side,
            },
        );
    }
}

/// Symbols whose drawing reaches out of their cell, each after every key it may follow, and keeps how
/// each of the two cells looks.
fn draw_overlaps(looks: &mut Looks, font: &NSFont) {
    let attributes = attributes(font, &NSColor::blackColor());
    // SAFETY: the attributes are a font and a colour under their own names.
    let advance = unsafe { NSString::from_str("M").sizeWithAttributes(Some(&attributes)) }.width;
    let side = (font.pointSize() * 2.4).ceil() as usize;
    // A terminal's cells are whole pixels, rounded either way.
    let cells = advance.floor() as usize..=advance.ceil() as usize;
    for (cell, first) in cells.flat_map(|cell| "⌘⌥⌃⇧⌫".chars().map(move |first| (cell, first))) {
        for second in "⌫⌦⎋⏎↩⇥".chars() {
            let Some(sheet) = blank(4 * cell as isize, side as isize) else {
                return;
            };
            let drawn = draw_on(&sheet, || {
                NSColor::whiteColor().setFill();
                NSRectFill(NSRect::new(
                    NSPoint::new(0.0, 0.0),
                    NSSize::new(4.0 * cell as f64, side as f64),
                ));
                for (at, sign) in [first, second].into_iter().enumerate() {
                    let point = NSPoint::new(((at + 1) * cell) as f64, (side / 4) as f64);
                    // SAFETY: as above.
                    unsafe {
                        NSString::from_str(&sign.to_string()).drawAtPoint_withAttributes(point, Some(&attributes))
                    };
                }
            });
            let Some(pixels) = drawn.and_then(|()| pixels(&sheet)) else {
                return;
            };
            let between = 2 * cell;
            // The first alone in its cell, and the second too or with what it reaches out with.
            for (sign, left, right) in [
                (first, 0, between),
                (second, between, between + cell),
                (second, between, 4 * cell),
            ] {
                let place = Place {
                    left,
                    top: 0,
                    right,
                    bottom: side,
                };
                looks.add(Hand::Terminal, sign, &pixels, place);
            }
        }
    }
}

/// A canvas' pixels without their opacity.
fn pixels(canvas: &NSBitmapImageRep) -> Option<Picture> {
    let (width, height) = (canvas.pixelsWide() as usize, canvas.pixelsHigh() as usize);
    let (stride, data) = (canvas.bytesPerRow() as usize, canvas.bitmapData());
    if data.is_null() || canvas.bitsPerPixel() != 32 {
        return None;
    }
    // SAFETY: the canvas owns `stride * height` bytes, four to a pixel, and outlives the slice.
    let bytes = unsafe { std::slice::from_raw_parts(data, stride * height) };
    let pixels = bytes
        .chunks_exact(stride)
        .flat_map(|row| row[..width * 4].as_chunks::<4>().0)
        .map(|[red, green, blue, _]| [*red, *green, *blue])
        .collect();
    Some(Picture { width, height, pixels })
}

/// An empty canvas.
fn blank(width: isize, height: isize) -> Option<Retained<NSBitmapImageRep>> {
    // SAFETY: with no planes given, the image allocates and owns its own pixels.
    unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            ptr::null_mut(),
            width,
            height,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    }
}

/// Runs `draw` with its drawing going to the canvas, where one unit is one pixel.
fn draw_on<T>(canvas: &NSBitmapImageRep, draw: impl FnOnce() -> T) -> Option<T> {
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(canvas)?;
    let before = NSGraphicsContext::currentContext();
    NSGraphicsContext::setCurrentContext(Some(&context));
    context.setImageInterpolation(NSImageInterpolation::High);
    let drawn = draw();
    context.flushGraphics();
    NSGraphicsContext::setCurrentContext(before.as_deref());
    Some(drawn)
}

/// The picture drawn `times` its size, with a border of its own background round it.
fn bordered(picture: &NSBitmapImageRep, times: isize) -> Option<Retained<NSBitmapImageRep>> {
    let (width, height) = (picture.pixelsWide() * times, picture.pixelsHigh() * times);
    let canvas = blank(width + 2 * BORDER, height + 2 * BORDER)?;
    let drawn = draw_on(&canvas, || {
        background(picture).setFill();
        let all = NSSize::new((width + 2 * BORDER) as f64, (height + 2 * BORDER) as f64);
        NSRectFill(NSRect::new(NSPoint::new(0.0, 0.0), all));
        picture.drawInRect(NSRect::new(
            NSPoint::new(BORDER as f64, BORDER as f64),
            NSSize::new(width as f64, height as f64),
        ))
    })?;
    drawn.then_some(canvas)
}

/// How strongly each pixel of a canvas made by `bordered` differs from its border.
fn ink(canvas: &NSBitmapImageRep) -> Option<Ink> {
    let (width, height) = (canvas.pixelsWide() as usize, canvas.pixelsHigh() as usize);
    let (stride, data) = (canvas.bytesPerRow() as usize, canvas.bitmapData());
    if data.is_null() || canvas.bitsPerPixel() != 32 {
        return None;
    }
    // SAFETY: the canvas owns `stride * height` bytes, four to a pixel, and outlives the slice.
    let bytes = unsafe { std::slice::from_raw_parts(data, stride * height) };
    let light = |pixel: &[u8; 4]| pixel[..3].iter().map(|part| u16::from(*part)).sum::<u16>();
    let ground = light(bytes.first_chunk()?);
    let pixels = bytes
        .chunks_exact(stride)
        .flat_map(|row| row[..width * 4].as_chunks::<4>().0)
        .map(|pixel| light(pixel).abs_diff(ground))
        .collect();
    Some(Ink { width, height, pixels })
}

/// The picture's background, taken from its corners: the colour two of them share, or the top
/// left one's when a corner happens to lie on a letter.
fn background(picture: &NSBitmapImageRep) -> Retained<NSColor> {
    let (right, bottom) = (picture.pixelsWide() - 1, picture.pixelsHigh() - 1);
    let corners: Vec<Retained<NSColor>> = [(0, 0), (right, 0), (0, bottom), (right, bottom)]
        .into_iter()
        .filter_map(|(x, y)| picture.colorAtX_y(x, y))
        .collect();
    let shared = corners
        .iter()
        .enumerate()
        .find(|(at, corner)| corners[at + 1..].iter().any(|other| other.isEqual(Some(&***corner))));
    match (shared, corners.first()) {
        (Some((_, corner)), _) => corner.clone(),
        (None, Some(first)) => first.clone(),
        (None, None) => NSColor::whiteColor(),
    }
}
