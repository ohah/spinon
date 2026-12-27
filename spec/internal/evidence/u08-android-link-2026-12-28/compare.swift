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
for tool in ["vite","rspack"] {
    for phase in ["initial","typed","saved","repeated","reset"] {
        let reference = pixels("../x16-html-2026-12-28/android-" + tool + "/" + phase + ".png")
        let current = pixels(tool + "/" + phase + ".png")
        if reference == current {
            print(tool,phase,"같음")
            continue
        }
        precondition(reference.count == current.count && current.count == 1080*2100*4)
        var left=1080,top=2400,right=0,bottom=0
        var count=0
        for index in stride(from:0,to:current.count,by:4) {
            if (0..<4).contains(where:{reference[index+$0] != current[index+$0]}) {
                let x=index/4%1080, y=index/4/1080+129
                left=min(left,x)
                right=max(right,x)
                top=min(top,y)
                bottom=max(bottom,y)
                count+=1
            }
        }
        // 입력 직후 두 캡처 사이에서 바뀐 커서의 사각형만 허용한다.
        precondition(phase=="typed" && left==151 && top==417 && right==155 && bottom==479 && count==315)
        print(tool,phase,"차이",count,left,top,right,bottom)
    }
}
