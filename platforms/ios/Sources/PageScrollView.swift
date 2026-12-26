import UIKit

/// 스크롤하는 대상의 자리와 움직일 수 있는 끝입니다. 단위는 기기의 픽셀이고, `id`가 0이면 문서입니다.
struct ScrollTarget: Equatable {
    var id: UInt64 = 0
    var at = SIMD2<Int32>()
    var start = SIMD2<Int32>()
    var end = SIMD2<Int32>()
}

/// 기본 문서 위에 놓는 투명한 스크롤 보기입니다. 끌기와 감속, 스크롤 막대는 UIKit이 맡고 문서는 그리지 않습니다.
///
/// 손가락이 닿으면 그 점에서 움직일 수 있는 대상을 방향마다 물어보고, 끌기 시작한 방향의 대상에 맞춰 내용의 크기와
/// 자리를 바꿉니다. 그래서 문서 안의 스크롤 상자도 같은 보기로 움직입니다.
final class PageScrollView: UIScrollView, UIScrollViewDelegate {
    /// 끄는 방향입니다. 순서는 `candidates`와 같습니다.
    static let directions: [SIMD2<Int32>] = [
        SIMD2(-1, 0), SIMD2(1, 0), SIMD2(0, -1), SIMD2(0, 1),
    ]

    /// 대상을 옮길 자리(기기의 픽셀)를 알립니다.
    var onScroll: ((_ target: UInt64, _ at: SIMD2<Int32>) -> Void)?
    /// 끌 대상을 정했음을 알립니다.
    var onRetarget: ((ScrollTarget) -> Void)?
    /// 손가락이 닿은 점(이 보기의 pt)을 알립니다. 방향마다 움직일 대상을 찾아 `candidates`에 넣어야 합니다.
    var onTouch: ((CGPoint) -> Void)?
    var candidates: [ScrollTarget] = []

    private var target = ScrollTarget()
    /// 1pt가 차지하는 기기의 픽셀 수
    var pixelsPerPoint: CGFloat = 1 {
        didSet { if pixelsPerPoint != oldValue { showsPosition() } }
    }
    private var isRetargeting = false
    /// 손가락이 닿고 아직 끌지 않은 동안입니다. UIKit은 닿은 순간에 내용이 넘치는 방향의 끌기만 알아보는데 그때는 어느
    /// 대상을 끌지 모르므로, 두 방향 모두 조금 넘치게 둡니다.
    private var isUndecided = false {
        didSet { if isUndecided != oldValue { updateContentSize() } }
    }
    private var lastTouch: TimeInterval = -1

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

    /// 새로 배치한 문서에서 지금 대상의 끝과 자리를 반영합니다. 내용이 짧아졌으면 새 끝에서 멈춥니다.
    func update(_ next: ScrollTarget) {
        let isMoved = next.id != target.id || next.start != target.start
        target = next
        if isMoved { showsPosition() } else { updateContentSize() }
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        updateContentSize()
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        let hit = super.hitTest(point, with: event)
        if hit != nil, let event, event.type == .touches, event.timestamp != lastTouch {
            lastTouch = event.timestamp
            candidates = []
            isUndecided = true
            onTouch?(CGPoint(x: point.x - bounds.minX, y: point.y - bounds.minY))
        }
        return hit
    }

    override func gestureRecognizerShouldBegin(_ recognizer: UIGestureRecognizer) -> Bool {
        if recognizer === panGestureRecognizer { retarget() }
        return super.gestureRecognizerShouldBegin(recognizer)
    }

    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        super.touchesEnded(touches, with: event)
        isUndecided = false
    }

    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) {
        super.touchesCancelled(touches, with: event)
        isUndecided = false
    }

    /// 끌기 시작한 방향의 대상으로 바꿉니다. 손가락을 왼쪽으로 끌면 내용의 오른쪽을 봅니다.
    private func retarget() {
        defer { isUndecided = false }
        guard candidates.count == Self.directions.count else { return }
        let velocity = panGestureRecognizer.velocity(in: self)
        let isHorizontal = abs(velocity.x) > abs(velocity.y)
        let direction = isHorizontal
            ? SIMD2<Int32>(velocity.x > 0 ? -1 : 1, 0)
            : SIMD2<Int32>(0, velocity.y > 0 ? -1 : 1)
        guard let index = Self.directions.firstIndex(of: direction) else { return }
        let next = candidates[index]
        guard next.id != target.id else { return }
        target = next
        onRetarget?(next)
        showsPosition()
    }

    /// 대상의 크기와 자리를 이 보기에 옮깁니다. 문서가 아닌 상자의 막대는 자리가 달라서 숨깁니다.
    private func showsPosition() {
        isRetargeting = true
        defer { isRetargeting = false }
        showsVerticalScrollIndicator = target.id == 0
        showsHorizontalScrollIndicator = target.id == 0
        updateContentSize()
        contentOffset = CGPoint(
            x: CGFloat(target.at.x - target.start.x) / pixelsPerPoint,
            y: CGFloat(target.at.y - target.start.y) / pixelsPerPoint
        )
    }

    private func updateContentSize() {
        let end = CGPoint(
            x: CGFloat(target.end.x - target.start.x) / pixelsPerPoint,
            y: CGFloat(target.end.y - target.start.y) / pixelsPerPoint
        )
        let least: CGFloat = isUndecided ? 1 : 0
        let size = CGSize(
            width: bounds.width + max(end.x, least), height: bounds.height + max(end.y, least)
        )
        guard contentSize != size else { return }
        contentSize = size
        if contentOffset.x > end.x || contentOffset.y > end.y {
            contentOffset = CGPoint(x: min(contentOffset.x, end.x), y: min(contentOffset.y, end.y))
        }
    }

    func scrollViewDidScroll(_ scrollView: UIScrollView) {
        guard !isRetargeting else { return }
        let pixels = { (points: CGFloat) in Int32((points * self.pixelsPerPoint).rounded()) }
        let moved = SIMD2(pixels(contentOffset.x), pixels(contentOffset.y))
        onScroll?(target.id, target.start &+ moved)
    }
}
