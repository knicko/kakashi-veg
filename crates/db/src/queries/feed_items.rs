use crate::Database;
use kakashi_types::FeedItem;
use libsql::params;

impl Database {
    pub async fn insert_feed_item(&self, item: &FeedItem) -> crate::Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO feed_items
             (id, feedId, ticker, coinName, amount, marketCap, wallet, walletAge,
              dormantTime, fundingSource, contract, txLink, condition, timestamp,
              isFirstMention, coinAge, conditionDesc, chatName)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            params![
                item.id.clone(),
                item.feed_id.clone(),
                item.ticker.clone(),
                item.coin_name.clone(),
                item.amount,
                item.market_cap.clone(),
                item.wallet.clone(),
                item.wallet_age.clone(),
                item.dormant_time.clone(),
                item.funding_source.clone(),
                item.contract.clone(),
                item.tx_link.clone(),
                item.condition,
                item.timestamp.clone(),
                item.is_first_mention as i32,
                item.coin_age.clone(),
                item.condition_desc.clone(),
                item.chat_name.clone(),
            ],
        ).await?;
        Ok(())
    }
}
