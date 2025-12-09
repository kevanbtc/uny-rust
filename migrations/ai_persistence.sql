-- ==============================================================================
-- AI PERSISTENCE LAYER - Database Schema for AI Systems
-- ==============================================================================
-- Purpose: Persist AI learning state, session context, and inter-AI communication
-- ==============================================================================

-- ===== AI Q-TABLE PERSISTENCE =====
-- Stores Q-learning state-action values for AI Policy RL

CREATE TABLE IF NOT EXISTS ai_q_table (
    id SERIAL PRIMARY KEY,
    agent_type VARCHAR(50) NOT NULL DEFAULT 'policy-rl',
    state_key JSONB NOT NULL,
    action VARCHAR(50) NOT NULL,
    q_value DOUBLE PRECISION NOT NULL,
    visit_count INTEGER DEFAULT 1,
    last_updated TIMESTAMPTZ DEFAULT NOW(),
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(agent_type, state_key, action)
);

CREATE INDEX idx_ai_q_table_agent_state ON ai_q_table(agent_type, state_key);
CREATE INDEX idx_ai_q_table_updated ON ai_q_table(last_updated DESC);

COMMENT ON TABLE ai_q_table IS 'Q-learning table persistence for AI agents';
COMMENT ON COLUMN ai_q_table.state_key IS 'JSON representation of state (mempool_size, network_load, etc.)';
COMMENT ON COLUMN ai_q_table.action IS 'Action taken (SetFeeMultiplier, RejectHighRisk, etc.)';
COMMENT ON COLUMN ai_q_table.q_value IS 'Expected reward for state-action pair';

-- ===== AI SESSION STATE =====
-- Preserves development session context for Copilot continuity

