//! Extraction on macOS: Apple Vision at its accurate level, detecting the language itself, with
//! language correction off because it rewrote correct code (ADR 0002).

use std::ptr;

use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::{AnyObject, NSObjectProtocol};
use objc2::AnyThread;
use objc2_app_kit::{
    NSBitmapImageRep, NSColor, NSDeviceRGBColorSpace, NSGraphicsContext, NSImageInterpolation, NSRectFill,
};
use objc2_foundation::{NSArray, NSData, NSDictionary, NSPoint, NSRect, NSSize, NSString};
use objc2_vision::{VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel};

use super::layout::Fragment;
use super::monospace::{self, Ink};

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
        let mut fragments = fragments(&canvas, 1)?;
        let fits = picture.pixelsWide().max(picture.pixelsHigh()) * ENLARGED <= LARGEST;
        if fits && small(&fragments) {
            let enlarged = bordered(&picture, ENLARGED).map(|canvas| self::fragments(&canvas, ENLARGED));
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
            monospace::tighten(&ink, &mut fragments, cell);
            Some(cell)
        });
        Ok(Found { fragments, cell })
    })
}

const UNPREPARED: &str = "the Screenshot could not be prepared for reading";

/// Whether what was found is small type, or nothing at all, which small type can also come to.
fn small(found: &[Fragment]) -> bool {
    let mut heights: Vec<f64> = found.iter().map(|piece| piece.height).collect();
    heights.sort_by(f64::total_cmp);
    heights.get(heights.len() / 2).is_none_or(|middle| *middle < SMALL)
}

/// One reading of a picture that was drawn `times` its size with a border round it. The places are
/// in pixels of the picture at its own size, with its border.
fn fragments(canvas: &NSBitmapImageRep, times: isize) -> Result<Vec<Fragment>, String> {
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
    Ok(observations
        .iter()
        .filter_map(|line| {
            let text = line.topCandidates(1).firstObject()?.string().to_string();
            // SAFETY: reading a property of a valid observation. Vision measures the box from the
            // picture's lower left corner.
            let place = unsafe { line.boundingBox() };
            Some(Fragment {
                text,
                left: (place.origin.x * wide - border) / times + border,
                top: ((1.0 - place.origin.y - place.size.height) * high - border) / times + border,
                width: place.size.width * wide / times,
                height: place.size.height * high / times,
            })
        })
        .collect())
}

/// The picture drawn `times` its size, with a border of its own background round it.
fn bordered(picture: &NSBitmapImageRep, times: isize) -> Option<Retained<NSBitmapImageRep>> {
    let (width, height) = (picture.pixelsWide() * times, picture.pixelsHigh() * times);
    // SAFETY: with no planes given, the image allocates and owns its own pixels.
    let canvas = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            ptr::null_mut(),
            width + 2 * BORDER,
            height + 2 * BORDER,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    }?;
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&canvas)?;
    let before = NSGraphicsContext::currentContext();
    NSGraphicsContext::setCurrentContext(Some(&context));
    context.setImageInterpolation(NSImageInterpolation::High);
    background(picture).setFill();
    let all = NSSize::new((width + 2 * BORDER) as f64, (height + 2 * BORDER) as f64);
    NSRectFill(NSRect::new(NSPoint::new(0.0, 0.0), all));
    // One unit of the canvas is one pixel.
    let middle = NSRect::new(
        NSPoint::new(BORDER as f64, BORDER as f64),
        NSSize::new(width as f64, height as f64),
    );
    let drawn = picture.drawInRect(middle);
    context.flushGraphics();
    NSGraphicsContext::setCurrentContext(before.as_deref());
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
