use kakashi_types::{
    FeedItem, PipelineNarrative, PipelineAlert, PipelineBriefing,
    PipelineAuthorSignal, PipelineDataPoint, PipelineAlertOutcome,
};
use tokio::sync::mpsc;

/// A Telegram message received from the scraper
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TelegramMessage {
    pub id: String,
    pub source_name: String,
    pub content: String,
    pub author: String,
    pub url: Option<String>,
    pub timestamp: String,
}

/// Events sent from the async backend to the UI thread
#[derive(Debug)]
pub enum BackendEvent {
    FeedItemReceived(FeedItem),
    TelegramMessageReceived(TelegramMessage),
    NarrativeDataUpdated {
        narratives: Vec<PipelineNarrative>,
        alerts: Vec<PipelineAlert>,
        briefings: Vec<PipelineBriefing>,
        signals: Vec<PipelineAuthorSignal>,
        data_points: Vec<PipelineDataPoint>,
        outcomes: Vec<PipelineAlertOutcome>,
    },
    ScraperLog(String),
    ScraperExited(String),
    Error(String),
    AiTokenReceived(String),
    AiStreamDone,
    AiStreamError(String),
}

/// Commands sent from the UI thread to the async backend
#[derive(Debug)]
pub enum UiCommand {
    Noop,
    AiQuery {
        user_message: String,
        system_prompt: String,
        history: Vec<(String, String)>,
    },
    AiCancel,
}

/// Bridge between egui UI and tokio async runtime
pub struct Bridge {
    pub event_rx: mpsc::UnboundedReceiver<BackendEvent>,
    pub command_tx: mpsc::UnboundedSender<UiCommand>,
}

impl Bridge {
    pub fn new(
        event_rx: mpsc::UnboundedReceiver<BackendEvent>,
        command_tx: mpsc::UnboundedSender<UiCommand>,
    ) -> Self {
        Self { event_rx, command_tx }
    }

    pub fn poll_events(&mut self) -> Vec<BackendEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.event_rx.try_recv() {
            events.push(event);
        }
        events
    }

    pub fn send_command(&self, cmd: UiCommand) {
        let _ = self.command_tx.send(cmd);
    }
}
