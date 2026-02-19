use libsql::{Builder, Connection, Database as LibsqlDb};
use std::path::Path;

pub mod models;
pub mod narrative;
pub mod queries;

pub use narrative::NarrativeReader;

pub type Result<T> = std::result::Result<T, libsql::Error>;

pub struct Database {
    pub db: LibsqlDb,
    pub conn: Connection,
}

impl Database {
    pub async fn open(path: &Path) -> Result<Self> {
        let path_str = path.to_string_lossy();
        let db = Builder::new_local(&*path_str).build().await?;
        let conn = db.connect()?;
        let database = Self { db, conn };
        database.create_tables().await?;
        Ok(database)
    }

    pub async fn open_in_memory() -> Result<Self> {
        let db = Builder::new_local(":memory:").build().await?;
        let conn = db.connect()?;
        let database = Self { db, conn };
        database.create_tables().await?;
        Ok(database)
    }

    async fn create_tables(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS feed_items (
                id TEXT PRIMARY KEY,
                feedId TEXT,
                ticker TEXT,
                coinName TEXT,
                amount REAL,
                marketCap TEXT,
                wallet TEXT,
                walletAge TEXT,
                dormantTime TEXT,
                fundingSource TEXT,
                contract TEXT,
                txLink TEXT,
                condition INTEGER,
                timestamp TEXT,
                isFirstMention INTEGER DEFAULT 0,
                createdAt TEXT DEFAULT (datetime('now')),
                coinAge TEXT,
                conditionDesc TEXT,
                chatName TEXT
            );

            CREATE INDEX IF NOT EXISTS idx_feed_items_contract ON feed_items(contract);
            CREATE INDEX IF NOT EXISTS idx_feed_items_feedId_contract ON feed_items(feedId, contract);

            CREATE TABLE IF NOT EXISTS wallet_cache (
                address TEXT PRIMARY KEY,
                first_seen INTEGER,
                last_swap INTEGER,
                total_swaps INTEGER,
                funded_by TEXT
            );

            CREATE TABLE IF NOT EXISTS wallet_analysis_cache (
                address TEXT PRIMARY KEY,
                analysis TEXT,
                cached_at INTEGER
            );

            CREATE TABLE IF NOT EXISTS token_names_cache (
                mint TEXT PRIMARY KEY,
                symbol TEXT,
                name TEXT
            );

            CREATE TABLE IF NOT EXISTS token_holders_cache (
                contract TEXT PRIMARY KEY,
                holders_json TEXT,
                symbol TEXT,
                total_supply REAL,
                status TEXT DEFAULT 'loading',
                loaded_count INTEGER DEFAULT 0,
                total_count INTEGER DEFAULT 0,
                cached_at INTEGER
            );

            CREATE TABLE IF NOT EXISTS user_feed_configs (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                name TEXT NOT NULL,
                color TEXT NOT NULL DEFAULT '#ffffff',
                source TEXT NOT NULL DEFAULT 'all',
                conditions TEXT NOT NULL DEFAULT '{}',
                sound_id TEXT,
                created_at TEXT DEFAULT (datetime('now')),
                updated_at TEXT DEFAULT (datetime('now'))
            );
            CREATE INDEX IF NOT EXISTS idx_user_feed_configs_user ON user_feed_configs(user_id);

            CREATE TABLE IF NOT EXISTS user_layouts (
                user_id TEXT PRIMARY KEY,
                layout_json TEXT NOT NULL DEFAULT '{}',
                updated_at TEXT DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS wallets (
                id TEXT PRIMARY KEY,
                userId TEXT,
                address TEXT,
                label TEXT,
                notes TEXT,
                tags TEXT DEFAULT '[]',
                createdAt TEXT DEFAULT (datetime('now')),
                updatedAt TEXT DEFAULT (datetime('now'))
            );
            CREATE INDEX IF NOT EXISTS idx_wallets_userId ON wallets(userId);

            CREATE TABLE IF NOT EXISTS wallet_groups (
                id TEXT PRIMARY KEY,
                userId TEXT,
                name TEXT,
                description TEXT DEFAULT '',
                created_at TEXT DEFAULT (datetime('now')),
                updated_at TEXT DEFAULT (datetime('now'))
            );
            CREATE INDEX IF NOT EXISTS idx_wallet_groups_userId ON wallet_groups(userId);

            CREATE TABLE IF NOT EXISTS wallet_group_members (
                group_id TEXT,
                address TEXT,
                added_at TEXT DEFAULT (datetime('now')),
                PRIMARY KEY (group_id, address)
            );

            CREATE TABLE IF NOT EXISTS token_scrapes (
                id TEXT PRIMARY KEY,
                userId TEXT,
                contract TEXT,
                token_symbol TEXT,
                status TEXT DEFAULT 'pending',
                wallet_count INTEGER DEFAULT 0,
                analyzed_count INTEGER DEFAULT 0,
                error_message TEXT,
                created_at TEXT DEFAULT (datetime('now')),
                updated_at TEXT DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS scraped_wallets (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                scrape_id TEXT,
                address TEXT,
                buy_volume_usd REAL DEFAULT 0,
                sell_volume_usd REAL DEFAULT 0,
                buy_count INTEGER DEFAULT 0,
                sell_count INTEGER DEFAULT 0,
                first_interaction TEXT,
                last_interaction TEXT,
                analysis_status TEXT DEFAULT 'pending',
                UNIQUE(scrape_id, address)
            );

            CREATE TABLE IF NOT EXISTS user_presets (
                id TEXT PRIMARY KEY,
                userId TEXT,
                name TEXT,
                source TEXT DEFAULT 'all',
                color TEXT DEFAULT '#ffffff',
                conditions TEXT DEFAULT '{}',
                description TEXT DEFAULT '',
                created_at TEXT DEFAULT (datetime('now'))
            );
            CREATE INDEX IF NOT EXISTS idx_user_presets_userId ON user_presets(userId);

            CREATE TABLE IF NOT EXISTS search_history (
                id TEXT PRIMARY KEY,
                userId TEXT,
                contract TEXT,
                symbol TEXT,
                searched_at TEXT DEFAULT (datetime('now')),
                UNIQUE(userId, contract)
            );

            CREATE TABLE IF NOT EXISTS trade_pages (
                id TEXT PRIMARY KEY,
                userId TEXT,
                name TEXT,
                layout TEXT DEFAULT '{}',
                updated_at TEXT DEFAULT (datetime('now'))
            );
            CREATE INDEX IF NOT EXISTS idx_trade_pages_userId ON trade_pages(userId);

            CREATE TABLE IF NOT EXISTS backtest_results (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                run_at TEXT DEFAULT (datetime('now')),
                movers_json TEXT,
                total_processed INTEGER DEFAULT 0,
                total_skipped INTEGER DEFAULT 0
            );
            "
        ).await?;
        Ok(())
    }
}
