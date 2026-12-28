import UIKit

final class CounterController: UIViewController {
    private let stack = UIStackView()
    private let heading = UILabel()
    private var index = -1
    private let items = (1...2000).map { "Item \($0)" + ($0 % 10 == 0 ? " red" : " blue") }

    override func viewDidLoad() {
        super.viewDidLoad()
        let page = UIView()
        attach(page)
        stack.axis = .vertical
        stack.alignment = .leading
        page.addSubview(stack)
        stack.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: page.leadingAnchor),
            stack.topAnchor.constraint(equalTo: page.topAnchor),
        ])
        heading.textColor = .black
        heading.font = .systemFont(ofSize: 16)
        append(heading, width: 320, height: 48)
        let button = UIButton(type: .custom)
        button.setTitle("Next", for: .normal)
        button.setTitleColor(.black, for: .normal)
        button.titleLabel?.font = .systemFont(ofSize: 16)
        button.backgroundColor = UIColor(red: 219/255, green: 234/255, blue: 254/255, alpha: 1)
        button.addAction(UIAction { [weak self] _ in self?.advance() }, for: .touchUpInside)
        append(button, width: 120, height: 48)
        let icon = UIImageView(image: UIImage(data: Data(base64Encoded: "ICON_BYTES")!))
        append(icon, width: 48, height: 48)
        advance()
    }

    private func append(_ view: UIView, width: CGFloat, height: CGFloat) {
        stack.addArrangedSubview(view)
        NSLayoutConstraint.activate([
            view.widthAnchor.constraint(equalToConstant: width),
            view.heightAnchor.constraint(equalToConstant: height),
        ])
    }

    private func line(_ value: String) {
        let label = UILabel()
        label.text = value
        label.textColor = .black
        label.font = .systemFont(ofSize: 14)
        append(label, width: 320, height: 40)
    }

    private func advance() {
        index = (index + 1) % 5
        for item in stack.arrangedSubviews.dropFirst(3) { item.removeFromSuperview() }
        if index == 3 {
            heading.text = "Notes"
            for i in 1...8 { line("Chapter \(i) opens with a small step.") }
            return
        }
        let rows = (index == 2 || index == 4) ? items.filter { $0.contains("red") } : items
        let start = index == 1 ? 8 : 0
        var title = index == 0 ? "Browse \(rows.count)" : index == 1 ? "Page 2" : "Red \(rows.count)"
        if index == 4 {
            var value = 7
            for _ in 0..<2000000 { value = (value * 17 + 31) % 1000003 }
            title = "Score \(value)"
        }
        heading.text = title
        for item in rows[start..<(start + 8)] { line(item) }
    }
}
