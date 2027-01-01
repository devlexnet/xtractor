// Draws the Screenshots that Extraction is tested against (SPEC: Reliability), and the small
// image that warms the engine up at launch. They are made for the purpose, never real captures.
// Run from the repo root: swift scripts/make-fixtures.swift
import AppKit

func png(_ text: String, px: CGFloat, dark: Bool, mono: Bool, cols: CGFloat, rows: CGFloat, to path: String) throws {
  let w = Int(px * cols), h = Int(px * rows)
  let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: w, pixelsHigh: h, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
  NSGraphicsContext.saveGraphicsState()
  NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
  (dark ? NSColor(white: 0.12, alpha: 1) : NSColor.white).setFill()
  NSRect(x: 0, y: 0, width: w, height: h).fill()
  let font = mono ? NSFont.monospacedSystemFont(ofSize: px, weight: .regular) : NSFont.systemFont(ofSize: px)
  (text as NSString).draw(in: NSRect(x: px, y: px, width: CGFloat(w) - 2 * px, height: CGFloat(h) - 2 * px), withAttributes: [.font: font, .foregroundColor: dark ? NSColor(white: 0.9, alpha: 1) : NSColor.black])
  NSGraphicsContext.restoreGraphicsState()
  try rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}

/// A Screenshot as a Region marked close round the text gives it: `margin` points of background
/// and no more, at one pixel a point, as on a display that is not Retina.
func close(_ text: String, px: CGFloat, margin: CGFloat, mono: Bool = false, ink: NSColor = .black, paper: NSColor = .white, to path: String) throws {
  let font = mono ? NSFont(name: "Menlo", size: px)! : NSFont.systemFont(ofSize: px)
  let s = NSAttributedString(string: text, attributes: [.font: font, .foregroundColor: ink])
  let size = s.boundingRect(with: NSSize(width: 2000, height: 2000), options: [.usesLineFragmentOrigin]).size
  let w = Int(ceil(size.width + 2 * margin)), h = Int(ceil(size.height + 2 * margin))
  let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: w, pixelsHigh: h, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
  NSGraphicsContext.saveGraphicsState()
  NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
  paper.setFill()
  NSRect(x: 0, y: 0, width: w, height: h).fill()
  s.draw(with: NSRect(x: margin, y: margin, width: size.width + 2, height: size.height + 2), options: [.usesLineFragmentOrigin])
  NSGraphicsContext.restoreGraphicsState()
  try rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}

let dir = "src-tauri/tests/fixtures/"
let prose = "The quick brown fox jumps over the lazy dog.\nInvoice 2026-12-12, total 1 249,50 kr."
let norwegian = "Blåbærsyltetøy på brødskiva.\nVi sees på fredag klokka åtte."
let code = "fn main() {\n    println!(\"hello {}\", 42);\n}"

try png(prose, px: 26, dark: false, mono: false, cols: 40, rows: 5, to: dir + "prose.png")
try png(prose, px: 26, dark: true, mono: false, cols: 40, rows: 5, to: dir + "prose-dark.png")
try png(prose, px: 13, dark: false, mono: false, cols: 40, rows: 5, to: dir + "prose-small.png")
try png(norwegian, px: 26, dark: false, mono: false, cols: 40, rows: 5, to: dir + "norwegian.png")
try png(code, px: 26, dark: false, mono: true, cols: 40, rows: 6, to: dir + "code.png")
try png("", px: 26, dark: false, mono: false, cols: 20, rows: 5, to: dir + "blank.png")
try png("Xtractor reads text.", px: 26, dark: false, mono: false, cols: 20, rows: 3, to: "src-tauri/src/extraction/warmup.png")

// Regions marked close round the text, small type, and pieces the engine gives out of order.
try close("- eggs\n- milk\n- 2 kg flour", px: 13, margin: 0, to: dir + "close-list.png")
try close("Lighthouse-7G", px: 13, margin: 0, to: dir + "close-word.png")
try close("v2.13.0 (build 4471)", px: 9, margin: 2, ink: NSColor(white: 0.45, alpha: 1), to: dir + "small-grey.png")
try close("Last updated 3 minutes ago", px: 8, margin: 6, to: dir + "small-8px.png")
try close("{\n  \"hotkey\": \"control+alt+KeyW\",\n  \"set_up\": true\n}", px: 12, margin: 12, mono: true, ink: NSColor(white: 0.9, alpha: 1), paper: NSColor(white: 0.12, alpha: 1), to: dir + "json-dark.png")

// Brackets alone on their lines, which the engine leaves out.
try close("int main(void)\n{\n    if (ready)\n    {\n        run(first[0], 2);\n    }\n    return 0;\n}", px: 28, margin: 12, mono: true, to: dir + "lone-braces.png")
try close("list.forEach(\n  [\n    1, 2\n  ],\n  (item) => {\n    show(item);\n  }\n);", px: 26, margin: 12, mono: true, ink: NSColor(white: 0.9, alpha: 1), paper: NSColor(white: 0.12, alpha: 1), to: dir + "lone-brackets.png")
// Signs alone on a line that are no brackets.
try close("let total = 12;\n  ›\nlet next = total + 1;\n  |\nprint(total, next);", px: 26, margin: 12, mono: true, to: dir + "lone-signs.png")

