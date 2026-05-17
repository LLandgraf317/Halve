import Link from "next/link";
import { getTranslations } from "next-intl/server";

export default async function AnalyticsPage() {
  const t = await getTranslations();
  return (
    <main className="mx-auto max-w-3xl p-6 space-y-6">
      <Link href="/dashboard" className="text-sm text-sky-700">
        ← {t("common.back")}
      </Link>
      <header>
        <h1 className="text-2xl font-semibold">{t("analytics.title")}</h1>
      </header>

      <section className="rounded-2xl bg-white p-6 shadow">
        <h2 className="text-sm uppercase text-gray-500">{t("analytics.byCategory")}</h2>
        <p className="mt-2 text-sm text-gray-500">
          Analytics charts hook up once the API exposes /v1/analytics/*.
        </p>
      </section>
    </main>
  );
}
