import express from 'express';
import cors from 'cors';
import pg from 'pg';

const { Pool } = pg;

const app = express();
const PORT = 3002;

// Database connection
const pool = new Pool({
  connectionString: 'postgresql://unykorn:dev_password@localhost:5432/unykorn_indexer',
  max: 20,
  idleTimeoutMillis: 30000,
  connectionTimeoutMillis: 2000,
});

// Middleware
app.use(cors({
  origin: '*',
  methods: ['GET', 'POST', 'OPTIONS'],
  allowedHeaders: ['Content-Type', 'Authorization'],
  credentials: false
}));
app.use(express.json());

// Authentication middleware
const AUTH_TOKEN = process.env.DB_PROXY_TOKEN || 'unykorn_secure_token_2025';

function authenticate(req, res, next) {
  const token = req.headers['authorization']?.replace('Bearer ', '');
  if (token !== AUTH_TOKEN) {
    return res.status(401).json({ error: 'Unauthorized' });
  }
  next();
}

// Health check
app.get('/health', (req, res) => {
  res.json({ status: 'ok', timestamp: new Date().toISOString() });
});

// Query endpoint
app.post('/query', authenticate, async (req, res) => {
  try {
    const { query, params = [] } = req.body;
    
    if (!query) {
      return res.status(400).json({ error: 'Query is required' });
    }

    const result = await pool.query(query, params);
    
    res.json({
      success: true,
      rows: result.rows,
      rowCount: result.rowCount,
    });
  } catch (error) {
    console.error('Query error:', error);
    res.status(500).json({
      success: false,
      error: error.message,
    });
  }
});

// Start server
app.listen(PORT, () => {
  console.log(`✅ Database proxy running on http://localhost:${PORT}`);
  console.log(`🔒 Auth token: ${AUTH_TOKEN}`);
  console.log(`📡 Ready to proxy queries to PostgreSQL`);
});
