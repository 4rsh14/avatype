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
/// 0.5.2 tokens (pure-black default, soft-dark/light/system and
/// curated accent from the app's preference in the App Group;
/// see Shared/Theme.swift for the iOS limits) and fa/en/ar
/// interface strings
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

    /// Resolved theme colours; re-read on each appearance so a
    /// mode/accent change in the app applies next time the
    /// keyboard opens.
    private var theme: AvaThemeColors {
        AvaThemeResolver.resolve(
            mode: AppPrefs.themeMode, accentId: AppPrefs.accentId,
            systemDark: traitCollection.userInterfaceStyle == .dark
        ).colors
    }

    private func color(_ hex: Int) -> UIColor {
        UIColor(avaHex: hex)
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        uiLanguage = InterfaceLanguage.currentResolution().language
        let rtl = uiLanguage == "fa" || uiLanguage == "ar"
        view.semanticContentAttribute = rtl
            ? .forceRightToLeft : .forceLeftToRight
        view.backgroundColor = color(theme.bg)
        view.tintColor = color(theme.accent)

        statusLabel.textColor = color(theme.text)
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
            button.backgroundColor = color(theme.accent)
            button.layer.borderColor = color(theme.accent).cgColor
            button.setTitleColor(color(theme.onAccent), for: .normal)
            button.setTitleColor(color(theme.textFaint), for: .disabled)
        } else {
            button.backgroundColor = color(theme.surfaceRaised)
            button.layer.borderColor = color(theme.border).cgColor
            button.setTitleColor(color(theme.text), for: .normal)
        }
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        view.backgroundColor = color(theme.bg)
        view.tintColor = color(theme.accent)
        statusLabel.textColor = color(theme.text)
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
                insertButton.backgroundColor = color(theme.recording)
                insertButton.layer.borderColor =
                    color(theme.recording).cgColor
                insertButton.setTitleColor(
                    color(AvaThemeResolver.bestOnColor(theme.recording)),
                    for: .normal)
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
