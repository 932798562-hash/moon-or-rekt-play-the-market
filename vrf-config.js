// MOON OR REKT — MagicBlock VRF configuration (Solana devnet).
// Live devnet deployment (0tx draft lease to 2027-01-02; own-id deployment
// pending one faucet step — see program/DEPLOYMENT.md).
window.MARKET_VRF_CONFIG = {
  cluster: "devnet",
  rpcUrl: "https://api.devnet.solana.com",
  // Anchor program that requests randomness and consumes the VRF callback.
  programId: "Dk2ZtD57Mm9zMXuj5FUMWCqLeyWmucSpoqdt5SwEHkX5",
  // MagicBlock VRF oracle queue (base layer, devnet) and VRF program.
  oracleQueue: "Cuj97ggrhhidhbu39TijNVqE74xvKJ69gDervRUXAxGh",
  vrfProgramId: "Vrf1RNUjXmQGjmQrQLvJHs9SNkvDJEsRVFPkfSQUwGz",
  // Ephemeral Rollup queue (delegated) — used if the game account is delegated.
  ephemeralQueue: "5hBR571xnXppuCPveTrctfTU7tJLSN94nq7kv7FRK5Tc",
};
