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
///
/// 0.4.0 tokens (dark default, light/system from the app's
/// preference in the App Group) and fa/en/ar interface strings
/// with RTL layout for fa/ar. Every button is at least 44pt tall.
/// The extension's PrimaryLanguage stays fa-IR (static plist
/// attribute; Persian is first-class) while the visible UI
/// follows the resolved interface language.
final class KeyboardViewController: UIInputViewController {
    private let statusLabel = UILabel()
    private let insertButton = UIButton(type: .system)
    private var uiLanguage = InterfaceLanguage.currentResolution().language

    private func t(_ key: String) -> String {
        Strings.t(key, uiLanguage)
    }

    private var isDark: Bool {
        switch AppPrefs.themeMode {
        case .dark: return true
        case .light: return false
        case .system: return traitCollection.userInterfaceStyle == .dark
        }
    }

    private func color(_ hex: Int) -> UIColor {
        UIColor(
            red: CGFloat((hex >> 16) & 0xff) / 255,
            green: CGFloat((hex >> 8) & 0xff) / 255,
            blue: CGFloat(hex & 0xff) / 255,
            alpha: 1)
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        uiLanguage = InterfaceLanguage.currentResolution().language
        let rtl = uiLanguage == "fa" || uiLanguage == "ar"
        view.semanticContentAttribute = rtl
            ? .forceRightToLeft : .forceLeftToRight
        view.backgroundColor = color(isDark ? 0x101117 : 0xf8f7fb)
        view.tintColor = color(isDark ? 0xa78bfa : 0x7657c8)

        statusLabel.textColor = color(isDark ? 0xf2f0fa : 0x1b1a24)
        statusLabel.textAlignment = .center
        statusLabel.font = .preferredFont(forTextStyle: .footnote)
        statusLabel.numberOfLines = 0

        insertButton.setTitle(t("kb_insert"), for: .normal)
        insertButton.titleLabel?.font =
            .preferredFont(forTextStyle: .title3)
        insertButton.addTarget(
            self, action: #selector(insertPendingText),
            for: .touchUpInside)
        stylePill(insertButton, filled: true)

        let openAppButton = UIButton(type: .system)
        openAppButton.setTitle(t("kb_record_in_app"), for: .normal)
        openAppButton.addTarget(
            self, action: #selector(openContainingApp),
            for: .touchUpInside)
        stylePill(openAppButton, filled: false)

        let row = UIStackView()
        row.axis = .horizontal
        row.distribution = .fillEqually
        row.spacing = 8
        for (title, label, action) in [
            ("⌫", t("ime_backspace"), #selector(deleteBackward)),
            (t("ime_space"), t("ime_space"), #selector(insertSpace)),
            ("⏎", t("kb_newline"), #selector(insertNewline)),
            ("🌐", t("kb_next_keyboard"), #selector(nextKeyboard)),
        ] {
            let button = UIButton(type: .system)
            button.setTitle(title, for: .normal)
            button.accessibilityLabel = label
            button.addTarget(self, action: action, for: .touchUpInside)
            stylePill(button, filled: false)
            row.addArrangedSubview(button)
        }

        let stack = UIStackView(arrangedSubviews: [
            statusLabel, insertButton, openAppButton, row,
        ])
        stack.axis = .vertical
        stack.spacing = 10
        stack.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(
                equalTo: view.leadingAnchor, constant: 16),
            stack.trailingAnchor.constraint(
                equalTo: view.trailingAnchor, constant: -16),
            stack.topAnchor.constraint(
                equalTo: view.topAnchor, constant: 12),
            stack.bottomAnchor.constraint(
                equalTo: view.bottomAnchor, constant: -12),
            insertButton.heightAnchor.constraint(
                greaterThanOrEqualToConstant: 52),
            openAppButton.heightAnchor.constraint(
                greaterThanOrEqualToConstant: 48),
            row.heightAnchor.constraint(greaterThanOrEqualToConstant: 48),
        ])
        refreshStatus()
    }

    private func stylePill(_ button: UIButton, filled: Bool) {
        button.layer.cornerRadius = 24
        button.layer.borderWidth = 1
        if filled {
            button.backgroundColor = color(isDark ? 0xa78bfa : 0x7657c8)
            button.layer.borderColor =
                color(isDark ? 0xa78bfa : 0x7657c8).cgColor
            button.setTitleColor(
                color(isDark ? 0x1b1430 : 0xffffff), for: .normal)
            button.setTitleColor(
                color(isDark ? 0xa7a3bc : 0x5c5a6e), for: .disabled)
        } else {
            button.backgroundColor = color(isDark ? 0x191a24 : 0xffffff)
            button.layer.borderColor =
                color(isDark ? 0x2a2b3a : 0xe2def0).cgColor
            button.setTitleColor(
                color(isDark ? 0xf2f0fa : 0x1b1a24), for: .normal)
        }
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        refreshStatus()
    }

    private func refreshStatus() {
        // Peek without consuming: the insert button consumes.
        // An unavailable App Group (provisioning / Full Access)
        // is shown explicitly instead of looking like "no text".
        do {
            if let pending = try AvaTypeBridge.peekPendingText() {
                statusLabel.text = pending
                insertButton.isEnabled = true
                // Mint only for the ready-to-insert state.
                insertButton.backgroundColor = color(
                    isDark ? 0x5eead4 : 0x0d9488)
                insertButton.layer.borderColor = color(
                    isDark ? 0x5eead4 : 0x0d9488).cgColor
            } else {
                statusLabel.text = t("kb_no_text")
                insertButton.isEnabled = false
                stylePill(insertButton, filled: true)
            }
        } catch {
            statusLabel.text = Strings.format(
                "kb_app_group_error", uiLanguage,
                [error.localizedDescription])
            insertButton.isEnabled = false
        }
    }

    @objc private func insertPendingText() {
        do {
            guard let text = try AvaTypeBridge.takePendingText() else {
                refreshStatus()
                return
            }
            textDocumentProxy.insertText(text)
            refreshStatus()
        } catch {
            statusLabel.text = Strings.format(
                "kb_app_group_error", uiLanguage,
                [error.localizedDescription])
            insertButton.isEnabled = false
        }
    }

    @objc private func openContainingApp() {
        guard let url = URL(string: "avatype://dictate") else { return }
        extensionContext?.open(url) { [weak self] success in
            guard !success else { return }
            DispatchQueue.main.async {
                self?.statusLabel.text = self?.t("kb_open_failed")
            }
        }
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
