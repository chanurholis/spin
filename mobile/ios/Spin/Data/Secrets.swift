import Foundation
import OSLog
import Security

/// What the core keeps in the phone's keychain: the sign-in and the ListenBrainz token.
final class Secrets: Platform, @unchecked Sendable {
    private let logger = Logger(subsystem: "io.github.chanurholis.spin", category: "core")

    private func query(_ name: String) -> [CFString: Any] {
        [kSecClass: kSecClassGenericPassword, kSecAttrService: "spin", kSecAttrAccount: name]
    }

    func secret(name: String) -> Data? {
        var found: CFTypeRef?
        let ask = query(name).merging([kSecReturnData: true, kSecMatchLimit: kSecMatchLimitOne]) { $1 }
        return SecItemCopyMatching(ask as CFDictionary, &found) == errSecSuccess ? found as? Data : nil
    }

    func setSecret(name: String, value: Data) -> Bool {
        // Read while the phone is locked too: music goes on then. Never in a backup.
        let new: [CFString: Any] = [kSecValueData: value, kSecAttrAccessible: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly]
        let changed = SecItemUpdate(query(name) as CFDictionary, new as CFDictionary)
        if changed != errSecItemNotFound { return changed == errSecSuccess }
        return SecItemAdd(query(name).merging(new) { $1 } as CFDictionary, nil) == errSecSuccess
    }

    func deleteSecret(name: String) {
        SecItemDelete(query(name) as CFDictionary)
    }

    func log(warning: Bool, line: String) {
        if warning { logger.warning("\(line, privacy: .public)") } else { logger.debug("\(line, privacy: .public)") }
    }
}
