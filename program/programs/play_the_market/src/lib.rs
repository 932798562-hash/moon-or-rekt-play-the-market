//! Play the Market — a tiny market-event game powered by MagicBlock VRF.
//!
//! Flow (Solana base layer, devnet):
//!   1. `initialize`     — create the per-player `Game` PDA (seeds ["game", payer]).
//!   2. `request_event`  — CPI into the MagicBlock VRF program asking for
//!                         randomness, naming `callback_event` as the callback.
//!   3. `callback_event` — invoked by the VRF program (authenticated by the
//!                         scoped VRF identity signer injected by
//!                         `#[vrf_callback]`); derives a market event tier and
//!                         multiplier from the verified randomness and stores
//!                         them in the `Game` account.
//!
//! Event tiers (roll = randomness[0] * 100 / 256, in 0..=99; see `event_from_roll`):
//!   0 = CRASH   -80%  (roll < 12, weight 12%)
//!   1 = DIP     -35%  (roll < 38, weight 26%)
//!   2 = CHOP      0%  (roll < 68, weight 30%)
//!   3 = RALLY   +25%  (roll < 87, weight 19%)
//!   4 = MOON    +80%  (roll < 97, weight 10%)
//!   5 = JACKPOT +200% (roll >= 97, weight 3%)

use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::{vrf, vrf_callback};
use ephemeral_rollups_sdk::vrf::{
    self,
    consts::program_identity_pubkey,
    instructions::{create_request_randomness_ix_const, RequestRandomnessParams},
    types::SerializableAccountMeta,
};

declare_id!("FurozuWx2ppK16aE5mAdACmmeMyyXF3LRCJ6sUHrXQ2w");

/// This program's identity PDA (seeds ["identity"] under this program),
/// derived at compile time as required by the VRF SDK.
const PROGRAM_IDENTITY: Pubkey = program_identity_pubkey(&crate::ID);

#[program]
pub mod play_the_market {
    use super::*;

    /// Create (or no-op if it already exists) the caller's game account.
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let game = &mut ctx.accounts.game;
        // init_if_needed: only stamp fields on first creation so re-calling
        // initialize never wipes an in-progress game.
        if game.authority == Pubkey::default() {
            game.authority = ctx.accounts.payer.key();
            game.last_event = EVENT_CHOP;
            game.last_multiplier_bps = 0;
            game.rounds = 0;
            game.last_randomness = [0u8; 32];
            game.last_client_seed = 0;
            game.bump = ctx.bumps.game;
        }
        Ok(())
    }

    /// Ask MagicBlock VRF for randomness. The result arrives asynchronously
    /// in `callback_event`. `client_seed` is echoed back through
    /// `callback_args` so the client can match a callback to its request.
    pub fn request_event(ctx: Context<RequestEvent>, client_seed: u8) -> Result<()> {
        // Caller seed mixes the client seed with the current round so repeat
        // requests from the same player are not identical.
        let mut caller_seed = [0u8; 32];
        caller_seed[0] = client_seed;
        caller_seed[1..5].copy_from_slice(&ctx.accounts.game.rounds.to_le_bytes());
        caller_seed[5..32].copy_from_slice(&ctx.accounts.payer.key().to_bytes()[..27]);

        let ix = create_request_randomness_ix_const(
            RequestRandomnessParams {
                payer: ctx.accounts.payer.key(),
                oracle_queue: ctx.accounts.oracle_queue.key(),
                callback_program_id: ID,
                callback_discriminator: instruction::CallbackEvent::DISCRIMINATOR.to_vec(),
                // Accounts the VRF program passes to callback_event, in the
                // order declared after the injected vrf_program_identity
                // signer: [game (writable), payer (readonly)].
                accounts_metas: Some(vec![
                    SerializableAccountMeta {
                        pubkey: ctx.accounts.game.key(),
                        is_signer: false,
                        is_writable: true,
                    },
                    SerializableAccountMeta {
                        pubkey: ctx.accounts.payer.key(),
                        is_signer: false,
                        is_writable: false,
                    },
                ]),
                caller_seed,
                // Borsh-encoded extra callback argument: client_seed: u8.
                callback_args: Some(vec![client_seed]),
            },
            PROGRAM_IDENTITY,
        );
        ctx.accounts
            .invoke_signed_vrf(&ctx.accounts.payer.to_account_info(), &ix)?;
        Ok(())
    }

    /// VRF callback. Only the MagicBlock VRF program can invoke this: the
    /// `#[vrf_callback]` macro injects a `vrf_program_identity` signer
    /// constrained to the scoped identity PDA for this program.
    pub fn callback_event(
        ctx: Context<CallbackEvent>,
        randomness: [u8; 32],
        client_seed: u8,
    ) -> Result<()> {
        // roll in 0..=99, same derivation the frontend demo uses.
        let roll = (randomness[0] as u16 * 100 / 256) as u8;
        let (event, multiplier_bps) = event_from_roll(roll);
        let game = &mut ctx.accounts.game;
        game.last_event = event;
        game.last_multiplier_bps = multiplier_bps;
        game.rounds = game.rounds.saturating_add(1);
        game.last_randomness = randomness;
        game.last_client_seed = client_seed;
        msg!(
            "market event {} multiplier_bps {} round {}",
            event,
            multiplier_bps,
            game.rounds
        );
        Ok(())
    }
}

