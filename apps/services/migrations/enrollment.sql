CREATE TABLE IF NOT EXISTS inbox (id text PRIMARY KEY, received timestamptz NOT NULL DEFAULT now());
CREATE TABLE IF NOT EXISTS bookings (
 id text PRIMARY KEY, workshop text NOT NULL REFERENCES workshops(id), actor text NOT NULL,
 seq bigint NOT NULL, status text NOT NULL CHECK(status IN ('confirmed','waiting','cancelled')),
 UNIQUE(workshop,seq)
);
CREATE UNIQUE INDEX IF NOT EXISTS one_active ON bookings(workshop,actor) WHERE status <> 'cancelled';
