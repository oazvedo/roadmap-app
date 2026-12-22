CREATE TABLE llm_provider_configs (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    provider VARCHAR(30) NOT NULL
        CHECK (provider IN ('anthropic', 'openai', 'xai', 'openai_compatible')),
    model VARCHAR(100),
    base_url VARCHAR(500),
    api_key_ciphertext BYTEA NOT NULL,
    api_key_iv BYTEA NOT NULL CHECK (length(api_key_iv) = 12),
    api_key_auth_tag BYTEA NOT NULL CHECK (length(api_key_auth_tag) = 16),
    encrypted_dek BYTEA NOT NULL,
    dek_iv BYTEA NOT NULL CHECK (length(dek_iv) = 12),
    dek_auth_tag BYTEA NOT NULL CHECK (length(dek_auth_tag) = 16),
    kek_version INT NOT NULL,
    masked_key VARCHAR(20) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'unverified'
        CHECK (status IN ('valid', 'invalid', 'unverified')),
    is_active BOOLEAN NOT NULL DEFAULT true,
    last_tested_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    CHECK ((provider = 'openai_compatible') = (base_url IS NOT NULL))
);

CREATE INDEX llm_provider_configs_user_id ON llm_provider_configs (user_id);
CREATE UNIQUE INDEX llm_provider_configs_user_ativa ON llm_provider_configs (user_id) WHERE is_active = true;
CREATE INDEX llm_provider_configs_kek_version ON llm_provider_configs (kek_version);