pub const EVENT_CRASH: u8 = 0;
pub const EVENT_DIP: u8 = 1;
pub const EVENT_CHOP: u8 = 2;
pub const EVENT_RALLY: u8 = 3;
pub const EVENT_MOON: u8 = 4;
pub const EVENT_JACKPOT: u8 = 5;

/// Map a roll in 0..=99 to (event tier, multiplier in basis points).
/// 10_000 bps = 100%, so -8_000 bps = -80%, +20_000 bps = +200%.
pub fn event_from_roll(roll: u8) -> (u8, i32) {
    match roll {
        0..=11 => (EVENT_CRASH, -8_000),
        12..=37 => (EVENT_DIP, -3_500),
        38..=67 => (EVENT_CHOP, 0),
        68..=86 => (EVENT_RALLY, 2_500),
        87..=96 => (EVENT_MOON, 8_000),
        _ => (EVENT_JACKPOT, 20_000),
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init_if_needed,
        payer = payer,
        space = 8 + Game::INIT_SPACE,
        seeds = [b"game", payer.key().as_ref()],
        bump
    )]
    pub game: Account<'info, Game>,
    pub system_program: Program<'info, System>,
}

/// `#[vrf]` injects program_identity / vrf_program / slot_hashes /
/// system_program and provides `invoke_signed_vrf`.
#[vrf]
#[derive(Accounts)]
pub struct RequestEvent<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"game", payer.key().as_ref()],
        bump = game.bump,
        constraint = game.authority == payer.key() @ GameError::WrongAuthority
    )]
    pub game: Account<'info, Game>,
    /// CHECK: MagicBlock VRF oracle queue (base layer / devnet default queue).
    #[account(mut, address = vrf::consts::DEFAULT_QUEUE)]
    pub oracle_queue: UncheckedAccount<'info>,
}

/// `#[vrf_callback]` injects the scoped `vrf_program_identity` signer as the
/// first account; the remaining accounts are the ones named in
/// `accounts_metas` at request time.
#[vrf_callback]
#[derive(Accounts)]
pub struct CallbackEvent<'info> {
    #[account(
        mut,
        seeds = [b"game", payer.key().as_ref()],
        bump = game.bump
    )]
    pub game: Account<'info, Game>,
    /// CHECK: player key, only used to derive the game PDA seeds.
    pub payer: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Game {
    pub authority: Pubkey,
    /// Last market event tier: 0 CRASH, 1 DIP, 2 CHOP, 3 RALLY, 4 MOON, 5 JACKPOT.
    pub last_event: u8,
    /// Last multiplier in basis points (e.g. -8000 = -80%, 20000 = +200%).
    pub last_multiplier_bps: i32,
    /// Number of VRF callbacks settled for this player.
    pub rounds: u32,
    /// Raw verified randomness from the last callback.
    pub last_randomness: [u8; 32],
    /// Client seed echoed from the last settled request.
    pub last_client_seed: u8,
    pub bump: u8,
}

#[error_code]
pub enum GameError {
    #[msg("Game account authority does not match payer")]
    WrongAuthority,
}
