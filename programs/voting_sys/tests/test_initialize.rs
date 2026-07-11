use {
    anchor_lang::{
        prelude::*,
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

#[test]
fn test_init_poll_and_candidate() {
    let program_id = voting_sys::id();

    let payer = Keypair::new();

    let poll_id: u64 = 1;
    let candidate = "Alice".to_string();

    let (poll_pda, _) = Pubkey::find_program_address(
        &[b"poll", &poll_id.to_le_bytes()],
        &program_id,
    );

    let (candidate_pda, _) = Pubkey::find_program_address(
        &[&poll_id.to_le_bytes(), candidate.as_bytes()],
        &program_id,
    );

    let mut svm = LiteSVM::new();

    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/voting_sys.so"
    ));

    svm.add_program(program_id, bytes).unwrap();

    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();

    //--------------------------------------------------------
    // Init Poll
    //--------------------------------------------------------

    let instruction = Instruction::new_with_bytes(
        program_id,
        &voting_sys::instruction::InitPool {
            poll_id,
            start: 100,
            end: 200,
            name: "Election".to_string(),
            description: "President Election".to_string(),
        }
        .data(),
        voting_sys::accounts::InitPool {
            signer: payer.pubkey(),
            poll_account: poll_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let blockhash = svm.latest_blockhash();

    let message =
        Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);

    let tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(message), &[&payer]).unwrap();

    svm.send_transaction(tx).unwrap();

    //--------------------------------------------------------
    // Verify Poll
    //--------------------------------------------------------

    let poll_account = svm.get_account(&poll_pda).unwrap();

    let mut data = poll_account.data.as_slice();

    let poll =
        voting_sys::PollAccount::try_deserialize(&mut data).unwrap();

    assert_eq!(poll.poll_name, "Election");
    assert_eq!(poll.description, "President Election");
    assert_eq!(poll.poll_option_index, 0);

    //--------------------------------------------------------
    // Initialize Candidate
    //--------------------------------------------------------

    let instruction = Instruction::new_with_bytes(
        program_id,
        &voting_sys::instruction::InitializeCandidate {
            poll_id,
            candidate: candidate.clone(),
        }
        .data(),
        voting_sys::accounts::InitializedCandidate {
            signer: payer.pubkey(),
            poll_account: poll_pda,
            candidate_account: candidate_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let blockhash = svm.latest_blockhash();

    let message =
        Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);

    let tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(message), &[&payer]).unwrap();

    svm.send_transaction(tx).unwrap();

    //--------------------------------------------------------
    // Verify Candidate
    //--------------------------------------------------------

    let candidate_account = svm.get_account(&candidate_pda).unwrap();

    let mut data = candidate_account.data.as_slice();

    let candidate_state =
        voting_sys::CandidateSpace::try_deserialize(&mut data).unwrap();

    assert_eq!(candidate_state.candidate_name, "Alice");
    assert_eq!(candidate_state.candidate_vote, 0);

    //--------------------------------------------------------
    // Verify Poll Updated
    //--------------------------------------------------------

    let poll_account = svm.get_account(&poll_pda).unwrap();

    let mut data = poll_account.data.as_slice();

    let poll =
        voting_sys::PollAccount::try_deserialize(&mut data).unwrap();

    assert_eq!(poll.poll_option_index, 1);
}