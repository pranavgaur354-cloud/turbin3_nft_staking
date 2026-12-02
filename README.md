# Turbin3 — NFT Staking on Metaplex Core

A learning project: a Solana (Anchor 1.2.2) program for staking Metaplex Core NFTs.

## Features (planned)
- Stake / unstake Core NFTs (frozen via FreezeDelegate while staked)
- `claim_rewards` — collect rewards without unstaking
- `burn_staked_nft` — burn a staked NFT via BurnDelegate for a one-time bonus
- `total_staked` Attribute tracked on the Collection
- *(Optional)* Oracle plugin: transfers allowed only 09:00–17:00 UTC, with a permissionless crank

See the design: [`docs/superpowers/specs/2026-12-02-nft-staking-core-design.md`](docs/superpowers/specs/2026-12-02-nft-staking-core-design.md)

## Status
Design approved. Stage 1 (base stake/unstake) in progress.
