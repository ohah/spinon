import AppKit
import Foundation
func center(_ path: String, _ x: Int, _ y: Int) -> [Int] {
    let image = NSBitmapImageRep(data: try! Data(contentsOf: URL(fileURLWithPath: path)))!
    let color = image.colorAt(x: x, y: y)!.usingColorSpace(.sRGB)!
    return [color.redComponent, color.greenComponent, color.blueComponent].map { Int(($0 * 255).rounded()) }
}
let dir = URL(fileURLWithPath: #filePath).deletingLastPathComponent().path + "/"
for (suffix, file) in [("A", "a-slow"), ("B", "b-fast")] {
    let rgb = center("tests/fixtures/resources/c18-4-async-" + file + ".png", 0, 0)
    for (target, x, y) in [("web",60,310),("ios",180,1116),("android",158,942)] {
        for tool in ["vite","rspack"] {
            let actual = center(dir + target + "-" + tool + "/icon" + suffix + ".png", x, y)
            precondition(actual == rgb)
            print(target, tool, suffix, rgb, actual)
        }
    }
}
