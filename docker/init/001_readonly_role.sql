-- Disposable lab database.
--
-- The app connects as pglens_ro, a SELECT-only role. The Rust adapter adds
-- read-only sessions and statement timeouts on top of these grants.

CREATE ROLE pglens_ro LOGIN PASSWORD 'pglens_ro';

GRANT CONNECT ON DATABASE pglens_lab TO pglens_ro;
GRANT USAGE ON SCHEMA public TO pglens_ro;

-- Applies to objects created later by the bootstrap user (pglens).
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT SELECT ON TABLES TO pglens_ro;

CREATE TABLE demo_account (
    id          bigserial PRIMARY KEY,
    balance     numeric(12,2) NOT NULL,
    opened_at   timestamptz NOT NULL DEFAULT now(),
    note        text
);

COMMENT ON TABLE demo_account IS
    'Synthetic data for result-grid, numeric precision, and NULL fidelity tests.';

INSERT INTO demo_account (balance, note)
SELECT
    (random() * 100000)::numeric(12,2),
    CASE WHEN g % 7 = 0 THEN NULL ELSE 'seed row ' || g END
FROM generate_series(1, 1000) AS g;

GRANT SELECT ON ALL TABLES IN SCHEMA public TO pglens_ro;
