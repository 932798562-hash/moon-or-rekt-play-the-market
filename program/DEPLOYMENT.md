# Deployment evidence — Play the Market (MagicBlock VRF, Solana devnet)

Date: 2026-12-20 (Asia/Shanghai). Cluster: **devnet only**, no real funds.

## TL;DR

- The Anchor program compiles (sBPF **v3**, required on devnet since
  2026-12-02) and is **deployed on devnet** with a **real MagicBlock VRF
  callback settled on-chain** (evidence below).
- Because the public devnet RPC faucet is closed (HTTP 410) and no
  programmatic faucet could fund program rent, the live deployment uses a
  free 0tx.io "draft" lease: 0tx fronted the rent and holds the upgrade
  authority; the lease was extended to **2027-01-02**. The identical source
  also builds under our own program id, ready to deploy the moment the
  payer wallet is funded from the official web faucet (one manual step,
  see "Remaining step").

## Toolchain (installed under `../.toolchain/`)

| Tool | Version | Source |
|---|---|---|
| Anchor CLI | 1.0.2 | official prebuilt release (otter-sec/anchor) |
| Solana / Agave CLI | 3.1.9 | official anza-xyz/agave release tarball |
| Rust / Cargo | 1.89.0 | rustup (static.rust-lang.org), minimal profile |
| Node | v24.22.1 | preinstalled |
| platform-tools | v1.56 (for sBPF v3) | fetched by cargo-build-sbf `--tools-version v1.56` |

Dependency combination that compiles (pinned in `Cargo.lock`):

- `anchor-lang =1.0.2` with `init-if-needed`, **and all anchor sub-crates
  locked to 1.0.2** (`cargo update -p <crate> --precise 1.0.2`). Without
  this, Cargo resolves the derive crates to 1.2.2, whose `init_if_needed`
  codegen references `anchor_lang::system_program::CreateAccountAllowPrefund`,
  which does not exist in anchor-lang 1.0.2 — build fails.
- `ephemeral-rollups-sdk =0.18.2` with features `["anchor", "vrf"]`
  (0.18 line as required; `anchor` = anchor-modern = anchor-lang ^1.0).

Build commands:

```bash
anchor build                                  # IDL + sBPF v0 .so (devnet rejects v0)
cargo-build-sbf --manifest-path programs/play_the_market/Cargo.toml \
  --arch v3 --tools-version v1.56             # deployable sBPF v3 .so
```

Note: devnet only accepts sBPF v3 deployments since 2026-12-02
(SIMD-0500); the MagicBlock quickstart version table (Solana 3.1.9 /
platform-tools v1.52) predates that and produces undeployable v0 binaries.
platform-tools v1.56 keeps Rust 1.89.0 and adds the sbpfv3 target.

Program binary: 155,088 bytes, ELF `e_flags = 0x3` (sBPF v3).

## Live devnet deployment (draft lease)

- Program ID: `Dk2ZtD57Mm9zMXuj5FUMWCqLeyWmucSpoqdt5SwEHkX5`
  - Explorer: https://explorer.solana.com/address/Dk2ZtD57Mm9zMXuj5FUMWCqLeyWmucSpoqdt5SwEHkX5?cluster=devnet
  - Deploy tx: `26kwhHwuTirpjsdmwEBDnrosPuUcQKy8qeq2rDzWfWvt5iW2GVF1c4ehQUzSfsSdp21TGw8bKs7aztT9tZijBpmh`
    https://explorer.solana.com/tx/26kwhHwuTirpjsdmwEBDnrosPuUcQKy8qeq2rDzWfWvt5iW2GVF1c4ehQUzSfsSdp21TGw8bKs7aztT9tZijBpmh?cluster=devnet
  - `.so` sha256: `7f7711522df008f6cf0bae69dc399953c166a023dc733c662398e7898ebe9427`
  - IDL: `draft/play_the_market.json` (also hosted at the lease IDL URL)
  - Lease expires **2027-01-02T16:55:55Z** (extended free of charge);
    at expiry 0tx closes the program and reclaims rent. Upgrade authority
    is held by 0tx for the lease; in-place upgrades are possible via the
    lease secret (stored in `.keys/draft-lease.json`, gitignored).
- Payer / player wallet (fresh devnet-only keypair, `.keys/payer.json`):
  `NwcVkwK7e5SBbDSUaKUeqz8BYLcmkAV45KiXa6zW8pk`
- Game PDA (seeds `["game", payer]`):
  `34bguYy5Z8PCXKheKz9fK1g12tvesF55fgMR1Ny4CM2b`

## VRF round-trip evidence (real, on devnet)

Client: `client/request-event.mjs` (client_seed = 42). Full log:
`client-run-draft2.log`.

1. `initialize` tx:
   `4Wifpxpk76jvNMPmWktAnuBExNJ3dUkq2GX6MLewrhV58RuERrB2vTNBjFDXepkAbtVEGgtvxfDLdeinybpBE8eZ`
   https://explorer.solana.com/tx/4Wifpxpk76jvNMPmWktAnuBExNJ3dUkq2GX6MLewrhV58RuERrB2vTNBjFDXepkAbtVEGgtvxfDLdeinybpBE8eZ?cluster=devnet
