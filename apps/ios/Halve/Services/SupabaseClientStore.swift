import Foundation
import Supabase

enum HalveConfig {
    /// Reads from Info.plist (set via xcconfig or build settings).
    /// For dev, override with `SUPABASE_URL` env var in the scheme.
    static var supabaseURL: URL {
        if let s = ProcessInfo.processInfo.environment["SUPABASE_URL"],
           let url = URL(string: s) { return url }
        if let s = Bundle.main.object(forInfoDictionaryKey: "SUPABASE_URL") as? String,
           let url = URL(string: s) { return url }
        return URL(string: "http://localhost:54321")!
    }

    static var supabaseAnonKey: String {
        ProcessInfo.processInfo.environment["SUPABASE_ANON_KEY"]
            ?? (Bundle.main.object(forInfoDictionaryKey: "SUPABASE_ANON_KEY") as? String)
            ?? ""
    }

    static var apiBaseURL: URL {
        if let s = ProcessInfo.processInfo.environment["API_URL"],
           let url = URL(string: s) { return url }
        return URL(string: "http://localhost:8080")!
    }
}

enum SupabaseClientStore {
    static let shared = SupabaseClient(
        supabaseURL: HalveConfig.supabaseURL,
        supabaseKey: HalveConfig.supabaseAnonKey
    )
}
