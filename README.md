# Mini-PIX em Rust — Estudo de Caso (Linguagens de Programação)

Este projeto é um estudo de caso prático desenvolvido para a disciplina de **Linguagens de Programação** (PUC Minas). Ele simula o núcleo de processamento de transações bancárias utilizando **apenas a biblioteca padrão do Rust (`std`)**, sem dependências externas, para demonstrar os principais conceitos teóricos da disciplina aplicados na prática.

---

## Estrutura do Projeto e Execução

```text
mini_pix/
├── Cargo.toml       # Manifesto do projeto (metadados e dependências)
├── README.md        # Documentação e guia de apresentação
└── src/
    ├── banco.rs     # Etapas 1 e 2: Modelagem, Encapsulamento e Regras de Fluxo
    └── main.rs      # Etapas 3 e 4: Memória (Ownership/Borrowing), Traits e Iteradores
```

### Como executar
Certifique-se de ter o **Rust** (`rustup` e `cargo`) instalado. No terminal, dentro da pasta raiz do projeto, execute:

```bash
cargo run
```

---

## Etapa 1: Valores, Sistemas de Tipos e Encapsulamento

**Arquivo:** `src/banco.rs`

Em Rust, não existem classes tradicionais com herança. A linguagem é modelada com a separação do que seriam as classe para o que seriam os métodos dessas classes. Isso acontece como:

* Os **dados relacionandos** à uma entidade são agrupados com `struct`.

* Para que funções que trabalhem com esses dados (métodos), é utilizado um bloco `impl` (abreviação de **implementação**) que é associado a uma estrutura e pode ser usado para agrupar funções.

* Se você conhece **Java** ou **C++** também deve saber o que é uma **interface**, uma forma de descrever comportamentos (métodos) que diferentes tipos podem compartilhar. No Rust temos bloco `trait` (traço).

* O Rust possui seus próprios `traits` implícitos. E eles podem ser atribuídos às estruturas por meio do **atributo de macro**. No exemplo, `#[derive(Debug, PartialEq)]` introduz:

    * `Debug` - formatação para depuração. Permite imprimir uma `struct` ou `enum` utizando `{:?}` no comando `println!()`;

    * `PartialEq` - comparação de igualdade. Ex.: `status == StatusConta::Bloqueada`

>**Sistemas de Tipos (Tipos Algébricos):** Em linguagens como C ou Java, um `enum` geralmente serve apenas para listar constantes simples. No Rust, o `enum` é um Tipo Algébrico de Dados (**Tipo Soma** / **Tagged Union**): cada variante pode carregar seus próprios dados anexados.
>
> **Encapsulamento:** Tudo em um módulo é **privado por padrão**. Apenas o que é marcado explicitamente com `pub` fica visível externamente. Assim, o campo `saldo` só pode ser alterado por métodos controlados.

```rust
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

// Separação entre dados (struct) e comportamento (impl)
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
```

---

## Etapa 2: Amarrações e Sequenciadores

**Arquivos:** `src/banco.rs` e `src/main.rs`

>* **Amarrações (*Bindings*):** Por influência do paradigma funcional, toda amarração (`let`) é **imutável por padrão**. Para alterar um dado, é obrigatório declarar explicitamente `let mut` (ou receber uma referência mutável `&mut`).
>
>* **Sequenciadores:** Rust não utiliza exceções (`try/catch`) nem valores nulos (`null`). Operações que podem falhar retornam o tipo `Result<Ok, Err>`. O sequenciador `match` realiza *Pattern Matching* **exaustivo**, obrigando o programador a tratar todos os casos em tempo de compilação.

```rust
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

    // Pattern Matching exaustivo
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

    origem.saldo -= valor;
    destino.saldo += valor;

    // Amarração imutável por padrão com inferência de tipo
    let descricao = format!(
        "PIX de R$ {:.2} | {} -> {}",
        valor, origem.titular, destino.titular
    );

    Ok(Recibo { descricao, valor })
}
```

No `src/main.rs`, o resultado é tratado explicitamente via `match`:

