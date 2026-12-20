# MOON OR REKT — Play the Market

A play-money market game for **Solana Blitz v11 (Play the Market: Entertainment Finance)**.
Draft a real Solana token, call long or short, size your bet — then one verifiable
market event settles you and five rival traders at the same time.

**No real funds are wagered, traded or custodied. Chips only.**

**Live demo:** https://932798562-hash.github.io/moon-or-rekt-play-the-market/

## How to play

1. **Draft your token** — BONK, JUP, RAY, SOL, or a mystery minutes-old token.
   Each card shows a **DueDilly score (0–100)**: our token due-diligence model
   (safety · liquidity · market quality · coverage) over CoinGecko data,
   snapshot Dec 11, 2026. BONK 72.1 · JUP 70.9 · RAY 67.9 · SOL 63.8 · mystery 1.5 (AVOID).
2. **Call it** — LONG profits when the market event is green; SHORT profits on a
   crash but pays 35% funding drag.
3. **Size your bet** — 100 to all-in, from a 10,000-chip bankroll.
4. **Reveal** — one market event (CRASH −80% · DIP −35% · CHOP 0% · RALLY +25% ·
   MOON +80% · JACKPOT +200%, weighted 12/26/30/19/10/3) settles every position.
   Your token's **swing factor** — derived from its DueDilly score and 90-day
   volatility — scales the outcome: SOL swings 0.65×, the mystery token 1.50×
   (plus 6%/round thin-liquidity slippage). Safer score, smoother ride;
   AVOID score, lottery ticket.
5. **10 rounds** against 5 rival traders with fixed personalities
   (Diamond Dana, Quant Quinn, Short-Squeeze Sam, Degen Ape, Mystery Max).
   Finish #1 for the crown; grades run S → REKT.

Expected value is ≈ −0.5%/round for scored tokens (a small house edge, like any
entertainment product) and ≈ −3% for the mystery token — the score literally
teaches risk while you play.

## MagicBlock VRF integration

The market event roll is designed to come from **MagicBlock VRF** so neither the
house nor the player can rig or preview it:

- `program/` — Anchor program (`play_the_market`) using
  `ephemeral-rollups-sdk 0.18` with the `anchor` + `vrf` features.
  - `initialize` creates a per-player game PDA (`seeds = ["game", payer]`).
  - `request_event(client_seed)` CPIs into the MagicBlock VRF program
    (`Vrf1RNUjXmQGjmQrQLvJHs9SNkvDJEsRVFPkfSQUwGz`) via
    `create_request_randomness_ix_const`, naming the devnet base-layer oracle
    queue `Cuj97ggrhhidhbu39TijNVqE74xvKJ69gDervRUXAxGh` (`DEFAULT_QUEUE`)
    and our `callback_event` instruction as the callback.
  - `callback_event(randomness, client_seed)` is guarded by `#[vrf_callback]`
    (only the scoped VRF identity PDA can invoke it), derives the event from
    the verified random bytes with the same weighted table as the frontend,
    and writes `last_event`, `last_multiplier_bps`, `last_randomness`, `rounds`
    into the game account.
- **Live on devnet**: program `Dk2ZtD57Mm9zMXuj5FUMWCqLeyWmucSpoqdt5SwEHkX5`
  ([explorer](https://explorer.solana.com/address/Dk2ZtD57Mm9zMXuj5FUMWCqLeyWmucSpoqdt5SwEHkX5?cluster=devnet)).
  A full VRF round-trip is already settled on-chain: request tx
  `3eJkF3KDgJsMdecNuFZCvnYu7aeNAF2krYXdLqKEJFrBHSJmSZ2mPsAJTh8co5fwWwKgpCouR7chDNKWrwQdAEms`,
  oracle callback tx
  `2eZK88p9zPsTvXnVotF7kZouvpgdGRA6b3PBUgpRvf2nNXKc9nZ7KLhXgwzfKVaALMK7WXn25yNLskkteTun1nLM`
  (~3 slots later), settling CRASH (−8000 bps) from randomness `04a45a3f…321d1b`.
  Full evidence: [`program/DEPLOYMENT.md`](program/DEPLOYMENT.md).
  Disclosure: the public devnet faucet is closed, so the live deployment runs
  on a free 0tx.io draft lease (rent fronted by 0tx, lease to 2027-01-02);
  the same source builds under our own program id
  `FurozuWx2ppK16aE5mAdACmmeMyyXF3LRCJ6sUHrXQ2w`, ready to deploy permanently
  after one official-faucet funding step (documented in DEPLOYMENT.md).
- `vrf-config.js` — cluster, RPC, program id and queue addresses consumed by the
  frontend's **On-chain · Devnet** mode.

### Two roll modes in the demo

- **Demo roll** (default): a local SHA-256 commit–reveal. The commitment hash is
  shown *before* the reveal and the seed after, so the roll cannot be re-rolled.
  Anyone can play instantly, no wallet needed. It is labelled as a demo roll —
  it does not claim to be on-chain VRF.
- **On-chain · Devnet**: requests real MagicBlock VRF randomness from the
  deployed program (wallet signature on devnet; play-money chips only).
  The frontend builds the `initialize` / `request_event` instructions directly
  from the IDL discriminators and polls the game PDA until the callback lands.
  If no wallet is present, the UI says so plainly and falls back to the demo
  roll instead of stalling or faking it.

## Run it

No build step, no dependencies, works offline:

```bash
# just open the file
open index.html
# or serve it
python3 -m http.server 8000   # then http://localhost:8000
```

On-chain client script (after deploying `program/`):

```bash
cd program/client && npm install && node request-event.mjs
```

## Tech stack

- Frontend: single-file HTML/CSS/JS (`index.html`), canvas sparklines,
  WebAudio SFX, zero dependencies, no API keys anywhere (token data is a
  baked-in DueDilly/CoinGecko snapshot).
- On-chain: Anchor program in Rust, `ephemeral-rollups-sdk 0.18`
  (`anchor` + `vrf` features), MagicBlock VRF on Solana devnet.
- DueDilly scores come from our Long Tail hackathon token due-diligence agent
  (CoinGecko market/on-chain data → explainable 0–100 score).

## Screenshots

`screenshots/01-home.png` · `02-pick.png` · `03-event.png` · `04-final.png` · `05-mobile.png`

## Disclaimer

Entertainment only. Scores are our model's output, not investment advice.
Nothing here is a solicitation to trade any token.
