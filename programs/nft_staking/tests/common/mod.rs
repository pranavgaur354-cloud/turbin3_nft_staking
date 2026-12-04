//! Shared LiteSVM helpers for every test file. Include with `mod common;`.
#![allow(dead_code)]

use {
    anchor_lang::{prelude::Pubkey, solana_program::instruction::Instruction},
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

/// Fresh VM with our program + the real mpl-core program, and a funded admin.
pub fn setup() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();
    let ours = include_bytes!(concat!(env!("CARGO_TARGET_TMPDIR"), "/../deploy/nft_staking.so"));
    svm.add_program(nft_staking::id(), ours).unwrap();
    let core = include_bytes!("../fixtures/mpl_core.so");
    svm.add_program(mpl_core::ID, core).unwrap();
    let admin = Keypair::new();
    svm.airdrop(&admin.pubkey(), 100_000_000_000).unwrap();
    (svm, admin)
}

/// Sign and send; Err carries the program logs so failures are readable.
pub fn send(svm: &mut LiteSVM, ixs: &[Instruction], payer: &Keypair, signers: &[&Keypair]) -> Result<(), String> {
    let msg = Message::new_with_blockhash(ixs, Some(&payer.pubkey()), &svm.latest_blockhash());
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    let res = svm.send_transaction(tx).map(|_| ()).map_err(|e| format!("{:?}\n{}", e.err, e.meta.logs.join("\n")));
    svm.expire_blockhash();
    res
}

pub fn fetch_asset(svm: &LiteSVM, asset: &Pubkey) -> Box<mpl_core::Asset> {
    mpl_core::Asset::from_bytes(&svm.get_account(asset).expect("asset missing").data).unwrap()
}

pub fn fetch_collection(svm: &LiteSVM, collection: &Pubkey) -> Box<mpl_core::Collection> {
    mpl_core::Collection::from_bytes(&svm.get_account(collection).expect("collection missing").data).unwrap()
}

pub fn update_authority_pda(collection: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[nft_staking::UPDATE_AUTHORITY_SEED, collection.as_ref()], &nft_staking::id()).0
}

pub fn config_pda() -> Pubkey {
    Pubkey::find_program_address(&[nft_staking::CONFIG_SEED], &nft_staking::id()).0
}
