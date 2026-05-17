-- Seed FX rates so local dev works without hitting the network.
-- Real values get refreshed by the API's fx_rate_cache loop.
insert into public.fx_rate_cache (base, quote, rate) values
    ('EUR', 'KRW', 1480.0000000000),
    ('KRW', 'EUR', 0.0006756800),
    ('EUR', 'USD', 1.0800000000),
    ('USD', 'EUR', 0.9259259259),
    ('USD', 'KRW', 1370.0000000000),
    ('KRW', 'USD', 0.0007299270)
on conflict (base, quote) do update set rate = excluded.rate, fetched_at = now();
