//! Extraction against Screenshots drawn for the purpose (scripts/make-fixtures.swift). Each has
//! a floor for how much of its text must be matched; a drop below it fails (SPEC: Reliability).

use xtractor_lib::extraction::{extract, languages, Extraction};

fn read(name: &str) -> Result<Extraction, String> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    extract(&std::fs::read(path).expect("fixture"))
}

/// Fails when less than `floor` of `expected` is matched: 1.0 is every character right.
fn matches(name: &str, expected: &str, floor: f64) {
    let text = match read(name) {
        Ok(Extraction::Text(text)) => text,
        other => panic!("{name}: expected text, got {other:?}"),
    };
    let matched = 1.0 - distance(expected, &text) as f64 / expected.chars().count() as f64;
    assert!(
        matched >= floor,
        "{name}: matched {matched:.3}, floor {floor}\n  expected: {expected:?}\n  got:      {text:?}"
    );
}

/// How many characters must be added, dropped or changed to turn `a` into `b`.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let change = diagonal + usize::from(x != *y);
            diagonal = row[j + 1];
            row[j + 1] = change.min(row[j] + 1).min(diagonal + 1);
        }
    }
    row[b.len()]
}

const PROSE: &str = "The quick brown fox jumps over the lazy dog.\nInvoice 2026-12-12, total 1 249,50 kr.";

#[test]
fn reads_prose_with_its_line_breaks() {
    matches("prose.png", PROSE, 1.0);
}

#[test]
fn reads_light_text_on_dark() {
    matches("prose-dark.png", PROSE, 1.0);
}

/// 13 px type, as on a display that is not Retina: Vision drops the first line's full stop.
#[test]
fn reads_small_type() {
    matches("prose-small.png", PROSE, 0.98);
}

/// The engine's languages grow with macOS. Norwegian is among them on macOS 26 and not on macOS 15,
/// where å comes out as ä and ø as e and there is nothing to hold the engine to.
/// `the_engine_reads_what_this_mac_must` keeps this from being skipped unnoticed.
#[test]
fn reads_norwegian_letters() {
    if !languages().iter().any(|language| language == "nb-NO") {
        eprintln!("skipped: this macOS's engine does not read Norwegian");
        return;
    }
    matches(
        "norwegian.png",
        "Blåbærsyltetøy på brødskiva.\nVi sees på fredag klokka åtte.",
        1.0,
    );
}

/// CI names the languages each of its Macs must read, in XTRACTOR_MUST_READ, separated by commas.
#[test]
fn the_engine_reads_what_this_mac_must() {
    let reads = languages();
    assert!(
        reads.iter().any(|language| language == "en-US"),
        "the engine reads {reads:?}"
    );
    let Ok(must) = std::env::var("XTRACTOR_MUST_READ") else {
        return;
    };
    for language in must.split(',').map(str::trim).filter(|language| !language.is_empty()) {
        assert!(
            reads.iter().any(|read| read == language),
            "this Mac must read {language}, but its engine reads {reads:?}"
        );
    }
}

/// Vision gives no indentation, and reads monospaced `main()` as `main ()`.
#[test]
fn reads_code_without_rewriting_it() {
    matches("code.png", "fn main() {\nprintln!(\"hello {}\", 42);\n}", 0.97);
}

#[test]
fn a_blank_screenshot_is_no_text() {
    assert_eq!(read("blank.png"), Ok(Extraction::NoText));
}

#[test]
fn bytes_that_are_no_image_are_a_failure() {
    assert!(extract(b"not an image").is_err());
}

#[test]
fn counts_changed_characters() {
    assert_eq!(distance("main()", "main ()"), 1);
    assert_eq!(distance("dog.", "dog"), 1);
    assert_eq!(distance("same", "same"), 0);
}
