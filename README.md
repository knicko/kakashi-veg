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
- **Auto-Start Scraper** — The Telegram scraper launches automatically when you open the app (after one-time setup)

## Prerequisites

- **Rust** 1.75+ ([install](https://rustup.rs))
- **Python 3.8+** (for the Telegram scraper — the app auto-installs pip dependencies)
- **Telegram API credentials** (get them at [my.telegram.org](https://my.telegram.org))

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

### 2. Connect your Telegram

Go to [my.telegram.org](https://my.telegram.org), log in, go to "API development tools", and create an app. You'll get an **API ID** and **API Hash**.

### 3. Run the app

```bash
cargo run -p kakashi-veg
```

A desktop window opens. Go to the **Telegram** tab, click **Connect Telegram**, and enter:
- Your API ID
- Your API Hash
- Your phone number
- The channels you want to monitor (e.g. `@somechannel`)

Click **Save Config**.

### 4. First-time Telegram login (one time only)

The first time, you need to verify your phone with Telegram. Run this once in a separate terminal:

```bash
cd scrapers/telegram_scraper
pip install -r requirements.txt
python tg_scraper.py
```

It will send a verification code to your phone. Enter it, and a session file is created. You can close this terminal after — **you won't need to do this again**.

### 5. Restart the app

```bash
cargo run -p kakashi-veg
```

The scraper now auto-starts with the app. You'll see "SCRAPER: RUNNING" in the status bar at the bottom, and messages will start flowing in. The Telegram tab shows a live scraper log while it connects.

### Try with mock data first

Want to see the UI before setting up Telegram? Feed fake messages:

```bash
chmod +x mock_veg.sh
./mock_veg.sh
```

This sends 33 mock messages across 10 channels. Add keywords like `solana`, `bork`, or `ai` in the watchlist to see matches light up.

## How It Works

```
┌──────────────────────────────────────────────┐
│              Kakashi-Veg App                  │
│                                              │
│  ┌─────────┐   ┌──────────┐   ┌──────────┐  │
│  │Narratives│  │ Telegram │   │ AI Bar   │  │
│  │Keywords  │  │ Feed     │   │ (Cmd+K)  │  │
│  │Alerts    │  │ Config   │   │          │  │
│  │Summary   │  │ Matches  │   │          │  │
│  └─────────┘   └──────────┘   └──────────┘  │
│         ▲            ▲                       │
│         │            │                       │
│    ┌────┴────────────┴────┐                  │
│    │  Local HTTP Server   │ (localhost:3001) │
│    └──────────┬───────────┘                  │
│               ▲                              │
│    ┌──────────┴───────────┐                  │
│    │  Telegram Scraper    │ (auto-started)   │
│    │  (Python/Telethon)   │                  │
│    └──────────────────────┘                  │
└──────────────────────────────────────────────┘
```

On launch, the app:
1. Starts an HTTP server on `localhost:3001`
2. Checks for your Telegram config + session files
3. Auto-installs Python dependencies if needed
4. Spawns the scraper as a background process
5. Pipes scraper output to the UI as a live log
6. Kills the scraper automatically when you close the app

## Features Guide

### Narratives Tab

| Sub-tab | Description |
|---------|-------------|
| **Keywords** | Shows each watched keyword as a card with TG count, pipeline count, matching narratives, and latest message preview. Includes a mention velocity chart at the top. |
| **Alerts** | Raw feed of all pipeline data points with an alerts side panel. Click an alert to highlight matching messages. |
| **Summary** | Table showing mention counts per keyword per Telegram channel. |

### Telegram Tab

- Live message feed from all monitored channels
- Filter bar to search messages
- Keyword match panel on the right side
- Scraper status + live log (while connecting)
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
│   │       ├── main.rs           # Entry point, server, scraper auto-start
│   │       ├── bridge.rs         # Backend ↔ UI message passing
│   │       ├── state.rs          # Application state
│   │       ├── theme.rs          # Bloomberg-style dark theme
│   │       └── ui/
│   │           ├── mod.rs        # App frame + event processing
│   │           ├── nav.rs        # Top navigation bar
│   │           ├── narratives/   # Keywords, Alerts, Summary tabs
│   │           ├── telegram/     # Telegram feed + config + scraper log
│   │           └── ai_bar.rs     # AI command bar overlay
│   ├── types/                    # Shared data types
│   ├── db/                       # Database access (libsql/Turso)
│   ├── server/                   # HTTP server (axum, port 3001)
│   └── external/                 # API clients (Anthropic Claude)
├── scrapers/
│   └── telegram_scraper/         # Python Telegram scraper (auto-started)
│       ├── tg_scraper.py
│       ├── config.example.json
│       └── requirements.txt
└── mock_veg.sh                   # Feed mock data for testing
```

## Security Notes

- The HTTP server binds to `127.0.0.1:3001` (localhost only) — not exposed to the network
- Telegram API credentials are stored locally in `scrapers/telegram_scraper/config.json` — this file is gitignored
- The Telegram session file (`.session`) is gitignored — never committed
- The `ANTHROPIC_API_KEY` is read from environment variables, never stored on disk by the app
- The scraper process is killed automatically when the app closes (`kill_on_drop`)
- No telemetry, no analytics, no external connections except what you explicitly configure

## Troubleshooting

**"SCRAPER: OFF" in the status bar**
- If you haven't set up Telegram yet: go to the Telegram tab and connect your account
- If you see "First-time Telegram login required": run the scraper manually once (see step 4 above)
- Check the scraper log in the Telegram tab for details

**"Narrative Pipeline not connected"**
- This is normal if you don't have a narrative.db file. The Keywords, Alerts, and Summary tabs still work with Telegram data alone.
- To use pipeline features, set `NARRATIVE_DB_PATH` to point to a narrative.db file.

**Port 3001 already in use**
```bash
lsof -ti:3001 | xargs kill -9
```

**Python not found**
- Install Python 3 from [python.org](https://www.python.org/downloads/) or via your package manager
- Make sure `python3` or `python` is on your PATH

**Scraper crashes or disconnects**
- Check the scraper log in the Telegram tab for error details
- Verify your API credentials at [my.telegram.org](https://my.telegram.org)
- Make sure the channels in your config are ones you've actually joined on Telegram

## License

MIT