// Key symbols and other common ones, which Vision has no letters for (SPEC: Symbols).
let symbols = [
  "command": "⌘K", "option": "⌥K", "shift": "⇧K", "return": "⌘⏎", "delete": "⌘⌫", "escape": "⌥⎋",
  "tab": "⇥K", "caps-lock": "⇪K", "forward-delete": "⌦K", "return-hook": "↩K", "arrows": "← ↓", "check": "✓ Done", "not-equal": "a ≠ b",
]
for (name, text) in symbols { try close(text, px: 26, margin: 12, to: dir + "symbol-\(name).png") }
try close("Press ⌘K to search.", px: 17, margin: 12, to: dir + "symbol-sentence.png")
// Signs of much the same shapes that must stay as they are.
try close("Press ^C to stop.", px: 26, margin: 12, to: dir + "caret-key.png")
try close("x^2 + y^2", px: 20, margin: 12, mono: true, to: dir + "caret-power.png")
try close("git commit -m 'one'", px: 17, margin: 12, mono: true, to: dir + "option-letter.png")

/// The Hotkey as the website shows it: on a pill in a sentence, or as three key caps, at two
/// pixels a point.
func hotkey(caps: Bool, to path: String) throws {
  let z: CGFloat = 2, px = (caps ? 18 : 17.5) * z
  let font = NSFont(descriptor: NSFont.systemFont(ofSize: px, weight: .semibold).fontDescriptor.withDesign(.rounded)!, size: px)!
  let w = Int((caps ? 150 : 90) * z), h = Int((caps ? 58 : 42) * z)
  let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: w, pixelsHigh: h, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
  NSGraphicsContext.saveGraphicsState()
  NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
  (caps ? NSColor(red: 0.33, green: 0.32, blue: 0.95, alpha: 1) : NSColor.white).setFill()
  NSRect(x: 0, y: 0, width: w, height: h).fill()
  if caps {
    for (at, key) in ["⌃", "⌥", "W"].enumerated() {
      let x = (10 + 44 * CGFloat(at)) * z, side = 38 * z
      NSColor(white: 1, alpha: 0.2).setFill()
      NSBezierPath(roundedRect: NSRect(x: x, y: 10 * z, width: side, height: side), xRadius: 9 * z, yRadius: 9 * z).fill()
      let s = NSAttributedString(string: key, attributes: [.font: font, .foregroundColor: NSColor.white]), size = s.size()
      s.draw(at: NSPoint(x: x + (side - size.width) / 2, y: 10 * z + (side - size.height) / 2))
    }
  } else {
    let s = NSAttributedString(string: "⌃⌥W", attributes: [.font: font, .foregroundColor: NSColor.black, .kern: 0.06 * px])
    NSColor(red: 0.92, green: 0.92, blue: 0.97, alpha: 1).setFill()
    NSBezierPath(roundedRect: NSRect(x: 10 * z, y: 8 * z, width: s.size().width + px, height: 26 * z), xRadius: 7 * z, yRadius: 7 * z).fill()
    s.draw(at: NSPoint(x: 10 * z + px / 2, y: 10 * z))
  }
  NSGraphicsContext.restoreGraphicsState()
  try rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}
try hotkey(caps: false, to: dir + "hotkey-pill.png")
try hotkey(caps: true, to: dir + "hotkey-caps.png")

/// A line as a terminal such as Ghostty draws it, at two pixels a point: each character in a cell of
/// its own, all equally wide, in JetBrains Mono, whose key symbols fill their cells and so touch.
func terminal(_ text: String, points: CGFloat, dark: Bool = true, bold: Bool = false, to path: String) throws {
  let file = URL(fileURLWithPath: "src-tauri/src/extraction/fonts/JetBrainsMono-\(bold ? "Bold" : "Regular").ttf")
  let descriptor = (CTFontManagerCreateFontDescriptorsFromURL(file as CFURL) as! [CTFontDescriptor])[0]
  let px = points * 2, font = CTFontCreateWithFontDescriptor(descriptor, px, nil)
  let units = Array(text.utf16)
  var glyphs = [CGGlyph](repeating: 0, count: units.count)
  guard CTFontGetGlyphsForCharacters(font, units, &glyphs, units.count) else { fatalError("the font lacks a sign in \(text)") }
  let cell = (px * 0.6).rounded()
  let w = Int(cell) * (units.count + 2), h = Int(px * 2.2)
  let context = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
  context.setFillColor(CGColor(gray: dark ? 0.15 : 1, alpha: 1))
  context.fill(CGRect(x: 0, y: 0, width: w, height: h))
  context.setFillColor(CGColor(gray: dark ? 0.87 : 0.1, alpha: 1))
  let places = units.indices.map { CGPoint(x: cell * CGFloat($0 + 1), y: (px * 0.8).rounded()) }
  CTFontDrawGlyphs(font, glyphs, places, units.count, context)
  try NSBitmapImageRep(cgImage: context.makeImage()!).representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}
try terminal("⌃⌥W   ⌘⇧P   ⌘⏎   ⌥⌫   ⎋", points: 15, to: dir + "terminal-keys.png")
try terminal("⌃⌥W   ⌘⇧P   ⌘⏎   ⌥⌫   ⎋", points: 13, dark: false, bold: true, to: dir + "terminal-keys-light.png")
try terminal("use ⌥⌫ to delete a word", points: 15, to: dir + "terminal-sentence.png")
try terminal("if (a != b && c <= d) { x += 1; }", points: 15, to: dir + "terminal-code.png")
