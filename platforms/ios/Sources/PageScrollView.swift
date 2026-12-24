import UIKit

/// 기본 문서 위에 놓는 투명한 스크롤 보기입니다. 끌기와 감속, 스크롤 막대는 UIKit이 맡고 문서는 그리지 않습니다.
final class PageScrollView: UIScrollView, UIScrollViewDelegate {
    /// 문서를 옮길 자리(기기의 픽셀)를 알립니다.
    var onScroll: ((_ x: Int32, _ y: Int32) -> Void)?
    /// 문서의 끝(기기의 픽셀)
    private var limit = CGSize.zero
    private var pixelsPerPoint: CGFloat = 1

    override init(frame: CGRect) {
        super.init(frame: frame)
        backgroundColor = .clear
        bounces = false
        isDirectionalLockEnabled = true
        contentInsetAdjustmentBehavior = .never
        delegate = self
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("코드로만 만듭니다")
    }

    /// 새로 배치한 문서의 끝을 반영합니다. 문서가 짧아졌으면 새 끝에서 멈춥니다.
    func setLimit(x: Int32, y: Int32, pixelsPerPoint: CGFloat) {
        guard pixelsPerPoint > 0 else { return }
        limit = CGSize(width: CGFloat(x), height: CGFloat(y))
        self.pixelsPerPoint = pixelsPerPoint
        updateContentSize()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        updateContentSize()
    }

    private func updateContentSize() {
        let end = CGPoint(x: limit.width / pixelsPerPoint, y: limit.height / pixelsPerPoint)
        let size = CGSize(width: bounds.width + end.x, height: bounds.height + end.y)
        guard contentSize != size else { return }
        contentSize = size
        if contentOffset.x > end.x || contentOffset.y > end.y {
            contentOffset = CGPoint(x: min(contentOffset.x, end.x), y: min(contentOffset.y, end.y))
        }
    }

    func scrollViewDidScroll(_ scrollView: UIScrollView) {
        let pixels = { (points: CGFloat) in Int32((points * self.pixelsPerPoint).rounded()) }
        onScroll?(pixels(contentOffset.x), pixels(contentOffset.y))
    }
}
