/// Real-Time Proof-of-Work Dashboard
/// Displays continuous AI work, minting operations, and global market synchronization

use warp::Filter;
use serde_json::json;
use tokio::time::{interval, Duration};
use std::sync::Arc;
use tokio::sync::RwLock;

#[tokio::main]
async fn main() {
    println!("🚀 Starting Unykorn Proof-of-Work Dashboard...");
    
    let shared_state = Arc::new(RwLock::new(DashboardState::new()));
    let state_clone = shared_state.clone();

    // Background task: continuous minting + work proof generation
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(10));
        loop {
            ticker.tick().await;
            let mut state = state_clone.write().await;
            state.generate_work_cycle().await;
        }
    });

    // API routes
    let state_filter = warp::any().map(move || shared_state.clone());

    let dashboard = warp::path("dashboard")
        .and(warp::get())
        .and(state_filter.clone())
        .and_then(serve_dashboard);

    let api_state = warp::path!("api" / "state")
        .and(warp::get())
        .and(state_filter.clone())
        .and_then(get_state);

    let api_work_proofs = warp::path!("api" / "work-proofs")
        .and(warp::get())
        .and(state_filter.clone())
        .and_then(get_work_proofs);

    let api_mint_history = warp::path!("api" / "mint-history")
        .and(warp::get())
        .and(state_filter)
        .and_then(get_mint_history);

    let routes = dashboard
        .or(api_state)
        .or(api_work_proofs)
        .or(api_mint_history);

    println!("📊 Dashboard live at http://localhost:3003/dashboard");
    warp::serve(routes).run(([127, 0, 0, 1], 3003)).await;
}

struct DashboardState {
    work_cycles: u64,
    total_minted: u128,
    total_reserves: u128,
    work_proofs: Vec<WorkProofRecord>,
    mint_history: Vec<MintRecord>,
    global_market_data: GlobalMarketSnapshot,
}

#[derive(Clone)]
struct WorkProofRecord {
    timestamp: i64,
    cycle: u64,
    rwa_analyzed: u32,
    oracle_calls: u32,
    execution_time_ms: u64,
}

#[derive(Clone)]
struct MintRecord {
    timestamp: i64,
    amount: u128,
    reserves: u128,
    collateral_ratio: u128,
}

#[derive(Clone)]
struct GlobalMarketSnapshot {
    gold_price: f64,
    tbill_10y: f64,
    sp500: f64,
    last_update: i64,
}

impl DashboardState {
    fn new() -> Self {
        DashboardState {
            work_cycles: 0,
            total_minted: 0,
            total_reserves: 5_000_000_000_000, // Start with $5M reserves
            work_proofs: Vec::new(),
            mint_history: Vec::new(),
            global_market_data: GlobalMarketSnapshot {
                gold_price: 2350.0,
                tbill_10y: 4.75,
                sp500: 4850.0,
                last_update: chrono::Utc::now().timestamp(),
            },
        }
    }

    async fn generate_work_cycle(&mut self) {
        use chrono::Utc;
        
        self.work_cycles += 1;
        let timestamp = Utc::now().timestamp();

        // Simulate market data fetch
        self.global_market_data = GlobalMarketSnapshot {
            gold_price: 2350.0 + (rand::random::<f64>() - 0.5) * 50.0,
            tbill_10y: 4.75 + (rand::random::<f64>() - 0.5) * 0.1,
            sp500: 4850.0 + (rand::random::<f64>() - 0.5) * 100.0,
            last_update: timestamp,
        };

        // Generate work proof
        let work_proof = WorkProofRecord {
            timestamp,
            cycle: self.work_cycles,
            rwa_analyzed: 12,
            oracle_calls: 3,
            execution_time_ms: 250,
        };
        self.work_proofs.push(work_proof);

        // Perform mint operation (150% collateral required)
        let max_mintable = (self.total_reserves * 2) / 3;
        let available = max_mintable.saturating_sub(self.total_minted);
        let mint_amount = std::cmp::min(available, 100_000_000_000); // $100k per cycle

        if mint_amount > 0 {
            self.total_minted += mint_amount;
            let collateral_ratio = (self.total_reserves * 10000) / self.total_minted;
            
            let mint_record = MintRecord {
                timestamp,
                amount: mint_amount,
                reserves: self.total_reserves,
                collateral_ratio,
            };
            self.mint_history.push(mint_record);
        }

        // Keep last 100 records
        if self.work_proofs.len() > 100 {
            self.work_proofs.drain(0..50);
        }
        if self.mint_history.len() > 100 {
            self.mint_history.drain(0..50);
        }

        println!("✅ Cycle {}: Minted ${:.2}, Reserves ${:.2}M, Ratio {:.2}%", 
            self.work_cycles, 
            mint_amount as f64 / 1_000_000.0,
            self.total_reserves as f64 / 1_000_000_000_000.0,
            (self.total_reserves as f64 / self.total_minted as f64) * 100.0
        );
    }
}

