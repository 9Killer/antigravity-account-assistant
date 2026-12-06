import AppKit
let dir = URL(fileURLWithPath:CommandLine.arguments[1])
for size in [16,32,64,128,256,512,1024] {
 let bitmap = NSBitmapImageRep(bitmapDataPlanes:nil,pixelsWide:size,pixelsHigh:size,bitsPerSample:8,samplesPerPixel:4,hasAlpha:true,isPlanar:false,colorSpaceName:.deviceRGB,bytesPerRow:0,bitsPerPixel:0)!
 NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep:bitmap)
 let transform = AffineTransform(scale:CGFloat(size)/128)
 (transform as NSAffineTransform).concat()
 let tile=NSBezierPath(roundedRect:NSRect(x:8,y:8,width:112,height:112),xRadius:25,yRadius:25)
 let base=NSGradient(starting:NSColor(srgbRed:0.12,green:0.16,blue:0.28,alpha:1),ending:NSColor(srgbRed:0.24,green:0.25,blue:0.50,alpha:1))!
 base.draw(in:tile,angle:60)
 NSColor(white:1,alpha:0.18).setStroke(); tile.lineWidth=1; tile.stroke()
 func stroke(_ start:NSPoint,_ control1:NSPoint,_ control2:NSPoint,_ end:NSPoint,_ color:NSColor,_ width:CGFloat){
   let path=NSBezierPath(); path.move(to:start); path.curve(to:end,controlPoint1:control1,controlPoint2:control2)
   path.lineWidth=width; path.lineCapStyle = .round; color.setStroke(); path.stroke()
 }
 stroke(.init(x:32,y:49),.init(x:48,y:49),.init(x:53,y:89),.init(x:66,y:90),NSColor(srgbRed:0.55,green:0.83,blue:1,alpha:1),10)
 stroke(.init(x:66,y:90),.init(x:78,y:90),.init(x:79,y:56),.init(x:96,y:55),NSColor(srgbRed:0.76,green:0.69,blue:1,alpha:1),10)
 stroke(.init(x:48,y:39),.init(x:64,y:39),.init(x:65,y:59),.init(x:73,y:62),NSColor(white:0.95,alpha:1),6)
 for (name,n) in [(16,1),(16,2),(32,1),(32,2),(128,1),(128,2),(256,1),(256,2),(512,1),(512,2)] where name*n==size {
  let suffix=n==2 ? "@2x" : ""
  try bitmap.representation(using:.png,properties:[:])!.write(to:dir.appendingPathComponent("icon_\(name)x\(name)\(suffix).png"))
 }
}
