mod banco; // Importa o módulo encapsulado src/banco.rs

use banco::{transferir, Conta, Recibo};

// ETAPA 4 (Definições): Abstração via Trait (composição em vez de herança)

trait Tarifavel {
    fn calcular_tarifa(&self, valor: f64) -> f64;
}

struct ContaComum;
struct ContaEmpresarial;

impl Tarifavel for ContaComum {
    fn calcular_tarifa(&self, valor: f64) -> f64 {
        valor * 0.01 // 1% de tarifa
    }
}

impl Tarifavel for ContaEmpresarial {
    fn calcular_tarifa(&self, _valor: f64) -> f64 {
        2.50 // Tarifa fixa
    }
}

// ETAPA 3 (Definição): Armazenamento (Stack/Heap), Ownership e Borrowing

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

    // --- EXECUÇÃO ETAPA 2: Tratamento explícito de erros com Result e match ---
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

    // --- EXECUÇÃO ETAPA 3: Ownership e Borrowing ---
    // ROTEIRO AO VIVO: Apague o '&' abaixo e na assinatura de registrar_auditoria,
    // rode 'cargo run' para mostrar o Borrow Checker barrando o uso após Move, e restaure.
    registrar_auditoria(&recibo1);
    println!("[COMPROVANTE] Cliente visualiza: {}\n", recibo1.descricao);

    // --- EXECUÇÃO ETAPA 4: Polimorfismo (Traits) e Paradigma Funcional ---
    let plano_comum = ContaComum;
    let plano_empresa = ContaEmpresarial;
    println!(
        "[TARIFAS] Comum: R$ {:.2} | Empresarial: R$ {:.2}",
        plano_comum.calcular_tarifa(1200.0),
        plano_empresa.calcular_tarifa(1200.0)
    );

    // Vetor dinâmico na Heap (Vec) + Closures + Iteradores (Zero-Cost Abstractions)
    let recibo2 = transferir(&mut ana, &mut bruno, 300.0).unwrap();
    let recibo3 = transferir(&mut bruno, &mut ana, 1500.0).unwrap();
    let historico: Vec<Recibo> = vec![recibo1, recibo2, recibo3];

    let total_alto_valor: f64 = historico
        .iter()
        .filter(|r| r.valor >= 1000.0) // Closure capturando critério de filtro
        .map(|r| r.valor)
        .sum();

    println!(
        "[RELATÓRIO] Soma dos PIX >= R$ 1.000,00: R$ {:.2}",
        total_alto_valor
    );
    println!(
        "[SALDOS FINAIS] Ana: R$ {:.2} | Bruno: R$ {:.2}",
        ana.consultar_saldo(),
        bruno.consultar_saldo()
    );
}