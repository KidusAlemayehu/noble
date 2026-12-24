import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

export const UPDATE_CHECK_INTERVAL_SEC = 86400;
export const INSTALL_UPDATE_COMMAND =
    'curl -fsSL https://raw.githubusercontent.com/KidusAlemayehu/noble/main/packaging/install.sh | bash';
export const RELEASES_LATEST_URL = 'https://github.com/KidusAlemayehu/noble/releases/latest';
const GITHUB_LATEST_API_URL = 'https://api.github.com/repos/KidusAlemayehu/noble/releases/latest';

export function normalizeVersion(raw) {
    if (typeof raw !== 'string') {
        return '';
    }
    const cleaned = raw.trim().replace(/^noble\s+/i, '').replace(/^v/i, '');
    const match = cleaned.match(/^(\d+)\.(\d+)\.(\d+)/);
    return match ? `${Number(match[1])}.${Number(match[2])}.${Number(match[3])}` : '';
}

export function compareSemver(a, b) {
    const na = normalizeVersion(a);
    const nb = normalizeVersion(b);
    if (!na || !nb) {
        return 0;
    }
    const pa = na.split('.').map(Number);
    const pb = nb.split('.').map(Number);
    for (let i = 0; i < 3; i++) {
        if (pa[i] > pb[i]) {
            return 1;
        }
        if (pa[i] < pb[i]) {
            return -1;
        }
    }
    return 0;
}

export function isUpdateAvailable(currentVersion, latestVersion, dismissedVersion = '') {
    const cur = normalizeVersion(currentVersion);
    const lat = normalizeVersion(latestVersion);
    if (!cur || !lat) {
        return false;
    }
    if (compareSemver(lat, cur) <= 0) {
        return false;
    }
    const dis = normalizeVersion(dismissedVersion);
    return !dis || dis !== lat;
}

export function fetchInstalledCliVersion(binPath, cancellable = null) {
    return new Promise((resolve, reject) => {
        if (!GLib.file_test(binPath, GLib.FileTest.IS_EXECUTABLE)) {
            resolve('');
            return;
        }
        const proc = Gio.Subprocess.new([binPath, '--version'], Gio.SubprocessFlags.STDOUT_PIPE);
        proc.communicate_utf8_async(null, cancellable, (source, res) => {
            try {
                const [, stdout] = source.communicate_utf8_finish(res);
                if (!source.get_successful()) {
                    resolve('');
                    return;
                }
                resolve(normalizeVersion(stdout));
            } catch (e) {
                reject(e);
            }
        });
    });
}

export async function fetchLatestReleaseVersion(cancellable = null) {
    const {default: Soup} = await import('gi://Soup?version=3.0');
    const session = new Soup.Session({timeout: 5});
    session.user_agent = 'noble-gnome-extension';
    const message = Soup.Message.new('GET', GITHUB_LATEST_API_URL);
    message.request_headers.append('Accept', 'application/vnd.github+json');

    const bytes = await new Promise((resolve, reject) => {
        session.send_and_read_async(message, GLib.PRIORITY_DEFAULT, cancellable, (src, res) => {
            try {
                resolve(src.send_and_read_finish(res));
            } catch (e) {
                reject(e);
            }
        });
    });

    if (message.status_code < 200 || message.status_code >= 300) {
        return null;
    }
    const text = new TextDecoder('utf-8').decode(bytes.get_data());
    const payload = JSON.parse(text);
    const version = normalizeVersion(payload?.tag_name ?? '');
    if (!version) {
        return null;
    }
    return {
        version,
        url: typeof payload?.html_url === 'string' ? payload.html_url : RELEASES_LATEST_URL,
    };
}
