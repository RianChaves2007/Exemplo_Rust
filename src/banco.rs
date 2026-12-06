
// ETAPA 1: Valores, Sistemas de Tipos (Tipos Algébricos) e Encapsulamento

#[derive(Debug, PartialEq)]
pub enum StatusConta {
    Ativa,
    Bloqueada,
}

// Enum carregando dados: modela falhas no sistema de tipos (substitui null e exceções)
#[derive(Debug)]
pub enum ErroTransacao {
    SaldoInsuficiente { disponivel: f64, solicitado: f64 },
    ContaBloqueada,
    ValorInvalido,
}

// Separação entre dados (struct) e comportamento (impl). Não há classes/herança.
pub struct Conta {
    pub titular: String, // Público
    saldo: f64,          // Privado por padrão (encapsulamento estrito)
    status: StatusConta, // Privado por padrão
}

impl Conta {
    pub fn nova(titular: &str, saldo_inicial: f64) -> Self {
        Self {
            titular: String::from(titular), // String dinâmica alocada na Heap
            saldo: saldo_inicial,
            status: StatusConta::Ativa,
        }
    }

    pub fn consultar_saldo(&self) -> f64 {
        self.saldo // Retorno implícito (baseado em expressão, sem ';')
    }

    pub fn bloquear(&mut self) {
        self.status = StatusConta::Bloqueada;
    }
}

// ETAPA 2: Amarrações (let / let mut) e Sequenciadores (match / Result)

#[derive(Debug)]
pub struct Recibo {
    pub descricao: String,
    pub valor: f64,
}

pub fn transferir(
    origem: &mut Conta,
    destino: &mut Conta,
    valor: f64,
    ) -> Result<Recibo, ErroTransacao> {
        
    if valor <= 0.0 {
        return Err(ErroTransacao::ValorInvalido);
    }

    // Sequenciador match: Pattern Matching exaustivo (compilador obriga tratar todos os casos)
    match (&origem.status, &destino.status) {
        (StatusConta::Bloqueada, _) | (_, StatusConta::Bloqueada) => {
            return Err(ErroTransacao::ContaBloqueada);
        }
        (StatusConta::Ativa, StatusConta::Ativa) => {}
    }

    if origem.saldo < valor {
        return Err(ErroTransacao::SaldoInsuficiente {
            disponivel: origem.saldo,
            solicitado: valor,
        });
    }

    // Mutação explícita permitida apenas via referência mutável (&mut)
    origem.saldo -= valor;
    destino.saldo += valor;

    // Amarração imutável por padrão (let) com inferência de tipo
    let descricao = format!(
        "PIX de R$ {:.2} | {} -> {}",
        valor, origem.titular, destino.titular
    );

    Ok(Recibo { descricao, valor })
}