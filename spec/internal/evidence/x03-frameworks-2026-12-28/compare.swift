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
let dir = CommandLine.arguments[1]
for platform in ["android","ios","web"] {
    for stage in ["initial","typed","saved","repeated","reset"] {
        let path = "/"+platform+"-rspack/"+stage+".png"
        let (w,h,a) = read(dir+"/vue"+path)
        let (u,v,b) = read(dir+"/svelte"+path)
        precondition(w==u && v==h)
        var minX=w,minY=h,maxX=0,maxY=0,n=0
        for i in 0..<(w*h*4) where a[i] != b[i] {
            let x=(i/4)%w,y=i/4/w
            minX=min(minX,x); maxX=max(maxX,x); minY=min(minY,y); maxY=max(maxY,y)
            n+=1
        }
        print(platform,stage,w,h,n==0 ? "same" : "different",n==0 ? [] : [minX,minY,maxX,maxY])
    }
}
