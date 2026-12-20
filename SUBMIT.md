# Solana Blitz v11 — submission copy draft

> Deadline: Dec 22, 2026, 18:00 Beijing time. Only the Telegram handle is filled at submission time.

## Project name

MOON OR REKT — Play the Market

## One-liner

Draft real Solana tokens scored by our DueDilly due-diligence agent, call long or
short, and let MagicBlock VRF reveal the one market event that settles you and
five rival traders — provably fair entertainment finance, play-money only.

## Description (short)

MOON OR REKT turns token due diligence into a game. Every card is a real Solana
token (BONK, JUP, RAY, SOL — plus one mystery minutes-old token) carrying a
DueDilly score (0–100) computed from CoinGecko market and on-chain data:
safety, liquidity, market quality, coverage. The score is not decoration — it
sets your swing factor, so a safe token rides smooth while the 1.5/100 AVOID
token is a lottery ticket that bleeds slippage. Each round you draft, call long
or short, and size your bet; then a single market event (CRASH to JACKPOT)
settles you and five rival traders at once. Ten rounds, one leaderboard, grades
from S to REKT. No real funds are ever wagered.

## How it uses MagicBlock (technical)

The market-event roll comes from **MagicBlock VRF**. Our Anchor program
(`play_the_market`, `ephemeral-rollups-sdk 0.18` with `anchor` + `vrf` features)
requests randomness by CPI into the VRF program against the devnet oracle queue
(`DEFAULT_QUEUE`), and the oracle's signed callback (`#[vrf_callback]`, scoped
VRF identity only) derives the event from the verified random bytes and writes
it into the player's game PDA. Neither house nor player can preview or re-roll
the event — that verifiable fairness is the core of the game, and the same
request/callback pattern drops straight into an Ephemeral Rollup by switching
to the delegated queue for sub-100ms rounds.

- Program id (devnet, live): Dk2ZtD57Mm9zMXuj5FUMWCqLeyWmucSpoqdt5SwEHkX5
  https://explorer.solana.com/address/Dk2ZtD57Mm9zMXuj5FUMWCqLeyWmucSpoqdt5SwEHkX5?cluster=devnet
- Request tx: 3eJkF3KDgJsMdecNuFZCvnYu7aeNAF2krYXdLqKEJFrBHSJmSZ2mPsAJTh8co5fwWwKgpCouR7chDNKWrwQdAEms
- Callback tx (oracle, ~3 slots later): 2eZK88p9zPsTvXnVotF7kZouvpgdGRA6b3PBUgpRvf2nNXKc9nZ7KLhXgwzfKVaALMK7WXn25yNLskkteTun1nLM
  Settled state: rounds=1, CRASH, −8000 bps, randomness 04a45a3f…321d1b (full evidence in program/DEPLOYMENT.md)
- Disclosure: devnet faucet is closed, so the live program runs on a free 0tx.io
  draft lease (to 2027-01-02); identical source builds under our own id
  FurozuWx2ppK16aE5mAdACmmeMyyXF3LRCJ6sUHrXQ2w for permanent deployment.
- The browser demo also ships a clearly-labelled local commit–reveal demo roll
  so anyone can play instantly with no wallet; on-chain mode requests real VRF.

## Links

- Live demo: https://932798562-hash.github.io/moon-or-rekt-play-the-market/
- GitHub repo: https://github.com/932798562-hash/moon-or-rekt-play-the-market
- Demo video: https://github.com/932798562-hash/moon-or-rekt-play-the-market/blob/main/demo.mp4 (44s, English captions)

## Team / contact

Ye (@932798562ymm on X) / Telegram: [filled at submission]

## Notes for the form

- Theme fit: Play the Market — Entertainment Finance. It is literally a market
  game; the finance is real data (DueDilly scores over CoinGecko), the
  entertainment is the draft/long-short/leaderboard loop.
- Cross-entry note: DueDilly was built for the CoinGecko Long Tail hackathon;
  this game is its entertainment-finance spin-off, rebuilt around MagicBlock VRF.
- Safety: play-money chips only, no wagering/trading/custody, devnet only.