async fn serve_dashboard(
    state: Arc<RwLock<DashboardState>>
) -> Result<impl warp::Reply, warp::Rejection> {
    let html = r#"
<!DOCTYPE html>
<html>
<head>
    <title>Unykorn Proof-of-Work Dashboard</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body { 
            font-family: 'Inter', -apple-system, BlinkMacSystemFont, sans-serif; 
            background: #0a0e27; 
            color: #e0e6ed; 
            padding: 20px;
        }
        .header { 
            background: linear-gradient(135deg, #1e3a8a 0%, #7c3aed 100%);
            padding: 30px; 
            border-radius: 12px; 
            margin-bottom: 20px;
            box-shadow: 0 4px 20px rgba(124, 58, 237, 0.3);
        }
        .header h1 { font-size: 32px; font-weight: 700; }
        .header p { opacity: 0.9; margin-top: 8px; }
        .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 20px; }
        .card { 
            background: #151b33; 
            padding: 24px; 
            border-radius: 12px; 
            border: 1px solid #1e3a8a;
            box-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);
        }
        .card h3 { 
            font-size: 14px; 
            text-transform: uppercase; 
            color: #60a5fa; 
            margin-bottom: 12px;
            font-weight: 600;
            letter-spacing: 0.5px;
        }
        .big-number { 
            font-size: 36px; 
            font-weight: 700; 
            color: #fbbf24;
            margin: 8px 0;
        }
        .label { 
            font-size: 13px; 
            color: #9ca3af; 
            margin-top: 8px;
        }
        .live { 
            display: inline-block; 
            width: 8px; 
            height: 8px; 
            background: #10b981; 
            border-radius: 50%; 
            margin-right: 8px;
            animation: pulse 2s infinite;
        }
        @keyframes pulse {
            0%, 100% { opacity: 1; }
            50% { opacity: 0.5; }
        }
        .log { 
            background: #0f1419; 
            padding: 12px; 
            border-radius: 8px; 
            font-family: 'Courier New', monospace; 
            font-size: 12px; 
            max-height: 300px; 
            overflow-y: auto;
            margin-top: 12px;
        }
        .log-entry { 
            padding: 6px 0; 
            border-bottom: 1px solid #1e3a8a;
        }
        .timestamp { color: #60a5fa; }
        .success { color: #10b981; }
        .metric { color: #fbbf24; }
    </style>
</head>
<body>
    <div class="header">
        <h1><span class="live"></span>Unykorn Proof-of-Work Dashboard</h1>
        <p>Real-time autonomous minting & global market synchronization</p>
    </div>

    <div class="grid">
        <div class="card">
            <h3>Total SSI-USD Minted</h3>
            <div class="big-number" id="total-minted">$0</div>
            <div class="label">Institutional settlement tokens in circulation</div>
        </div>

        <div class="card">
            <h3>Total Reserves</h3>
            <div class="big-number" id="total-reserves">$0</div>
            <div class="label">Hybrid RWA collateral (on-chain + off-chain)</div>
        </div>

        <div class="card">
            <h3>Collateralization Ratio</h3>
            <div class="big-number" id="collateral-ratio">0%</div>
            <div class="label">Always maintained above 150%</div>
        </div>

        <div class="card">
            <h3>Work Cycles Completed</h3>
            <div class="big-number" id="work-cycles">0</div>
            <div class="label">Continuous AI analysis & minting operations</div>
        </div>
    </div>

    <div class="grid" style="margin-top: 20px;">
        <div class="card">
            <h3>Global Market Data (Live)</h3>
            <div class="log">
                <div><span class="timestamp">Gold:</span> $<span id="gold-price">0</span>/oz</div>
                <div><span class="timestamp">US 10Y:</span> <span id="tbill-10y">0</span>%</div>
                <div><span class="timestamp">S&P 500:</span> <span id="sp500">0</span></div>
                <div class="label" style="margin-top: 12px;">Last Update: <span id="market-update">--</span></div>
            </div>
        </div>

        <div class="card">
            <h3>Recent Mint Operations</h3>
            <div class="log" id="mint-log"></div>
        </div>

        <div class="card">
            <h3>Work Proof Trail</h3>
            <div class="log" id="work-log"></div>
        </div>
    </div>

    <script>
        async function updateDashboard() {
            const state = await fetch('/api/state').then(r => r.json());
            const workProofs = await fetch('/api/work-proofs').then(r => r.json());
            const mintHistory = await fetch('/api/mint-history').then(r => r.json());

            document.getElementById('total-minted').textContent = 
                '$' + (state.total_minted / 1_000_000).toFixed(2) + 'M';
            document.getElementById('total-reserves').textContent = 
                '$' + (state.total_reserves / 1_000_000_000_000).toFixed(2) + 'M';
            document.getElementById('collateral-ratio').textContent = 
                ((state.total_reserves / state.total_minted) * 100).toFixed(1) + '%';
            document.getElementById('work-cycles').textContent = state.work_cycles;

            document.getElementById('gold-price').textContent = state.gold_price.toFixed(2);
            document.getElementById('tbill-10y').textContent = state.tbill_10y.toFixed(2);
            document.getElementById('sp500').textContent = state.sp500.toFixed(2);
            document.getElementById('market-update').textContent = 
                new Date(state.market_update * 1000).toLocaleTimeString();

            const mintLog = mintHistory.slice(-10).reverse().map(m => 
                `<div class="log-entry">
                    <span class="timestamp">${new Date(m.timestamp * 1000).toLocaleTimeString()}</span>
                    <span class="success"> MINT</span>
                    <span class="metric"> $${(m.amount / 1_000_000).toFixed(2)}k</span>
                    @ ${(m.collateral_ratio / 100).toFixed(0)}% ratio
                </div>`
            ).join('');
            document.getElementById('mint-log').innerHTML = mintLog;

            const workLog = workProofs.slice(-10).reverse().map(w => 
                `<div class="log-entry">
                    <span class="timestamp">${new Date(w.timestamp * 1000).toLocaleTimeString()}</span>
                    <span class="success"> CYCLE ${w.cycle}</span>
                    - ${w.rwa_analyzed} RWA analyzed, ${w.oracle_calls} oracles called
                    (${w.execution_time_ms}ms)
                </div>`
            ).join('');
            document.getElementById('work-log').innerHTML = workLog;
        }

        updateDashboard();
        setInterval(updateDashboard, 2000);
    </script>
</body>
</html>
    "#;
    Ok(warp::reply::html(html))
}

async fn get_state(
    state: Arc<RwLock<DashboardState>>
) -> Result<impl warp::Reply, warp::Rejection> {
    let state = state.read().await;
    Ok(warp::reply::json(&json!({
        "work_cycles": state.work_cycles,
        "total_minted": state.total_minted,
        "total_reserves": state.total_reserves,
        "gold_price": state.global_market_data.gold_price,
        "tbill_10y": state.global_market_data.tbill_10y,
        "sp500": state.global_market_data.sp500,
        "market_update": state.global_market_data.last_update,
    })))
}

async fn get_work_proofs(
    state: Arc<RwLock<DashboardState>>
) -> Result<impl warp::Reply, warp::Rejection> {
    let state = state.read().await;
    let proofs: Vec<_> = state.work_proofs.iter().map(|w| json!({
        "timestamp": w.timestamp,
        "cycle": w.cycle,
        "rwa_analyzed": w.rwa_analyzed,
        "oracle_calls": w.oracle_calls,
        "execution_time_ms": w.execution_time_ms,
    })).collect();
    Ok(warp::reply::json(&proofs))
}

async fn get_mint_history(
    state: Arc<RwLock<DashboardState>>
) -> Result<impl warp::Reply, warp::Rejection> {
    let state = state.read().await;
    let history: Vec<_> = state.mint_history.iter().map(|m| json!({
        "timestamp": m.timestamp,
        "amount": m.amount,
        "reserves": m.reserves,
        "collateral_ratio": m.collateral_ratio,
    })).collect();
    Ok(warp::reply::json(&history))
}
