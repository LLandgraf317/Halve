import SwiftUI

struct ListDetailView: View {
    let list: ExpenseListSummary

    @State private var expenses: [ExpenseDTO] = []
    @State private var balance: [BalanceEntry] = []
    @State private var error: String?

    var body: some View {
        List {
            Section("list.members") {
                ForEach(balance, id: \.self) { b in
                    HStack {
                        Text(b.display_name)
                        Spacer()
                        Text("\(b.net) \(b.currency)")
                            .monospacedDigit()
                            .foregroundStyle(Double(b.net) ?? 0 >= 0 ? .green : .red)
                    }
                }
            }
            Section("list.addExpense") {
                if expenses.isEmpty {
                    Text("list.noExpenses").foregroundStyle(.secondary)
                } else {
                    ForEach(expenses) { e in
                        VStack(alignment: .leading, spacing: 2) {
                            HStack {
                                Text(e.description.isEmpty ? "—" : e.description)
                                Spacer()
                                Text("\(e.amount) \(e.currency)").monospacedDigit()
                            }
                            Text(e.occurred_at, style: .date)
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                    }
                }
            }
            if let error {
                Section { Text(error).foregroundStyle(.red) }
            }
        }
        .navigationTitle(list.name)
        .task { await reload() }
        .refreshable { await reload() }
    }

    @MainActor
    private func reload() async {
        do {
            async let e = HalveAPI.shared.expenses(listID: list.id)
            async let b = HalveAPI.shared.balance(listID: list.id)
            self.expenses = try await e
            self.balance = try await b
            self.error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }
}
