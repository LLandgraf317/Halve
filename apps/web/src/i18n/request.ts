import { getRequestConfig } from "next-intl/server";
import { messages, defaultLocale, type Locale } from "@halve/i18n";
import { routing } from "./routing";

export default getRequestConfig(async ({ requestLocale }) => {
  const requested = await requestLocale;
  const locale = (routing.locales as readonly string[]).includes(requested ?? "")
    ? (requested as Locale)
    : defaultLocale;
  return {
    locale,
    messages: messages[locale],
  };
});