2. `request_event(42)` tx (CPI into MagicBlock VRF
   `Vrf1RNUjXmQGjmQrQLvJHs9SNkvDJEsRVFPkfSQUwGz`, queue
   `Cuj97ggrhhidhbu39TijNVqE74xvKJ69gDervRUXAxGh`):
   `3eJkF3KDgJsMdecNuFZCvnYu7aeNAF2krYXdLqKEJFrBHSJmSZ2mPsAJTh8co5fwWwKgpCouR7chDNKWrwQdAEms`
   https://explorer.solana.com/tx/3eJkF3KDgJsMdecNuFZCvnYu7aeNAF2krYXdLqKEJFrBHSJmSZ2mPsAJTh8co5fwWwKgpCouR7chDNKWrwQdAEms?cluster=devnet
3. VRF callback tx (submitted by the MagicBlock oracle ~3 slots later):
   `2eZK88p9zPsTvXnVotF7kZouvpgdGRA6b3PBUgpRvf2nNXKc9nZ7KLhXgwzfKVaALMK7WXn25yNLskkteTun1nLM`
   https://explorer.solana.com/tx/2eZK88p9zPsTvXnVotF7kZouvpgdGRA6b3PBUgpRvf2nNXKc9nZ7KLhXgwzfKVaALMK7WXn25yNLskkteTun1nLM?cluster=devnet
   Logs: `Instruction: CallbackEvent`,
   `market event 0 multiplier_bps -8000 round 1` (4,962 CU).
4. Settled game state after callback:

```json
{
  "authority": "NwcVkwK7e5SBbDSUaKUeqz8BYLcmkAV45KiXa6zW8pk",
  "lastEvent": 0,
  "lastEventName": "CRASH",
  "lastMultiplierBps": -8000,
  "rounds": 1,
  "lastRandomness": "04a45a3fede4f49a3a45f41efaf8b554c2d23b0009cc777a524feaf12f321d1b",
  "lastClientSeed": 42,
  "bump": 255
}
```

Event derivation (matches frontend): `roll = randomness[0] * 100 / 256`
(here `0x04 * 100 / 256 = 1` → CRASH). Tiers: roll <12 CRASH -80%
(-8000 bps), <38 DIP -35% (-3500), <68 CHOP 0%, <87 RALLY +25% (+2500),
<97 MOON +80% (+8000), else JACKPOT +200% (+20000).

## Funding / airdrop situation

- `requestAirdrop` on `api.devnet.solana.com` returns HTTP 410
  "The RPC faucet is closed on this cluster" (closed since 2026-12-01).
- 0tx.io drip (agent faucet listed in Solana's official faucet docs):
  **0.1 devnet SOL received** —
  tx `2Myucw9apV6e6doXnnmdM5S6CgU9aMMV11jhe64sfdkQjTEacy1dCJL1WuWvWrgPyyoqdmr9s5C22HQ95jNVJUmy`
  https://explorer.solana.com/tx/2Myucw9apV6e6doXnnmdM5S6CgU9aMMV11jhe64sfdkQjTEacy1dCJL1WuWvWrgPyyoqdmr9s5C22HQ95jNVJUmy?cluster=devnet
  (limit 0.1 SOL/address/24h; enough for game rent + VRF request fees —
  the round above cost ~0.0011 SOL total — but not program rent).
- devnet-pow proof-of-work faucet: all meaningful faucet source accounts
  are empty on-chain (checked every spec; only a difficulty-2 /
  0.0000001 SOL faucet is funded), so mining cannot fund rent.
- Program rent for 155 KB ≈ 0.40 SOL (devnet rent), peak deploy balance
  ≈ 0.85 SOL including the buffer account — hence the draft lease above.

## Own program id (ready, not yet deployed)

- Program ID: `FurozuWx2ppK16aE5mAdACmmeMyyXF3LRCJ6sUHrXQ2w`
  (keypair in `target/deploy/play_the_market-keypair.json`, gitignored;
  source `declare_id!` and `Anchor.toml` already point here)
- sBPF v3 `.so` built: `target/deploy/play_the_market.so`,
  sha256 `929bbe083964138947136c595cc5485fac5cb0574d1ac521b65935b4ae5304a6`
- IDL: `target/idl/play_the_market.json`

### Remaining step (one manual action)

Fund the payer `NwcVkwK7e5SBbDSUaKUeqz8BYLcmkAV45KiXa6zW8pk` with
≥ 1 devnet SOL at https://faucet.solana.com (devnet, paste address,
pick 2.5 or 5 SOL, pass the captcha; no sign-in needed). Then:

```bash
solana program deploy target/deploy/play_the_market.so \
  --program-id target/deploy/play_the_market-keypair.json \
  --keypair .keys/payer.json --url devnet
cd client && node request-event.mjs 42
```

That gives a permanent deployment under our own upgrade authority;
update this file with the new program id / txs and point the frontend
at it. Until then, the draft-lease deployment above is live and proven.
