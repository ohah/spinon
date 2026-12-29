import Foundation
import ImageIO
import CoreGraphics
func read(_ name: String) -> (Int, Int, [UInt8]) {
    let uri = URL(fileURLWithPath:name) as CFURL
    let source = CGImageSourceCreateWithURL(uri,nil)!
    let image = CGImageSourceCreateImageAtIndex(source,0,nil)!
    let w = image.width, h = image.height
    var bytes = [UInt8](repeating:0,count:w*h*4)
    bytes.withUnsafeMutableBytes { p in
        let ctx = CGContext(data:p.baseAddress,width:w,height:h,bitsPerComponent:8,bytesPerRow:w*4,space:CGColorSpaceCreateDeviceRGB(),bitmapInfo:CGImageAlphaInfo.premultipliedLast.rawValue)!
        ctx.draw(image,in:CGRect(x:0,y:0,width:w,height:h))
    }
    return (w,h,bytes)
}

// 글리프 경계의 안티앨리어싱을 감안해 한 행의 양 끝과 가운데가 모두 채워졌는지 확인한다.
let dir=CommandLine.arguments[1]
let mode=CommandLine.arguments.dropFirst(2).first
let control=mode=="control"
let ota=mode=="ota"
var valid=true
for (platform,scale) in [("web",1.0),("android",2.625),("ios",3.0)] {
    if ota && platform=="web" {continue}
    let stages=ota ? Array(CommandLine.arguments.dropFirst(3)) :
        (platform=="web" ? ["initial","tap"] : ["initial","tap","resumed"])
    if ota && (stages.count != 21 || Set(stages).count != 21) {exit(1)}
    for stage in stages {
        let (w,h,a)=read(dir+"/"+platform+(ota ? "/" : "-")+stage+".png")
        var longest=0,solidRows=0
        let expected=(ota ? stage.hasSuffix("-tap") : stage != "initial") ? 120.0 : 80.0
        for y in 0..<h {
            var first=w,last = -1,ink=0
            for x in 0..<w {
                let i=(y*w+x)*4
                if a[i]>160 && a[i+1]<70 && a[i+2]>55 && a[i+2]<155 {
                    first=min(first,x)
                    last=x
                    ink+=1
                }
            }
            if ink>0 {
                longest=max(longest,last-first+1)
                if Double(ink)>=Double(last-first+1)*0.92 { solidRows+=1 }
            }
        }
        let width=Double(longest)/scale
        let match=abs(width-expected)<=2 && Double(solidRows)/scale>=16
        print(platform,stage,"pixels",longest,"scale",scale,"css",width,"solid",solidRows,"target",expected)
        valid = valid && longest>0 && (control ? !match : match)
    }
}
if !valid { exit(1) }
