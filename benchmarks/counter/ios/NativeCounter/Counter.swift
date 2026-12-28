import UIKit

final class CounterController: UIViewController {
    private let stack = UIStackView()
    private let count = UILabel()
    private var items: [UILabel] = []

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
        addLine(count, "Count 0")
        let row = UIStackView()
        for (name, delta) in [("Add", 1), ("Remove", -1)] {
            let button = UIButton(type: .custom)
            button.setTitle(name, for: .normal)
            button.setTitleColor(.black, for: .normal)
            button.titleLabel?.font = .systemFont(ofSize: 16)
            button.backgroundColor = UIColor(red: 219/255, green: 234/255, blue: 254/255, alpha: 1)
            button.addAction(UIAction { [weak self] _ in self?.update(delta) }, for: .touchUpInside)
            append(button, to: row)
        }
        stack.addArrangedSubview(row)
    }

    private func append(_ view: UIView, to parent: UIStackView) {
        parent.addArrangedSubview(view)
        NSLayoutConstraint.activate([
            view.widthAnchor.constraint(equalToConstant: 120),
            view.heightAnchor.constraint(equalToConstant: 48),
        ])
    }

    private func addLine(_ label: UILabel, _ text: String) {
        label.text = text
        label.textColor = .black
        label.font = .systemFont(ofSize: 16)
        append(label, to: stack)
    }

    private func update(_ delta: Int) {
        guard (0...3).contains(items.count + delta) else { return }
        if delta > 0 {
            let label = UILabel()
            items.append(label)
            addLine(label, "Item \(items.count)")
        } else {
            items.removeLast().removeFromSuperview()
        }
        count.text = "Count \(items.count)"
    }
}
