// 비교 앱은 번들이 넘기는 PNG 데이터만 읽는다.
extension CounterController: LynxImageFetcher {
    @objc(loadImageWithURL:size:contextInfo:completion:)
    func loadImage(with url: URL, size: CGSize, contextInfo: [AnyHashable: Any]?,
                   completion: @escaping LynxImageLoadCompletionBlock) -> () -> Void {
        let encoded = url.absoluteString
        let prefix = "data:image/png;base64,"
        if encoded.hasPrefix(prefix), encoded.utf8.count <= 16384,
           let data = Data(base64Encoded: String(encoded.dropFirst(prefix.count))),
           let image = UIImage(data: data) {
            completion(image, nil, url)
        } else {
            completion(nil, CocoaError(.fileReadCorruptFile), url)
        }
        return {}
    }
}
