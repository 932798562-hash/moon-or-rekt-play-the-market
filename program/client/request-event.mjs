#!/usr/bin/env node
// Play the Market — devnet client.
//
// Runs initialize + request_event against the deployed program, then polls
// the game PDA until the MagicBlock VRF callback lands (rounds increases).
// Prints tx signatures and the settled state as JSON.
//
// Usage:
//   node client/request-event.mjs [clientSeed]
// Env:
//   RPC_URL      default https://api.devnet.solana.com
//   PAYER_PATH   default ../.keys/payer.json (relative to this file)
//   IDL_PATH     default ../target/idl/play_the_market.json
//   POLL_SECONDS default 180

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import anchor from "@coral-xyz/anchor";
import { Connection, Keypair, PublicKey, SYSVAR_SLOT_HASHES_PUBKEY, SystemProgram } from "@solana/web3.js";

const here = dirname(fileURLToPath(import.meta.url));
const RPC_URL = process.env.RPC_URL || "https://api.devnet.solana.com";
const PAYER_PATH = process.env.PAYER_PATH || join(here, "..", ".keys", "payer.json");
const IDL_PATH = process.env.IDL_PATH || join(here, "..", "target", "idl", "play_the_market.json");
const POLL_SECONDS = Number(process.env.POLL_SECONDS || 180);
const clientSeed = Number(process.argv[2] ?? Math.floor(Math.random() * 256)) & 0xff;

// MagicBlock VRF (base layer / devnet).
const VRF_PROGRAM_ID = new PublicKey("Vrf1RNUjXmQGjmQrQLvJHs9SNkvDJEsRVFPkfSQUwGz");
const DEFAULT_QUEUE = new PublicKey("Cuj97ggrhhidhbu39TijNVqE74xvKJ69gDervRUXAxGh");

const EVENT_NAMES = ["CRASH", "DIP", "CHOP", "RALLY", "MOON", "JACKPOT"];

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Send a built transaction and confirm by HTTP polling (no websocket,
// which is unreliable behind some proxies).
async function sendAndConfirm(connection, tx, payer) {
  const { blockhash, lastValidBlockHeight } = await connection.getLatestBlockhash("confirmed");
  tx.recentBlockhash = blockhash;
  tx.feePayer = payer.publicKey;
  tx.sign(payer);
  const sig = await connection.sendRawTransaction(tx.serialize(), { skipPreflight: false });
  const deadline = Date.now() + 90_000;
  while (Date.now() < deadline) {
    const { value } = await connection.getSignatureStatuses([sig], { searchTransactionHistory: true });
    const st = value[0];
    if (st) {
      if (st.err) throw new Error(`tx ${sig} failed: ${JSON.stringify(st.err)}`);
      if (st.confirmationStatus === "confirmed" || st.confirmationStatus === "finalized") return sig;
    }
    if ((await connection.getBlockHeight("confirmed")) > lastValidBlockHeight) {
      throw new Error(`tx ${sig} expired (blockhash too old)`);
    }
    await sleep(1500);
  }
  throw new Error(`tx ${sig} not confirmed within 90s`);
}

function stateJson(s) {
  return {
    authority: s.authority.toBase58(),
    lastEvent: s.lastEvent,
    lastEventName: EVENT_NAMES[s.lastEvent] ?? `unknown(${s.lastEvent})`,
    lastMultiplierBps: s.lastMultiplierBps,
    rounds: s.rounds,
    lastRandomness: Buffer.from(s.lastRandomness).toString("hex"),
    lastClientSeed: s.lastClientSeed,
    bump: s.bump,
  };
}

async function main() {
  const payer = Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(PAYER_PATH, "utf8"))));
  const idl = JSON.parse(readFileSync(IDL_PATH, "utf8"));
  const connection = new Connection(RPC_URL, "confirmed");
  const wallet = new anchor.Wallet(payer);
  const provider = new anchor.AnchorProvider(connection, wallet, { commitment: "confirmed" });
  const program = new anchor.Program(idl, provider);

  const [gamePda] = PublicKey.findProgramAddressSync(
    [Buffer.from("game"), payer.publicKey.toBuffer()],
    program.programId,
  );
  const [programIdentity] = PublicKey.findProgramAddressSync(
    [Buffer.from("identity")],
    program.programId,
  );

  console.log(JSON.stringify({
    rpc: RPC_URL,
    programId: program.programId.toBase58(),
    payer: payer.publicKey.toBase58(),
    gamePda: gamePda.toBase58(),
    programIdentity: programIdentity.toBase58(),
    oracleQueue: DEFAULT_QUEUE.toBase58(),
    clientSeed,
    balanceSol: (await connection.getBalance(payer.publicKey)) / 1e9,
  }, null, 2));

  const initTx = await sendAndConfirm(connection, await program.methods
    .initialize()
    .accountsPartial({ payer: payer.publicKey, game: gamePda, systemProgram: SystemProgram.programId })
    .transaction(), payer);
  console.log("initialize tx:", initTx);
  console.log("explorer:", `https://explorer.solana.com/tx/${initTx}?cluster=devnet`);

  const before = await program.account.game.fetch(gamePda);
  console.log("state before request:", JSON.stringify(stateJson(before)));

  const requestTx = await sendAndConfirm(connection, await program.methods
    .requestEvent(clientSeed)
    .accountsPartial({
      payer: payer.publicKey,
      game: gamePda,
      oracleQueue: DEFAULT_QUEUE,
      programIdentity,
      vrfProgram: VRF_PROGRAM_ID,
      slotHashes: SYSVAR_SLOT_HASHES_PUBKEY,
      systemProgram: SystemProgram.programId,
    })
    .transaction(), payer);
  console.log("request_event tx:", requestTx);
  console.log("explorer:", `https://explorer.solana.com/tx/${requestTx}?cluster=devnet`);

  const deadline = Date.now() + POLL_SECONDS * 1000;
  while (Date.now() < deadline) {
    await sleep(3000);
    const s = await program.account.game.fetch(gamePda);
    console.log(`poll rounds=${s.rounds} lastEvent=${s.lastEvent} lastClientSeed=${s.lastClientSeed}`);
    if (s.rounds > before.rounds) {
      console.log("VRF CALLBACK LANDED");
      console.log("state after callback:", JSON.stringify(stateJson(s), null, 2));
      return;
    }
  }
  console.error(`callback did not land within ${POLL_SECONDS}s (rounds still ${before.rounds})`);
  process.exit(2);
}

main().catch((e) => {
  console.error(e);
  if (e.logs) console.error(e.logs.join("\n"));
  process.exit(1);
});
