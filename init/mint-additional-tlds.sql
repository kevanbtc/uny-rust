-- Mint 14 Additional Sector TLDs
-- Completing the 25 Sovereign Namespace Architecture

INSERT INTO tlds (tld, owner, description, is_sovereign, created_at) VALUES
('.real', '0xUnykornProtocol', 'Real Estate Registry', true, NOW()),
('.water', '0xUnykornProtocol', 'Water Rights Registry', true, NOW()),
('.land', '0xUnykornProtocol', 'Land Deed Registry', true, NOW()),
('.agri', '0xUnykornProtocol', 'Agricultural Assets', true, NOW()),
('.mining', '0xUnykornProtocol', 'Mining Rights Registry', true, NOW()),
('.claim', '0xUnykornProtocol', 'Claims & Litigation', true, NOW()),
('.bond', '0xUnykornProtocol', 'Corporate Debt Registry', true, NOW()),
('.equity', '0xUnykornProtocol', 'Tokenized Equity', true, NOW()),
('.fund', '0xUnykornProtocol', 'Investment Vehicles', true, NOW()),
('.lease', '0xUnykornProtocol', 'Leasing Contracts', true, NOW()),
('.sukuk', '0xUnykornProtocol', 'Shariah Instruments', true, NOW()),
('.treasury', '0xUnykornProtocol', 'Government Debt', true, NOW()),
('.power', '0xUnykornProtocol', 'Grid Power Credits', true, NOW()),
('.compute', '0xUnykornProtocol', 'AI Compute RWAs', true, NOW()),
('.ip', '0xUnykornProtocol', 'Intellectual Property', true, NOW()),
('.copper', '0xUnykornProtocol', 'Industrial Metals', true, NOW()),
('.gov', '0xUnykornProtocol', 'Sovereign Entities', true, NOW())
ON CONFLICT (tld) DO NOTHING;

-- Verify total count
SELECT COUNT(*) as total_sovereign_tlds FROM tlds WHERE is_sovereign = true;

-- Show all TLDs
SELECT tld, description, is_sovereign FROM tlds ORDER BY created_at;
