import Foundation
import Supabase

struct ExpenseListSummary: Codable, Identifiable, Hashable {
    let id: UUID
    let name: String
    let default_currency: String
    let archived: Bool
    let member_count: Int
    let updated_at: Date
}

struct Me: Codable {
    let id: UUID
    let email: String?
    let display_name: String
    let default_currency: String
    let locale: String
    let tier: String
}

struct BalanceEntry: Codable, Hashable {
    let user_id: UUID
    let display_name: String
    let currency: String
    let net: String
}

struct ExpenseDTO: Codable, Identifiable, Hashable {
    let id: UUID
    let amount: String
    let currency: String
    let description: String
    let paid_by: UUID
    let occurred_at: Date
}

enum APIError: Error {
    case notAuthenticated
    case http(Int, String)
}

actor HalveAPI {
    static let shared = HalveAPI()

    private let decoder: JSONDecoder
    private let encoder: JSONEncoder

    init() {
        let d = JSONDecoder()
        d.dateDecodingStrategy = .iso8601
        self.decoder = d
        let e = JSONEncoder()
        e.dateEncodingStrategy = .iso8601
        self.encoder = e
    }

    func me() async throws -> Me { try await get("/v1/me") }
    func lists() async throws -> [ExpenseListSummary] { try await get("/v1/lists") }
    func balance(listID: UUID) async throws -> [BalanceEntry] {
        try await get("/v1/lists/\(listID.uuidString.lowercased())/balance")
    }
    func expenses(listID: UUID) async throws -> [ExpenseDTO] {
        try await get("/v1/lists/\(listID.uuidString.lowercased())/expenses")
    }

    private func get<T: Decodable>(_ path: String) async throws -> T {
        let token = try await SupabaseClientStore.shared.auth.session.accessToken
        var req = URLRequest(url: HalveConfig.apiBaseURL.appending(path: path))
        req.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        let (data, resp) = try await URLSession.shared.data(for: req)
        guard let http = resp as? HTTPURLResponse else {
            throw APIError.http(0, "no response")
        }
        if !(200..<300).contains(http.statusCode) {
            throw APIError.http(http.statusCode, String(data: data, encoding: .utf8) ?? "")
        }
        return try decoder.decode(T.self, from: data)
    }
}
