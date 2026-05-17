import Link from "next/link";
import { getTranslations } from "next-intl/server";
import { apiFetch, type ExpenseListSummary, type Me } from "@/lib/api";

export default async function DashboardPage() {
  const t = await getTranslations();
  const [me, lists] = await Promise.all([
    apiFetch<Me>("/v1/me"),
    apiFetch<ExpenseListSummary[]>("/v1/lists"),
  ]);

  return (
    <main className="mx-auto max-w-3xl p-6 space-y-6">
      <header className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-semibold">{t("dashboard.title")}</h1>
          <p className="text-sm text-gray-500">
            {me.display_name} · {t(`tier.${me.tier}`)}
          </p>
        </div>
        <Link
          href="/analytics"
          className="rounded-lg bg-gray-900 px-3 py-2 text-sm text-white"
        >
          {t("dashboard.viewAnalytics")}
        </Link>
      </header>

      <section className="grid grid-cols-2 gap-4">
        <div className="rounded-2xl bg-white p-4 shadow">
          <div className="text-xs uppercase text-gray-500">{t("dashboard.youOwe")}</div>
          <div className="mt-1 text-xl font-semibold">—</div>
        </div>
        <div className="rounded-2xl bg-white p-4 shadow">
          <div className="text-xs uppercase text-gray-500">{t("dashboard.youAreOwed")}</div>
          <div className="mt-1 text-xl font-semibold">—</div>
        </div>
      </section>

      <section>
        <div className="mb-2 flex items-center justify-between">
          <h2 className="text-lg font-medium">{t("dashboard.yourLists")}</h2>
          <button className="rounded-lg bg-sky-600 px-3 py-1.5 text-sm text-white">
            {t("dashboard.newList")}
          </button>
        </div>
        {lists.length === 0 ? (
          <p className="rounded-2xl bg-white p-6 text-center text-sm text-gray-500 shadow">
            {t("dashboard.noListsYet")}
          </p>
        ) : (
          <ul className="space-y-2">
            {lists.map((l) => (
              <li key={l.id}>
                <Link
                  href={`/lists/${l.id}`}
                  className="block rounded-2xl bg-white p-4 shadow hover:bg-gray-50"
                >
                  <div className="font-medium">{l.name}</div>
                  <div className="text-xs text-gray-500">
                    {l.member_count} · {l.default_currency}
                  </div>
                </Link>
              </li>
            ))}
          </ul>
        )}
      </section>
    </main>
  );
}
