# Roteiro de apresentação do TCC 1

**Tema — Segurança em cartões MIFARE Classic: análise das vulnerabilidades e de suas implicações**

Roteiro baseado nas 10 páginas de `index.html`. A fala está planejada para **12 minutos e 30 segundos**, com **2 minutos e 30 segundos de margem** até o limite de 15 minutos. As perguntas da banca ficam após o encerramento.

Use os tópicos como lembretes durante o ensaio. Os tempos incluem a explicação dos elementos visuais e a passagem para a página seguinte.

## Distribuição do tempo

| Página | Tema | Duração | Intervalo acumulado |
| --- | --- | --- | --- |
| 1 | Capa | 0min30s | 00:00–00:30 |
| 2 | Contexto | 2min00s | 00:30–02:30 |
| 3 | Objetivo e escopo | 1min00s | 02:30–03:30 |
| 4 | Funcionamento do cartão | 1min25s | 03:30–04:55 |
| 5 | Classes de fragilidade | 1min20s | 04:55–06:15 |
| 6 | Evolução das pesquisas | 1min30s | 06:15–07:45 |
| 7 | Implicações | 1min15s | 07:45–09:00 |
| 8 | Metodologia | 1min25s | 09:00–10:25 |
| 9 | Ensaios planejados | 1min40s | 10:25–12:05 |
| 10 | Encerramento e referências | 0min25s | 12:05–12:30 |
| — | Margem para pausas e transições | 2min30s | Até 15:00 |

## Página 1 — Capa

**Tempo previsto de 30 segundos. Avançar até 00:30.**

- Cumprimentar a banca e apresentar seu nome, Pedro Guilherme Leal de Araujo.
- Apresentar o título do trabalho e mencionar a orientação do Prof. Me. Rogério da Silva.
- Situar a entrega como TCC 1, com revisão bibliográfica e planejamento dos experimentos.
- Introduzir o tema com a ideia de que um cartão pequeno participa de decisões importantes, como permitir acesso ou registrar uma passagem.

## Página 2 — Contexto

**Tempo previsto de 2 minutos. Avançar até 02:30.**

### Os cartões MIFARE Classic usam identificação por radiofrequência, ou RFID, em 13,56 MHz, e podem interagir com leitores NFC compatíveis. Eles aparecem em aplicações como bilhetagem eletrônica e controle de acesso, nas quais os dados do cartão podem influenciar uma decisão do sistema. Apesar da ampla utilização, pesquisas publicadas há anos documentam fragilidades na cifra Crypto1, no protocolo de autenticação e em certas formas de implantação. Neste trabalho, organizo essas vulnerabilidades, explico em quais condições podem ser exploradas e analiso seus possíveis impactos e medidas para reduzir os riscos

- Explicar que o MIFARE Classic é usado em bilhetagem e controle de acesso, com comunicação sem contato a 13,56 MHz.
- Apontar no slide as variantes 1K e 4K. A memória é organizada em setores, com chaves e permissões para controlar as operações.
- Apresentar o Crypto1 como a cifra usada na autenticação, associada a chaves de 48 bits.
- Explicar a relevância da pesquisa pela existência de sistemas legados cuja substituição envolve cartões, leitores, programas e processos.
- Relacionar o risco às decisões dos leitores e servidores que recebem as informações do cartão.

## Página 3 — Objetivo e escopo

**Tempo previsto de 1 minuto. Avançar até 03:30.**

### Fala sugerida

O objetivo deste trabalho é analisar as vulnerabilidades do MIFARE Classic e discutir como reduzir os riscos nos sistemas que ainda utilizam essa tecnologia. No TCC 1, organizei os fundamentos do cartão, revisei os estudos sobre suas falhas e defini um método para verificar alguns cenários em laboratório. Os experimentos e a comparação dos resultados com a literatura ficam para o TCC 2. Por isso, as conclusões que apresento hoje vêm da revisão bibliográfica e documental; ainda não são resultados obtidos em uma bancada. Essa separação deixa claro o que já foi demonstrado por outros pesquisadores e o que pretendo verificar na próxima etapa.

- Apresentar o objetivo geral de analisar as vulnerabilidades e apoiar decisões de mitigação e migração.
- Destacar as entregas do TCC 1, que abrangem os fundamentos, a revisão dos trabalhos, a classificação das fragilidades e o método proposto.
- Apontar as atividades do TCC 2, com execução dos ensaios, registro de evidências e comparação com a literatura.
- Explicar que as conclusões apresentadas nesta etapa são bibliográficas. Os resultados experimentais serão produzidos na continuidade da pesquisa.

## Página 4 — Funcionamento do cartão

**Tempo previsto de 1 minuto e 25 segundos. Avançar até 04:55.**

### Fala sugerida

