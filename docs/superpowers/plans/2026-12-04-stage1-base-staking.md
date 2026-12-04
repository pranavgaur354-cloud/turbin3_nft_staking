# Stage 1 — Base Core NFT Staking Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A working Anchor program that creates a Core collection owned by a program PDA, mints Core NFTs into it, and lets owners stake (freeze) and unstake (thaw) them.

**Architecture:** One Anchor program `nft_staking`. All Core interaction is CPI through `mpl-core` builders. A data-less PDA `["update_authority", collection]` is the collection's update authority and the authority of the FreezeDelegate/BurnDelegate plugins, so the program signs for every non-owner action. Stake timing lives in an asset-level Attributes plugin.

**Tech Stack:** Anchor 1.2.2, `mpl-core = "0.12.1"` (default features, NOT `anchor`), `anchor-spl` 1.2.2 (token_2022, associated_token), LiteSVM 0.15 Rust tests, Rust toolchain 1.89.0.

**Spec:** `docs/superpowers/specs/2026-12-02-nft-staking-core-design.md`

## Global Constraints

- Mirror `../turbin3_token_22` layout: `src/{lib,constants,error,state,instructions}.rs`, `src/instructions/<ix>.rs` each with a `handle_<ix>` fn, tests in `programs/nft_staking/tests/`.
- `rust-toolchain.toml` channel `1.89.0`; workspace `Cargo.toml` copied from token-22 (overflow-checks = true).
- mpl-core program id `CoREENxT6tW1HoK8ypY1SxRMZTcVPm7R94rH4PZNhX7d`; binary at `tests/fixtures/mpl_core.so` (committed; `.gitignore` already allows it).
- Seeds (exact bytes): `b"config"`, `b"update_authority"`, `b"reward_mint"`.
- Attribute keys (exact strings): `"staked_at"`, `"last_claimed_at"`; values are decimal unix seconds; `"0"` = not staked.
- **Learning mode:** the learner writes (a) the stake plugin construction in Task 4 Step 3 and (b) the `signer_seeds` in Task 5 Step 3. Claude prepares the surrounding file with a `// TODO(learner)` marker and stops for them.

## Review Focus

1. Someone other than the owner calls `stake` on another person's NFT → must fail (owner signature required by Core for owner-managed plugins). Test: `stake_by_non_owner_fails` (Task 4).
2. Staking an already-staked NFT → must fail with `AlreadyStaked`, not silently reset `staked_at`. Test: `double_stake_fails` (Task 4).
3. Unstaking an NFT that isn't staked → must fail with `NotStaked`. Test: `unstake_unstaked_fails` (Task 5).
4. Passing an asset from a *different* collection, or a forged `update_authority` account → must fail (seeds constraint + `asset.collection == collection` check). Test: `stake_wrong_collection_fails` (Task 4).
5. Re-staking after an unstake must work (Attributes plugin already exists → update, not add). Test: `restake_after_unstake_works` (Task 5).

---

### Task 1: Scaffold, dependencies, and LiteSVM harness

**Files:**
- Create: `Anchor.toml`, `Cargo.toml`, `rust-toolchain.toml`, `programs/nft_staking/Cargo.toml`, `programs/nft_staking/src/{lib,constants,error,state,instructions}.rs`
- Create: `tests/fixtures/mpl_core.so`
- Test: `programs/nft_staking/tests/common/mod.rs`, `programs/nft_staking/tests/test_setup.rs`

**Interfaces:**
- Produces (tests/common): `setup() -> (LiteSVM, Keypair /*admin*/)` loading both programs; `send(&mut LiteSVM, &[Instruction], &Keypair, &[&Keypair]) -> Result<(), String>`; `fetch_asset(&LiteSVM, &Pubkey) -> Box<mpl_core::Asset>`; `fetch_collection(&LiteSVM, &Pubkey) -> Box<mpl_core::Collection>`; `update_authority_pda(&Pubkey /*collection*/) -> Pubkey`; `config_pda() -> Pubkey`.

- [ ] **Step 1:** `anchor init` in scratchpad with `--test-template rust` if available, copy structure in; set program name `nft_staking`; `anchor keys sync`.
- [ ] **Step 2:** `solana program dump -u m CoREENxT6tW1HoK8ypY1SxRMZTcVPm7R94rH4PZNhX7d tests/fixtures/mpl_core.so`.
- [ ] **Step 3:** Write `test_setup.rs::programs_load` — asserts `svm.get_account(&mpl_core::ID).unwrap().executable` and same for `nft_staking::id()`.
- [ ] **Step 4:** `anchor build && cargo test -p nft_staking --test test_setup` → PASS.
- [ ] **Step 5:** Commit `chore: scaffold anchor program with mpl-core and litesvm harness`.

### Task 2: `initialize_config`

**Files:** Create `src/instructions/initialize_config.rs`; modify `state.rs`, `lib.rs`. Test: `tests/test_config.rs`.

