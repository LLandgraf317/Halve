import en from "../locales/en.json";
import ko from "../locales/ko.json";
import de from "../locales/de.json";
import es from "../locales/es.json";

export const locales = ["en", "ko", "de", "es"] as const;
export type Locale = (typeof locales)[number];
export const defaultLocale: Locale = "en";

export const messages = { en, ko, de, es } as const;
export type Messages = typeof en;
