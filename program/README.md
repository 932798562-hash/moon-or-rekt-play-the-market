# Play the Market — MagicBlock VRF program

A tiny market-event game program for Solana Blitz v11. Each round, the
player requests randomness from **MagicBlock VRF** on the Solana base layer
(devnet); the verified randomness arrives asynchronously in a callback and
is turned into a market event that moves the player's position.

No Ephemeral Rollup delegation is used — this is the base-layer VRF route
(`DEFAULT_QUEUE` oracle queue).

## Instructions

| Instruction | Description |
|---|---|
| `initialize` | Creates the caller's `Game` PDA (seeds `["game", payer]`, `init_if_needed`; re-calling never resets an in-progress game). |
| `request_event(client_seed: u8)` | CPIs into the MagicBlock VRF program (`Vrf1RNUjXmQGjmQrQLvJHs9SNkvDJEsRVFPkfSQUwGz`) via `create_request_randomness_ix_const` + `invoke_signed_vrf`, naming `callback_event` as the callback. `client_seed` is echoed back through `callback_args`. |
| `callback_event(randomness: [u8; 32], client_seed: u8)` | Invoked by the VRF program only. Derives the event tier/multiplier from the verified randomness and writes it to the `Game` account, incrementing `rounds`. |

## VRF integration

- Dependency: `ephemeral-rollups-sdk =0.18.2` with features `["anchor", "vrf"]`
  (the 0.18 line; `anchor` selects the Anchor 1.x support), plus
  `anchor-lang =1.0.2` with `init-if-needed`.
- The request context is annotated `#[vrf]`, which injects
  `program_identity` / `vrf_program` / `slot_hashes` / `system_program`
  accounts and provides `invoke_signed_vrf`. The `oracle_queue` account is
  constrained to `vrf::consts::DEFAULT_QUEUE`
  (`Cuj97ggrhhidhbu39TijNVqE74xvKJ69gDervRUXAxGh`, base layer / devnet).
- The callback context is annotated `#[vrf_callback]`, which injects a
  `vrf_program_identity` signer constrained to the scoped per-program VRF
  identity PDA — only the VRF program can sign for it, so the callback
  cannot be spoofed by a user.
- `accounts_metas` at request time names the accounts the callback receives
  (after the injected identity signer): the writable `game` PDA and the
  readonly player key (used for PDA seed derivation).
- The program identity PDA is derived at compile time:
  `const PROGRAM_IDENTITY: Pubkey = program_identity_pubkey(&crate::ID);`

## Game state

`Game` PDA fields: `authority`, `last_event` (u8 tier),
`last_multiplier_bps` (i32, basis points), `rounds` (u32),
`last_randomness` ([u8; 32]), `last_client_seed` (u8), `bump`.

Event tiers, from `roll = randomness[0] * 100 / 256` (in `0..=99`, the same
derivation the frontend demo uses):

| Tier | Name | Multiplier | Roll | Weight |
|---|---|---|---|---|
| 0 | CRASH | -80% (-8000 bps) | < 12 | 12% |
| 1 | DIP | -35% (-3500 bps) | < 38 | 26% |
| 2 | CHOP | 0% | < 68 | 30% |
| 3 | RALLY | +25% (+2500 bps) | < 87 | 19% |
| 4 | MOON | +80% (+8000 bps) | < 97 | 10% |
| 5 | JACKPOT | +200% (+20000 bps) | >= 97 | 3% |

## Build & run (devnet)

```bash
anchor build                              # IDL (and a v0 .so; devnet rejects v0)
cargo-build-sbf --manifest-path programs/play_the_market/Cargo.toml \
  --arch v3 --tools-version v1.56         # deployable sBPF v3 .so
solana program deploy target/deploy/play_the_market.so \
  --program-id target/deploy/play_the_market-keypair.json \
  --keypair .keys/payer.json --url devnet
cd client && npm install
node request-event.mjs                    # initialize + request, polls for callback
```

Devnet only accepts sBPF v3 program deployments since 2026-12-02
(SIMD-0500), hence `--arch v3` with platform-tools v1.56. Anchor
sub-crates are locked to 1.0.2 in `Cargo.lock` (see `DEPLOYMENT.md`).

See `DEPLOYMENT.md` for the actual devnet deployment evidence
(program id, transaction signatures, settled callback state).
