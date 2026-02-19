#!/bin/bash
# Mock data feeder for kakashi-veg
# Sends realistic Telegram messages to localhost:3001

URL="http://localhost:3001/api/hot/messages/batch"
ID=100

send() {
  curl -s -X POST "$URL" -H "Content-Type: application/json" -d "$1" > /dev/null
}

echo "Feeding mock Telegram messages to kakashi-veg..."

# Batch 1 — crypto alpha channel
send '[
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Crypto Alpha","content":"$PEPE looking strong, volume picking up on Binance. Whales accumulating heavily past 24h.","author":"@whale_watcher","url":"https://t.me/cryptoalpha/1001","timestamp":"2026-02-18T22:50:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Crypto Alpha","content":"Breaking: Coinbase listing announcement for $WIF coming next week per insider sources","author":"@cb_leaks","url":"https://t.me/cryptoalpha/1002","timestamp":"2026-02-18T22:51:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Crypto Alpha","content":"Solana TPS just hit 65k, new ATH. Network upgrades paying off big time.","author":"@sol_maxi","url":"https://t.me/cryptoalpha/1003","timestamp":"2026-02-18T22:52:00+00:00"}
]'
echo "  [1/10] Crypto Alpha batch sent"
sleep 1

# Batch 2 — defi degen channel
send '[
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"DeFi Degen","content":"New Solana memecoin $BORK just launched, already 500k mcap in 10 mins. Dev renounced.","author":"@defi_chad","url":"https://t.me/defidegen/2042","timestamp":"2026-02-18T22:53:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"DeFi Degen","content":"$BORK update: now at 2M mcap, Raydium pool growing fast. This could be the next $BONK","author":"@defi_chad","url":"https://t.me/defidegen/2043","timestamp":"2026-02-18T22:54:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"DeFi Degen","content":"Jupiter airdrop checker is live! Check your allocation at jup.ag/airdrop2","author":"@airdrop_hunter","url":"https://t.me/defidegen/2044","timestamp":"2026-02-18T22:55:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"DeFi Degen","content":"Seeing massive inflows to Kamino Finance vaults. TVL up 40% this week. Something brewing?","author":"@yield_farmer","url":"https://t.me/defidegen/2045","timestamp":"2026-02-18T22:56:00+00:00"}
]'
echo "  [2/10] DeFi Degen batch sent"
sleep 1

# Batch 3 — whale alerts
send '[
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Whale Alerts","content":"ALERT: 50M USDT transferred from Binance to unknown wallet. Possible OTC deal.","author":"@whale_alert_bot","url":"https://t.me/whalealerts/5001","timestamp":"2026-02-18T22:57:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Whale Alerts","content":"Wallet 7xKp...3nRm bought 2.1M $RAY in the last hour. First activity in 6 months.","author":"@whale_alert_bot","url":"https://t.me/whalealerts/5002","timestamp":"2026-02-18T22:58:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Whale Alerts","content":"Smart money wallet accumulated $450k worth of $JTO over 3 days. Same wallet that called $JUP early.","author":"@whale_alert_bot","url":"https://t.me/whalealerts/5003","timestamp":"2026-02-18T22:59:00+00:00"}
]'
echo "  [3/10] Whale Alerts batch sent"
sleep 1

# Batch 4 — sol ecosystem
send '[
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Solana Ecosystem","content":"Marinade Finance launching new liquid staking product. mSOL holders get boosted rewards.","author":"@sol_defi","url":"https://t.me/solecosystem/3001","timestamp":"2026-02-18T23:00:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Solana Ecosystem","content":"Tensor NFT marketplace volume surpassed Magic Eden for the first time. SOL NFTs are back.","author":"@nft_analyst","url":"https://t.me/solecosystem/3002","timestamp":"2026-02-18T23:01:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Solana Ecosystem","content":"Pyth Network oracle just integrated with 15 new DeFi protocols. Data feeds expanding fast.","author":"@sol_builder","url":"https://t.me/solecosystem/3003","timestamp":"2026-02-18T23:02:00+00:00"}
]'
echo "  [4/10] Solana Ecosystem batch sent"
sleep 1

# Batch 5 — trading signals
send '[
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Trading Signals","content":"BTC breaking out of the descending wedge on the 4H. Target $105k if it holds above $98.5k.","author":"@chart_master","url":"https://t.me/tradingsigs/4001","timestamp":"2026-02-18T23:03:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Trading Signals","content":"ETH/BTC ratio at historic lows. Either ETH catches up massively or we see further divergence.","author":"@ratio_trader","url":"https://t.me/tradingsigs/4002","timestamp":"2026-02-18T23:04:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Trading Signals","content":"SOL funding rate going negative on Binance perps. Short squeeze incoming? Last time this happened we pumped 30%.","author":"@perp_degen","url":"https://t.me/tradingsigs/4003","timestamp":"2026-02-18T23:05:00+00:00"}
]'
echo "  [5/10] Trading Signals batch sent"
sleep 1

