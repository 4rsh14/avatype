import AVFoundation
import SwiftUI

/// Containing app: downloads the model, records (keyboard extensions
/// cannot access the microphone on iOS), batch-transcribes on-device
/// and hands the text to the keyboard extension through the App
/// Group, with copy/share as a fallback.
///
/// Batch dictation only: record, stop, then the complete recording
/// (at most `AudioRecorder.maxSeconds`) is transcribed. There is no
/// live/streaming transcription, and the AvaType keyboard is a
/// voice-dictation keyboard, not a full QWERTY keyboard. There is
/// no default language: the user must pick one first.
/// Project-site theme (4rsh14.github.io/avatype): dark background,
/// panel cards, turquoise accent — same tokens as desktop/Android.
enum AvaTheme {
    static let background = Color(red: 0x0e / 255, green: 0x12 / 255, blue: 0x17 / 255)
    static let panel = Color(red: 0x15 / 255, green: 0x1a / 255, blue: 0x21 / 255)
    static let border = Color(red: 0x30 / 255, green: 0x39 / 255, blue: 0x47 / 255)
    static let text = Color(red: 0xec / 255, green: 0xf1 / 255, blue: 0xf7 / 255)
    static let accent = Color(red: 0x42 / 255, green: 0xdd / 255, blue: 0xf4 / 255)
}

struct ContentView: View {
    @State private var status = "در حال بررسی مدل…"
    @State private var text = ""
    @State private var recording = false
    /// "" means "not chosen yet"; never silently defaulted.
    @State private var lang = AvaTypeBridge.selectionOrNil()?.language ?? ""
    @State private var ensuringModel = false
    @State private var ensureGeneration = 0
    @State private var finishingRecording = false

    private let recorder = AudioRecorder()

