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

/// The indentation is put back, as the engine gives none, and the spaces it adds are taken out: it
/// reads monospaced `main()` as `main ()`.
#[test]
fn reads_code_without_rewriting_it() {
    matches("code.png", "fn main() {\n    println!(\"hello {}\", 42);\n}", 1.0);
}

/// The engine leaves out most brackets alone on a line, here the first `{`. The floor allows for the
/// `]` it reads as an l and, on some Macs, the 0 as ø, but not for a bracket left out.
#[test]
fn reads_braces_alone_on_a_line() {
    matches(
        "lone-braces.png",
        "int main(void)\n{\n    if (ready)\n    {\n        run(first[0], 2);\n    }\n    return 0;\n}",
        0.97,
    );
}

/// Here it left out `[`, `],` and `}`. The `],` is still missing, which the floor allows for.
#[test]
fn reads_brackets_alone_on_a_line() {
    matches(
        "lone-brackets.png",
        "list.forEach(\n  [\n    1, 2\n  ],\n  (item) => {\n    show(item);\n  }\n);",
        0.92,
    );
}

/// Signs alone on a line that are no brackets, as a cursor, don't become any.
#[test]
fn signs_alone_on_a_line_do_not_become_brackets() {
    let Ok(Extraction::Text(text)) = read("lone-signs.png") else {
        panic!("no text");
    };
    let alone = |line: &str| !line.trim().is_empty() && line.trim().chars().all(|sign| "{}()[]".contains(sign));
    assert!(!text.lines().any(alone), "{text:?}");
}

/// A Region marked close round the text: before the Screenshot was given a border, the first line
/// was lost and the G came out as €.
#[test]
fn reads_text_that_touches_the_edge() {
    matches("close-list.png", "- eggs\n- milk\n- 2 kg flour", 1.0);
    matches("close-word.png", "Lighthouse-7G", 1.0);
}

/// Type of 8 and 9 px, as on a display that is not Retina: read once it came out as
/// `V2.13.0 (DUI0 4471`; read again enlarged it is right.
#[test]
fn reads_very_small_type() {
    matches("small-grey.png", "v2.13.0 (build 4471)", 1.0);
    matches("small-8px.png", "Last updated 3 minutes ago", 1.0);
}

/// The Hotkey as the website shows it. Vision has no letters for key symbols: the pill came out as
/// `^IW` or upside down, and of the key caps only the W was found (ADR 0005).
#[test]
fn reads_the_hotkey_as_the_website_shows_it() {
    matches("hotkey-pill.png", "⌃⌥W", 1.0);
}

#[test]
fn reads_the_hotkey_on_key_caps() {
    matches("hotkey-caps.png", "⌃ ⌥ W", 1.0);
}

#[test]
fn reads_the_command_key() {
    matches("symbol-command.png", "⌘K", 1.0);
}

#[test]
fn reads_the_option_key() {
    matches("symbol-option.png", "⌥K", 1.0);
}

#[test]
fn reads_the_shift_key() {
    matches("symbol-shift.png", "⇧K", 1.0);
}

#[test]
fn reads_the_return_key() {
    matches("symbol-return.png", "⌘⏎", 1.0);
}

#[test]
fn reads_the_delete_key() {
    matches("symbol-delete.png", "⌘⌫", 1.0);
}

#[test]
fn reads_the_escape_key() {
    matches("symbol-escape.png", "⌥⎋", 1.0);
}

#[test]
fn reads_arrows() {
    matches("symbol-arrows.png", "← ↓", 1.0);
}

#[test]
fn reads_a_check_mark() {
    matches("symbol-check.png", "✓ Done", 1.0);
}

#[test]
fn reads_not_equal() {
    matches("symbol-not-equal.png", "a ≠ b", 1.0);
}

#[test]
fn reads_the_tab_key() {
    matches("symbol-tab.png", "⇥K", 1.0);
}

