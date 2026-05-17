import SwiftUI

struct LoginView: View {
    @EnvironmentObject var session: SessionStore
    @State private var email = ""
    @State private var password = ""
    @State private var mode: Mode = .signIn
    @State private var error: String?
    @State private var busy = false

    enum Mode { case signIn, signUp }

    var body: some View {
        VStack(spacing: 16) {
            Text("app.name")
                .font(.largeTitle.bold())
            Text("app.tagline")
                .font(.subheadline)
                .foregroundStyle(.secondary)

            TextField("auth.email", text: $email)
                .textContentType(.emailAddress)
                .keyboardType(.emailAddress)
                .autocapitalization(.none)
                .textFieldStyle(.roundedBorder)

            SecureField("auth.password", text: $password)
                .textContentType(mode == .signUp ? .newPassword : .password)
                .textFieldStyle(.roundedBorder)

            if let error {
                Text(error).font(.footnote).foregroundStyle(.red)
            }

            Button {
                Task { await submit() }
            } label: {
                Text(mode == .signIn ? "auth.signIn" : "auth.signUp")
                    .frame(maxWidth: .infinity)
            }
            .buttonStyle(.borderedProminent)
            .disabled(busy)

            Button {
                mode = mode == .signIn ? .signUp : .signIn
            } label: {
                Text(mode == .signIn ? "auth.noAccount" : "auth.haveAccount")
                    .font(.footnote)
            }
        }
        .padding()
    }

    @MainActor
    private func submit() async {
        error = nil
        busy = true
        defer { busy = false }
        do {
            switch mode {
            case .signIn: try await session.signIn(email: email, password: password)
            case .signUp: try await session.signUp(email: email, password: password)
            }
        } catch {
            self.error = error.localizedDescription
        }
    }
}