CREATE TABLE IF NOT EXISTS ai_session_state (
    id SERIAL PRIMARY KEY,
    session_key VARCHAR(100) UNIQUE NOT NULL,
    state_data JSONB NOT NULL,
    version INTEGER DEFAULT 1,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_ai_session_updated ON ai_session_state(updated_at DESC);
CREATE INDEX idx_ai_session_key ON ai_session_state(session_key);

COMMENT ON TABLE ai_session_state IS 'Session state for Copilot context preservation';
COMMENT ON COLUMN ai_session_state.state_data IS 'Full session state JSON (blockchain state, tasks, issues, etc.)';

-- ===== AI LEARNING HISTORY =====
-- Audit trail of all AI learning episodes

CREATE TABLE IF NOT EXISTS ai_learning_history (
    id SERIAL PRIMARY KEY,
    agent_type VARCHAR(50) NOT NULL,
    episode INTEGER NOT NULL,
    reward DOUBLE PRECISION NOT NULL,
    state_before JSONB,
    action JSONB,
    state_after JSONB,
    metadata JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_ai_learning_agent_episode ON ai_learning_history(agent_type, episode DESC);
CREATE INDEX idx_ai_learning_created ON ai_learning_history(created_at DESC);

COMMENT ON TABLE ai_learning_history IS 'Historical record of AI learning episodes';
COMMENT ON COLUMN ai_learning_history.reward IS 'Reward received for action in state';

-- ===== AI METRICS ANALYSIS =====
-- Stores correlation analysis results from AI Fee Optimizer

CREATE TABLE IF NOT EXISTS ai_metrics_analysis (
    id SERIAL PRIMARY KEY,
    analysis_type VARCHAR(50) NOT NULL,
    time_window_hours INTEGER NOT NULL,
    results JSONB NOT NULL,
    confidence_score DOUBLE PRECISION,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_ai_metrics_type_created ON ai_metrics_analysis(analysis_type, created_at DESC);

COMMENT ON TABLE ai_metrics_analysis IS 'Correlation and elasticity analysis results';
COMMENT ON COLUMN ai_metrics_analysis.analysis_type IS 'Type: correlation, elasticity, time-patterns, comprehensive';

-- ===== AI RECOMMENDATIONS =====
-- Policy recommendations from AI systems

CREATE TABLE IF NOT EXISTS ai_recommendations (
    id SERIAL PRIMARY KEY,
    agent_type VARCHAR(50) NOT NULL,
    recommendation JSONB NOT NULL,
    confidence_score DOUBLE PRECISION NOT NULL,
    applied BOOLEAN DEFAULT FALSE,
    applied_at TIMESTAMPTZ,
    outcome JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_ai_recommendations_agent_created ON ai_recommendations(agent_type, created_at DESC);
CREATE INDEX idx_ai_recommendations_applied ON ai_recommendations(applied, applied_at);

COMMENT ON TABLE ai_recommendations IS 'AI-generated policy recommendations';
COMMENT ON COLUMN ai_recommendations.recommendation IS 'Full recommendation JSON (fee_multiplier, risk_premiums, etc.)';

-- ===== AI INTER-AGENT MESSAGES =====
-- Message history for AI-to-AI communication

CREATE TABLE IF NOT EXISTS ai_messages (
    id SERIAL PRIMARY KEY,
    from_agent VARCHAR(50) NOT NULL,
    to_agent VARCHAR(50) NOT NULL,
    message_type VARCHAR(50) NOT NULL,
    payload JSONB NOT NULL,
    delivered BOOLEAN DEFAULT FALSE,
    delivered_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_ai_messages_to_agent ON ai_messages(to_agent, delivered, created_at DESC);
CREATE INDEX idx_ai_messages_type ON ai_messages(message_type);

COMMENT ON TABLE ai_messages IS 'Inter-AI agent message queue';
COMMENT ON COLUMN ai_messages.message_type IS 'Type: learning_update, policy_change, metric_alert, etc.)';

-- ===== AI HEALTH STATUS =====
-- Service health tracking

CREATE TABLE IF NOT EXISTS ai_service_health (
    id SERIAL PRIMARY KEY,
    service_name VARCHAR(50) UNIQUE NOT NULL,
    is_healthy BOOLEAN NOT NULL,
    last_check TIMESTAMPTZ NOT NULL,
    metadata JSONB,
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_ai_service_health_updated ON ai_service_health(updated_at DESC);

COMMENT ON TABLE ai_service_health IS 'AI service health monitoring';

-- ===== FUNCTIONS =====

-- Update ai_session_state timestamp on update
CREATE OR REPLACE FUNCTION update_ai_session_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    NEW.version = OLD.version + 1;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_ai_session_updated
BEFORE UPDATE ON ai_session_state
FOR EACH ROW
EXECUTE FUNCTION update_ai_session_updated_at();

-- Update ai_service_health timestamp on update
CREATE OR REPLACE FUNCTION update_ai_service_health_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_ai_service_health_updated
BEFORE UPDATE ON ai_service_health
FOR EACH ROW
EXECUTE FUNCTION update_ai_service_health_updated_at();

-- ===== INITIAL DATA =====

-- Initialize session state table with current session
INSERT INTO ai_session_state (session_key, state_data) VALUES
('2025-12-09_initial', '{
    "session_id": "2025-12-09_initial",
    "created_at": "2025-12-09T10:00:00Z",
    "last_updated": "2025-12-09T10:00:00Z",
    "phase": "docker_integration",
    "blockchain_state": {
        "block_height": 0,
        "revenue_unyk": 0.0,
        "tld_count": 3,
        "mempool_size": 0
    },
    "completed_tasks": [
        "compiled_node_binary",
        "fixed_sqlx_type_errors",
        "created_autonomous_minter",
        "created_ai_orchestrator"
    ],
    "active_issues": [],
    "ai_learning_state": {
        "policy_rl_episodes": 0,
        "fee_optimizer_last_analysis": null,
        "total_reward_accumulated": 0.0,
        "exploration_rate": 0.3
    },
    "deployment_status": {
        "services_running": ["postgres", "ai-policy", "db-proxy"],
        "services_pending": ["ai-fee-optimizer", "ai-orchestrator", "autonomous-minter"]
    },
    "next_steps": [
        "deploy_ai_orchestrator",
        "deploy_ai_fee_optimizer",
        "start_autonomous_minter",
        "test_full_ai_stack"
    ]
}'::jsonb)
ON CONFLICT (session_key) DO NOTHING;

-- Initialize service health tracking
INSERT INTO ai_service_health (service_name, is_healthy, last_check) VALUES
('ai-policy-rl', false, NOW()),
('ai-fee-optimizer', false, NOW()),
('ai-orchestrator', false, NOW()),
('autonomous-minter', false, NOW())
ON CONFLICT (service_name) DO NOTHING;

-- ===== GRANTS =====

GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO unykorn;
GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO unykorn;

-- ===== VERIFICATION =====

DO $$
BEGIN
    RAISE NOTICE 'AI Persistence Layer initialized successfully';
    RAISE NOTICE 'Tables created: ai_q_table, ai_session_state, ai_learning_history, ai_metrics_analysis';
    RAISE NOTICE 'AI systems can now persist Q-tables and session state';
END $$;
