import React
import React_RCTAppDelegate
import ReactAppDependencyProvider
import UIKit

final class CounterController: UIViewController {
    private let delegate = CounterFactoryDelegate()
    private var factory: RCTReactNativeFactory?

    override func viewDidLoad() {
        super.viewDidLoad()
        delegate.dependencyProvider = RCTAppDependencyProvider()
        let factory = RCTReactNativeFactory(delegate: delegate)
        self.factory = factory
        attach(factory.rootViewFactory.view(withModuleName: "Counter", initialProperties: nil))
    }
}

private final class CounterFactoryDelegate: RCTDefaultReactNativeFactoryDelegate {
    override func bundleURL() -> URL? {
        Bundle.main.url(forResource: "main", withExtension: "jsbundle")
    }
}