Para entender os riscos, vale acompanhar o caminho de uma operação. Primeiro, o leitor seleciona o cartão por meio do UID, que funciona como identificador, mas não prova sozinho que a credencial é autêntica. Em seguida, o leitor tenta autenticar o setor usando uma das chaves, A ou B, e o mecanismo Crypto1. Mesmo depois da autenticação, as condições de acesso daquele setor determinam se um bloco pode ser lido ou alterado. Por fim, a aplicação interpreta o dado e decide o que fazer. Em uma porta, por exemplo, ela pode conferir na retaguarda se o direito de acesso continua válido. Essa última decisão é importante: uma falha no cartão pode expor dados, mas seu efeito no sistema depende também das verificações feitas fora dele.

- Percorrer o fluxo da esquerda para a direita, começando pela seleção do cartão por meio do UID.
- Explicar que o UID é transmitido durante essa seleção e funciona como identificador.
- Apontar o papel do leitor, que autentica o setor usando uma chave A ou B e o protocolo associado ao Crypto1.
- Explicar que as condições de acesso do setor determinam quais operações podem ser realizadas após a autenticação.
- Encerrar o fluxo na aplicação, responsável por interpretar os dados e decidir sobre acesso ou transação.
- Usar como exemplo uma porta cuja aplicação consulta se o direito de acesso continua válido antes de autorizar a entrada.

## Página 5 — Classes de fragilidade

**Tempo previsto de 1 minuto e 20 segundos. Avançar até 06:15.**

### Fala sugerida

Organizei as fragilidades em três camadas. A primeira é a cifra: o Crypto1 possui propriedades estruturais que foram exploradas em estudos de recuperação de chaves. A segunda é o protocolo de autenticação. Dependendo da revisão do cartão e das condições do teste, a geração de desafios, os bits de paridade e a autenticação entre setores podem fornecer informações úteis a um ataque. A terceira camada é a implantação: usar chaves padrão, repetir a mesma chave em muitos cartões ou autorizar alguém apenas pelo UID são escolhas do sistema. Essa distinção importa porque mudar uma configuração insegura pode reduzir um risco específico, mas não altera as fragilidades próprias da cifra e do protocolo.

- Apresentar as três camadas usadas para organizar a análise.
- Na cifra, mencionar as propriedades estruturais do Crypto1 que permitem estratégias de recuperação de chaves.
- No protocolo, explicar que a geração de desafios, os bits de paridade e a autenticação aninhada podem fornecer informações exploráveis.
- Na implantação, citar chaves padrão, reutilização de chaves e decisões de acesso baseadas exclusivamente no UID.
- Explicar que substituir chaves padrão reduz uma exposição de configuração. As propriedades da cifra e do protocolo também precisam entrar na avaliação da segurança.

## Página 6 — Evolução das pesquisas

**Tempo previsto de 1 minuto e 30 segundos. Avançar até 07:45.**

### Fala sugerida

A linha do tempo mostra como o conhecimento sobre o Classic avançou. Em 2008, Nohl e colaboradores reconstruíram o Crypto1 por engenharia reversa. No mesmo período, de Koning Gans e colaboradores demonstraram um ataque prático, enquanto Garcia e colaboradores detalharam a cifra e outras fragilidades do protocolo. Em 2009, novas pesquisas mostraram ataques que, em determinadas condições, exigiam apenas interação com o cartão. Uma das técnicas, chamada Nested, parte de uma chave de setor já conhecida para investigar outras chaves. Em 2015, Meijer e Verdult estudaram cartões com gerador de desafios endurecido e apresentaram o Hardnested, que também exige uma chave inicial conhecida. Portanto, os nomes das técnicas não são intercambiáveis: cada uma depende de condições específicas da amostra e do acesso disponível.

- Em 2008, destacar a engenharia reversa descrita por Nohl e colaboradores, o ataque prático de de Koning Gans e colaboradores e a análise do Crypto1 por Garcia e colaboradores.
- Em 2009, destacar os ataques com interação direta com o cartão e os estudos sobre paridade e autenticação aninhada.
- Associar o nome Nested Attack à autenticação aninhada que parte de uma chave de setor conhecida.
- Em 2015, apresentar o estudo de Meijer e Verdult sobre cartões com gerador endurecido, associado ao Hardnested e à precondição de uma chave conhecida.
- Explicar que a linha do tempo orienta a escolha da técnica conforme o modelo, a revisão e as condições observadas na amostra.

## Página 7 — Implicações

**Tempo previsto de 1 minuto e 15 segundos. Avançar até 09:00.**

### Fala sugerida

Este slide separa quatro resultados que às vezes aparecem juntos sob a palavra “clonagem”. Recuperar uma chave permite tentar autenticar o setor protegido por ela. Ler ou alterar um bloco é uma etapa seguinte e depende das permissões configuradas. Reproduzir dados ou o comportamento de uma credencial exige ainda outra verificação. Só posso dizer que houve impacto na aplicação se ela aceitar essa segunda credencial ou o dado alterado segundo um critério definido. Uma retaguarda que consulta direitos, registra eventos e bloqueia credenciais pode limitar algumas consequências. Por isso, no experimento, pretendo registrar separadamente a chave recuperada, o acesso à memória e a decisão da aplicação simulada.

