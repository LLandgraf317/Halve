-- Halve: initial schema
-- Conventions:
--   * All money is numeric(20,4) — enough for any real-world currency precision
--   * Currency codes are ISO 4217 (e.g. 'EUR', 'KRW', 'USD')
--   * All timestamps are timestamptz
--   * Soft tier enforcement happens in the API; hard enforcement is in triggers below

create extension if not exists "uuid-ossp";
create extension if not exists "pgcrypto";

-- =========================================================================
-- Enums
-- =========================================================================

create type tier as enum ('free', 'pro');
create type list_role as enum ('owner', 'editor', 'viewer');
create type payment_kind as enum ('bank', 'paypal', 'toss', 'kakaopay');
create type friendship_status as enum ('pending', 'accepted', 'blocked');
create type settlement_method as enum ('bank', 'paypal', 'toss', 'kakaopay', 'manual');
create type conversion_source as enum ('api', 'manual');

-- =========================================================================
-- Profiles (extends auth.users)
-- =========================================================================

create table public.profiles (
    id uuid primary key references auth.users(id) on delete cascade,
    display_name text not null,
    default_currency text not null default 'EUR',
    locale text not null default 'en' check (locale in ('en', 'ko', 'de', 'es')),
    avatar_url text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

-- Auto-create profile row when a user signs up
create or replace function public.handle_new_user()
returns trigger language plpgsql security definer set search_path = public as $$
begin
    insert into public.profiles (id, display_name, locale)
    values (
        new.id,
        coalesce(new.raw_user_meta_data->>'display_name', split_part(new.email, '@', 1)),
        coalesce(new.raw_user_meta_data->>'locale', 'en')
    );
    insert into public.subscriptions (user_id, tier) values (new.id, 'free');
    return new;
end;
$$;

create trigger on_auth_user_created
    after insert on auth.users
    for each row execute function public.handle_new_user();

-- =========================================================================
-- Subscriptions
-- =========================================================================

create table public.subscriptions (
    user_id uuid primary key references public.profiles(id) on delete cascade,
    tier tier not null default 'free',
    provider text,                    -- 'stripe' | 'revenuecat' | null
    external_id text,                 -- stripe customer id / revenuecat app user id
    current_period_end timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

-- =========================================================================
-- Expense lists
-- =========================================================================

create table public.expense_lists (
    id uuid primary key default uuid_generate_v4(),
    owner_id uuid not null references public.profiles(id) on delete restrict,
    name text not null,
    default_currency text not null default 'EUR',
    archived boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index expense_lists_owner_idx on public.expense_lists(owner_id);

create table public.expense_list_members (
    list_id uuid not null references public.expense_lists(id) on delete cascade,
    user_id uuid not null references public.profiles(id) on delete cascade,
    role list_role not null default 'editor',
    added_at timestamptz not null default now(),
    primary key (list_id, user_id)
);

create index members_user_idx on public.expense_list_members(user_id);

-- Make the owner a member automatically
create or replace function public.handle_new_list()
returns trigger language plpgsql as $$
begin
    insert into public.expense_list_members (list_id, user_id, role)
    values (new.id, new.owner_id, 'owner');
    return new;
end;
$$;

create trigger on_list_created
    after insert on public.expense_lists
    for each row execute function public.handle_new_list();

-- =========================================================================
-- Categories
-- =========================================================================

create table public.categories (
    id uuid primary key default uuid_generate_v4(),
    list_id uuid references public.expense_lists(id) on delete cascade,  -- null = global preset
    name text not null,
    icon text,                  -- emoji or icon key
    color text,                 -- hex
    created_at timestamptz not null default now()
);

-- Seed global preset categories (list_id = null)
insert into public.categories (name, icon, color) values
    ('food',           '🍜', '#F59E0B'),
    ('groceries',      '🛒', '#10B981'),
    ('transport',      '🚇', '#3B82F6'),
    ('rent',           '🏠', '#8B5CF6'),
    ('utilities',      '💡', '#EAB308'),
    ('entertainment',  '🎬', '#EC4899'),
    ('travel',         '✈️', '#06B6D4'),
    ('shopping',       '🛍️', '#F97316'),
    ('other',          '📦', '#6B7280');

-- =========================================================================
-- Expenses
-- =========================================================================

create table public.expenses (
    id uuid primary key default uuid_generate_v4(),
    list_id uuid not null references public.expense_lists(id) on delete cascade,
    paid_by uuid not null references public.profiles(id) on delete restrict,
    amount numeric(20,4) not null check (amount > 0),
    currency text not null,
    category_id uuid references public.categories(id) on delete set null,
    description text not null default '',
    occurred_at timestamptz not null default now(),
    created_by uuid not null references public.profiles(id) on delete restrict,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index expenses_list_idx on public.expenses(list_id, occurred_at desc);
create index expenses_payer_idx on public.expenses(paid_by);

-- expense_shares: who owes what for an expense.
-- If no rows exist for an expense, the API treats it as an equal split among all members at the time of insert.
-- The API always materializes shares to avoid recomputing on every read.
create table public.expense_shares (
    expense_id uuid not null references public.expenses(id) on delete cascade,
    user_id uuid not null references public.profiles(id) on delete restrict,
    share_amount numeric(20,4) not null check (share_amount >= 0),
    primary key (expense_id, user_id)
);

-- =========================================================================
-- Conversions: when a user converts an expense from one currency to another
-- =========================================================================

create table public.expense_conversions (
    id uuid primary key default uuid_generate_v4(),
    expense_id uuid not null references public.expenses(id) on delete cascade,
    from_currency text not null,
    to_currency text not null,
    rate numeric(20,10) not null check (rate > 0),
    converted_amount numeric(20,4) not null check (converted_amount > 0),
    source conversion_source not null default 'api',
    converted_by uuid not null references public.profiles(id) on delete restrict,
    converted_at timestamptz not null default now()
);

create index conversions_expense_idx on public.expense_conversions(expense_id, converted_at desc);

-- =========================================================================
-- Payment methods (per user)
-- =========================================================================

create table public.payment_methods (
    id uuid primary key default uuid_generate_v4(),
    user_id uuid not null references public.profiles(id) on delete cascade,
    kind payment_kind not null,
    display_name text not null,                -- "Kookmin Checking" / "PayPal main"
    account_identifier text not null,          -- IBAN / email / phone / handle
    bank_code text,                            -- KR bank code, used when kind='bank' or 'toss'
    is_default boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index payment_methods_user_idx on public.payment_methods(user_id);

-- =========================================================================
-- Friendships (undirected, canonicalized so user_a < user_b)
-- =========================================================================

create table public.friendships (
    user_a uuid not null references public.profiles(id) on delete cascade,
    user_b uuid not null references public.profiles(id) on delete cascade,
    status friendship_status not null default 'pending',
    requested_by uuid not null references public.profiles(id) on delete cascade,
    requested_at timestamptz not null default now(),
    responded_at timestamptz,
    primary key (user_a, user_b),
    constraint friendships_ordered check (user_a < user_b)
);

create index friendships_b_idx on public.friendships(user_b);

-- =========================================================================
-- Settlements (records that debts have been paid)
-- =========================================================================

create table public.settlements (
    id uuid primary key default uuid_generate_v4(),
    list_id uuid references public.expense_lists(id) on delete cascade,
    from_user uuid not null references public.profiles(id) on delete restrict,
    to_user uuid not null references public.profiles(id) on delete restrict,
    amount numeric(20,4) not null check (amount > 0),
    currency text not null,
    method settlement_method not null,
    note text,
    settled_at timestamptz not null default now(),
    created_at timestamptz not null default now()
);

create index settlements_list_idx on public.settlements(list_id, settled_at desc);
create index settlements_users_idx on public.settlements(from_user, to_user);

-- =========================================================================
-- FX rate cache (shared across all users)
-- =========================================================================

create table public.fx_rate_cache (
    base text not null,
    quote text not null,
    rate numeric(20,10) not null check (rate > 0),
    fetched_at timestamptz not null default now(),
    primary key (base, quote)
);

-- =========================================================================
-- Free-tier enforcement triggers (defense in depth — API checks first)
-- =========================================================================

-- A list owned by a free-tier user may have at most 2 members.
create or replace function public.enforce_free_tier_member_limit()
returns trigger language plpgsql as $$
declare
    owner_tier tier;
    member_count int;
begin
    select s.tier into owner_tier
    from public.expense_lists l
    join public.subscriptions s on s.user_id = l.owner_id
    where l.id = new.list_id;

    if owner_tier = 'free' then
        select count(*) into member_count
        from public.expense_list_members
        where list_id = new.list_id;
        if member_count >= 2 then
            raise exception 'free_tier_member_limit'
                using errcode = 'check_violation';
        end if;
    end if;
    return new;
end;
$$;

create trigger enforce_free_tier_members
    before insert on public.expense_list_members
    for each row execute function public.enforce_free_tier_member_limit();

-- An expense in a list owned by a free-tier user must be in KRW or EUR.
create or replace function public.enforce_free_tier_currency()
returns trigger language plpgsql as $$
declare
    owner_tier tier;
begin
    select s.tier into owner_tier
    from public.expense_lists l
    join public.subscriptions s on s.user_id = l.owner_id
    where l.id = new.list_id;

    if owner_tier = 'free' and new.currency not in ('KRW', 'EUR') then
        raise exception 'free_tier_currency_not_supported'
            using errcode = 'check_violation';
    end if;
    return new;
end;
$$;

create trigger enforce_free_tier_expense_currency
    before insert or update of currency on public.expenses
    for each row execute function public.enforce_free_tier_currency();

-- =========================================================================
-- updated_at triggers
-- =========================================================================

create or replace function public.touch_updated_at()
returns trigger language plpgsql as $$
begin
    new.updated_at = now();
    return new;
end;
$$;

create trigger touch_profiles before update on public.profiles
    for each row execute function public.touch_updated_at();
create trigger touch_subscriptions before update on public.subscriptions
    for each row execute function public.touch_updated_at();
create trigger touch_lists before update on public.expense_lists
    for each row execute function public.touch_updated_at();
create trigger touch_expenses before update on public.expenses
    for each row execute function public.touch_updated_at();
create trigger touch_payment_methods before update on public.payment_methods
    for each row execute function public.touch_updated_at();

-- =========================================================================
-- RLS
-- =========================================================================

alter table public.profiles            enable row level security;
alter table public.subscriptions       enable row level security;
alter table public.expense_lists       enable row level security;
alter table public.expense_list_members enable row level security;
alter table public.categories          enable row level security;
alter table public.expenses            enable row level security;
alter table public.expense_shares      enable row level security;
alter table public.expense_conversions enable row level security;
alter table public.payment_methods     enable row level security;
alter table public.friendships         enable row level security;
alter table public.settlements         enable row level security;
alter table public.fx_rate_cache       enable row level security;

-- Helper: is the caller a member of the given list?
create or replace function public.is_list_member(target_list uuid)
returns boolean language sql stable security definer set search_path = public as $$
    select exists (
        select 1 from public.expense_list_members
        where list_id = target_list and user_id = auth.uid()
    );
$$;

-- Helper: is the caller the list owner?
create or replace function public.is_list_owner(target_list uuid)
returns boolean language sql stable security definer set search_path = public as $$
    select exists (
        select 1 from public.expense_lists
        where id = target_list and owner_id = auth.uid()
    );
$$;

-- Helper: are these two users friends (accepted)?
create or replace function public.are_friends(other uuid)
returns boolean language sql stable security definer set search_path = public as $$
    select exists (
        select 1 from public.friendships
        where status = 'accepted'
          and ((user_a = auth.uid() and user_b = other)
            or (user_b = auth.uid() and user_a = other))
    );
$$;

-- profiles: anyone can see their own; friends + list co-members can see basic fields
create policy profiles_self_select on public.profiles
    for select using (id = auth.uid());
create policy profiles_friends_select on public.profiles
    for select using (public.are_friends(id));
create policy profiles_self_update on public.profiles
    for update using (id = auth.uid());

-- subscriptions: read own only; writes via service role
create policy subscriptions_self_select on public.subscriptions
    for select using (user_id = auth.uid());

-- expense_lists: members can read; any authed user can create their own
create policy lists_member_select on public.expense_lists
    for select using (public.is_list_member(id));
create policy lists_insert_self on public.expense_lists
    for insert with check (owner_id = auth.uid());
create policy lists_owner_update on public.expense_lists
    for update using (public.is_list_owner(id));
create policy lists_owner_delete on public.expense_lists
    for delete using (public.is_list_owner(id));

-- members: visible to list members; owner manages
create policy members_member_select on public.expense_list_members
    for select using (public.is_list_member(list_id));
create policy members_owner_insert on public.expense_list_members
    for insert with check (public.is_list_owner(list_id));
create policy members_self_or_owner_delete on public.expense_list_members
    for delete using (user_id = auth.uid() or public.is_list_owner(list_id));

-- categories: global presets visible to everyone authed; list-scoped to members
create policy categories_select on public.categories
    for select using (list_id is null or public.is_list_member(list_id));
create policy categories_insert on public.categories
    for insert with check (list_id is not null and public.is_list_member(list_id));
create policy categories_update on public.categories
    for update using (list_id is not null and public.is_list_member(list_id));
create policy categories_delete on public.categories
    for delete using (list_id is not null and public.is_list_owner(list_id));

-- expenses: list members can read/write
create policy expenses_member_select on public.expenses
    for select using (public.is_list_member(list_id));
create policy expenses_member_insert on public.expenses
    for insert with check (public.is_list_member(list_id) and created_by = auth.uid());
create policy expenses_member_update on public.expenses
    for update using (public.is_list_member(list_id));
create policy expenses_member_delete on public.expenses
    for delete using (public.is_list_member(list_id));

-- expense_shares: gated through parent expense
create policy shares_member_select on public.expense_shares
    for select using (exists (
        select 1 from public.expenses e
        where e.id = expense_id and public.is_list_member(e.list_id)
    ));
create policy shares_member_write on public.expense_shares
    for all using (exists (
        select 1 from public.expenses e
        where e.id = expense_id and public.is_list_member(e.list_id)
    ));

-- conversions: same as shares
create policy conversions_member_select on public.expense_conversions
    for select using (exists (
        select 1 from public.expenses e
        where e.id = expense_id and public.is_list_member(e.list_id)
    ));
create policy conversions_member_write on public.expense_conversions
    for all using (exists (
        select 1 from public.expenses e
        where e.id = expense_id and public.is_list_member(e.list_id)
    ));

-- payment_methods: owner-only writes; friends can read for redirect/settle UI
create policy pm_self_select on public.payment_methods
    for select using (user_id = auth.uid() or public.are_friends(user_id));
create policy pm_self_write on public.payment_methods
    for all using (user_id = auth.uid()) with check (user_id = auth.uid());

-- friendships: visible to either party; either party can update
create policy friendships_party_select on public.friendships
    for select using (auth.uid() in (user_a, user_b));
create policy friendships_party_insert on public.friendships
    for insert with check (auth.uid() in (user_a, user_b));
create policy friendships_party_update on public.friendships
    for update using (auth.uid() in (user_a, user_b));
create policy friendships_party_delete on public.friendships
    for delete using (auth.uid() in (user_a, user_b));

-- settlements: visible to list members and to the two parties; either party can insert
create policy settlements_select on public.settlements
    for select using (
        auth.uid() in (from_user, to_user)
        or (list_id is not null and public.is_list_member(list_id))
    );
create policy settlements_insert on public.settlements
    for insert with check (auth.uid() in (from_user, to_user));

-- fx_rate_cache: read for all authed; writes via service role
create policy fx_select_all on public.fx_rate_cache
    for select using (auth.role() = 'authenticated');
