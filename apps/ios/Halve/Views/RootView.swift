import SwiftUI

struct RootView: View {
    @EnvironmentObject var session: SessionStore

    var body: some View {
        Group {
            if session.isLoading {
                ProgressView()
            } else if session.session != nil {
                DashboardView()
            } else {
                LoginView()
            }
        }
    }
}