- Percorrer as quatro etapas do slide, da chave até a decisão do sistema.
- Explicar que conhecer uma chave permite tentar a autenticação no setor correspondente.
- Relacionar a leitura e a escrita às permissões configuradas nos blocos.
- Mencionar que a reprodução de dados ou do comportamento de uma credencial será avaliada conforme o efeito observado na aplicação.
- Apresentar o papel da retaguarda, que pode consultar o estado autorizado, registrar eventos e bloquear credenciais.
- Destacar que cada etapa possui condições e evidências próprias, necessárias para avaliar o impacto.

## Página 8 — Metodologia

**Tempo previsto de 1 minuto e 25 segundos. Avançar até 10:25.**

### Fala sugerida

A pesquisa é aplicada porque pretende apoiar decisões de segurança em sistemas legados. Também é exploratória e descritiva: organizo as vulnerabilidades e descrevo as condições em que cada uma pode ser observada. A revisão usa artigos originais e documentação técnica. Para a parte experimental, defini um modelo de ameaça restrito: acesso temporário a cartões de teste, equipamento compatível e, apenas quando a técnica exigir, uma chave inicial conhecida. Os ensaios serão feitos em bancada isolada, com cartões próprios e dados sintéticos. Vou registrar modelo e configuração do cartão, ferramentas utilizadas, tempos, êxitos e falhas. Isso permite comparar o que foi observado com a literatura sem apresentar o resultado de uma amostra pequena como regra para todos os cartões ou sistemas.

- Explicar a natureza aplicada da pesquisa pela intenção de apoiar a avaliação de segurança de sistemas legados.
- Justificar o caráter exploratório e descritivo pela organização das vulnerabilidades e pelo registro das condições de cada cenário.
- Apresentar a revisão de artigos originais e da documentação técnica como base do trabalho.
- Explicar o modelo de ameaça, com acesso temporário ao cartão de teste e equipamento compatível. Alguns cenários pressupõem uma chave previamente conhecida.
- Informar que os cartões e o leitor serão do pesquisador e que os testes usarão dados sintéticos em bancada isolada.
- Mencionar que as evidências incluirão configurações, tempos, êxitos e falhas, para permitir interpretar os resultados obtidos.

## Página 9 — Ensaios planejados

**Tempo previsto de 1 minuto e 40 segundos. Avançar até 12:05.**

### Fala sugerida

Planejei quatro cenários, cada um com uma pergunta e um critério de sucesso. Primeiro, vou caracterizar o cartão e guardar uma referência de sua memória para comparar o estado antes e depois dos testes. No segundo cenário, vou verificar a exposição causada por uma chave padrão e compará-la com um setor configurado com chave diferente. No terceiro, a técnica de recuperação será escolhida conforme a revisão do cartão e as condições que ela exige. Se houver uma chave inicial conhecida, isso será declarado; a chave que se pretende recuperar não será fornecida ao procedimento. Se nenhuma técnica for aplicável à amostra, registrarei essa limitação. No quarto cenário, uma aplicação simulada comparará duas políticas: aceitar o valor lido no cartão ou consultar o direito autorizado na retaguarda. Em todos os casos, registrarei repetições, tempos e falhas. Recuperar uma chave, acessar um bloco e obter autorização são resultados diferentes e serão analisados separadamente.

- **Caracterização** — Identificar a amostra, sua memória e as condições relevantes para os testes. Criar uma referência para comparar o estado antes e depois dos ensaios.
- **Configuração** — Verificar o acesso com chave padrão e comparar com uma configuração de chave alterada. Registrar a exposição decorrente da configuração.
- **Recuperação** — Selecionar uma técnica compatível com a amostra, declarar a eventual chave inicial conhecida e registrar a recuperação da chave-alvo, os tempos e as falhas.
- **Aplicação** — Comparar uma política que aceita a informação do cartão com outra que consulta o estado autorizado na retaguarda simulada.
- Destacar que o critério de sucesso será declarado para cada cenário, incluindo chave recuperada, dados acessíveis e decisão da aplicação.
- Mencionar que modelo, leitor, software e repetições serão registrados antes da coleta, conforme o planejamento metodológico.

## Página 10 — Encerramento e referências

**Tempo previsto de 25 segundos. Encerrar até 12:30.**

### Fala sugerida

Estas são as principais pesquisas e fontes técnicas usadas no trabalho; as referências completas estão no texto do TCC. Agradeço ao meu orientador, à banca e a todos os presentes pela atenção. Fico à disposição para as perguntas.

- Indicar que as referências apresentadas reúnem os trabalhos científicos centrais e a documentação técnica usada na pesquisa.
- Agradecer à banca, ao orientador e às pessoas presentes.
- Encerrar a exposição e abrir espaço para perguntas.

## Ajuste durante o ensaio

Ao chegar à página 8, confira se o tempo está próximo de 09:00. Caso tenha usado parte da margem, reduza os exemplos complementares e preserve a explicação do método e dos quatro ensaios. Na página 10, basta indicar as referências e agradecer. O encerramento deve ocorrer até 15:00.
