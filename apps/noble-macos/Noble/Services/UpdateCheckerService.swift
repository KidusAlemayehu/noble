import Foundation

public struct UpdateInfo: Equatable, Sendable {
    public let currentVersion: String
    public let latestVersion: String
    public let releaseURL: URL

    public init(currentVersion: String, latestVersion: String, releaseURL: URL) {
        self.currentVersion = currentVersion
        self.latestVersion = latestVersion
        self.releaseURL = releaseURL
    }
}

public enum UpdateCheckerService {
    public static let checkIntervalSeconds: TimeInterval = 86_400
    public static let installCommand =
        "curl -fsSL https://raw.githubusercontent.com/KidusAlemayehu/noble/main/packaging/install.sh | bash"
    public static let defaultReleasesURL =
        URL(string: "https://github.com/KidusAlemayehu/noble/releases/latest")!
    private static let latestAPIURL =
        URL(string: "https://api.github.com/repos/KidusAlemayehu/noble/releases/latest")!

    private struct GitHubReleaseResponse: Decodable {
        let tagName: String
        let htmlUrl: String?

        enum CodingKeys: String, CodingKey {
            case tagName = "tag_name"
            case htmlUrl = "html_url"
        }
    }

    public static func installedAppVersion() -> String {
        let raw = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "0.2.0"
        let normalized = normalizeVersion(raw)
        return normalized.isEmpty ? "0.2.0" : normalized
    }

    public static func normalizeVersion(_ raw: String) -> String {
        var trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmed.lowercased().hasPrefix("v") {
            trimmed.removeFirst()
        }
        let core = trimmed.split(separator: "-", maxSplits: 1).first.map(String.init) ?? trimmed
        let parts = core.split(separator: ".").compactMap { Int($0) }
        guard parts.count >= 3 else {
            return ""
        }
        return "\(parts[0]).\(parts[1]).\(parts[2])"
    }

    public static func compareSemver(_ lhs: String, _ rhs: String) -> Int {
        let nl = normalizeVersion(lhs)
        let nr = normalizeVersion(rhs)
        guard !nl.isEmpty, !nr.isEmpty else {
            return 0
        }
        let pl = nl.split(separator: ".").compactMap { Int($0) }
        let pr = nr.split(separator: ".").compactMap { Int($0) }
        for i in 0..<3 {
            if pl[i] > pr[i] { return 1 }
            if pl[i] < pr[i] { return -1 }
        }
        return 0
    }

    public static func isUpdateAvailable(current: String, latest: String, dismissed: String = "") -> Bool {
        let cur = normalizeVersion(current)
        let lat = normalizeVersion(latest)
        guard !cur.isEmpty, !lat.isEmpty, compareSemver(lat, cur) > 0 else {
            return false
        }
        let dis = normalizeVersion(dismissed)
        return dis.isEmpty || dis != lat
    }

    public static func fetchLatestRelease() async -> (version: String, url: URL)? {
        var request = URLRequest(url: latestAPIURL, timeoutInterval: 5)
        request.setValue("application/vnd.github+json", forHTTPHeaderField: "Accept")
        request.setValue("noble-macos", forHTTPHeaderField: "User-Agent")

        do {
            let (data, response) = try await URLSession.shared.data(for: request)
            guard let http = response as? HTTPURLResponse, (200...299).contains(http.statusCode) else {
                return nil
            }
            let decoded = try JSONDecoder().decode(GitHubReleaseResponse.self, from: data)
            let version = normalizeVersion(decoded.tagName)
            guard !version.isEmpty else {
                return nil
            }
            let url = decoded.htmlUrl.flatMap(URL.init(string:)) ?? defaultReleasesURL
            return (version, url)
        } catch {
            return nil
        }
    }
}
