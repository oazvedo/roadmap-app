CREATE TABLE login_throttles (
    email_hash BYTEA PRIMARY KEY,
    failure_count SMALLINT NOT NULL,
    window_started_at TIMESTAMPTZ NOT NULL,
    blocked_until TIMESTAMPTZ
);
