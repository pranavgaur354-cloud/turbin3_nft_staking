use anchor_lang::prelude::*;

/// PDA holding global settings (admin, reward rate, burn bonus).
#[constant]
pub const CONFIG_SEED: &[u8] = b"config";

/// Data-less PDA that is the Collection's update authority and the authority
/// of every FreezeDelegate / BurnDelegate plugin our program adds.
/// Full seeds: ["update_authority", collection]
#[constant]
pub const UPDATE_AUTHORITY_SEED: &[u8] = b"update_authority";

/// Token-2022 reward mint PDA.
#[constant]
pub const REWARD_MINT_SEED: &[u8] = b"reward_mint";

/// Attribute keys written on each staked asset (values = unix seconds as decimal strings).
pub const ATTR_STAKED_AT: &str = "staked_at";
pub const ATTR_LAST_CLAIMED_AT: &str = "last_claimed_at";
