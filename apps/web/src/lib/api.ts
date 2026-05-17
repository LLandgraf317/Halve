import { supabaseServer } from "./supabase-server";

const API_URL = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080";

export type ExpenseListSummary = {
  id: string;
  name: string;
  default_currency: string;
  archived: boolean;
  member_count: number;
  updated_at: string;
};

export type BalanceEntry = {
  user_id: string;
  display_name: string;
  currency: string;
  net: string; // Decimal, returned as string
};

export type Me = {
  id: string;
  email: string | null;
  display_name: string;
  default_currency: string;
  locale: string;
  tier: "free" | "pro";
  subscription_period_end: string | null;
};

/**
 * Server-side fetch against the Rust API. Pulls the user's Supabase access
 * token from the SSR session and forwards it as a Bearer token.
 */
export async function apiFetch<T>(path: string, init: RequestInit = {}): Promise<T> {
  const supabase = await supabaseServer();
  const { data: { session } } = await supabase.auth.getSession();
  if (!session) throw new Error("not_authenticated");

  const res = await fetch(`${API_URL}${path}`, {
    ...init,
    headers: {
      Authorization: `Bearer ${session.access_token}`,
      "Content-Type": "application/json",
      ...init.headers,
    },
    cache: "no-store",
  });
  if (!res.ok) {
    const text = await res.text();
    throw new Error(`api ${res.status}: ${text}`);
  }
  return res.json() as Promise<T>;
}