#[test]
fn reads_the_caps_lock_key() {
    matches("symbol-caps-lock.png", "⇪K", 1.0);
}

#[test]
fn reads_the_forward_delete_key() {
    matches("symbol-forward-delete.png", "⌦K", 1.0);
}

#[test]
fn reads_the_hooked_return_key() {
    matches("symbol-return-hook.png", "↩K", 1.0);
}

#[test]
fn reads_a_key_symbol_in_a_sentence() {
    matches("symbol-sentence.png", "Press ⌘K to search.", 1.0);
}

/// Key symbols as a terminal shows them, in a font with symbols of its own, and touching: they came
/// out as `^TW HTP 1x ⎋`.
#[test]
fn reads_key_symbols_in_a_terminal() {
    matches("terminal-keys.png", "⌃⌥W ⌘⇧P ⌘⏎ ⌥⌫ ⎋", 1.0);
}

#[test]
fn reads_key_symbols_in_a_light_terminal() {
    matches("terminal-keys-light.png", "⌃⌥W ⌘⇧P ⌘⏎ ⌥⌫ ⎋", 1.0);
}

#[test]
fn reads_key_symbols_in_a_sentence_in_a_terminal() {
    matches("terminal-sentence.png", "use ⌥⌫ to delete a word", 1.0);
}

#[test]
fn code_in_a_terminal_stays_as_it_is() {
    matches("terminal-code.png", "if (a != b && c <= d) { x += 1; }", 1.0);
}

/// Ordinary signs shaped like key symbols stay as they are. `-m` is much like ⇥.
#[test]
fn signs_like_key_symbols_stay_as_they_are() {
    matches("option-letter.png", "git commit -m 'one'", 1.0);
    matches("caret-key.png", "Press ^C to stop.", 1.0);
    matches("caret-power.png", "x^2 + y^2", 1.0);
}

/// The engine gives a key and its value as two pieces and the braces out of order; they come out
/// as seen. It reads the W as w, which the floor allows for.
#[test]
fn puts_pieces_back_in_their_lines() {
    matches(
        "json-dark.png",
        "{\n  \"hotkey\": \"control+alt+KeyW\",\n  \"set_up\": true\n}",
        0.98,
    );
}

/// A tool, not a check: scores every `name.png` in the folder XTRACTOR_SCORE names against the
/// text in `name.txt`, to compare two ways of reading on the same Screenshots.
/// `XTRACTOR_SCORE=folder cargo test --test extraction scores -- --ignored --nocapture`
#[test]
#[ignore = "a measuring tool; needs XTRACTOR_SCORE"]
fn scores_a_folder_of_screenshots() {
    let folder = std::env::var("XTRACTOR_SCORE").expect("XTRACTOR_SCORE names a folder");
    let mut pictures: Vec<_> = std::fs::read_dir(&folder)
        .expect("folder")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
        .collect();
    pictures.sort();
    let (mut exact, mut matched, mut spent) = (0, 0.0, 0);
    for picture in &pictures {
        let expected = std::fs::read_to_string(picture.with_extension("txt")).expect("expected text");
        let started = std::time::Instant::now();
        let text = match extract(&std::fs::read(picture).expect("picture")) {
            Ok(Extraction::Text(text)) => text,
            Ok(Extraction::NoText) => String::new(),
            Err(err) => format!("Extraction Failure: {err}"),
        };
        spent += started.elapsed().as_millis();
        let score = (1.0 - distance(&expected, &text) as f64 / expected.chars().count() as f64).max(0.0);
        matched += score;
        if text == expected {
            exact += 1;
        } else {
            let name = picture.file_stem().unwrap_or_default().to_string_lossy();
            println!("{score:.2} {name}: {text:?}");
        }
    }
    let count = pictures.len();
    println!(
        "{exact} of {count} exact; matched {:.3}; {} ms each",
        matched / count as f64,
        spent / count.max(1) as u128
    );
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
