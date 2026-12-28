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
let dir=CommandLine.arguments[1]
for next in ["vite","rspack"] {
    for platform in ["web","android","ios"] {
        for stage in platform=="web" ? ["initial","tap"] : ["initial","tap","resumed"] {
            let path="/"+platform+"-"+stage+".png"
            let (w,h,a)=read(dir+"/x01-embedded-2026-12-28/"+next+path)
            let (u,v,b)=read(dir+"/x01-png-2026-12-28/"+next+path)
            precondition(w==u && v==h)
            var minX=w,minY=h,maxX=0,maxY=0,n=0
            for i in 0..<(w*h) where (0..<4).contains(where:{a[i*4+$0] != b[i*4+$0]}) {
                let x=i%w,y=i/w
                minX=min(minX,x); maxX=max(maxX,x); minY=min(minY,y); maxY=max(maxY,y)
                n+=1
            }
            precondition(n==0 || (platform=="ios" && maxY < 117) || (platform=="android" && maxY < 53))
            print(next, platform, stage,w,h,n,n==0 ? [] : [minX,minY,maxX,maxY])
        }
    }
}
