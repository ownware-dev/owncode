import en from "../locales/en.json";
import ptBr from "../locales/pt-BR.json";

export type Locale = "en" | "pt-BR";
export type Messages = typeof en;

const CATALOG: Record<Locale, Messages> = {
  en,
  "pt-BR": ptBr,
};

export function detectInitialLocale(): Locale {
  return navigator.language.toLowerCase().startsWith("pt") ? "pt-BR" : "en";
}

export function getMessages(locale: Locale): Messages {
  return CATALOG[locale];
}
