import SwiftUI

struct DashboardView: View {
    @EnvironmentObject var session: SessionStore
    @State private var me: Me?
    @State private var lists: [ExpenseListSummary] = []
    @State private var error: String?

    var body: some View {
        NavigationStack {
            List {
                Section {
                    HStack {
                        Text("dashboard.youOwe").foregroundStyle(.secondary)
                        Spacer()
                        Text("—").monospacedDigit()
                    }
                    HStack {
                        Text("dashboard.youAreOwed").foregroundStyle(.secondary)
                        Spacer()
                        Text("—").monospacedDigit()
                    }
                }

                Section("dashboard.yourLists") {
                    if lists.isEmpty {
                        Text("dashboard.noListsYet").foregroundStyle(.secondary)
                    } else {
                        ForEach(lists) { l in
                            NavigationLink(value: l) {
                                VStack(alignment: .leading) {
                                    Text(l.name)
                                    Text("\(l.member_count) · \(l.default_currency)")
                                        .font(.caption)
                                        .foregroundStyle(.secondary)
                                }
                            }
                        }
                    }
                }

                if let error {
                    Section { Text(error).foregroundStyle(.red) }
                }
            }
            .navigationTitle("dashboard.title")
            .navigationDestination(for: ExpenseListSummary.self) { ListDetailView(list: $0) }
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Menu {
                        Button("auth.signOut", role: .destructive) {
                            Task { await session.signOut() }
                        }
                    } label: {
                        Image(systemName: "person.crop.circle")
                    }
                }
            }
            .task { await reload() }
            .refreshable { await reload() }
        }
    }

    @MainActor
    private func reload() async {
        do {
            async let m = HalveAPI.shared.me()
            async let l = HalveAPI.shared.lists()
            self.me = try await m
            self.lists = try await l
            self.error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }
}
