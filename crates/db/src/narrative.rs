use kakashi_types::{
    NarrativeSource, PipelineNarrative, PipelineAlert, PipelineBriefing,
    PipelineAuthorSignal, PipelineDataPoint, PipelineAlertOutcome,
    TopicTimeBucket, TopicTimeSeries,
};
use libsql::{Builder, Connection, Database, Value};
use std::path::Path;

pub type Result<T> = std::result::Result<T, libsql::Error>;

/// Read-only client for the Narrative Pipeline's SQLite database.
pub struct NarrativeReader {
    db: Database,
    conn: Connection,
}

impl NarrativeReader {
    pub async fn open(path: &Path) -> Result<Self> {
        let path_str = path.to_string_lossy();
        let db = if let (Ok(url), Ok(token)) = (
            std::env::var("TURSO_DATABASE_URL"),
            std::env::var("TURSO_AUTH_TOKEN"),
        ) {
            Builder::new_remote_replica(&*path_str, url, token)
                .sync_interval(std::time::Duration::from_secs(15))
                .build()
                .await?
        } else {
            Builder::new_local(&*path_str).build().await?
        };
        let conn = db.connect()?;
        Ok(Self { db, conn })
    }

    pub async fn sync(&self) -> Result<()> {
        let _ = self.db.sync().await;
        Ok(())
    }

    pub async fn top_narratives(&self, limit: u32) -> Result<Vec<PipelineNarrative>> {
        let mut rows = self.conn.query(
            "SELECT id, label, keywords, score, velocity, volume, sources, first_seen, last_seen, sample_texts
             FROM narratives ORDER BY score DESC LIMIT ?1",
            [limit as i64],
        ).await?;

        let mut results = Vec::new();
        while let Some(row) = rows.next().await? {
            let keywords_json: String = row.get::<String>(2)?;
            let sources_json: String = row.get::<String>(6)?;
            let sample_json: String = row.get::<String>(9)?;

            results.push(PipelineNarrative {
                id: row.get::<String>(0)?,
                label: row.get::<String>(1)?,
                keywords: serde_json::from_str(&keywords_json).unwrap_or_default(),
                score: row.get::<f64>(3)?,
                velocity: row.get::<f64>(4)?,
                volume: row.get::<i64>(5).unwrap_or(0) as u32,
                sources: parse_sources(&sources_json),
                first_seen: row.get::<String>(7)?,
                last_seen: row.get::<String>(8)?,
                sample_texts: serde_json::from_str(&sample_json).unwrap_or_default(),
            });
        }
        Ok(results)
    }

    pub async fn recent_alerts(&self, hours: u32) -> Result<Vec<PipelineAlert>> {
        let offset = format!("-{} hours", hours);
        let mut rows = self.conn.query(
            "SELECT id, label, keywords, breakout_at, trigger
             FROM narrative_history
             WHERE breakout_at >= datetime('now', ?1)
             ORDER BY breakout_at DESC",
            [Value::Text(offset)],
        ).await?;

        let mut results = Vec::new();
        while let Some(row) = rows.next().await? {
            let keywords_json: String = row.get::<String>(2)?;
            results.push(PipelineAlert {
                id: row.get::<String>(0)?,
                label: row.get::<String>(1)?,
                keywords: serde_json::from_str(&keywords_json).unwrap_or_default(),
                breakout_at: row.get::<String>(3)?,
                trigger: row.get::<String>(4)?,
            });
        }
        Ok(results)
    }

    pub async fn recent_briefings(&self, limit: u32) -> Result<Vec<PipelineBriefing>> {
        let mut rows = self.conn.query(
            "SELECT id, topic, trigger, briefing, created_at
             FROM briefings ORDER BY created_at DESC LIMIT ?1",
            [limit as i64],
        ).await?;

        let mut results = Vec::new();
        while let Some(row) = rows.next().await? {
            results.push(PipelineBriefing {
                id: row.get::<String>(0)?,
                topic: row.get::<String>(1)?,
                trigger: row.get::<String>(2)?,
                briefing: row.get::<String>(3)?,
                created_at: row.get::<String>(4)?,
            });
        }
        Ok(results)
    }

