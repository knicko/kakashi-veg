# Kakashi-Veg

A Bloomberg-style desktop terminal for monitoring Telegram channels and tracking keyword narratives in real-time. Built with Rust and [egui](https://github.com/emilk/egui).

![Rust](https://img.shields.io/badge/Rust-1.75+-orange) ![License](https://img.shields.io/badge/license-MIT-blue)

## What It Does

- **Telegram Monitoring** — Connect your Telegram account and monitor multiple channels/groups in a unified feed
- **Keyword Watchlist** — Track specific keywords across all incoming messages with real-time match counts
- **Mention Velocity Chart** — Visualize how fast keywords are being mentioned over time (15-minute windows)
- **Narrative Pipeline Integration** — Optionally connects to a narrative detection database for deeper analysis (topics, alerts, signals)
- **AI Command Bar** — Ask questions about your data using Claude AI (Cmd+K to open)
- **Summary Table** — See which Telegram group mentioned each keyword and how many times

## Prerequisites

- **Rust** 1.75+ ([install](https://rustup.rs))
- **Telegram API credentials** (get them at [my.telegram.org](https://my.telegram.org))
- **Python 3.8+** (only needed if running the Telegram scraper)

### Optional

- `ANTHROPIC_API_KEY` environment variable for the AI Command Bar feature
- A `narrative.db` file from the [Narrative Pipeline](https://github.com/knicko/kakashi) for the full narratives experience

## Quick Start

### 1. Clone and build

```bash
git clone https://github.com/knicko/kakashi-veg.git
cd kakashi-veg
cargo build --release
```

### 2. Run the app

```bash
cargo run -p kakashi-veg
```

The app opens a desktop window. The HTTP server starts on `localhost:3001` to receive messages from scrapers.

### 3. Connect Telegram

**Option A: Through the UI**

1. Go to the **Telegram** tab
2. Click **Connect Telegram**
3. Enter your API ID, API Hash, and phone number
4. Add the channels/groups you want to monitor
5. Click **Save Config**

This writes a config file to `scrapers/telegram_scraper/config.json`.

**Option B: Manual config**

```bash
cp scrapers/telegram_scraper/config.example.json scrapers/telegram_scraper/config.json
```

Edit `config.json` with your credentials:

```json
{
    "api_id": 12345678,
    "api_hash": "your_api_hash_here",
    "server_url": "http://localhost:3001",
    "monitor_chats": [
        "@somechannel",
        "https://t.me/somechat"
    ]
}
```

### 4. Start the Telegram scraper

```bash
cd scrapers/telegram_scraper
pip install -r requirements.txt
python tg_scraper.py
```

On first run it will ask for your phone verification code.

### 5. Try with mock data

Don't have Telegram set up yet? Feed fake messages to see the UI in action:

```bash
chmod +x mock_veg.sh
./mock_veg.sh
```

This sends 33 mock messages across 10 channels. Add keywords like `solana`, `bork`, or `ai` in the watchlist to see matches light up.

## Features Guide

### Narratives Tab

| Sub-tab | Description |
|---------|-------------|
| **Keywords** | Shows each watched keyword as a card with TG count, pipeline count, matching narratives, and latest message preview. Includes a velocity chart at the top. |
| **Alerts** | Raw feed of all pipeline data points with an alerts side panel. Click an alert to highlight matching messages. |
| **Summary** | Table showing mention counts per keyword per Telegram channel. |

### Telegram Tab

- Live message feed from all monitored channels
- Filter bar to search messages
- Keyword match panel on the right side
- Connect Telegram button for credential management

### AI Command Bar

Press **Cmd+K** (or Ctrl+K) to open. Ask natural language questions about your data. Requires `ANTHROPIC_API_KEY` environment variable.

```bash
export ANTHROPIC_API_KEY=sk-ant-...
```

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| Cmd+K | Toggle AI Command Bar |
| Escape | Close AI Command Bar |

## Environment Variables

| Variable | Required | Description |
|----------|----------|-------------|
| `ANTHROPIC_API_KEY` | No | Enables AI Command Bar (Claude Haiku) |
| `NARRATIVE_DB_PATH` | No | Path to a `narrative.db` from the Narrative Pipeline |
| `TURSO_DATABASE_URL` | No | Turso cloud database URL for remote sync |
| `TURSO_AUTH_TOKEN` | No | Turso auth token (required with TURSO_DATABASE_URL) |

## Project Structure

```
kakashi-veg/
├── Cargo.toml                    # Workspace root
├── crates/
│   ├── veg/                      # Main binary — the desktop app
│   │   └── src/
│   │       ├── main.rs           # Entry point, server, polling
│   │       ├── bridge.rs         # Backend ↔ UI message passing
│   │       ├── state.rs          # Application state
│   │       ├── theme.rs          # Bloomberg-style dark theme
│   │       └── ui/
│   │           ├── mod.rs        # App frame + event processing
│   │           ├── nav.rs        # Top navigation bar
│   │           ├── narratives/   # Keywords, Alerts, Summary tabs
│   │           ├── telegram/     # Telegram feed + config panel
│   │           └── ai_bar.rs     # AI command bar overlay
│   ├── types/                    # Shared data types
│   ├── db/                       # Database access (libsql/Turso)
│   ├── server/                   # HTTP server (axum, port 3001)
│   └── external/                 # API clients (Anthropic Claude)
├── scrapers/
│   └── telegram_scraper/         # Python Telegram scraper
│       ├── tg_scraper.py
│       ├── config.example.json
│       └── requirements.txt
└── mock_veg.sh                   # Feed mock data for testing
```

## Security Notes

- The HTTP server binds to `127.0.0.1:3001` (localhost only) — it is not exposed to the network
- Telegram API credentials are stored locally in `scrapers/telegram_scraper/config.json` — this file is gitignored
- The `ANTHROPIC_API_KEY` is read from environment variables, never stored on disk by the app
- No telemetry, no analytics, no external connections except what you explicitly configure

## Troubleshooting

**"Narrative Pipeline not connected"**
- This is normal if you don't have a narrative.db file. The Keywords, Alerts, and Summary tabs still work with Telegram data alone.
- To use pipeline features, set `NARRATIVE_DB_PATH` to point to a narrative.db file.

**Port 3001 already in use**
```bash
lsof -ti:3001 | xargs kill -9
```

**Telegram scraper won't connect**
- Make sure the app is running first (it starts the server on port 3001)
- Verify your API credentials at [my.telegram.org](https://my.telegram.org)
- Check that `server_url` in config.json is `http://localhost:3001`

## License

MIT
