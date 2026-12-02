# NFT Staking on Metaplex Core — Design

Date: 2026-12-02

## Intent

A learning project (Turbin3 assignment). The goal is for the learner to *understand*
Metaplex Core plugins and PDA-signed CPIs by building a staking program step by
step, writing the key logic themselves. Working code matters; understanding matters more.

## Goals

- Base staking: stake / unstake a Core NFT (frozen while staked).
- Task 1a `claim_rewards`: mint accrued rewards; NFT stays staked and frozen.
- Task 1b `burn_staked_nft`: burn a staked NFT via BurnDelegate for a large one-time bonus.
- Task 1c `"total_staked"` Attribute on the Collection, +1 on stake, −1 on unstake/burn.
- Task 2 (optional): Oracle external plugin restricting Transfer to 09:00–17:00 UTC,
  permissionless crank with a lamport reward, and a program `transfer_nft` instruction.

## Non-goals

- No frontend. No mainnet deploy. No marketplace integration.

## Anti-goals

- Code the learner can't explain. Every stage ends with the learner able to say
  *which account signs, and why Core accepts that signature*.

## Constraints (verified 2026-12-02)

- Toolchain matches sibling `turbin3_token_22`: Anchor 1.2.2, Rust 1.89 toolchain file,
  LiteSVM Rust tests.
- `mpl-core = "0.12.1"` **without** its `anchor` feature (that feature pins anchor-lang 0.31/0.32).
  Default features share `solana-program` 3.x with Anchor 1.2.2; a CPI via
  `AddPluginV1CpiBuilder::invoke_signed` compile-checks cleanly.
- Tests need the mpl-core program binary: `solana program dump` from mainnet into
  `tests/fixtures/mpl_core.so`, loaded into LiteSVM.

## Approaches considered

| Approach | Trade-off | Decision |
|---|---|---|
| A. Build incrementally from scratch in 5 stages | Slower, but each concept is learned before it's depended on | **Chosen** |
| B. Find a reference program and extend | Faster start, but skips the foundational freeze/authority lesson | Rejected (no starter code exists anyway) |
| C. Full skeleton with TODOs everywhere | Fastest to "works", least understanding | Rejected — conflicts with learning goal |

## Architecture

### Authorities (the core idea of the whole project)

- **`update_authority` PDA** — seeds `["update_authority", collection]`. Set as the
  Collection's update authority at creation. Because the program can sign for it, the
  program can (a) edit Collection Attributes (Task 1c), (b) add the Oracle adapter (Task 2).
- **FreezeDelegate & BurnDelegate** are *owner-managed* plugins: adding them requires the
  NFT owner's signature (they sign `stake`). Their plugin authority is set to the
  `update_authority` PDA so the program can later thaw/burn without the owner's key.
- Rule of thumb the learner should internalize: *owner-managed plugins need the owner to add
  them; authority-managed plugins need the update authority.*

### Accounts

- **Config PDA** `["config"]`: admin, `rewards_per_second` (u64), `burn_bonus` (u64),
  `reward_mint`, bumps.
- **Reward mint**: Token-2022 (ties to the learner's previous project), mint authority = Config PDA.
  Use `anchor_spl::token_interface` so classic SPL would also work.
- **Stake timing** is stored on the NFT itself via an asset-level **Attributes** plugin
  (`staked_at`, `last_claimed_at`) rather than a separate StakeRecord PDA. Reason: Task 1c
  already requires Attributes, so this teaches the plugin once and reuses it; no extra rent.

### Instructions by stage

1. **Base**
   - `initialize_config`, `create_collection` (update authority = PDA),
     `mint_nft` (in collection), `stake`, `unstake`.
   - `stake`: add FreezeDelegate{frozen:true} + BurnDelegate (authority = PDA), write
     timing Attributes.
   - `unstake`: pay pending rewards, thaw, remove FreezeDelegate (+ BurnDelegate), clear timing.
2. **`claim_rewards`**: `reward = (now − last_claimed_at) × rewards_per_second`; mint to
   user ATA (init_if_needed); set `last_claimed_at = now`. Freeze untouched.
3. **`burn_staked_nft`**: pay pending rewards + `burn_bonus`; thaw (frozen assets reject burn),
   then `BurnV1` signed by PDA as BurnDelegate authority; decrement `total_staked`.
4. **Collection stats**: helper that reads the Collection's Attributes, parses
   `"total_staked"`, applies ±1 with checked math, writes back (UpdateCollectionPluginV1
   signed by PDA; AddCollectionPluginV1 on first use).
5. **Oracle (optional)**
   - `init_oracle`: Oracle PDA `["oracle"]` laid out per mpl-core's `OracleValidation::V1`
     (create/transfer/burn/update results); vault PDA `["vault"]` funded with lamports.
   - Add `Oracle` external plugin adapter to the Collection: lifecycle check `Transfer` only,
     capability `Reject`, base address = Oracle PDA.
   - `crank_oracle` (permissionless): reads `Clock`, sets transfer = Pass inside 09–17 UTC,
     Rejected outside. Pays a fixed reward from vault **only if** the state actually flips and
     `now` is within a window (e.g. 5 min) of a boundary.
   - `transfer_nft`: `TransferV1` CPI with the Oracle PDA passed as a remaining account.

## Learner contributions (what they write themselves)

- Stage 1: the stake-time plugin list + which signer seeds to pass.
- Stage 2: reward math (overflow-safe, time unit choice).
- Stage 3: ordering of thaw → burn → reward and why order matters.
- Stage 4: Attribute read-modify-write helper.
- Stage 5: crank window logic and when to pay.

## Testing

LiteSVM tests per stage in `programs/<name>/tests/`. Time-dependent logic tested by
warping the `Clock` sysvar. Each stage's tests must pass before the next begins.

## Calls made by Claude (open to correction)

- Token-2022 reward mint; Attributes-on-asset for timing instead of a StakeRecord PDA;
  numeric parameters (rate, bonus, crank window) are config values, not constants;
  unstake auto-claims pending rewards; burn also pays pending rewards on top of the bonus.
