//! Pure domain helpers: tier rules, currency rules, deep-link builders.

use rust_decimal::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type, serde::Serialize, serde::Deserialize)]
#[sqlx(type_name = "tier", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Free,
    Pro,
}

impl Tier {
    pub fn supports_currency(self, currency: &str) -> bool {
        match self {
            Tier::Pro => true,
            Tier::Free => matches!(currency, "KRW" | "EUR"),
        }
    }

    pub fn max_list_members(self) -> Option<usize> {
        match self {
            Tier::Pro => None,
            Tier::Free => Some(2),
        }
    }
}

#[derive(Debug, Clone, Copy, sqlx::Type, serde::Serialize, serde::Deserialize)]
#[sqlx(type_name = "payment_kind", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum PaymentKind {
    Bank,
    Paypal,
    Toss,
    Kakaopay,
}

/// Build the deep link the client should open to settle a debt.
///
/// We construct URLs from saved-payment-method data. No money flows through us —
/// the user is just redirected to the friend's payment app/page with the
/// recipient and amount prefilled when supported.
pub fn settle_url(
    kind: PaymentKind,
    account_identifier: &str,
    bank_code: Option<&str>,
    amount: Decimal,
    currency: &str,
    note: Option<&str>,
) -> String {
    let amount_str = amount.normalize().to_string();
    match kind {
        PaymentKind::Toss => {
            // Toss Send URL scheme (supertoss://send) — opens the Toss app prefilled.
            // Real scheme params vary; this is the common shape.
            let bank = bank_code.unwrap_or("");
            format!(
                "supertoss://send?bankCode={bank}&accountNo={acc}&amount={amount_str}",
                acc = urlencoding(account_identifier),
            )
        }
        PaymentKind::Kakaopay => {
            // KakaoPay send-money deep link via KakaoTalk
            format!(
                "kakaotalk://kakaopay/money/to/bank?bank_code={bank}&bank_account={acc}&amount={amount_str}",
                bank = bank_code.unwrap_or(""),
                acc = urlencoding(account_identifier),
            )
        }
        PaymentKind::Paypal => {
            // paypal.me link — opens in browser or PayPal app
            let user = account_identifier.trim_start_matches('@');
            format!(
                "https://paypal.me/{user}/{amount_str}{currency}",
                currency = currency,
            )
        }
        PaymentKind::Bank => {
            // No universal bank deep-link; fall back to a payto: URI per RFC 8905.
            let mut url = format!("payto://iban/{}", urlencoding(account_identifier));
            url.push_str(&format!("?amount={currency}:{amount_str}"));
            if let Some(n) = note {
                url.push_str(&format!("&message={}", urlencoding(n)));
            }
            url
        }
    }
}

fn urlencoding(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{:02X}", b),
        })
        .collect()
}

/// Equal split helper. Distributes `amount` across `n` users in the expense's currency unit,
/// putting any rounding remainder onto the first share so totals reconcile to the cent.
pub fn equal_split(amount: Decimal, member_ids: &[Uuid]) -> Vec<(Uuid, Decimal)> {
    let n = member_ids.len();
    if n == 0 {
        return vec![];
    }
    let per = (amount / Decimal::from(n as u64)).round_dp(4);
    let total = per * Decimal::from(n as u64);
    let remainder = amount - total;
    member_ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let share = if i == 0 { per + remainder } else { per };
            (*id, share)
        })
        .collect()
}