# Batch 6 — ai and tech narratives
send '[
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"AI x Crypto","content":"$RENDER pumping hard after NVIDIA partnership rumors. AI narrative is THE play for 2026.","author":"@ai_degen","url":"https://t.me/aixcrypto/6001","timestamp":"2026-02-18T23:06:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"AI x Crypto","content":"New AI agent token on Solana — $AGENT — built on top of Claude API. Already doing 10M daily volume.","author":"@ai_degen","url":"https://t.me/aixcrypto/6002","timestamp":"2026-02-18T23:07:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"AI x Crypto","content":"The intersection of AI and DePIN is going to be massive. $RNDR $AKT $TAO all looking strong.","author":"@tech_alpha","url":"https://t.me/aixcrypto/6003","timestamp":"2026-02-18T23:08:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"AI x Crypto","content":"Bittensor subnet 32 just went live. Training compute costs dropping 10x. $TAO holders eating good.","author":"@subnet_watcher","url":"https://t.me/aixcrypto/6004","timestamp":"2026-02-18T23:09:00+00:00"}
]'
echo "  [6/10] AI x Crypto batch sent"
sleep 1

# Batch 7 — meme coin calls
send '[
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Meme Coin Calls","content":"$POPCAT just got listed on Bybit. Every CEX listing = pump. Easy 2x from here.","author":"@meme_caller","url":"https://t.me/memecalls/7001","timestamp":"2026-02-18T23:10:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Meme Coin Calls","content":"New meta: political memecoins. $TRUMP and $MAGA both pumping ahead of midterms news.","author":"@political_degen","url":"https://t.me/memecalls/7002","timestamp":"2026-02-18T23:11:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Meme Coin Calls","content":"Cat memecoins making a comeback. $MEW $POPCAT $MOG all up 20%+ today. Dogs are OUT, cats are IN.","author":"@meme_caller","url":"https://t.me/memecalls/7003","timestamp":"2026-02-18T23:12:00+00:00"}
]'
echo "  [7/10] Meme Coin Calls batch sent"
sleep 1

# Batch 8 — macro and regulation
send '[
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Crypto Macro","content":"Fed minutes just dropped — dovish tone. Rate cuts expected in March. Risk-on assets about to fly.","author":"@macro_monk","url":"https://t.me/cryptomacro/8001","timestamp":"2026-02-18T23:13:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Crypto Macro","content":"SEC just approved spot ETH ETF options trading. This is MASSIVE for institutional adoption.","author":"@reg_watcher","url":"https://t.me/cryptomacro/8002","timestamp":"2026-02-18T23:14:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Crypto Macro","content":"Stablecoin bill passing Senate committee next week. Clear regulatory framework = bullish.","author":"@dc_insider","url":"https://t.me/cryptomacro/8003","timestamp":"2026-02-18T23:15:00+00:00"}
]'
echo "  [8/10] Crypto Macro batch sent"
sleep 1

# Batch 9 — on-chain analytics
send '[
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"On-Chain Intel","content":"Exchange outflows hit 3-month high. 24k BTC left exchanges in the past week. Supply shock loading.","author":"@onchain_data","url":"https://t.me/onchainintel/9001","timestamp":"2026-02-18T23:16:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"On-Chain Intel","content":"USDC mint just printed $500M. Last time this happened we saw a major rally within 48 hours.","author":"@circle_watcher","url":"https://t.me/onchainintel/9002","timestamp":"2026-02-18T23:17:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"On-Chain Intel","content":"Solana DEX volume at $8.2B today. Higher than Ethereum for the 5th consecutive day.","author":"@dex_tracker","url":"https://t.me/onchainintel/9003","timestamp":"2026-02-18T23:18:00+00:00"}
]'
echo "  [9/10] On-Chain Intel batch sent"
sleep 1

# Batch 10 — mixed alpha
send '[
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Alpha Leaks","content":"Insider info: major gaming studio announcing web3 integration next week. $IMX and $GALA will benefit.","author":"@alpha_insider","url":"https://t.me/alphaleaks/10001","timestamp":"2026-02-18T23:19:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Alpha Leaks","content":"Aave v4 launch confirmed for March. New features include native cross-chain lending. $AAVE sleeping giant.","author":"@defi_insider","url":"https://t.me/alphaleaks/10002","timestamp":"2026-02-18T23:20:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Alpha Leaks","content":"Pudgy Penguins floor just hit 25 ETH. The Walmart toy deal is driving massive retail interest.","author":"@nft_alpha","url":"https://t.me/alphaleaks/10003","timestamp":"2026-02-18T23:21:00+00:00"},
  {"id":"tg-mock-'$((ID++))'","platform":"Telegram","source_name":"Alpha Leaks","content":"Thread on why $BORK is the next 100x: renounced dev, LP burned, strong community, cat meta. NFA.","author":"@gem_finder","url":"https://t.me/alphaleaks/10004","timestamp":"2026-02-18T23:22:00+00:00"}
]'
echo "  [10/10] Alpha Leaks batch sent"

echo ""
echo "Done! Sent 33 mock Telegram messages across 10 channels."
echo "Try adding keywords like 'solana', 'bork', 'ai' in the Narratives watchlist!"
