use anchor_lang::{AccountDeserialize, prelude::Pubkey};
use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_signer::Signer;

fn create_mission(svm: &mut LiteSVM, creator: &Keypair) -> Pubkey {
    let creator_pubkey = creator.pubkey();

    // Derivar PDA del contador
    let (mission_counter_pda, _) = Pubkey::find_program_address(
        &[
            logra::constants::MISSION_COUNTER_SEED,
            creator_pubkey.as_ref(),
        ],
        &logra::ID,
    );

    // Obtener el ID de la siguiente misión
    let mission_counter_account = match svm.get_account(&mission_counter_pda){
        Some(account) => {
            logra::MissionCounter::try_deserialize(
                &mut account.data.as_slice()
            )
            .unwrap()
            .count
        }
        None => 0,
    };
}

#[test]
fn test_create_multiple_missions(){
    // ARRANGE: preparar el entorno
    let mut svm = LiteSVM::new();

    // Cargar el programa compilado
    svm.add_program(logra::ID, include_bytes!("../../../target/deploy/logra.so"))
        .unwrap();

    // Crear wallet de prueba
    let creator = Keypair::new();
    // Financiar wallet con SOL de prueba
    svm.airdrop(&creator.pubkey(), 2_000_000_000).unwrap();
    // Verificar que la wallet tiene fondos
    assert!(svm.get_account(&creator.pubkey()).is_some());
}
