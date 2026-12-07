mod banco; // Importa o módulo encapsulado src/banco.rs

use banco::{transferir, Conta, Recibo};

// Recebe &Recibo (empréstimo imutável) para ler sem tomar posse (Move) da Heap
fn registrar_auditoria(recibo: &Recibo) {
    println!("[AUDITORIA] Registrado: {}", recibo.descricao);
}

fn main() {
    println!("=== SISTEMA MINI-PIX (RUST) ===\n");

    // Amarrações mutáveis explícitas (let mut)
    let mut ana = Conta::nova("Ana", 2000.0);
    let mut bruno = Conta::nova("Bruno", 500.0);
    let mut carlos = Conta::nova("Carlos", 100.0);
    carlos.bloquear();


    let recibo1 = match transferir(&mut ana, &mut bruno, 1200.0) {
        Ok(recibo) => {
            println!("[SUCESSO] {}", recibo.descricao);
            recibo
        }
        Err(erro) => panic!("Falha inesperada: {:?}", erro),
    };

    // Simulando erro previsto em tempo de compilação (sem try/catch)
    match transferir(&mut carlos, &mut bruno, 50.0) {
        Ok(_) => {}
        Err(erro) => println!("[BLOQUEADO] Erro tratado via Result: {:?}\n", erro),
    }

    // Apagar '&' para mostrar
    registrar_auditoria(&recibo1);
    println!(
        "[COMPROVANTE] Cliente visualiza: {} (Valor: R$ {:.2})\n",
        recibo1.descricao, recibo1.valor
    );

    println!(
        "[SALDOS FINAIS] Ana: R$ {:.2} | Bruno: R$ {:.2}",
        ana.consultar_saldo(),
        bruno.consultar_saldo()
    );
}