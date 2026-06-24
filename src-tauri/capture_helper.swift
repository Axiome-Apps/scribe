/// capture_helper — Capture son système (ScreenCaptureKit) + micro (AVAudioEngine).
/// Les deux flux sont mixés et écrits dans un WAV 16kHz mono.
/// Usage : capture_helper <output.wav>
/// Envoyer "stop\n" sur stdin pour arrêter l'enregistrement.
import AVFoundation
import CoreMedia
import Foundation
import ScreenCaptureKit

// ─── WAV writer ───────────────────────────────────────────────────────────────

func writeWav(path: String, samples: [Float], sampleRate: UInt32) throws {
    guard path != "/dev/null" else { return }
    var data = Data()
    let dataSize = UInt32(samples.count * 4)

    func le<T: FixedWidthInteger>(_ v: T) -> Data {
        var x = v.littleEndian
        return Data(bytes: &x, count: MemoryLayout<T>.size)
    }
    func leFloat(_ v: Float) -> Data {
        var x = v
        return Data(bytes: &x, count: 4)
    }

    data += "RIFF".data(using: .ascii)!
    data += le(UInt32(36 + dataSize))
    data += "WAVE".data(using: .ascii)!
    data += "fmt ".data(using: .ascii)!
    data += le(UInt32(16))
    data += le(UInt16(3))  // IEEE float PCM
    data += le(UInt16(1))  // mono
    data += le(UInt32(sampleRate))
    data += le(UInt32(sampleRate * 4))
    data += le(UInt16(4))
    data += le(UInt16(32))
    data += "data".data(using: .ascii)!
    data += le(UInt32(dataSize))
    for s in samples { data += leFloat(s) }

    try data.write(to: URL(fileURLWithPath: path))
}

// ─── Rééchantillonnage linéaire ───────────────────────────────────────────────

func resampleLinear(_ input: [Float], from: Double, to: Double) -> [Float] {
    guard from != to, !input.isEmpty else { return input }
    let ratio = from / to
    let outLen = Int(Double(input.count) / ratio)
    return (0..<outLen).map { i in
        let pos = Double(i) * ratio
        let idx = Int(pos)
        let frac = Float(pos - Double(idx))
        guard idx + 1 < input.count else { return input.last ?? 0 }
        return input[idx] * (1 - frac) + input[idx + 1] * frac
    }
}

// ─── Capture son système (ScreenCaptureKit) ───────────────────────────────────

final class SystemAudioHandler: NSObject, SCStreamOutput, SCStreamDelegate {
    private var buffer: [Float] = []
    private let lock = NSLock()
    private(set) var sampleRate: Double = 48_000

    func stream(
        _ stream: SCStream,
        didOutputSampleBuffer sampleBuffer: CMSampleBuffer,
        of type: SCStreamOutputType
    ) {
        guard type == .audio else { return }
        guard
            let fmt = CMSampleBufferGetFormatDescription(sampleBuffer),
            let asbd = CMAudioFormatDescriptionGetStreamBasicDescription(fmt)
        else { return }

        let actualRate = asbd.pointee.mSampleRate
        if actualRate > 0 { sampleRate = actualRate }

        let numFrames = CMSampleBufferGetNumSamples(sampleBuffer)
        guard numFrames > 0 else { return }
        let numChannels = max(1, Int(asbd.pointee.mChannelsPerFrame))

        // AudioBufferList gère correctement les formats interleaved ET non-interleaved
        let abl = AudioBufferList.allocate(maximumBuffers: numChannels)
        var blockBuf: CMBlockBuffer?
        let status = CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(
            sampleBuffer, bufferListSizeNeededOut: nil,
            bufferListOut: abl.unsafeMutablePointer,
            bufferListSize: AudioBufferList.sizeInBytes(maximumBuffers: numChannels),
            blockBufferAllocator: nil, blockBufferMemoryAllocator: nil,
            flags: 0, blockBufferOut: &blockBuf)

        defer { abl.unsafeMutablePointer.deallocate() }
        guard status == noErr else { return }

        var mono = [Float](repeating: 0, count: numFrames)
        var totalChannels = 0

        for i in 0..<Int(abl.count) {
            let ab = abl[i]
            guard let data = ab.mData else { continue }
            let chInBuffer = Int(ab.mNumberChannels)
            let floats = UnsafeBufferPointer(
                start: data.bindMemory(to: Float.self, capacity: numFrames * chInBuffer),
                count: numFrames * chInBuffer)
            for frame in 0..<numFrames {
                for ch in 0..<chInBuffer {
                    mono[frame] += floats[frame * chInBuffer + ch]
                }
            }
            totalChannels += chInBuffer
        }

        if totalChannels > 1 {
            let div = Float(totalChannels)
            mono = mono.map { $0 / div }
        }

        lock.lock()
        buffer.append(contentsOf: mono)
        lock.unlock()
    }

    func stream(_ stream: SCStream, didStopWithError error: Error) {
        fputs("Stream système stoppé: \(error)\n", stderr)
    }

    func drain() -> [Float] {
        lock.lock()
        defer { lock.unlock() }
        return buffer
    }

    func recentRMS(window: Int = 2400) -> Float {
        lock.lock()
        let samples = Array(buffer.suffix(window))
        lock.unlock()
        guard !samples.isEmpty else { return 0 }
        return sqrt(samples.reduce(0) { $0 + $1 * $1 } / Float(samples.count))
    }
}

// ─── Capture micro (AVAudioEngine) ───────────────────────────────────────────

final class MicCapture {
    private var buffer: [Float] = []
    private let lock = NSLock()
    private let engine = AVAudioEngine()
    private(set) var sampleRate: Double = 44100
    private(set) var started = false

