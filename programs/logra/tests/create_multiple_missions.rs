use std::format;

use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas, prelude::Pubkey, solana_program::system_program};
use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_message::{Instruction, Message};
use solana_signer::Signer;
use solana_transaction::Transaction;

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
    let mission_id = match svm.get_account(&mission_counter_pda){
        Some(account) => {
            logra::MissionCounter::try_deserialize(
                &mut account.data.as_slice()
            )
            .unwrap()
            .count
        }
        None => 0,
    };

    // Derivar PDA de la misión
    let (mission_pda, _) = Pubkey::find_program_address(
        &[
            logra::constants::MISSION_SEED,
            creator_pubkey.as_ref(),
            mission_id.to_le_bytes().as_ref(),
        ],
        &logra::ID,
    );

    // Data para la instrucción de Crear Misión
    let instruction_data = logra::instruction::CreateMission {
        name: format!("Missión {}", mission_id + 1),
        description: "Misión de prueba".to_string(),
        start_at: None,
        end_at: None,
    };

    // Cuentas para la instrucción de Crear Misión
    let accounts = logra::accounts::CreateMission {
        creator: creator_pubkey,
        mission_counter: mission_counter_pda,
        mission: mission_pda,
        system_program: system_program::ID,
    };

    // Construir la instrucción
    let instruction = Instruction{
        program_id: logra::ID,
        accounts: accounts.to_account_metas(None),
        data: instruction_data.data(),
    };

    // Crear el mensaje de la transacción
    let message = Message::new(
        &[instruction],
        Some(&creator_pubkey)
    );

    // Crear y firmar la transacción
    let transaction = Transaction::new(&[creator], message, svm.latest_blockhash());

    svm.send_transaction(transaction)
        .unwrap_or_else(|error| panic!("Error creando misión: {error:#?}"));

    mission_pda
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