    pub async fn author_signals(&self, limit: u32) -> Result<Vec<PipelineAuthorSignal>> {
        let mut rows = self.conn.query(
            "SELECT author, source, topics_called_early, total_topics, avg_lead_hours, hit_rate, early_signal, updated_at
             FROM author_signals ORDER BY early_signal DESC LIMIT ?1",
            [limit as i64],
        ).await?;

        let mut results = Vec::new();
        while let Some(row) = rows.next().await? {
            let source_str: String = row.get::<String>(1)?;
            results.push(PipelineAuthorSignal {
                author: row.get::<String>(0)?,
                source: parse_source(&source_str),
                topics_called_early: row.get::<i64>(2).unwrap_or(0) as u32,
                total_topics: row.get::<i64>(3).unwrap_or(0) as u32,
                avg_lead_hours: row.get::<f64>(4)?,
                hit_rate: row.get::<f64>(5)?,
                early_signal: row.get::<f64>(6)?,
                updated_at: row.get::<String>(7)?,
            });
        }
        Ok(results)
    }

    pub async fn recent_data_points(&self, limit: u32) -> Result<Vec<PipelineDataPoint>> {
        // Try with engagement columns first, fall back to basic query if columns don't exist
        let result = self.conn.query(
            "SELECT id, text, source, author, channel, timestamp, url, likes, retweets, replies, views, followers
             FROM data_points ORDER BY timestamp DESC LIMIT ?1",
            [limit as i64],
        ).await;

        match result {
            Ok(mut rows) => {
                let mut results = Vec::new();
                while let Some(row) = rows.next().await? {
                    let source_str: String = row.get::<String>(2)?;
                    results.push(PipelineDataPoint {
                        id: row.get::<String>(0)?,
                        text: row.get::<String>(1)?,
                        source: parse_source(&source_str),
                        author: row.get::<String>(3)?,
                        channel: row.get::<String>(4)?,
                        timestamp: row.get::<String>(5)?,
                        url: row.get::<Option<String>>(6)?,
                        likes: row.get::<Option<i64>>(7)?.map(|v| v as u32),
                        retweets: row.get::<Option<i64>>(8)?.map(|v| v as u32),
                        replies: row.get::<Option<i64>>(9)?.map(|v| v as u32),
                        views: row.get::<Option<i64>>(10)?.map(|v| v as u64),
                        followers: row.get::<Option<i64>>(11)?.map(|v| v as u32),
                    });
                }
                Ok(results)
            }
            Err(_) => {
                // Engagement columns don't exist yet — use basic query
                let mut rows = self.conn.query(
                    "SELECT id, text, source, author, channel, timestamp, url
                     FROM data_points ORDER BY timestamp DESC LIMIT ?1",
                    [limit as i64],
                ).await?;
                let mut results = Vec::new();
                while let Some(row) = rows.next().await? {
                    let source_str: String = row.get::<String>(2)?;
                    results.push(PipelineDataPoint {
                        id: row.get::<String>(0)?,
                        text: row.get::<String>(1)?,
                        source: parse_source(&source_str),
                        author: row.get::<String>(3)?,
                        channel: row.get::<String>(4)?,
                        timestamp: row.get::<String>(5)?,
                        url: row.get::<Option<String>>(6)?,
                        likes: None,
                        retweets: None,
                        replies: None,
                        views: None,
                        followers: None,
                    });
                }
                Ok(results)
            }
        }
    }

