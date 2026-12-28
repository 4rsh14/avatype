import UIKit

/// AvaType voice-dictation keyboard extension — not a full QWERTY
/// keyboard.
///
/// iOS does not allow keyboard extensions to access the microphone,
/// so batch dictation (record, stop, then transcribe; no live
/// transcription) happens in the containing app; this keyboard
/// inserts the pending text from the shared App Group container.
/// It also offers basic editing keys so it can stay the active
/// keyboard; switch keyboards for typing.
final class KeyboardViewController: UIInputViewController {
    private let statusLabel = UILabel()
    private let insertButton = UIButton(type: .system)

    override func viewDidLoad() {
        super.viewDidLoad()
        // Project-site theme tokens, same as desktop/Android.
        view.backgroundColor = UIColor(red: 0x0e / 255, green: 0x12 / 255, blue: 0x17 / 255, alpha: 1)
        view.tintColor = UIColor(red: 0x42 / 255, green: 0xdd / 255, blue: 0xf4 / 255, alpha: 1)

        statusLabel.textColor = UIColor(red: 0xec / 255, green: 0xf1 / 255, blue: 0xf7 / 255, alpha: 1)
        statusLabel.textAlignment = .center
        statusLabel.font = .preferredFont(forTextStyle: .footnote)
        statusLabel.numberOfLines = 0

        insertButton.setTitle("درج متن آواتایپ", for: .normal)
        insertButton.titleLabel?.font = .preferredFont(forTextStyle: .title3)
        insertButton.addTarget(self, action: #selector(insertPendingText), for: .touchUpInside)

        let openAppButton = UIButton(type: .system)
        openAppButton.setTitle("🎙 ضبط در برنامه آواتایپ", for: .normal)
        openAppButton.addTarget(self, action: #selector(openContainingApp), for: .touchUpInside)

        let row = UIStackView()
        row.axis = .horizontal
        row.distribution = .fillEqually
        for (title, action) in [
            ("⌫", #selector(deleteBackward)),
            ("فاصله", #selector(insertSpace)),
            ("⏎", #selector(insertNewline)),
            ("🌐", #selector(nextKeyboard)),
        ] {
            let button = UIButton(type: .system)
            button.setTitle(title, for: .normal)
            button.addTarget(self, action: action, for: .touchUpInside)
            row.addArrangedSubview(button)
        }

        let stack = UIStackView(arrangedSubviews: [statusLabel, insertButton, openAppButton, row])
        stack.axis = .vertical
        stack.spacing = 12
        stack.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 16),
            stack.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -16),
            stack.topAnchor.constraint(equalTo: view.topAnchor, constant: 12),
            stack.bottomAnchor.constraint(equalTo: view.bottomAnchor, constant: -12),
        ])
        refreshStatus()
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        refreshStatus()
    }

    private func refreshStatus() {
        // Peek without consuming: the insert button consumes.
        let pending = UserDefaults(suiteName: AvaTypeBridge.appGroup)?
            .string(forKey: "pendingText")
        if let pending, !pending.isEmpty {
            statusLabel.text = pending
            insertButton.isEnabled = true
        } else {
            statusLabel.text = "متنی آماده نیست؛ در برنامه آواتایپ ضبط کنید. (Batch dictation in the app; this is not a full QWERTY keyboard.)"
            insertButton.isEnabled = false
        }
    }

    @objc private func insertPendingText() {
        guard let text = AvaTypeBridge.takePendingText() else {
            refreshStatus()
            return
        }
        textDocumentProxy.insertText(text)
        refreshStatus()
    }

    @objc private func openContainingApp() {
        guard let url = URL(string: "avatype://dictate") else { return }
        extensionContext?.open(url, completionHandler: nil)
    }

    @objc private func deleteBackward() {
        textDocumentProxy.deleteBackward()
    }

    @objc private func insertSpace() {
        textDocumentProxy.insertText(" ")
    }

    @objc private func insertNewline() {
        textDocumentProxy.insertText("\n")
    }

    @objc private func nextKeyboard() {
        advanceToNextInputMode()
    }
}
