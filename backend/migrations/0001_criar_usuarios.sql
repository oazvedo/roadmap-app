CREATE TABLE users (
    id UUID PRIMARY KEY,
    email VARCHAR(254) NOT NULL UNIQUE CHECK (email = lower(email)),
    password_hash VARCHAR(255) NOT NULL,
    display_name VARCHAR(120),
    locale VARCHAR(10) NOT NULL DEFAULT 'pt-BR',
    weekly_hours_default SMALLINT CHECK (weekly_hours_default BETWEEN 1 AND 60),
    consent_privacy_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    deleted_at TIMESTAMPTZ
);
