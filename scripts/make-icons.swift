// Draws Xtractor's icons: a viewfinder marking a Region, with the letter X inside it.
// Run from the repo root: swift scripts/make-icons.swift && pnpm tauri icon src-tauri/icons/app-icon.png
import AppKit

func png(_ size: Int, to path: String, _ draw: () -> Void) throws {
  let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
  NSGraphicsContext.saveGraphicsState()
  NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
  draw()
  NSGraphicsContext.restoreGraphicsState()
  try rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}

/// The four rounded corners of a viewfinder round `r`, each with arms `arm` long.
func viewfinder(_ r: NSRect, arm: CGFloat, radius: CGFloat) -> NSBezierPath {
  let p = NSBezierPath()
  let corners: [(NSPoint, CGFloat, CGFloat)] = [
    (NSPoint(x: r.minX, y: r.minY), 1, 1), (NSPoint(x: r.maxX, y: r.minY), -1, 1),
    (NSPoint(x: r.maxX, y: r.maxY), -1, -1), (NSPoint(x: r.minX, y: r.maxY), 1, -1),
  ]
  for (c, dx, dy) in corners {
    p.move(to: NSPoint(x: c.x, y: c.y + dy * arm))
    p.appendArc(from: c, to: NSPoint(x: c.x + dx * arm, y: c.y), radius: radius)
    p.line(to: NSPoint(x: c.x + dx * arm, y: c.y))
  }
  return p
}

/// A text cursor centred on `c`: a stem `height` tall whose ends curl out by `serif`.
func cursor(_ c: NSPoint, height: CGFloat, serif: CGFloat) -> NSBezierPath {
  let p = NSBezierPath()
  let h = height / 2, curl = serif * 0.8
  p.move(to: NSPoint(x: c.x, y: c.y - h + curl))
  p.line(to: NSPoint(x: c.x, y: c.y + h - curl))
  for end in [-1, 1] as [CGFloat] {
    for side in [-1, 1] as [CGFloat] {
      let stem = NSPoint(x: c.x, y: c.y + end * (h - curl))
      let tip = NSPoint(x: c.x + side * serif, y: c.y + end * h)
      p.move(to: stem)
      p.curve(to: tip, controlPoint1: NSPoint(x: c.x, y: c.y + end * h), controlPoint2: NSPoint(x: c.x + side * serif * 0.4, y: c.y + end * h))
    }
  }
  return p
}

/// The letter X in the rounded system face, centred on `c`, its capitals `height` tall.
func letterX(_ c: NSPoint, height: CGFloat, color: NSColor) {
  let base = NSFont.systemFont(ofSize: height, weight: .heavy)
  let font = base.fontDescriptor.withDesign(.rounded).flatMap { NSFont(descriptor: $0, size: 0) } ?? base
  // Scale so the capital, not the whole line, is `height` tall.
  let sized = NSFont(descriptor: font.fontDescriptor, size: height * height / font.capHeight)!
  let text = NSAttributedString(string: "X", attributes: [.font: sized, .foregroundColor: color])
  let box = text.boundingRect(with: .zero, options: [.usesLineFragmentOrigin])
  let at = NSPoint(x: c.x - box.width / 2, y: c.y - sized.capHeight / 2 + sized.descender)
  text.draw(at: at)
}

func stroke(_ path: NSBezierPath, _ width: CGFloat) {
  path.lineWidth = width
  path.lineCapStyle = .round
  path.lineJoinStyle = .round
  path.stroke()
}

// The app icon: the usual macOS shape, 824 points square on a 1024 canvas.
try png(1024, to: "src-tauri/icons/app-icon.png") {
  let body = NSRect(x: 100, y: 100, width: 824, height: 824)
  let shape = NSBezierPath(roundedRect: body, xRadius: 186, yRadius: 186)

  NSGraphicsContext.saveGraphicsState()
  let lift = NSShadow()
  lift.shadowOffset = NSSize(width: 0, height: -12)
  lift.shadowBlurRadius = 26
  lift.shadowColor = NSColor(white: 0, alpha: 0.28)
  lift.set()
  NSColor(srgbRed: 0.35, green: 0.45, blue: 0.95, alpha: 1).setFill()
  shape.fill()
  NSGraphicsContext.restoreGraphicsState()

  // Violet at the top left, through blue, to sea green at the bottom right.
  NSGradient(colorsAndLocations:
    (NSColor(srgbRed: 0.44, green: 0.35, blue: 0.97, alpha: 1), 0),
    (NSColor(srgbRed: 0.30, green: 0.55, blue: 0.96, alpha: 1), 0.58),
    (NSColor(srgbRed: 0.34, green: 0.84, blue: 0.86, alpha: 1), 1))!.draw(in: shape, angle: -45)

  // Light caught along the top edge, as on glass.
  NSGraphicsContext.saveGraphicsState()
  shape.addClip()
  NSGradient(colors: [NSColor(white: 1, alpha: 0.30), NSColor(white: 1, alpha: 0)])!.draw(in: NSRect(x: 100, y: 560, width: 824, height: 364), angle: -90)
  NSGraphicsContext.restoreGraphicsState()
  NSColor(white: 1, alpha: 0.38).setStroke()
  let rim = NSBezierPath(roundedRect: body.insetBy(dx: 3, dy: 3), xRadius: 183, yRadius: 183)
  rim.lineWidth = 6
  rim.stroke()

  let glow = NSShadow()
  glow.shadowOffset = NSSize(width: 0, height: -8)
  glow.shadowBlurRadius = 18
  glow.shadowColor = NSColor(srgbRed: 0.12, green: 0.12, blue: 0.45, alpha: 0.35)
  glow.set()
  NSColor.white.setStroke()
  stroke(viewfinder(NSRect(x: 292, y: 292, width: 440, height: 440), arm: 118, radius: 62), 50)
  letterX(NSPoint(x: 512, y: 512), height: 236, color: .white)
}

// The Tray icons are template images: black on clear, tinted by macOS. 44 pixels is 22 points.
func tray(_ name: String, _ inside: @escaping () -> Void) throws {
  try png(44, to: "src-tauri/icons/" + name) {
    NSColor.black.setStroke(); NSColor.black.setFill()
    stroke(viewfinder(NSRect(x: 6, y: 6, width: 32, height: 32), arm: 9, radius: 5), 3.200)
    inside()
  }
}
// Idle: the letter X in the viewfinder.
try tray("tray.png") { letterX(NSPoint(x: 22, y: 22), height: 15, color: .black) }
// Working: an Extraction is running.
try tray("tray-working.png") { for x in [14, 22, 30] as [CGFloat] { NSBezierPath(ovalIn: NSRect(x: x - 2.300, y: 19.700, width: 4.600, height: 4.600)).fill() } }
// Warning: the Hotkey could not be registered.
try tray("tray-warning.png") {
  let mark = NSBezierPath(); mark.move(to: NSPoint(x: 22, y: 30)); mark.line(to: NSPoint(x: 22, y: 20)); stroke(mark, 3.600)
  NSBezierPath(ovalIn: NSRect(x: 19.700, y: 12, width: 4.600, height: 4.600)).fill()
}
