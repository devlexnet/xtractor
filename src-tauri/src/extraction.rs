//! Extraction: reading the text out of a Screenshot. Each platform uses the operating system's own
//! engine behind this one interface (ADR 0002).

mod layout;
mod lone;
mod monospace;
mod symbols;
#[cfg(target_os = "macos")]
mod vision;

use std::time::Instant;

/// A small picture of a few words, read once at launch to load the engine.
const WARMUP: &[u8] = include_bytes!("extraction/warmup.png");

/// How an Extraction that finished ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Extraction {
    /// The Extracted Text: lines as seen on screen, without trailing spaces.
    Text(String),
    /// Nothing readable was found.
    NoText,
}

/// Reads the text in a Screenshot, given as the bytes of an image file. `Err` is an Extraction
/// Failure and says why.
pub fn extract(screenshot: &[u8]) -> Result<Extraction, String> {
    let found = vision::read(screenshot)?;
    Ok(shape(layout::lines(found.fragments, found.cell)))
}

/// The languages this computer's engine reads, as identifiers like `nb-NO`. Text in any other
/// language is still read, but its own letters may come out as their nearest look-alikes.
pub fn languages() -> Vec<String> {
    vision::languages()
}

/// Runs the engine once, so the first Capture doesn't pay for loading it (ADR 0003).
pub fn warm_up() {
    let started = Instant::now();
    match extract(WARMUP) {
        Ok(_) => log::info!(
            "Extraction engine ready after {} ms; it reads {}",
            started.elapsed().as_millis(),
            languages().join(", ")
        ),
        Err(err) => log::error!("Extraction engine failed to warm up: {err}"),
    }
}

/// Wakes the engine while the user marks the Region. Left alone for 20 seconds it reads the next
/// picture three to four times slower (about 170 ms against 40), and marking a Region takes
/// longer than waking does.
pub fn wake() {
    let _ = vision::read(WARMUP);
}

/// Keeps line breaks as seen, trims trailing spaces, and drops blank lines at either end.
fn shape(lines: Vec<String>) -> Extraction {
    let lines: Vec<&str> = lines.iter().map(|line| line.trim_end()).collect();
    let first = lines.iter().position(|line| !line.is_empty());
    let last = lines.iter().rposition(|line| !line.is_empty());
    match (first, last) {
        (Some(first), Some(last)) => Extraction::Text(lines[first..=last].join("\n")),
        _ => Extraction::NoText,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shaped(lines: &[&str]) -> Extraction {
        shape(lines.iter().map(ToString::to_string).collect())
    }

    #[test]
    fn keeps_line_breaks_and_trims_trailing_spaces() {
        assert_eq!(shaped(&["one  ", "", "two\t"]), Extraction::Text("one\n\ntwo".into()));
    }

    #[test]
    fn drops_blank_lines_at_either_end() {
        assert_eq!(shaped(&["", " ", "one", "  "]), Extraction::Text("one".into()));
    }

    #[test]
    fn nothing_readable_is_no_text() {
        assert_eq!(shaped(&[]), Extraction::NoText);
        assert_eq!(shaped(&["  ", ""]), Extraction::NoText);
    }
}
