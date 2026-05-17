import Link from "next/link";
import { getTranslations } from "next-intl/server";
import { apiFetch, type BalanceEntry } from "@/lib/api";

type ListDetail = {
  id: string;
  name: string;
  default_currency: string;
  archived: boolean;
  owner_id: string;
  members: { user_id: string; display_name: string; role: string }[];
};

type Expense = {
  id: string;
  amount: string;
  currency: string;
  description: string;
  paid_by: string;
  occurred_at: string;
};

export default async function ListPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  const t = await getTranslations();
  const [detail, expenses, balance] = await Promise.all([
    apiFetch<ListDetail>(`/v1/lists/${id}`),
    apiFetch<Expense[]>(`/v1/lists/${id}/expenses`),
    apiFetch<BalanceEntry[]>(`/v1/lists/${id}/balance`),
  ]);

  return (
    <main className="mx-auto max-w-3xl p-6 space-y-6">
      <Link href="/dashboard" className="text-sm text-sky-700">
        ← {t("common.back")}
      </Link>
      <header>
        <h1 className="text-2xl font-semibold">{detail.name}</h1>
        <p className="text-sm text-gray-500">
          {detail.members.map((m) => m.display_name).join(", ")}
        </p>
      </header>

      <section>
        <h2 className="mb-2 text-sm uppercase text-gray-500">Balances</h2>
        <ul className="space-y-1">
          {balance.map((b) => (
            <li
              key={`${b.user_id}-${b.currency}`}
              className="flex justify-between rounded-lg bg-white px-3 py-2 shadow-sm"
            >
              <span>{b.display_name}</span>
              <span className={Number(b.net) >= 0 ? "text-emerald-600" : "text-red-600"}>
                {b.net} {b.currency}
              </span>
            </li>
          ))}
        </ul>
      </section>

      <section>
        <div className="mb-2 flex items-center justify-between">
          <h2 className="text-lg font-medium">{t("list.addExpense")}</h2>
        </div>
        {expenses.length === 0 ? (
          <p className="rounded-2xl bg-white p-6 text-center text-sm text-gray-500 shadow">
            {t("list.noExpenses")}
          </p>
        ) : (
          <ul className="space-y-2">
            {expenses.map((e) => (
              <li key={e.id} className="rounded-2xl bg-white p-4 shadow">
                <div className="flex items-baseline justify-between">
                  <div className="font-medium">{e.description || "—"}</div>
                  <div className="font-mono">
                    {e.amount} {e.currency}
                  </div>
                </div>
                <div className="text-xs text-gray-500">
                  {new Date(e.occurred_at).toLocaleString()}
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>
    </main>
  );
}
