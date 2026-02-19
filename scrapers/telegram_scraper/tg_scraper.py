"""
Telegram Scraper for Kakashi Terminal — What's Hot

Monitors your joined Telegram channels/groups and sends messages
to the Kakashi Terminal server in real-time.

Setup:
  1. Go to https://my.telegram.org → API development tools
  2. Create an app to get your API ID and API Hash
  3. Copy config.example.json to config.json and fill in your credentials
  4. pip install -r requirements.txt
  5. python tg_scraper.py
  6. First run will ask for your phone number + verification code
"""

import asyncio
import json
import os
import sys
from datetime import datetime, timezone
from pathlib import Path

# Force unbuffered output on Windows
sys.stdout.reconfigure(line_buffering=True)
sys.stderr.reconfigure(line_buffering=True)
os.environ["PYTHONUNBUFFERED"] = "1"

print("== Telegram Scraper booting ==", flush=True)

try:
    import httpx
    from telethon import TelegramClient, events
    from telethon.tl.types import Channel, Chat, User
    print("  Dependencies loaded OK", flush=True)
except ImportError as e:
    print(f"Missing dependency: {e}", flush=True)
    print("Run: pip install -r requirements.txt", flush=True)
    sys.exit(1)

# ── Config ───────────────────────────────────────────────────────

SCRIPT_DIR = Path(__file__).parent
CONFIG_PATH = SCRIPT_DIR / "config.json"
SESSION_PATH = SCRIPT_DIR / "kakashi_session"


def load_config() -> dict:
    if not CONFIG_PATH.exists():
        print("ERROR: config.json not found.", flush=True)
        print("Copy config.example.json to config.json and fill in your credentials.", flush=True)
        sys.exit(1)
    with open(CONFIG_PATH) as f:
        cfg = json.load(f)
    print(f"  Config loaded: {len(cfg.get('monitor_chats', []))} chats configured", flush=True)
    return cfg


def normalize_chat_id(chat_id: int) -> int:
    """Normalize a Telegram chat ID to its positive form for consistent lookups.
    Telegram uses -100XXXXXXXXXX for channels/supergroups, -XXXXXXXXXX for groups.
    Telethon entity.id returns just the positive XXXXXXXXXX part."""
    if chat_id < 0:
        s = str(chat_id)
        if s.startswith("-100"):
            return int(s[4:])  # strip -100 prefix
        else:
            return abs(chat_id)  # strip just the minus
    return chat_id


# ── Message → HotMessage ────────────────────────────────────────

def message_to_hot(message, chat_title: str, chat_username: str | None) -> dict | None:
    """Convert a Telethon message to a HotMessage payload."""
    text = message.text or message.message or ""
    if not text.strip():
        return None

    source = f"@{chat_username}" if chat_username else chat_title
    sender_name = ""
    if message.sender:
        if hasattr(message.sender, "first_name"):
            sender_name = (message.sender.first_name or "") + " " + (message.sender.last_name or "")
            sender_name = sender_name.strip()
        elif hasattr(message.sender, "title"):
            sender_name = message.sender.title or ""
        if hasattr(message.sender, "username") and message.sender.username:
            sender_name = f"@{message.sender.username}"

    msg_url = None
    if chat_username:
        msg_url = f"https://t.me/{chat_username}/{message.id}"

    timestamp = datetime.now(timezone.utc).isoformat()
    if message.date:
        timestamp = message.date.isoformat()

    return {
        "id": f"tg-{message.chat_id}-{message.id}",
        "platform": "Telegram",
        "source_name": source,
        "content": text,
        "author": sender_name or source,
        "url": msg_url,
        "timestamp": timestamp,
    }


# ── Server POST ─────────────────────────────────────────────────

async def send_to_server(http: httpx.AsyncClient, server_url: str, messages: list[dict]):
    if not messages:
        return
    url = f"{server_url}/api/hot/messages/batch"
    try:
        resp = await http.post(url, json=messages, timeout=10.0)
        if resp.status_code == 200:
            print(f"  -> Sent {len(messages)} messages to server", flush=True)
        else:
            print(f"  -> Server returned {resp.status_code}: {resp.text}", flush=True)
    except Exception as e:
        print(f"  -> Failed to send: {e}", flush=True)


# ── Main ─────────────────────────────────────────────────────────

