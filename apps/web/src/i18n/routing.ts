import { defineRouting } from "next-intl/routing";
import { locales, defaultLocale } from "@halve/i18n";

export const routing = defineRouting({
  locales: [...locales],
  defaultLocale,
  localePrefix: "as-needed",
});