**Interfaces:**
- Produces: `#[account] pub struct Config { admin: Pubkey, rewards_per_second: u64, burn_bonus: u64, reward_mint: Pubkey, bump: u8, reward_mint_bump: u8 }`; ix `initialize_config(rewards_per_second: u64, burn_bonus: u64)`. Reward mint = Token-2022 PDA `["reward_mint"]`, decimals 6, mint authority = Config PDA.

- [ ] **Step 1:** Test `initialize_config_sets_fields`: after ix, Config deserializes with given values; reward mint's `mint_authority == Some(config_pda)`, decimals 6.
- [ ] **Step 2:** Run → FAIL (ix missing).
- [ ] **Step 3:** Implement with Anchor `init` constraints (`mint::authority = config`, `mint::token_program = token_program`).
- [ ] **Step 4:** Run → PASS. Also test `initialize_config_twice_fails`.
- [ ] **Step 5:** Commit `feat: initialize_config with token-2022 reward mint`.

### Task 3: `create_collection` and `mint_nft`

**Files:** Create `src/instructions/{create_collection,mint_nft}.rs`. Test: `tests/test_mint.rs`.

**Interfaces:**
- Produces: `create_collection(name: String, uri: String)` — accounts `admin` (signer, must equal `config.admin`), `collection` (new keypair signer), `update_authority` (PDA, UncheckedAccount), `config`, `mpl_core_program`, `system_program`. CPI `CreateCollectionV2CpiBuilder` with `.update_authority(Some(pda))`.
- Produces: `mint_nft(name: String, uri: String)` — accounts `admin`, `owner` (UncheckedAccount), `asset` (new keypair signer), `collection`, `update_authority` PDA, `mpl_core_program`, `system_program`. CPI `CreateV2CpiBuilder` with `.collection(Some)`, `.authority(Some(pda))`, `.owner(Some(owner))`, signed by PDA seeds.

- [ ] **Step 1:** Tests `collection_update_authority_is_pda` (`fetch_collection(..).base.update_authority == update_authority_pda(collection)`) and `mint_into_collection` (asset `base.owner == user`, `base.update_authority == UpdateAuthority::Collection(collection)`).
- [ ] **Step 2:** Run → FAIL.
- [ ] **Step 3:** Implement both handlers.
- [ ] **Step 4:** Run → PASS.
- [ ] **Step 5:** Commit `feat: create collection and mint core nft under program pda`.

### Task 4: `stake` — **learner writes the plugin construction**

**Files:** Create `src/instructions/stake.rs`; modify `error.rs`. Test: `tests/test_stake.rs`.

**Interfaces:**
- Consumes: Task 3 accounts/PDA.
- Produces: `stake()` — accounts `owner` (signer, mut), `asset` (mut), `collection` (mut), `update_authority` PDA (seeds `["update_authority", collection]`), `mpl_core_program` (address = mpl_core::ID), `system_program`. Errors: `AlreadyStaked`, `WrongCollection`.
- Three CPIs: `AddPluginV1` FreezeDelegate{frozen:true} with `init_authority = PluginAuthority::Address{address: pda}` (owner signs); `AddPluginV1` BurnDelegate same authority (owner signs); Attributes write `staked_at = last_claimed_at = Clock::unix_timestamp` — `AddPluginV1` if absent, else `UpdatePluginV1` (PDA signs).

- [ ] **Step 1:** Tests: `stake_freezes_and_records_time` (freeze_delegate frozen == true with Address(pda) authority; burn_delegate present; attributes `staked_at` == clock); `staked_nft_cannot_transfer` (owner `TransferV1` fails); `double_stake_fails`; `stake_by_non_owner_fails`; `stake_wrong_collection_fails`.
- [ ] **Step 2:** Run → FAIL.
- [ ] **Step 3:** Claude writes accounts struct + Attributes read/write; **learner fills `// TODO(learner)`: build the FreezeDelegate and BurnDelegate `AddPluginV1CpiBuilder` calls and choose who signs each.**
- [ ] **Step 4:** Run → PASS.
- [ ] **Step 5:** Commit `feat: stake freezes nft via FreezeDelegate`.

### Task 5: `unstake` — **learner writes the signer seeds**

**Files:** Create `src/instructions/unstake.rs`. Test: `tests/test_unstake.rs`.

**Interfaces:**
- Produces: `unstake()` — same accounts as `stake`. CPIs: `UpdatePluginV1` FreezeDelegate{frozen:false} (PDA signs), `RemovePluginV1` FreezeDelegate and BurnDelegate (owner signs), Attributes `staked_at = "0"` (PDA signs). Error: `NotStaked`. (Reward payout added in Stage 2.)

- [ ] **Step 1:** Tests `unstake_thaws_and_allows_transfer`, `unstake_unstaked_fails`, `restake_after_unstake_works`.
- [ ] **Step 2:** Run → FAIL.
- [ ] **Step 3:** Claude writes handler; **learner fills `// TODO(learner)`: the `signer_seeds: &[&[&[u8]]]` for the update_authority PDA** (the PDA-refresher exercise).
- [ ] **Step 4:** Full suite `cargo test -p nft_staking` → all PASS.
- [ ] **Step 5:** Commit `feat: unstake thaws and removes delegates`; push to origin.