    var body: some View {
        VStack(spacing: 20) {
            Text("آواتایپ — AvaType")
                .font(.title.bold())
            Text("تایپ صوتی آفلاین — ۷۳ زبان")
                .foregroundStyle(.secondary)
            Text("Batch dictation: record, stop, then transcribe on-device "
                 + "(no live transcription). The AvaType keyboard is a "
                 + "voice-dictation keyboard, not a full QWERTY keyboard.")
                .font(.footnote)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
            Text(status)
                .font(.footnote)
                .foregroundStyle(.secondary)

            Picker("زبان", selection: $lang) {
                Text("انتخاب زبان — Choose language").tag("")
                ForEach(allLanguages) { language in
                    Text("\(language.native) (\(language.english))").tag(language.code)
                }
            }
            .onChange(of: lang) { _, newLang in
                guard !newLang.isEmpty else { return }
                do {
                    try AvaTypeBridge.setLanguage(newLang)
                    ensureGeneration += 1
                    Task { await ensureModel() }
                } catch {
                    status = "خطا: \(error.localizedDescription)"
                }
            }

            Button(recording ? "⏹ توقف" : "🎙 شروع گفتن") {
                toggleRecording()
            }
            .font(.title2)
            .buttonStyle(.borderedProminent)
            .disabled(lang.isEmpty && !recording)

            Text(text.isEmpty ? "…" : text)
                .frame(maxWidth: .infinity, minHeight: 90, alignment: .topLeading)
                .padding()
                .background(AvaTheme.panel, in: RoundedRectangle(cornerRadius: 12))
                .overlay(RoundedRectangle(cornerRadius: 12).stroke(AvaTheme.border))

            if !text.isEmpty {
                HStack {
                    Button("کپی") {
                        UIPasteboard.general.string = text
                    }
                    ShareLink(item: text) {
                        Text("اشتراک‌گذاری")
                    }
                }
                Text("اگر تحویل به کیبورد موفق بود، در برنامهٔ مقصد روی «درج متن» بزنید؛ وگرنه متن را کپی کنید.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)
            }

            Spacer()
            Text("صدا هرگز از گوشی خارج نمی‌شود. محدودیت iOS: کیبوردها به میکروفون دسترسی ندارند، برای همین ضبط در همین برنامه انجام می‌شود.")
                .font(.footnote)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
        }
        .padding()
        .foregroundStyle(AvaTheme.text)
        .tint(AvaTheme.accent)
        .background(AvaTheme.background.ignoresSafeArea())
        .environment(\.layoutDirection, .rightToLeft)
        .task {
            if lang.isEmpty {
                status = "اول زبان دیکته را انتخاب کنید — Choose a dictation language first"
            } else {
                await ensureModel()
            }
        }
        .onDisappear {
            if recording {
                recorder.cancel()
                recording = false
            }
        }
    }

    private func ensureModel() async {
        guard !lang.isEmpty, !ensuringModel else { return }
        do {
            if try AvaTypeBridge.isModelInstalled() {
                status = "مدل آماده است — آفلاین کار می‌کند"
                return
            }
        } catch {
            status = "خطا: \(error.localizedDescription)"
            return
        }
        ensuringModel = true
        let generation = ensureGeneration
        let chosen = lang
        status = "در حال دانلود مدل زبان انتخاب‌شده…"
        let result: Result<Void, Error> = await Task.detached {
            do {
                try AvaTypeBridge.ensureModel { downloaded, total in
                    guard total > 0 else { return }
                    let percent = Int(downloaded * 100 / total)
                    Task { @MainActor in
                        if generation == ensureGeneration {
                            status = "در حال دانلود مدل… \(percent)٪"
                        }
                    }
                }
                return .success(())
            } catch {
                return .failure(error)
            }
        }.value
        ensuringModel = false
        if generation != ensureGeneration || chosen != lang {
            // Selection changed mid-download; the native call cannot
            // be cancelled, but its result is stale — re-check for
            // the now-selected pack.
            await ensureModel()
            return
        }
        switch result {
        case .success:
            status = "مدل آماده است"
        case .failure(let error):
            status = "دانلود مدل ناموفق بود: \(error.localizedDescription)"
        }
    }

    private func toggleRecording() {
        if recording {
            finishRecording()
            return
        }
        guard !lang.isEmpty else {
            status = "اول زبان دیکته را انتخاب کنید — Choose a dictation language first"
            return
        }
        AVAudioApplication.requestRecordPermission { granted in
            DispatchQueue.main.async {
                guard granted else {
                    status = "دسترسی میکروفون داده نشد"
                    return
                }
                do {
                    try recorder.start(
                        onTimeout: {
                            DispatchQueue.main.async {
                                status = "حداکثر \(AudioRecorder.maxSeconds) ثانیه رسید؛ در حال رونویسی…"
                                finishRecording()
                            }
                        },
                        onError: { message in
                            DispatchQueue.main.async {
                                status = "خطای میکروفون: \(message)"
                                recording = false
                            }
                        })
                    recording = true
                    status = "در حال شنیدن… (حداکثر \(AudioRecorder.maxSeconds) ثانیه)"
                } catch {
                    status = "خطای میکروفون: \(error.localizedDescription)"
                }
            }
        }
    }

    private func finishRecording() {
        guard recording, !finishingRecording else { return }
        finishingRecording = true
        recording = false
        status = "در حال رونویسی…"
        let samples = recorder.stop()
        let chosenLang = lang
        Task.detached {
            do {
                let result = try AvaTypeBridge.transcribe(
                    samples: samples, lang: chosenLang)
                await MainActor.run {
                    text = result
                    if result.isEmpty {
                        status = "چیزی شنیده نشد"
                    } else {
                        do {
                            try AvaTypeBridge.storePendingText(result)
                            status = "آماده"
                        } catch {
                            // App Group handoff failed: the text is
                            // still on screen for copy/share, but do
                            // not claim the keyboard can insert it.
                            status = "متن آماده است اما تحویل به کیبورد "
                                + "ناموفق بود؛ کپی کنید. "
                                + "(\(error.localizedDescription))"
                        }
                    }
                    finishingRecording = false
                }
            } catch {
                await MainActor.run {
                    status = "خطا: \(error.localizedDescription)"
                    finishingRecording = false
                }
            }
        }
    }
}

/// Bounded 16 kHz mono float capture via AVAudioEngine (memory only).
///
/// At most `maxSeconds` are kept; at the cap, capture stops accepting
/// audio and `onTimeout` fires once. At most one recorder in the
/// process may capture at a time, repeated `start()` never installs
/// a second tap, and `stop()` is idempotent and clears the samples.
/// Callbacks run on an audio thread; dispatch to the main queue
/// before touching UI and do not call `stop()` synchronously from
/// a callback.
final class AudioRecorder {
    static let maxSeconds = 120
    static let maxSamples = 16000 * maxSeconds

    private let engine = AVAudioEngine()
    private let lock = NSLock()
    private var samples: [Float] = []
    private var tapInstalled = false
    private var accepting = false
    private var timeoutFired = false
    private var ownsActiveSlot = false

    // Process-wide single-recorder guard.
    private static let activeLock = NSLock()
    private static var active = false

    private(set) var isRecording = false

