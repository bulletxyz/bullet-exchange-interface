use borsh::{BorshDeserialize, to_vec};
use bullet_exchange_interface::address::Address;
use bullet_exchange_interface::transaction::timelock::{ProposalId, ProposalKey};
use bullet_exchange_interface::transaction::{RuntimeCall, TimelockCall};

fn clean(proposal_keys: Vec<ProposalKey<Address>>) -> RuntimeCall {
    RuntimeCall::Timelock(TimelockCall::CleanExpiredProposals { proposal_keys })
}

#[test]
fn clean_expired_proposals_borsh_layout() {
    let key = ProposalKey(Address([0xAB; 32]), ProposalId([0xCD; 32]));
    let mut one_key = vec![9, 2, 1, 0, 0, 0];
    one_key.extend([0xAB; 32]);
    one_key.extend([0xCD; 32]);

    for (name, call, expected) in [
        ("no keys", clean(vec![]), vec![9, 2, 0, 0, 0, 0]),
        ("one key", clean(vec![key]), one_key),
    ] {
        let bytes = to_vec(&call).unwrap();
        assert_eq!(bytes, expected, "{name}");
        assert_eq!(RuntimeCall::try_from_slice(&bytes).unwrap(), call, "{name}");
    }
}

#[test]
fn proposal_key_displays_as_the_runtime_cursor() {
    let key = ProposalKey(Address([0x11; 32]), ProposalId([0x22; 32]));

    assert_eq!(
        key.to_string(),
        format!("{}/proposals/0x{}", Address([0x11; 32]), "22".repeat(32))
    );
}
