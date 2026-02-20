import AppKit
import Foundation

struct Args {
    let title: String
    let message: String
    let primary: String
    let secondary: String?
    let icon: String?
    let timeout: TimeInterval?
}

enum HelperError: Error {
    case message(String)
}

struct Response: Codable {
    let status: String
    let button: String?
    let reason: String?
}

func parseArgs() throws -> Args {
    var values: [String: String] = [:]
    let args = Array(CommandLine.arguments.dropFirst())

    var i = 0
    while i < args.count {
        let key = args[i]
        guard key.hasPrefix("--") else {
            throw HelperError.message("unexpected argument: \(key)")
        }
        let normalized = String(key.dropFirst(2))
        let valueIndex = i + 1
        guard valueIndex < args.count else {
            throw HelperError.message("missing value for --\(normalized)")
        }
        values[normalized] = args[valueIndex]
        i += 2
    }

    guard let title = values["title"], !title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
        throw HelperError.message("--title is required")
    }
    guard let message = values["message"], !message.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
        throw HelperError.message("--message is required")
    }
    guard let primary = values["primary"], !primary.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
        throw HelperError.message("--primary is required")
    }

    let timeout: TimeInterval?
    if let raw = values["timeout"] {
        guard let parsed = TimeInterval(raw), parsed > 0 else {
            throw HelperError.message("--timeout must be a positive number")
        }
        timeout = parsed
    } else {
        timeout = nil
    }

    return Args(
        title: title,
        message: message,
        primary: primary,
        secondary: values["secondary"],
        icon: values["icon"],
        timeout: timeout
    )
}

func writeJSON(_ response: Response) {
    let encoder = JSONEncoder()
    guard let data = try? encoder.encode(response), let text = String(data: data, encoding: .utf8) else {
        fputs("{\"status\":\"cancelled\",\"reason\":\"internal\"}\n", stdout)
        return
    }
    fputs(text + "\n", stdout)
}

func runDialog(args: Args) -> Response {
    let app = NSApplication.shared
    app.setActivationPolicy(.accessory)
    app.activate(ignoringOtherApps: true)

    let alert = NSAlert()
    alert.messageText = args.title
    alert.informativeText = args.message
    alert.alertStyle = .informational
    alert.addButton(withTitle: args.primary)

    if let secondary = args.secondary {
        alert.addButton(withTitle: secondary)
    }

    if let iconPath = args.icon,
       let image = NSImage(contentsOfFile: iconPath) {
        alert.icon = image
    }

    var timedOut = false
    if let timeout = args.timeout {
        DispatchQueue.main.asyncAfter(deadline: .now() + timeout) {
            timedOut = true
            NSApp.abortModal()
        }
    }

    let response = alert.runModal()

    if timedOut {
        return Response(status: "cancelled", button: nil, reason: "timeout")
    }

    if response == .alertFirstButtonReturn {
        return Response(status: "selected", button: args.primary, reason: nil)
    }

    if response == .alertSecondButtonReturn {
        if let secondary = args.secondary {
            return Response(status: "selected", button: secondary, reason: nil)
        }

        return Response(status: "cancelled", button: nil, reason: "escape")
    }

    return Response(status: "cancelled", button: nil, reason: "dismissed")
}

do {
    let parsed = try parseArgs()
    let result = runDialog(args: parsed)
    writeJSON(result)

    if result.status == "cancelled" {
        exit(4)
    }

    exit(0)
} catch {
    let message: String
    if let helperError = error as? HelperError {
        switch helperError {
        case .message(let value):
            message = value
        }
    } else {
        message = error.localizedDescription
    }

    fputs(message + "\n", stderr)
    exit(1)
}
