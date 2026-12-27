import Foundation
import AppKit

let root = URL(fileURLWithPath:#filePath).deletingLastPathComponent()
func pixels(_ path:String,_ android:Bool) -> Data {
    let image = NSBitmapImageRep(data:try! Data(contentsOf:root.appendingPathComponent(path)))!
    precondition(image.pixelsWide == (android ? 1080:1206) && image.pixelsHigh == (android ? 2400:2622))
    let step = image.bytesPerRow
    precondition(step == image.pixelsWide*4)
    let top = android ? 129:186
    let end = android ? 2229:2520
    return Data(bytes:image.bitmapData!.advanced(by:top*step),count:(end-top)*step)
}
for platform in ["android","ios"] {
    let android = platform == "android"
    for tool in ["vite","rspack"] {
        let previous = android ? "../u08-android-link-2026-12-28/" : "../x16-html-2026-12-28/ios-"
        for stage in ["initial","typed","saved","repeated","reset"] {
            let file = tool + "/" + stage + ".png"
            let reference = pixels(previous+file,android)
            let current = pixels(platform+"-"+file,android)
            if reference == current {
                print(platform,tool,stage,"같음")
                continue
            }
            precondition(stage == "typed")
            let width = android ? 1080:1206
            var left=width,top=2622,right=0,bottom=0,count=0
            for index in stride(from:0,to:current.count,by:4) {
                if (0..<4).contains(where:{reference[index+$0] != current[index+$0]}) {
                    let x=index/4%width, y=index/4/width+(android ? 129:186)
                    left=min(left,x)
                    right=max(right,x)
                    top=min(top,y)
                    bottom=max(bottom,y)
                    count+=1
                }
            }
            print(platform,tool,stage,"차이",count,left,top,right,bottom)
        }
    }
}