```rust
let recibo1 = match transferir(&mut ana, &mut bruno, 1200.0) {
    Ok(recibo) => {
        println!("[SUCESSO] {}", recibo.descricao);
        recibo
    }
    Err(erro) => panic!("Falha inesperada: {:?}", erro),
};

match transferir(&mut carlos, &mut bruno, 50.0) {
    Ok(_) => {}
    Err(erro) => println!("[BLOQUEADO] Erro tratado via Result: {:?}\n", erro),
}
```

---

## Etapa 3: Armazenamento, *Ownership* e *Borrowing*

**Arquivo:** `src/main.rs`

Rust gerencia a memória de forma determinística **sem *Garbage Collector*** e sem `malloc`/`free` manuais:

* **Stack vs. Heap:** Tipos de tamanho fixo (`f64`) ficam na *Stack*; tipos dinâmicos (`String`, `Vec`) ficam na *Heap*.
* **Ownership (Posse):** Cada valor na *Heap* tem um único dono por vez. Quando o dono sai de escopo, a memória é liberada automaticamente (RAII).
* **Borrowing (Empréstimo):** Para ler um dado sem transferir a posse (*Move*), passamos uma referência imutável (`&`). O **Borrow Checker** valida essas regras em tempo de compilação, impedindo *use-after-free* e *dangling pointers*.

```rust
// Recebe &Recibo (empréstimo imutável) para ler sem tomar posse da memória na Heap
fn registrar_auditoria(recibo: &Recibo) {
    println!("[AUDITORIA] Registrado: {}", recibo.descricao);
}
```

```rust
// Chamada no main.rs:
registrar_auditoria(&recibo1);
println!("[COMPROVANTE] Cliente visualiza: {}\n", recibo1.descricao);
```

> **Demonstração do Borrow Checker:** Se o operador `&` for removido da assinatura de `registrar_auditoria` e de sua chamada, a posse de `recibo1` será movida (*Move*) para dentro da função e liberada ao final dela. Ao tentar imprimir `recibo1.descricao` na linha seguinte, o compilador bloqueará a compilação com o erro `borrow of moved value`.

---

## Etapa 4: Abstração e Paradigmas de Programação

**Arquivo:** `src/main.rs`

* **Abstração (`trait`):** Em vez de herança de classes, Rust usa **composição** por meio de *Traits* (contratos de comportamento), oferecendo polimorfismo de forma limpa e desacoplada.
* **Paradigma Multiparadigma (Funcional):** O uso de *Closures* (`|r| ...`) e Iteradores encadeados (`.iter().filter().map().sum()`) demonstra o estilo funcional declarativo com **Abstrações de Custo Zero** (*Zero-Cost Abstractions*), compilando com o mesmo desempenho de um laço imperativo em C.

```rust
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
```

Processamento em lote no `src/main.rs`:

```rust
let recibo2 = transferir(&mut ana, &mut bruno, 300.0).unwrap();
let recibo3 = transferir(&mut bruno, &mut ana, 1500.0).unwrap();
let historico: Vec<Recibo> = vec![recibo1, recibo2, recibo3];

let total_alto_valor: f64 = historico
    .iter()
    .filter(|r| r.valor >= 1000.0) // Closure
    .map(|r| r.valor)
    .sum();

println!(
    "[RELATÓRIO] Soma dos PIX >= R$ 1.000,00: R$ {:.2}",
    total_alto_valor
);
```

---

## Resumo dos Conceitos de LP Abordados

| Etapa | Arquivo | Conceitos de Linguagens de Programação |
| :--- | :--- | :--- |
| **Etapa 1** | `src/banco.rs` | Valores, Sistemas de Tipos (Tipos Algébricos) e Encapsulamento |
| **Etapa 2** | `src/banco.rs` / `main.rs` | Amarrações (`let`/`mut`) e Sequenciadores (`match`, `Result`) |
| **Etapa 3** | `src/main.rs` | Armazenamento (*Stack/Heap*, *Ownership*, *Borrowing*, RAII) |
| **Etapa 4** | `src/main.rs` | Abstração (*Traits*) e Paradigmas de Programação (Funcional/Iteradores) |

---

## Referências Recomendadas

* **Documentação Oficial do Rust (PT-BR):** [https://rust-lang.org/pt-BR/](https://rust-lang.org/pt-BR/)
* **W3Schools Rust Tutorial:** [https://www.w3schools.com/rust/index.php](https://www.w3schools.com/rust/index.php)