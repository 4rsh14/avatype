import AVFoundation
import SwiftUI

/// Containing app: downloads the model, records (keyboard extensions
/// cannot access the microphone on iOS), transcribes on-device and
/// hands the text to the keyboard extension through the App Group,
/// with copy/share as a fallback.
struct ContentView: View {
    @State private var status = "در حال بررسی مدل…"
    @State private var text = ""
    @State private var recording = false
    @State private var lang = AvaTypeBridge.language

    private let recorder = AudioRecorder()

    var body: some View {
        VStack(spacing: 20) {
            Text("آواتایپ — AvaType")
                .font(.title.bold())
            Text("تایپ صوتی آفلاین — ۷۳ زبان")
                .foregroundStyle(.secondary)
            Text(status)
                .font(.footnote)
                .foregroundStyle(.secondary)

            Picker("زبان", selection: $lang) {
                ForEach(allLanguages) { language in
                    Text("\(language.native) (\(language.english))").tag(language.code)
                }
            }
            .onChange(of: lang) { _, newLang in
                AvaTypeBridge.language = newLang
                Task { await ensureModel() }
            }

            Button(recording ? "⏹ توقف" : "🎙 شروع گفتن") {
                toggleRecording()
            }
            .font(.title2)
            .buttonStyle(.borderedProminent)

            Text(text.isEmpty ? "…" : text)
                .frame(maxWidth: .infinity, minHeight: 90, alignment: .topLeading)
                .padding()
                .background(.quaternary, in: RoundedRectangle(cornerRadius: 12))

            if !text.isEmpty {
                HStack {
                    Button("کپی") {
                        UIPasteboard.general.string = text
                    }
                    ShareLink(item: text) {
                        Text("اشتراک‌گذاری")
                    }
                }
                Text("متن آمادهٔ درج با کیبورد آواتایپ است؛ به برنامهٔ مقصد بروید و روی «درج متن» بزنید.")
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
        .environment(\.layoutDirection, .rightToLeft)
        .task { await ensureModel() }
    }

    private func ensureModel() async {
        if AvaTypeBridge.isModelInstalled {
            status = "مدل آماده است — آفلاین کار می‌کند"
            return
        }
        status = "در حال دانلود مدل زبان انتخاب‌شده…"
        let ok = await Task.detached { AvaTypeBridge.ensureModel() }.value
        status = ok ? "مدل آماده است" : "دانلود مدل ناموفق بود؛ اینترنت را بررسی کنید"
    }

    private func toggleRecording() {
        if recording {
            recording = false
            status = "در حال رونویسی…"
            let samples = recorder.stop()
            let chosenLang = lang
            Task.detached {
                let result = AvaTypeBridge.transcribe(samples: samples, lang: chosenLang)
                await MainActor.run {
                    text = result
                    if !result.isEmpty {
                        AvaTypeBridge.storePendingText(result)
                    }
                    status = result.isEmpty ? "چیزی شنیده نشد" : "آماده"
                }
            }
        } else {
            AVAudioApplication.requestRecordPermission { granted in
                DispatchQueue.main.async {
                    guard granted else {
                        status = "دسترسی میکروفون داده نشد"
                        return
                    }
                    do {
                        try recorder.start()
                        recording = true
                        status = "در حال شنیدن…"
                    } catch {
                        status = "خطای میکروفون: \(error.localizedDescription)"
                    }
                }
            }
        }
    }
}

/// 16 kHz mono float capture via AVAudioEngine (in memory only).
final class AudioRecorder {
    private let engine = AVAudioEngine()
    private var samples: [Float] = []
    private let lock = NSLock()

    func start() throws {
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
            throw NSError(domain: "AvaType", code: 1)
        }

        lock.lock()
        samples = []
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
            guard error == nil, let channel = converted.floatChannelData?[0] else { return }
            let chunk = Array(UnsafeBufferPointer(start: channel, count: Int(converted.frameLength)))
            self.lock.lock()
            self.samples.append(contentsOf: chunk)
            self.lock.unlock()
        }
        engine.prepare()
        try engine.start()
    }

    func stop() -> [Float] {
        engine.inputNode.removeTap(onBus: 0)
        engine.stop()
        try? AVAudioSession.sharedInstance().setActive(false)
        lock.lock()
        defer { lock.unlock() }
        return samples
    }
}