    enum RecorderError: Error, LocalizedError {
        case alreadyRecording
        case microphoneBusy
        case converterUnavailable

        var errorDescription: String? {
            switch self {
            case .alreadyRecording: return "already recording"
            case .microphoneBusy: return "microphone already in use by AvaType"
            case .converterUnavailable: return "audio converter unavailable"
            }
        }
    }

    func start(
        onTimeout: @escaping () -> Void = {},
        onError: @escaping (String) -> Void = { _ in }
    ) throws {
        lock.lock()
        if isRecording {
            lock.unlock()
            throw RecorderError.alreadyRecording
        }
        lock.unlock()

        AudioRecorder.activeLock.lock()
        if AudioRecorder.active {
            AudioRecorder.activeLock.unlock()
            throw RecorderError.microphoneBusy
        }
        AudioRecorder.active = true
        AudioRecorder.activeLock.unlock()
        lock.lock()
        ownsActiveSlot = true
        lock.unlock()

        do {
            let session = AVAudioSession.sharedInstance()
            try session.setCategory(.record, mode: .measurement)
            try session.setActive(true)

            let input = engine.inputNode
            let inputFormat = input.outputFormat(forBus: 0)
            guard let targetFormat = AVAudioFormat(
                commonFormat: .pcmFormatFloat32,
                sampleRate: 16000,
                channels: 1,
                interleaved: false
            ), let converter = AVAudioConverter(from: inputFormat, to: targetFormat) else {
                throw RecorderError.converterUnavailable
            }

            lock.lock()
            samples = []
            samples.reserveCapacity(AudioRecorder.maxSamples)
            accepting = true
            timeoutFired = false
            lock.unlock()

            input.installTap(onBus: 0, bufferSize: 4096, format: inputFormat) { [weak self] buffer, _ in
                guard let self else { return }
                let capacity = AVAudioFrameCount(
                    Double(buffer.frameLength) * 16000 / inputFormat.sampleRate + 1
                )
                guard let converted = AVAudioPCMBuffer(
                    pcmFormat: targetFormat, frameCapacity: capacity
                ) else { return }
                var error: NSError?
                converter.convert(to: converted, error: &error) { _, outStatus in
                    outStatus.pointee = .haveData
                    return buffer
                }
                if let error {
                    self.fail(message: error.localizedDescription, onError: onError)
                    return
                }
                guard let channel = converted.floatChannelData?[0] else { return }
                let chunk = Array(
                    UnsafeBufferPointer(start: channel, count: Int(converted.frameLength)))
                var fireTimeout = false
                self.lock.lock()
                if self.accepting {
                    let room = AudioRecorder.maxSamples - self.samples.count
                    if room > 0 {
                        self.samples.append(contentsOf: chunk.prefix(room))
                    }
                    if self.samples.count >= AudioRecorder.maxSamples {
                        self.accepting = false
                        if !self.timeoutFired {
                            self.timeoutFired = true
                            fireTimeout = true
                        }
                    }
                }
                self.lock.unlock()
                if fireTimeout { onTimeout() }
            }
            lock.lock()
            tapInstalled = true
            lock.unlock()

            engine.prepare()
            try engine.start()
            lock.lock()
            isRecording = true
            lock.unlock()
        } catch {
            teardown()
            throw error
        }
    }

    private func fail(message: String, onError: (String) -> Void) {
        lock.lock()
        let wasAccepting = accepting
        accepting = false
        lock.unlock()
        if wasAccepting { onError(message) }
    }

    /// Stop capture and return the samples. Idempotent: a second
    /// call returns an empty array. Samples are cleared either way.
    func stop() -> [Float] {
        teardown()
        lock.lock()
        defer { lock.unlock() }
        let captured = samples
        samples = []
        return captured
    }

    /// Stop capture and discard the samples.
    func cancel() {
        _ = stop()
    }

    private func teardown() {
        lock.lock()
        let hadTap = tapInstalled
        tapInstalled = false
        accepting = false
        let wasRecording = isRecording
        isRecording = false
        lock.unlock()

        if hadTap {
            engine.inputNode.removeTap(onBus: 0)
        }
        if engine.isRunning {
            engine.stop()
        }
        if hadTap || wasRecording {
            try? AVAudioSession.sharedInstance().setActive(false)
        }
        lock.lock()
        let owned = ownsActiveSlot
        ownsActiveSlot = false
        lock.unlock()
        if owned {
            AudioRecorder.activeLock.lock()
            AudioRecorder.active = false
            AudioRecorder.activeLock.unlock()
        }
    }
}
