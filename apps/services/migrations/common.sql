CREATE TABLE IF NOT EXISTS workshops (
 id text PRIMARY KEY, organizer text NOT NULL, card jsonb NOT NULL
);
CREATE TABLE IF NOT EXISTS receipts (
 actor text NOT NULL, operation text NOT NULL, intent text NOT NULL,
 fingerprint jsonb NOT NULL, result jsonb NOT NULL,
 PRIMARY KEY(actor,operation,intent)
);
