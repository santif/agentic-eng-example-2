CREATE TABLE IF NOT EXISTS outbox (
 id text PRIMARY KEY, payload jsonb NOT NULL, created timestamptz NOT NULL DEFAULT now(), sent timestamptz
);
