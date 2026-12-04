pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("CfMXarkB2Bgkku8miKqhKQg7HCJJ1MFoLKRiYQHaUge1");

#[program]
pub mod nft_staking {
    #[allow(unused_imports)]
    use super::*;
}
