mod bridge;
mod state;
mod theme;
mod ui;

use bridge::Bridge;
use kakashi_db::Database;
use kakashi_server::{ServerState, SharedServerState, build_router};
use std::sync::Arc;
use tokio::sync::{Mutex, broadcast, mpsc};

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("kakashi_veg=debug,info")
        .init();

    tracing::info!("Starting Kakashi-Veg");

    let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");

    // Communication channels
    let (feed_tx, _feed_rx) = broadcast::channel::<kakashi_types::FeedItem>(256);
    let (tg_tx, _tg_rx) = broadcast::channel::<bridge::TelegramMessage>(256);
    let (event_tx, event_rx) = mpsc::unbounded_channel::<bridge::BackendEvent>();
    let (command_tx, mut command_rx) = mpsc::unbounded_channel::<bridge::UiCommand>();

    // Open database
    let db_path = dirs::data_local_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("kakashi")
        .join("data.db");
    std::fs::create_dir_all(db_path.parent().unwrap()).ok();
    let db = rt.block_on(Database::open(&db_path)).expect("Failed to open database");
    tracing::info!("Database opened at {:?}", db_path);

    // Server state
    let server_state: SharedServerState = Arc::new(ServerState {
        db: Mutex::new(db),
        feed_tx: feed_tx.clone(),
    });

    // Feed broadcast listener
    let event_tx_feed = event_tx.clone();
    let mut feed_rx = feed_tx.subscribe();

    // Start axum server with telegram batch route
    let server_state_clone = server_state.clone();
    let tg_tx_route = tg_tx.clone();
    rt.spawn(async move {
        let base_router = build_router(server_state_clone);

        // Add telegram message batch endpoint
        let router = base_router
            .route("/api/hot/messages/batch", axum::routing::post(telegram_batch_handler))
            .layer(axum::Extension(tg_tx_route));

        let listener = tokio::net::TcpListener::bind("127.0.0.1:3001")
            .await
            .expect("Failed to bind port 3001");
        tracing::info!("axum server listening on http://127.0.0.1:3001");
        axum::serve(listener, router).await.expect("Server error");
    });

    // Feed item listener
    rt.spawn(async move {
        loop {
            match feed_rx.recv().await {
                Ok(item) => {
                    let _ = event_tx_feed.send(bridge::BackendEvent::FeedItemReceived(item));
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!("Feed listener lagged, missed {} items", n);
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // Telegram message listener
    let event_tx_tg = event_tx.clone();
    let mut tg_rx = tg_tx.subscribe();
    rt.spawn(async move {
        loop {
            match tg_rx.recv().await {
                Ok(msg) => {
                    let _ = event_tx_tg.send(bridge::BackendEvent::TelegramMessageReceived(msg));
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!("Telegram listener lagged, missed {} messages", n);
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // UI command handler (AI streaming)
    let event_tx_cmd = event_tx.clone();
    let cancel_notify = Arc::new(tokio::sync::Notify::new());
    let cancel_notify_cmd = cancel_notify.clone();
    rt.spawn(async move {
        let api_key = std::env::var("ANTHROPIC_API_KEY").ok();

        while let Some(cmd) = command_rx.recv().await {
            match cmd {
                bridge::UiCommand::Noop => {}
                bridge::UiCommand::AiCancel => {
                    cancel_notify_cmd.notify_one();
                }
                bridge::UiCommand::AiQuery { user_message, system_prompt, history } => {
                    let Some(ref key) = api_key else {
                        let _ = event_tx_cmd.send(bridge::BackendEvent::AiStreamError(
                            "ANTHROPIC_API_KEY not set. Set this environment variable and restart.".into()
                        ));
                        continue;
                    };

                    let key = key.clone();
                    let tx = event_tx_cmd.clone();
                    let cancel = cancel_notify_cmd.clone();

                    tokio::spawn(async move {
                        let mut messages: Vec<kakashi_external::anthropic::Message> = history
                            .iter()
                            .map(|(role, content)| kakashi_external::anthropic::Message {
                                role: if role == "user" {
                                    kakashi_external::anthropic::Role::User
                                } else {
                                    kakashi_external::anthropic::Role::Assistant
                                },
                                content: content.clone(),
                            })
                            .collect();

                        messages.push(kakashi_external::anthropic::Message {
                            role: kakashi_external::anthropic::Role::User,
                            content: user_message,
                        });

                        let request = kakashi_external::anthropic::MessagesRequest {
                            model: "claude-haiku-4-5-20251001".to_string(),
                            max_tokens: 2048,
                            system: system_prompt,
                            messages,
                            stream: true,
                        };

                        let (stream_tx, mut stream_rx) = tokio::sync::mpsc::unbounded_channel();

                        let stream_handle = tokio::spawn(
                            kakashi_external::anthropic::stream_message(
                                key.clone(), request, stream_tx,
                            )
                        );

                        loop {
                            tokio::select! {
                                event = stream_rx.recv() => {
                                    match event {
                                        Some(kakashi_external::anthropic::StreamEvent::Token(text)) => {
                                            let _ = tx.send(bridge::BackendEvent::AiTokenReceived(text));
                                        }
                                        Some(kakashi_external::anthropic::StreamEvent::Done) => {
                                            let _ = tx.send(bridge::BackendEvent::AiStreamDone);
                                            break;
                                        }
                                        Some(kakashi_external::anthropic::StreamEvent::Error(e)) => {
                                            let _ = tx.send(bridge::BackendEvent::AiStreamError(e));
                                            break;
                                        }
                                        None => {
                                            let _ = tx.send(bridge::BackendEvent::AiStreamDone);
                                            break;
                                        }
                                    }
                                }
                                _ = cancel.notified() => {
                                    stream_handle.abort();
                                    let _ = tx.send(bridge::BackendEvent::AiStreamDone);
                                    break;
                                }
                            }
                        }
                    });
                }
            }
        }
    });

    // Narrative Pipeline DB polling task
    let event_tx_narrative = event_tx.clone();
    rt.spawn(async move {
        let narrative_db_path = std::env::var("NARRATIVE_DB_PATH")
            .map(std::path::PathBuf::from)
            .ok()
            .and_then(|p| if p.exists() { Some(p) } else { None })
            .unwrap_or_else(|| {
                let home = dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
                let candidates = [
                    std::path::PathBuf::from("data/narrative.db"),
                    std::path::PathBuf::from("../data/narrative.db"),
                    std::path::PathBuf::from("narrative.db"),
                    home.join("Desktop/kakashi/data/narrative.db"),
                    home.join("Desktop/Narrative Pipeline/narrative.db"),
                    dirs::data_local_dir()
                        .unwrap_or_else(|| std::path::PathBuf::from("."))
                        .join("kakashi")
                        .join("narrative.db"),
                ];
                let fallback = candidates[0].clone();
                candidates.into_iter()
                    .find(|p| p.exists())
                    .unwrap_or(fallback)
            });

        tracing::info!("Narrative Pipeline DB path: {:?}", narrative_db_path);

        let reader = if std::env::var("TURSO_DATABASE_URL").is_ok() {
            kakashi_db::NarrativeReader::open(&narrative_db_path).await.ok()
        } else {
            None
        };

        loop {
            let active_reader = if let Some(ref r) = reader {
                Some(r)
            } else if narrative_db_path.exists() {
                None
            } else {
                tokio::time::sleep(std::time::Duration::from_secs(15)).await;
                continue;
            };

            let poll_result = async {
                if let Some(r) = active_reader {
                    poll_narrative_data(r, &event_tx_narrative).await;
                } else {
                    match kakashi_db::NarrativeReader::open(&narrative_db_path).await {
                        Ok(r) => poll_narrative_data(&r, &event_tx_narrative).await,
                        Err(e) => tracing::debug!("Could not open narrative DB: {}", e),
                    }
                }
            };
            poll_result.await;

            tokio::time::sleep(std::time::Duration::from_secs(15)).await;
        }
    });

    // Run eframe
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("KAKASHI-VEG")
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    let bridge = Bridge::new(event_rx, command_tx);

    eframe::run_native(
        "Kakashi-Veg",
        native_options,
        Box::new(move |cc| {
            theme::apply_bloomberg_theme(&cc.egui_ctx);
            Ok(Box::new(ui::VegApp::new(bridge, cc.egui_ctx.clone())))
        }),
    )
    .expect("Failed to run eframe");
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct HotMessage {
    id: String,
    platform: String,
    source_name: String,
    content: String,
    author: String,
    url: Option<String>,
    timestamp: String,
}

async fn telegram_batch_handler(
    axum::Extension(tg_tx): axum::Extension<broadcast::Sender<bridge::TelegramMessage>>,
    axum::Json(messages): axum::Json<Vec<HotMessage>>,
) -> axum::Json<serde_json::Value> {
    for msg in messages {
        let tg_msg = bridge::TelegramMessage {
            id: msg.id,
            source_name: msg.source_name,
            content: msg.content,
            author: msg.author,
            url: msg.url,
            timestamp: msg.timestamp,
        };
        let _ = tg_tx.send(tg_msg);
    }
    axum::Json(serde_json::json!({ "success": true }))
}

async fn poll_narrative_data(
    reader: &kakashi_db::NarrativeReader,
    event_tx: &tokio::sync::mpsc::UnboundedSender<bridge::BackendEvent>,
) {
    let narratives = reader.top_narratives(80).await.unwrap_or_default();
    let alerts = reader.recent_alerts(24).await.unwrap_or_default();
    let briefings = reader.recent_briefings(20).await.unwrap_or_default();
    let signals = reader.author_signals(20).await.unwrap_or_default();
    let data_points = reader.recent_data_points(200).await.unwrap_or_default();
    let outcomes = reader.recent_outcomes(20).await.unwrap_or_default();

    let _ = event_tx.send(bridge::BackendEvent::NarrativeDataUpdated {
        narratives,
        alerts,
        briefings,
        signals,
        data_points,
        outcomes,
    });
}
