# Crypto1 em Rust

Projeto didático com implementação do núcleo da cifra Crypto1 e duas operações explícitas para cifrar e decifrar bytes. Não depende de bibliotecas externas.

## Executar

Na raiz do repositório:

```bash
cd code-tests
cargo run -- cifrar 000102030405 "Olá, TCC!"
# 3fad51997556a9d03f8a

cargo run -- decifrar 000102030405 3fad51997556a9d03f8a
# Olá, TCC!
```

A chave tem **12 dígitos hexadecimais**, equivalentes a 48 bits. `encrypt` e `decrypt` também são aceitos no lugar dos comandos em português. Para verificar o projeto, use `cargo test`.

## Procurar uma chave em uma faixa

Uma mensagem cifrada não informa por si só quando uma tentativa de decifragem está correta. Por isso, o comando de busca exige um **trecho conhecido** do texto original, com pelo menos três bytes. O trecho pode aparecer em qualquer posição. No exemplo abaixo, a mensagem começa com `TCC:` e a chave está dentro da faixa pequena de `000000000000` a `0000000000ff`:

```bash
cargo run -- cifrar 00000000002a "TCC: ensaio autorizado"
# f14b119f1c4f1f876fe3c88ec9f6099257834f0a4aec

cargo run -- buscar f14b119f1c4f1f876fe3c88ec9f6099257834f0a4aec TCC: 000000000000 0000000000ff
# Quantidade máxima de chaves nesta busca: 256
# Digite y para iniciar: y
# Possível chave: 00000000002a
# Texto: TCC: ensaio autorizado
# Chaves testadas: 43
# Tempo até encontrar: ... s
```

A busca mostra o número de chaves na faixa **inclusive** e só começa se você digitar `y`. Ela distribui blocos de chaves pelas threads de CPU disponíveis, informa a porcentagem a cada milhão de chaves testadas e mostra o tempo decorrido ao terminar. Também abandona uma chave assim que os bytes decifrados formam uma sequência UTF-8 impossível, economizando o processamento do restante da mensagem. Digite outra resposta para cancelar. Se encontrar mais de uma correspondência, retorna a menor chave candidata da faixa. Isso identifica apenas uma **chave candidata**: trechos curtos podem coincidir por acaso, então confirme o resultado com mais texto conhecido ou outra mensagem de teste. O total de chaves testadas pode incluir tentativas simultâneas feitas antes de as outras threads receberem a notícia da descoberta.

Para a mensagem `Olá, TCC` (sem o `!` final), use uma faixa que contenha a chave do exemplo:

```bash
cargo run -- buscar 3fad51997556a9d03f TCC 000102030000 000102030fff
# Possível chave: 000102030405
# Texto: Olá, TCC
```

A faixa `000000000000` a `00ffffffffff` tem mais de um trilhão de chaves. O programa aceita essa faixa após a confirmação, mas a busca exaustiva pode levar muito tempo. Você pode interrompê-la com `Ctrl+C`.

Para uma busca longa, use `cargo run --release -- buscar ...`: o modo otimizado costuma ser mais rápido que o modo padrão de desenvolvimento.

## Usar como biblioteca

```rust
use crypto1_lab::{decrypt, encrypt};

let key = 0x0001_0203_0405;
let ciphertext = encrypt(key, b"teste")?;
let plaintext = decrypt(key, &ciphertext)?;
assert_eq!(plaintext, b"teste");
# Ok::<(), crypto1_lab::Crypto1Error>(())
```

O código também oferece `find_text_key(ciphertext, trecho, chave_inicial, chave_final)` e `find_text_key_with_progress` para busca em Rust.

**Limite do exemplo:** as funções começam sempre no mesmo estado para a mesma chave. Assim, duas mensagens cifradas com a mesma chave reutilizam o fluxo e podem revelar informações. O código serve para estudar a cifra, não para proteger dados reais. A autenticação MIFARE Classic completa inclui UID, desafios, paridade e regras do protocolo, que não estão implementados nesta CLI.

Fontes técnicas: [engenharia reversa original](https://www.cs.virginia.edu/~evans/pubs/usenix08/usenix08.pdf) e [convenção de estado e bits do projeto mfcuk](https://github.com/nfc-tools/mfcuk/blob/master/src/crypto1.c), com [constantes do filtro](https://github.com/nfc-tools/mfcuk/blob/master/src/crapto1.h).
