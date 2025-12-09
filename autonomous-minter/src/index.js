const axios = require('axios');
const fs = require('fs').promises;
const path = require('path');
const { v4: uuidv4 } = require('uuid');

// Configuration
const BLOCKCHAIN_API = process.env.BLOCKCHAIN_API || 'http://localhost:3030';
const IPFS_ROOT_CID = process.env.IPFS_ROOT_CID || 'QmYL5SxGZu8DMUvYPe1JXumA6TJjo9G9jv85AwK5k4nYS7';
const MINT_INTERVAL_SECONDS = parseInt(process.env.MINT_INTERVAL_SECONDS) || 10;
const OUTPUT_DIR = '/output';
const LOG_FILE = path.join(OUTPUT_DIR, 'blockchain-log.jsonl');

const USS_STANDARDS = [
    { id: 'USS-1', name: 'Fungible Asset Standard', type: 'token', description: 'Native fungible assets with compliance' },
    { id: 'USS-2', name: 'Identity Object Standard', type: 'nft', description: 'Sovereign identity credentials' },
    { id: 'USS-11', name: 'Vault-Bound Account Standard', type: 'account', description: 'Multi-asset programmable vaults' },
    { id: 'USS-20', name: 'TLD Authority Standard', type: 'registry', description: 'Top-level domain management' },
    { id: 'USS-21', name: 'Subdomain Registry Standard', type: 'registry', description: 'Subdomain minting and ownership' },
    { id: 'USS-30', name: 'Compliance Engine Standard', type: 'compliance', description: 'KYC/AML/sanctions enforcement' },
    { id: 'USS-31', name: 'Proof-of-Asset Oracle Standard', type: 'oracle', description: 'Real-world asset attestations' },
    { id: 'USS-32', name: 'AI Policy Standard', type: 'ai', description: 'Reinforcement learning governance' }
];

let mintCount = 0;

async function getBlockchainStatus() {
    try {
        const response = await axios.get(`${BLOCKCHAIN_API}/status`, { timeout: 3000 });
        return response.data;
    } catch (error) {
        console.warn(`[⚠] Blockchain API unavailable: ${error.message}`);
        return null;
    }
}

async function generateUSSMetadata(standard, blockHeight) {
    const timestamp = new Date().toISOString();
    const mintId = uuidv4();

    return {
        uss_id: standard.id,
        uss_name: standard.name,
        uss_type: standard.type,
        description: standard.description,
        mint_id: mintId,
        blockchain: {
            chain_id: 8810,
            block_height: blockHeight || 0,
            timestamp: timestamp
        },
        ipfs: {
            root_cid: IPFS_ROOT_CID,
            manifest_path: `${IPFS_ROOT_CID}/UNYKORN-IP-MANIFEST.json`
        },
        proof: {
            mint_number: mintCount + 1,
            autonomous: true,
            ai_generated: true
        }
    };
}

async function mintUSS(standard) {
    console.log(`[🔨] Minting ${standard.id}: ${standard.name}...`);

    const status = await getBlockchainStatus();
    const blockHeight = status?.block_height || 0;

    const metadata = await generateUSSMetadata(standard, blockHeight);
    
    // Save to file
    const filename = `${standard.id}_${metadata.mint_id.substring(0, 8)}.json`;
    const filepath = path.join(OUTPUT_DIR, filename);
    
    await fs.writeFile(filepath, JSON.stringify(metadata, null, 2));
    console.log(`[✓] Saved: ${filename}`);

    // Log to blockchain log
    const logEntry = {
        timestamp: metadata.blockchain.timestamp,
        block_height: blockHeight,
        uss_id: standard.id,
        mint_id: metadata.mint_id,
        type: 'uss_mint',
        file: filename
    };

    await fs.appendFile(LOG_FILE, JSON.stringify(logEntry) + '\n');

    mintCount++;

    // Generate proof batch every 8 mints
    if (mintCount % 8 === 0) {
        await generateProofBatch();
    }
}

async function generateProofBatch() {
    console.log(`[📋] Generating proof-of-existence batch (mint ${mintCount})...`);

    const proof = {
        batch_id: uuidv4(),
        timestamp: new Date().toISOString(),
        total_mints: mintCount,
        uss_standards: USS_STANDARDS.map(s => s.id),
        ipfs_root: IPFS_ROOT_CID,
        blockchain_chain_id: 8810,
        proof_type: 'autonomous_uss_mint_batch'
    };

    const filename = `proof_batch_${proof.batch_id.substring(0, 8)}.json`;
    const filepath = path.join(OUTPUT_DIR, filename);

    await fs.writeFile(filepath, JSON.stringify(proof, null, 2));
    console.log(`[✓] Proof batch saved: ${filename}`);
}

async function main() {
    console.log('');
    console.log('═══════════════════════════════════════════════════════════');
    console.log('   🤖 AUTONOMOUS USS MINTING ENGINE - AI-DRIVEN');
    console.log('═══════════════════════════════════════════════════════════');
    console.log('');
    console.log(`[✓] Blockchain API: ${BLOCKCHAIN_API}`);
    console.log(`[✓] IPFS Root: ${IPFS_ROOT_CID}`);
    console.log(`[✓] Mint Interval: ${MINT_INTERVAL_SECONDS} seconds`);
    console.log(`[✓] Output Directory: ${OUTPUT_DIR}`);
    console.log('');

    // Create output directory if it doesn't exist
    try {
        await fs.mkdir(OUTPUT_DIR, { recursive: true });
    } catch (error) {
        // Directory already exists
    }

    console.log('[🚀] Starting autonomous minting loop...\n');

    // Continuous minting loop
    while (true) {
        for (const standard of USS_STANDARDS) {
            try {
                await mintUSS(standard);
            } catch (error) {
                console.error(`[❌] Error minting ${standard.id}: ${error.message}`);
            }
        }

        console.log(`\n[💤] Waiting ${MINT_INTERVAL_SECONDS} seconds before next cycle...\n`);
        await new Promise(resolve => setTimeout(resolve, MINT_INTERVAL_SECONDS * 1000));
    }
}

// Handle graceful shutdown
process.on('SIGTERM', () => {
    console.log('\n[🛑] Received SIGTERM, shutting down gracefully...');
    console.log(`[📊] Total mints: ${mintCount}`);
    process.exit(0);
});

process.on('SIGINT', () => {
    console.log('\n[🛑] Received SIGINT, shutting down gracefully...');
    console.log(`[📊] Total mints: ${mintCount}`);
    process.exit(0);
});

main().catch(error => {
    console.error('[💥] Fatal error:', error);
    process.exit(1);
});
