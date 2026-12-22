CREATE TABLE llm_usage_logs (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    feature VARCHAR(40) NOT NULL,
    provider VARCHAR(30) NOT NULL,
    model VARCHAR(100),
    prompt_version VARCHAR(20),
    input_tokens INT,
    output_tokens INT,
    latency_ms INT NOT NULL,
    status VARCHAR(30) NOT NULL,
    request_id VARCHAR(64),
    created_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX llm_usage_logs_user_id_created_at ON llm_usage_logs (user_id, created_at DESC);
CREATE INDEX llm_usage_logs_feature_status ON llm_usage_logs (feature, status);