    pub async fn recent_outcomes(&self, limit: u32) -> Result<Vec<PipelineAlertOutcome>> {
        let mut rows = self.conn.query(
            "SELECT id, alert_topic, alert_trigger, keywords, pipeline_first_seen,
                    google_trends_spike, google_trends_peak, price_move_time,
                    price_move_pct, price_ticker, lead_hours_google, lead_hours_price,
                    validated, created_at
             FROM alert_outcomes ORDER BY created_at DESC LIMIT ?1",
            [limit as i64],
        ).await?;

        let mut results = Vec::new();
        while let Some(row) = rows.next().await? {
            let keywords_json: String = row.get::<String>(3)?;
            results.push(PipelineAlertOutcome {
                id: row.get::<String>(0)?,
                alert_topic: row.get::<String>(1)?,
                alert_trigger: row.get::<String>(2)?,
                keywords: serde_json::from_str(&keywords_json).unwrap_or_default(),
                pipeline_first_seen: row.get::<String>(4)?,
                google_trends_spike: row.get::<Option<String>>(5)?,
                google_trends_peak: row.get::<Option<i64>>(6)?.map(|v| v as u32),
                price_move_time: row.get::<Option<String>>(7)?,
                price_move_pct: row.get::<Option<f64>>(8)?,
                price_ticker: row.get::<Option<String>>(9)?,
                lead_hours_google: row.get::<Option<f64>>(10)?,
                lead_hours_price: row.get::<Option<f64>>(11)?,
                validated: row.get::<i64>(12).unwrap_or(0) != 0,
                created_at: row.get::<String>(13)?,
            });
        }
        Ok(results)
    }

    /// Aggregate data_points into hourly buckets for each topic (by keyword match).
    pub async fn topic_time_series(
        &self,
        topics: &[(String, Vec<String>)],
        days: u32,
    ) -> Result<Vec<TopicTimeSeries>> {
        let mut results = Vec::with_capacity(topics.len());

        for (label, keywords) in topics {
            let mut like_patterns: Vec<String> = Vec::new();
            like_patterns.push(format!("%{}%", label.to_lowercase()));
            for kw in keywords {
                like_patterns.push(format!("%{}%", kw.to_lowercase()));
            }

            let placeholders: Vec<String> = like_patterns.iter().enumerate()
                .map(|(i, _)| format!("LOWER(text) LIKE ?{}", i + 1))
                .collect();

            let sql = format!(
                "SELECT strftime('%Y-%m-%d %H:00', timestamp) AS hour_bucket, \
                        COUNT(*) AS cnt \
                 FROM data_points \
                 WHERE ({}) \
                   AND timestamp >= datetime('now', '-{} days') \
                 GROUP BY hour_bucket \
                 ORDER BY hour_bucket",
                placeholders.join(" OR "),
                days,
            );

            let params: Vec<Value> = like_patterns.into_iter()
                .map(|p| Value::Text(p))
                .collect();

            let mut rows = self.conn.query(&sql, params).await?;
            let mut buckets = Vec::new();
            while let Some(row) = rows.next().await? {
                let hour: String = row.get::<String>(0)?;
                let count: i64 = row.get::<i64>(1)?;
                let epoch = chrono::NaiveDateTime::parse_from_str(&hour, "%Y-%m-%d %H:%M")
                    .map(|ndt| ndt.and_utc().timestamp() as f64)
                    .unwrap_or(0.0);
                buckets.push(TopicTimeBucket {
                    hour,
                    epoch_secs: epoch,
                    count: count as u32,
                });
            }

            results.push(TopicTimeSeries {
                label: label.clone(),
                buckets,
            });
        }

        Ok(results)
    }
}

fn parse_source(s: &str) -> NarrativeSource {
    match s.to_lowercase().as_str() {
        "telegram" => NarrativeSource::Telegram,
        "twitter" => NarrativeSource::Twitter,
        _ => NarrativeSource::Mock,
    }
}

fn parse_sources(json: &str) -> Vec<NarrativeSource> {
    let strings: Vec<String> = serde_json::from_str(json).unwrap_or_default();
    strings.iter().map(|s| parse_source(s)).collect()
}