async def main():
    config = load_config()

    api_id = config["api_id"]
    api_hash = config["api_hash"]
    server_url = config.get("server_url", "http://localhost:3001")
    monitor_chats = config.get("monitor_chats", [])
    phone = config.get("phone", None)
    exclude_keywords = config.get("exclude_keywords", [])

    print(f"Telegram Scraper starting", flush=True)
    print(f"  Server: {server_url}", flush=True)
    print(f"  Monitoring: {len(monitor_chats)} chats", flush=True)
    if exclude_keywords:
        print(f"  Excluding chats containing: {exclude_keywords}", flush=True)
    print(f"  Session: {SESSION_PATH}.session (exists: {Path(str(SESSION_PATH) + '.session').exists()})", flush=True)

    client = TelegramClient(str(SESSION_PATH), api_id, api_hash)

    print("  Connecting to Telegram...", flush=True)
    await client.connect()
    print("  Connected.", flush=True)

    if not await client.is_user_authorized():
        print("  Session not authorized — need to log in.", flush=True)
        if phone:
            print(f"  Sending code to {phone}...", flush=True)
            await client.send_code_request(phone)
            code = input("  Enter the code you received: ")
            await client.sign_in(phone, code)
        else:
            print("  No phone in config. Add \"phone\": \"+1234567890\" to config.json", flush=True)
            print("  Or run with: python -i tg_scraper.py  to enter it interactively", flush=True)
            await client.start()

    me = await client.get_me()
    print(f"  Logged in as {me.first_name} (@{me.username})", flush=True)

    # Build a set of normalized chat IDs for fast lookup
    monitored_ids = set()
    for cid in monitor_chats:
        monitored_ids.add(normalize_chat_id(cid))

    # Resolve chat entities to get titles/usernames
    resolved_chats = {}  # normalized_id -> {title, username}
    if monitor_chats:
        print(f"\nResolving {len(monitor_chats)} monitored chats (this may take a moment)...", flush=True)
        success = 0
        failed = 0
        excluded = 0
        for i, chat_ref in enumerate(monitor_chats):
            try:
                entity = await client.get_entity(chat_ref)
                title = getattr(entity, "title", None) or getattr(entity, "first_name", str(chat_ref))
                username = getattr(entity, "username", None)

                # Check if chat title matches any exclude keyword
                title_upper = title.upper()
                skip = False
                for kw in exclude_keywords:
                    if kw.upper() in title_upper:
                        excluded += 1
                        if excluded <= 10:
                            print(f"  [EXCLUDED] {title} (matched '{kw}')", flush=True)
                        skip = True
                        break
                if skip:
                    # Remove from monitored_ids so events are also skipped
                    norm_id = normalize_chat_id(entity.id)
                    monitored_ids.discard(norm_id)
                    continue

                norm_id = normalize_chat_id(entity.id)
                resolved_chats[norm_id] = {
                    "title": title,
                    "username": username,
                }
                success += 1
                if success <= 5 or success % 20 == 0:
                    print(f"  [{success}/{len(monitor_chats)}] + {title} (id={entity.id}, norm={norm_id})", flush=True)
            except Exception as e:
                failed += 1
                if failed <= 5:
                    print(f"  ! Failed to resolve {chat_ref}: {e}", flush=True)
        print(f"  Resolved: {success} OK, {failed} failed, {excluded} excluded", flush=True)

        # Debug: show a few IDs so we can verify matching
        sample = list(resolved_chats.keys())[:3]
        print(f"  Sample resolved IDs (normalized): {sample}", flush=True)

    if not resolved_chats and not monitor_chats:
        print("\nNo specific chats configured — monitoring ALL incoming messages.", flush=True)

    http = httpx.AsyncClient()
    pending = []
    total_captured = 0
    total_sent = 0
    total_skipped = 0

    @client.on(events.NewMessage)
    async def handler(event):
        nonlocal total_captured, total_skipped

        raw_chat_id = event.chat_id
        norm_id = normalize_chat_id(raw_chat_id)

        # If monitoring specific chats, check against normalized IDs
        if monitored_ids:
            if norm_id not in monitored_ids and norm_id not in resolved_chats:
                total_skipped += 1
                # Log first few skipped messages so we can debug
                if total_skipped <= 5:
                    chat = await event.get_chat()
                    chat_title = getattr(chat, "title", None) or getattr(chat, "first_name", "?")
                    print(f"  [SKIP] chat_id={raw_chat_id} norm={norm_id} title={chat_title}", flush=True)
                elif total_skipped == 6:
                    print(f"  [SKIP] (suppressing further skip logs)", flush=True)
                return

        # Get chat info
        if norm_id in resolved_chats:
            info = resolved_chats[norm_id]
        else:
            chat = await event.get_chat()
            info = {
                "title": getattr(chat, "title", None) or getattr(chat, "first_name", "Unknown"),
                "username": getattr(chat, "username", None),
            }
            resolved_chats[norm_id] = info

        msg = message_to_hot(event.message, info["title"], info["username"])
        if msg:
            pending.append(msg)
            total_captured += 1
            content_preview = msg['content'][:80].replace('\n', ' ')
            print(f"[{datetime.now().strftime('%H:%M:%S')}] {info['title']}: {content_preview}", flush=True)

    # Batch sender — flush pending messages every 3 seconds
    async def batch_loop():
        nonlocal total_sent
        while True:
            await asyncio.sleep(3)
            if pending:
                batch = pending.copy()
                pending.clear()
                await send_to_server(http, server_url, batch)
                total_sent += len(batch)
                print(f"  [{total_captured} captured | {total_sent} sent | {total_skipped} skipped]", flush=True)

    print(f"\n{'='*50}", flush=True)
    print(f"Scraper running! Listening for messages...", flush=True)
    print(f"Monitored IDs (normalized): {len(monitored_ids)}", flush=True)
    print(f"Resolved chats: {len(resolved_chats)}", flush=True)
    print(f"(Ctrl+C to stop)", flush=True)
    print(f"{'='*50}\n", flush=True)

    # Run batch sender alongside the event listener
    asyncio.create_task(batch_loop())
    await client.run_until_disconnected()


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except KeyboardInterrupt:
        print("\nScraper stopped.", flush=True)
    except Exception as e:
        print(f"\nFATAL ERROR: {e}", flush=True)
        import traceback
        traceback.print_exc()
        input("Press Enter to exit...")
