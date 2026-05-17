First boot (4 commands)

  # 1. Install JS deps (web + i18n)
  pnpm install

  # 2. Start local Supabase (Postgres on :54322, Studio on :54323)
  brew install supabase/tap/supabase   # if needed
  supabase start                        # applies migrations + seed automatically

  # 3. Boot the Rust API (uses local Supabase Postgres)
  cp services/api/.env.example services/api/.env
  # fill in SUPABASE_JWT_SECRET from `supabase status` output
  cd services/api && cargo run

  # 4. Boot the web app
  cp apps/web/.env.example apps/web/.env.local
  # fill in NEXT_PUBLIC_SUPABASE_ANON_KEY from `supabase status`
  pnpm --filter @halve/web dev

  For iOS:
  brew install xcodegen
  cd apps/ios && xcodegen generate && open Halve.xcodeproj
  # In the scheme: set env vars SUPABASE_URL, SUPABASE_ANON_KEY, API_URL