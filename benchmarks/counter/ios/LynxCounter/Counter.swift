import UIKit

private final class CounterBundle: NSObject, LynxTemplateProvider {
    func loadTemplate(withUrl url: String!, onComplete callback: LynxTemplateLoadBlock!) {
        do {
            guard url == "main.lynx", let asset = Bundle.main.url(forResource: "main.lynx", withExtension: "bundle")
            else { throw CocoaError(.fileNoSuchFile) }
            callback(try Data(contentsOf: asset), nil)
        } catch {
            callback(nil, error)
        }
    }
}

final class CounterController: UIViewController {
    private var counter: LynxView?
    private var loaded = false

    override func viewDidLoad() {
        super.viewDidLoad()
        _ = LynxEnv.sharedInstance()
        let size = view.bounds.size
        let counter = LynxView { builder in
            builder.config = LynxConfig(provider: CounterBundle())
            builder.screenSize = size
        }
        counter.layoutWidthMode = .exact
        counter.layoutHeightMode = .exact
        attach(counter)
        self.counter = counter
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        guard let counter, !counter.bounds.isEmpty else { return }
        counter.preferredLayoutWidth = counter.bounds.width
        counter.preferredLayoutHeight = counter.bounds.height
        if !loaded {
            loaded = true
            counter.loadTemplate(fromURL: "main.lynx", initData: nil)
        }
    }
}
