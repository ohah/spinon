import Foundation
import AppKit

let root = URL(fileURLWithPath:#filePath).deletingLastPathComponent()
func pixels(_ path: String) -> Data {
    let image = NSBitmapImageRep(data:try! Data(contentsOf:root.appendingPathComponent(path)))!
    precondition(image.pixelsWide==1080 && image.pixelsHigh==2400)
    let step = image.bytesPerRow
    // 시스템 상태 표시줄과 내비게이션 막대를 제외한 같은 표면을 읽는다.
    return Data(bytes:image.bitmapData!.advanced(by:129*step),count:2100*step)
}
precondition(pixels("android-rspack/screen.png")==pixels("android-rspack/p.png"))
print("Android Rspack 앱 영역 같음")
