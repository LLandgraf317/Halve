import Foundation
import Supabase

@MainActor
final class SessionStore: ObservableObject {
    @Published var session: Session?
    @Published var isLoading = true

    private var authTask: Task<Void, Never>?

    func bootstrap() async {
        do {
            self.session = try await SupabaseClientStore.shared.auth.session
        } catch {
            self.session = nil
        }
        self.isLoading = false

        authTask?.cancel()
        authTask = Task { [weak self] in
            for await change in SupabaseClientStore.shared.auth.authStateChanges {
                await MainActor.run {
                    self?.session = change.session
                }
            }
        }
    }

    func signIn(email: String, password: String) async throws {
        try await SupabaseClientStore.shared.auth.signIn(email: email, password: password)
    }

    func signUp(email: String, password: String) async throws {
        try await SupabaseClientStore.shared.auth.signUp(email: email, password: password)
    }

    func signOut() async {
        try? await SupabaseClientStore.shared.auth.signOut()
    }
}
