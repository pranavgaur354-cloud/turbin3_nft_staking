//! Task 1: both programs load into LiteSVM.
//! Run: anchor build && cargo test -p nft_staking --test test_setup
mod common;

#[test]
fn programs_load() {
    let (svm, _admin) = common::setup();
    assert!(svm.get_account(&nft_staking::id()).unwrap().executable, "our program not loaded");
    assert!(svm.get_account(&mpl_core::ID).unwrap().executable, "mpl-core not loaded");
}