    func start() {
        let inputNode = engine.inputNode
        let format = inputNode.outputFormat(forBus: 0)
        sampleRate = format.sampleRate

        inputNode.installTap(onBus: 0, bufferSize: 1024, format: format) { [weak self] buf, _ in
            guard let self, let channelData = buf.floatChannelData else { return }
            let count = Int(buf.frameLength)
            let channels = Int(buf.format.channelCount)
            var mono = [Float](repeating: 0, count: count)
            for ch in 0..<channels {
                let data = UnsafeBufferPointer(start: channelData[ch], count: count)
                for i in 0..<count { mono[i] += data[i] }
            }
            if channels > 1 { mono = mono.map { $0 / Float(channels) } }
            self.lock.lock()
            self.buffer.append(contentsOf: mono)
            self.lock.unlock()
        }

        do {
            try engine.start()
            started = true
        } catch {
            fputs("Micro indisponible (permission refusée ?): \(error)\n", stderr)
            inputNode.removeTap(onBus: 0)
        }
    }

    func stop() {
        guard started else { return }
        engine.inputNode.removeTap(onBus: 0)
        engine.stop()
    }

    func drain() -> [Float] {
        lock.lock()
        defer { lock.unlock() }
        return buffer
    }

    func recentRMS(window: Int = 800) -> Float {
        lock.lock()
        let samples = Array(buffer.suffix(window))
        lock.unlock()
        guard !samples.isEmpty else { return 0 }
        return sqrt(samples.reduce(0) { $0 + $1 * $1 } / Float(samples.count))
    }
}

// ─── Niveau combiné + timer ───────────────────────────────────────────────────

func startLevelTimer(sys: SystemAudioHandler, mic: MicCapture) -> DispatchSourceTimer {
    let timer = DispatchSource.makeTimerSource(queue: .global())
    timer.schedule(deadline: .now(), repeating: .milliseconds(50))
    timer.setEventHandler {
        let level = max(sys.recentRMS(), mic.recentRMS())
        fputs("level:\(level)\n", stderr)
    }
    timer.resume()
    return timer
}

// ─── Mixage final ─────────────────────────────────────────────────────────────

func mix(_ a: [Float], _ b: [Float]) -> [Float] {
    let len = max(a.count, b.count)
    return (0..<len).map { i in
        let sa = i < a.count ? a[i] : 0
        let sb = i < b.count ? b[i] : 0
        return max(-1, min(1, sa + sb))
    }
}

// ─── Main ─────────────────────────────────────────────────────────────────────

guard CommandLine.arguments.count > 1 else {
    fputs("Usage: capture_helper <output.wav> [--no-system] [--no-mic]\n", stderr)
    exit(1)
}
let outputPath = CommandLine.arguments[1]
let enableSystem = !CommandLine.arguments.contains("--no-system")
let enableMic    = !CommandLine.arguments.contains("--no-mic")
let TARGET_RATE: Double = 16_000
let sema = DispatchSemaphore(value: 0)

fputs("Sources: système=\(enableSystem) micro=\(enableMic)\n", stderr)

Task {
    do {
        // --- Son système via ScreenCaptureKit ---
        let sysHandler = SystemAudioHandler()
        var stream: SCStream? = nil

        if enableSystem {
            let content = try await SCShareableContent.excludingDesktopWindows(
                false, onScreenWindowsOnly: false)
            guard let display = content.displays.first else {
                fputs("Aucun écran trouvé\n", stderr)
                exit(1)
            }
            let filter = SCContentFilter(
                display: display, excludingApplications: [], exceptingWindows: [])
            let config = SCStreamConfiguration()
            config.capturesAudio = true
            config.excludesCurrentProcessAudio = true
            config.width = 2
            config.height = 2
            config.minimumFrameInterval = CMTime(value: 1, timescale: 1)

            let s = SCStream(filter: filter, configuration: config, delegate: sysHandler)
            try s.addStreamOutput(sysHandler, type: .audio, sampleHandlerQueue: .global())
            try await s.startCapture()
            stream = s
        }

        // --- Micro via AVAudioEngine ---
        let mic = MicCapture()
        if enableMic {
            mic.start()
            if mic.started {
                fputs("Micro actif (\(Int(mic.sampleRate))Hz)\n", stderr)
            }
        }

        // --- Démarrage du timer de niveau ---
        let levelTimer = startLevelTimer(sys: sysHandler, mic: mic)

        fputs("ready\n", stderr)

        // Bloque jusqu'à "stop" sur stdin
        while let line = readLine() {
            if line.trimmingCharacters(in: .whitespacesAndNewlines) == "stop" { break }
        }

        levelTimer.cancel()
        mic.stop()
        if let s = stream { try await s.stopCapture() }

        // --- Mixage et export WAV ---
        let sysResampled = enableSystem
            ? resampleLinear(sysHandler.drain(), from: sysHandler.sampleRate, to: TARGET_RATE)
            : []
        let micResampled = (enableMic && mic.started)
            ? resampleLinear(mic.drain(), from: mic.sampleRate, to: TARGET_RATE)
            : []

        let finalSamples: [Float]
        switch (sysResampled.isEmpty, micResampled.isEmpty) {
        case (false, false): finalSamples = mix(sysResampled, micResampled)
        case (false, true):  finalSamples = sysResampled
        case (true, false):  finalSamples = micResampled
        default:
            fputs("Aucune source active\n", stderr)
            exit(1)
        }

        try writeWav(path: outputPath, samples: finalSamples, sampleRate: UInt32(TARGET_RATE))
        if enableSystem { fputs("Système: \(Int(sysHandler.sampleRate))Hz détecté\n", stderr) }
        fputs("done\n", stderr)
    } catch {
        fputs("Erreur capture: \(error)\n", stderr)
        exit(1)
    }
    sema.signal()
}

sema.wait()
