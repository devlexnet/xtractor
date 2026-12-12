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
