# INSTITUTO FEDERAL DE EDUCAÇÃO, CIÊNCIA E TECNOLOGIA DO PIAUÍ — IFPI

## CAMPUS TERESINA CENTRAL

### CURSO SUPERIOR DE TECNOLOGIA EM ANÁLISE E DESENVOLVIMENTO DE SISTEMAS

<br><br><br>

**PEDRO GUILHERME LEAL DE ARAUJO**

<br><br><br>

# SEGURANÇA EM CARTÕES MIFARE CLASSIC: ANÁLISE DAS VULNERABILIDADES E DE SUAS IMPLICAÇÕES

<br><br><br>

**TERESINA**  
**2026**

---

<!--
BASE DE TRABALHO

- Adequar capa, folha de rosto, margens, fonte, espaçamento, paginação e elementos
  pré-textuais ao manual institucional vigente do IFPI.
- Substituir todas as marcações [CITAR], [VALIDAR] e [RESULTADO] antes
  da entrega.
- Não manter no texto final afirmações factuais sem fonte.
- Atualizar o resumo somente depois de concluir os experimentos e a análise.
-->

## Folha de rosto

**PEDRO GUILHERME LEAL DE ARAUJO**

**SEGURANÇA EM CARTÕES MIFARE CLASSIC: ANÁLISE DAS VULNERABILIDADES E DE SUAS IMPLICAÇÕES**

Trabalho de Conclusão de Curso apresentado ao Curso Superior de Tecnologia em Análise e Desenvolvimento de Sistemas do Instituto Federal de Educação, Ciência e Tecnologia do Piauí — Campus Teresina Central, como requisito parcial para obtenção do título de Tecnólogo em Análise e Desenvolvimento de Sistemas.

Orientador(a): Prof.(a) [NOME DO(A) ORIENTADOR(A)]  
Coorientador(a), se houver: Prof.(a) [NOME]

**TERESINA**  
**2026**

---

## Folha de aprovação

**PEDRO GUILHERME LEAL DE ARAUJO**

**SEGURANÇA EM CARTÕES MIFARE CLASSIC: ANÁLISE DAS VULNERABILIDADES E DE SUAS IMPLICAÇÕES**

Trabalho aprovado em: [DIA] de [MÊS] de [ANO].

### Banca examinadora

- Prof.(a) [NOME] — Orientador(a) — IFPI
- Prof.(a) [NOME] — Examinador(a) — [INSTITUIÇÃO]
- Prof.(a) [NOME] — Examinador(a) — [INSTITUIÇÃO]

---

# RESUMO

Os cartões MIFARE Classic permanecem presentes em aplicações de bilhetagem eletrônica, identificação e controle de acesso, apesar da divulgação de fragilidades em seu mecanismo de segurança. Este trabalho analisa a arquitetura da tecnologia, com ênfase na organização da memória, no processo de autenticação e na cifra proprietária Crypto1, e sistematiza as principais classes de vulnerabilidades descritas na literatura. A pesquisa adota abordagem qualitativa, de natureza aplicada e caráter exploratório e descritivo, combinando revisão bibliográfica e documental com demonstrações experimentais conduzidas em ambiente controlado, utilizando exclusivamente cartões e equipamentos pertencentes ao pesquisador ou formalmente autorizados. Os experimentos são planejados para verificar, de modo reprodutível, como fragilidades conhecidas podem afetar a confidencialidade, a integridade e a autenticidade dos dados. **[RESULTADO: sintetizar em duas ou três frases os principais achados obtidos, sem introduzir informação que não apareça no corpo do trabalho.]** Ao final, são discutidas medidas compensatórias e estratégias de migração para tecnologias mais atuais. Espera-se que o estudo auxilie profissionais e instituições na avaliação dos riscos associados à manutenção de sistemas legados baseados em MIFARE Classic.

**Palavras-chave:** MIFARE Classic; RFID; segurança da informação; Crypto1; vulnerabilidades.

---

# ABSTRACT

MIFARE Classic cards remain in use in electronic ticketing, identification, and access-control applications despite the disclosure of weaknesses in their security mechanism. This study analyzes the technology's architecture, emphasizing memory organization, the authentication process, and the proprietary Crypto1 cipher, and systematizes the main classes of vulnerabilities reported in the literature. The research follows a qualitative, applied, exploratory, and descriptive approach, combining a bibliographic and documentary review with experimental demonstrations conducted in a controlled environment using only cards and equipment owned by the researcher or formally authorized. The experiments are designed to reproducibly assess how known weaknesses may affect data confidentiality, integrity, and authenticity. **[RESULT: summarize the main findings in two or three sentences after completing the experiments.]** Finally, compensating controls and migration strategies toward more current technologies are discussed. The study is expected to support professionals and institutions in assessing the risks of maintaining legacy systems based on MIFARE Classic.

**Keywords:** MIFARE Classic; RFID; information security; Crypto1; vulnerabilities.

---

# LISTA DE FIGURAS

> [Gerar automaticamente na versão diagramada.]

# LISTA DE QUADROS E TABELAS

> [Gerar automaticamente na versão diagramada.]

# LISTA DE ABREVIATURAS E SIGLAS

| Sigla | Significado |
|---|---|
| AES | *Advanced Encryption Standard* |
| HF | *High Frequency* |
| NFC | *Near Field Communication* |
| RFID | *Radio-Frequency Identification* |
| UID | *Unique Identifier* |

# SUMÁRIO

> [Gerar automaticamente após a diagramação. Não inserir números de página manualmente durante a redação.]

---

# 1 INTRODUÇÃO

A Identificação por Radiofrequência (*Radio-Frequency Identification* — RFID) permite identificar objetos ou indivíduos por meio da troca de dados entre uma etiqueta e um leitor. Por dispensar contato físico e linha de visada direta, a tecnologia foi incorporada a processos logísticos, sistemas de transporte, controle de acesso, varejo e identificação pessoal. A redução do custo dos componentes e a padronização das interfaces contribuíram para sua adoção em larga escala. [CITAR: obra de referência sobre RFID e norma técnica pertinente.]

Entre as soluções RFID de alta frequência, os cartões da família MIFARE alcançaram ampla utilização. O MIFARE Classic, lançado para aplicações como bilhetagem e controle de acesso, combina memória setorizada, autenticação por chaves e uma cifra proprietária denominada Crypto1. A compatibilidade com infraestruturas existentes, o baixo custo e a facilidade de implantação favoreceram sua permanência em sistemas legados. [CITAR: documentação técnica oficial da NXP e fonte histórica independente.]

Entretanto, a análise pública do Crypto1 e do protocolo de autenticação revelou limitações incompatíveis com requisitos contemporâneos de segurança. Trabalhos de engenharia reversa e criptoanálise demonstraram que o sigilo do algoritmo não era suficiente para sustentar a proteção oferecida. Dependendo da configuração e da arquitetura do sistema, essas limitações podem permitir recuperação de chaves, leitura ou alteração de dados e reprodução indevida de credenciais. [CITAR: artigos originais sobre engenharia reversa, Crypto1 e ataques ao MIFARE Classic.]

É importante distinguir a fragilidade do cartão da segurança do sistema completo. O impacto concreto depende de fatores como gestão de chaves, diversificação por cartão, armazenamento de dados sensíveis, validação no servidor, monitoramento de transações e controles físicos. Portanto, a simples presença de um MIFARE Classic não determina, isoladamente, o nível de risco, mas exige uma avaliação técnica do contexto em que ele opera.

Este trabalho investiga as vulnerabilidades conhecidas do MIFARE Classic e suas implicações para sistemas que ainda utilizam a tecnologia. Para isso, reúne fundamentos teóricos, classifica ataques descritos na literatura e realiza demonstrações em laboratório próprio e autorizado. Com base nos resultados, propõe critérios para mitigação durante a vida útil do legado e para migração a soluções mais robustas.

## 1.1 Problema de pesquisa

Quais vulnerabilidades conhecidas do MIFARE Classic comprometem suas propriedades de segurança e quais medidas técnicas e organizacionais podem reduzir os riscos enquanto sistemas legados são migrados para tecnologias mais robustas?

## 1.2 Pressuposto de pesquisa

Parte-se do pressuposto de que os mecanismos nativos do MIFARE Classic, quando usados como principal ou única barreira de proteção, não fornecem garantias adequadas diante das técnicas de ataque publicamente conhecidas. Admite-se, contudo, que o risco pode ser parcialmente reduzido por controles externos ao cartão e por uma estratégia planejada de migração.

> [VALIDAR com o(a) orientador(a) se o curso exige hipótese formal. Em pesquisa exploratória, o problema e os pressupostos podem ser suficientes.]

## 1.3 Justificativa

Mesmo após a divulgação de falhas relevantes, o MIFARE Classic continua presente em sistemas de controle de acesso, transporte e identificação. A base instalada, o custo de substituição e a dependência de leitores e softwares legados dificultam a migração imediata. Esse cenário pode levar organizações a confiar em mecanismos que já não atendem aos requisitos atuais, sobretudo quando as limitações do cartão não são compensadas por controles adicionais.

A relevância acadêmica do estudo reside na articulação entre conceitos de RFID, criptografia, análise de vulnerabilidades e gestão de riscos. Em termos profissionais e sociais, a pesquisa pode apoiar escolhas de arquitetura, priorização de investimentos e planejamento de migrações, evitando que decisões sejam orientadas apenas pelo custo imediato ou por uma percepção desatualizada de segurança.

A demonstração experimental complementa a revisão teórica ao tornar observáveis, em ambiente restrito e ético, as consequências práticas das fragilidades estudadas. O propósito não é desenvolver meios para acesso ilícito, mas produzir evidências que auxiliem a avaliação defensiva e a adoção de controles proporcionais ao risco.

## 1.4 Objetivos

### 1.4.1 Objetivo geral

Analisar as vulnerabilidades de segurança do MIFARE Classic e suas implicações práticas, a fim de propor medidas de mitigação e diretrizes de migração para sistemas que ainda empregam essa tecnologia.

### 1.4.2 Objetivos específicos

- Descrever os fundamentos de RFID e a arquitetura do MIFARE Classic, incluindo memória, autenticação, chaves de acesso e cifra Crypto1.
- Identificar e classificar, por meio da literatura científica e da documentação técnica, as principais vulnerabilidades e técnicas de ataque conhecidas.
- Relacionar as fragilidades identificadas às propriedades de confidencialidade, integridade, autenticidade e disponibilidade.
- Demonstrar, em ambiente controlado e autorizado, cenários selecionados que evidenciem o impacto prático das vulnerabilidades.
- Comparar os resultados experimentais com as conclusões apresentadas nas fontes estudadas.
- Propor medidas compensatórias para sistemas legados e critérios para migração a tecnologias mais robustas.

## 1.5 Delimitação e aspectos éticos

O estudo concentra-se nos cartões MIFARE Classic e nos mecanismos de segurança implementados no próprio cartão e em sua comunicação com o leitor. Não abrange o desenvolvimento de firmware, a exploração de sistemas em produção nem a análise de credenciais, equipamentos ou dados de terceiros.

Todos os ensaios devem ser realizados em bancada isolada, com cartões de teste e leitores pertencentes ao pesquisador ou cobertos por autorização expressa. Chaves, identificadores, capturas e conteúdos utilizados nas demonstrações serão sintéticos e não corresponderão a credenciais reais. O trabalho não disponibilizará segredos operacionais, dados pessoais nem procedimentos direcionados à violação de um sistema específico.

## 1.6 Organização do trabalho

Além desta introdução, o Capítulo 2 apresenta os fundamentos de RFID e do MIFARE Classic. O Capítulo 3 discute as vulnerabilidades e os trabalhos relacionados. O Capítulo 4 descreve os procedimentos metodológicos e o ambiente experimental. O Capítulo 5 apresenta e discute os resultados. O Capítulo 6 reúne recomendações de mitigação e migração. Por fim, o Capítulo 7 sintetiza as conclusões, as limitações e as possibilidades de trabalhos futuros.

---

# 2 FUNDAMENTAÇÃO TEÓRICA

## 2.1 Identificação por radiofrequência

### 2.1.1 Conceito e características

RFID é uma tecnologia de comunicação sem fio que emprega campos eletromagnéticos ou ondas de rádio para identificar e trocar dados com etiquetas eletrônicas. Um sistema típico é composto por etiqueta, leitor, antena e aplicação de retaguarda. As características variam conforme a frequência de operação, o tipo de alimentação, o alcance, a taxa de transmissão e os requisitos da aplicação. [CITAR: Finkenzeller ou equivalente; norma pertinente.]

### 2.1.2 Etiquetas passivas, semipassivas e ativas

Etiquetas passivas não possuem fonte própria de energia e são alimentadas pelo campo produzido pelo leitor. Etiquetas ativas usam bateria para alimentar seus circuitos e, conforme a arquitetura, iniciar transmissões. Etiquetas semipassivas também possuem bateria, mas normalmente dependem da interação com o leitor para a comunicação. [CITAR]

O MIFARE Classic pertence ao conjunto de dispositivos passivos de alta frequência, operando em 13,56 MHz. [CITAR: datasheet oficial e norma compatível.]

### 2.1.3 Componentes de um sistema RFID

**Etiqueta ou transponder.** Reúne antena e circuito integrado, podendo armazenar dados e executar funções de protocolo e segurança. No MIFARE Classic, o chip organiza a memória em setores e implementa a lógica de autenticação e cifragem.

**Leitor.** Gera o campo de radiofrequência, inicializa a comunicação, envia comandos e processa as respostas da etiqueta. Também pode atuar como ponte entre o cartão e o sistema de retaguarda.

**Antena.** Realiza o acoplamento entre leitor e etiqueta. Em aplicações HF de curto alcance, predomina o acoplamento indutivo. [CITAR]

**Sistema de retaguarda.** Valida regras de negócio, mantém cadastros e registros e, em arquiteturas mais seguras, impede que o cartão seja a única fonte de verdade.

### 2.1.4 Frequências e padronização

> Desenvolver um quadro comparando LF, HF e UHF: frequência típica, forma de acoplamento, alcance aproximado, vantagens, limitações e aplicações. Utilizar fontes normativas ou técnicas e evitar generalizações de alcance sem explicitar as condições de teste.

### 2.1.5 RFID e NFC

> Explicar a relação e a diferença entre os conceitos. NFC não deve ser usado como sinônimo de todo sistema RFID. Indicar quando um dispositivo NFC pode interagir com cartões compatíveis e quais limitações existem. [CITAR]

## 2.2 Fundamentos do MIFARE Classic

### 2.2.1 Origem, versões e aplicações

> Apresentar a família MIFARE e situar as versões Classic 1K e 4K. Diferenciar claramente MIFARE Classic de MIFARE Plus e MIFARE DESFire; não atribuir as vulnerabilidades do Classic a toda a família. [CITAR: documentação oficial.]

### 2.2.2 Compatibilidade com padrões

> Descrever a camada de comunicação aplicável e os limites da compatibilidade normativa. Verificar na documentação oficial a terminologia exata antes de afirmar conformidade integral. [CITAR]

### 2.2.3 Organização da memória

> Explicar setores, blocos, blocos de dados e *sector trailer*. Incluir figuras próprias ou licenciadas. Comparar 1K e 4K em um quadro, informando quantidade e distribuição de setores e capacidade efetivamente disponível ao usuário. [CITAR]

### 2.2.4 Chaves A e B e condições de acesso

> Explicar a função das chaves, dos bits de acesso e das permissões de leitura, escrita, incremento e decremento. Destacar que uma configuração incorreta dos bits de acesso pode tornar blocos indisponíveis ou ampliar indevidamente permissões. [CITAR]

### 2.2.5 Identificador do cartão

> Definir UID e discutir por que um identificador, isoladamente, não constitui segredo nem prova criptográfica de identidade. Distinguir versões e tamanhos de identificador apenas quando isso for relevante e estiver documentado. [CITAR]

### 2.2.6 Fluxo de seleção e autenticação

> Apresentar um diagrama de sequência simplificado entre leitor e cartão: ativação, seleção, autenticação e operação no bloco. Descrever os desafios aleatórios e a autenticação mútua em nível conceitual, remetendo os detalhes à documentação e aos artigos científicos. [CITAR]

### 2.2.7 A cifra Crypto1

> Descrever a finalidade da cifra, sua natureza proprietária à época do lançamento e suas características relevantes para a análise de segurança. Não confundir o tamanho nominal da chave com segurança efetiva. [CITAR: publicação original de engenharia reversa/criptoanálise.]

## 2.3 Fundamentos de segurança da informação

### 2.3.1 Confidencialidade, integridade e disponibilidade

> Definir a tríade e relacioná-la ao cenário: leitura indevida, alteração de saldo/permissão e interrupção ou bloqueio de uso. [CITAR]

### 2.3.2 Autenticidade, autorização e não repúdio

> Delimitar os conceitos. No contexto do cartão, enfatizar a diferença entre identificar um UID, autenticar uma chave e autorizar uma operação de negócio.

### 2.3.3 Ameaça, vulnerabilidade, impacto e risco

> Adotar uma terminologia consistente para a análise. Informar o referencial utilizado, como norma ou guia de gestão de riscos. [CITAR]

### 2.3.4 Princípios criptográficos aplicáveis

> Apresentar, de forma breve, cifra de fluxo, números aleatórios, desafios (*nonces*), autenticação mútua, gestão e diversificação de chaves. Explicar por que o desenho de um sistema criptográfico não deve depender do segredo do algoritmo. [CITAR]

---

# 3 VULNERABILIDADES E TRABALHOS RELACIONADOS

## 3.1 Evolução pública da análise de segurança

> Construir uma linha do tempo com fontes primárias: divulgação da engenharia reversa do Crypto1, publicações de criptoanálise, ataques subsequentes e respostas do fabricante. Para cada evento, registrar ano, contribuição e efeito sobre o modelo de ameaça. Evitar tratar a data de divulgação como data de surgimento da falha.

## 3.2 Fragilidades do Crypto1

> Explicar quais propriedades estruturais reduziram a segurança efetiva da cifra, com o nível matemático compatível com o curso. Separar falhas do algoritmo, do protocolo e da implantação. [CITAR: artigos científicos originais.]

## 3.3 Aleatoriedade e autenticação

> Discutir a qualidade e previsibilidade de desafios nas variantes analisadas, deixando claro a quais versões de hardware e cenários cada estudo se aplica. [CITAR]

## 3.4 Gestão inadequada de chaves

> Tratar chaves padrão, reutilização da mesma chave em muitos cartões, ausência de diversificação, exposição em leitores e rotação insuficiente. Esclarecer que parte desses problemas é de implantação, e não uma propriedade obrigatória do cartão.

## 3.5 Classes de ataque descritas na literatura

### 3.5.1 Recuperação de chaves

> Comparar conceitualmente as técnicas documentadas, seus pré-requisitos, as versões afetadas e o resultado esperado. A descrição deve ser suficiente para análise e reprodução no laboratório autorizado, sem direcionamento a alvos reais.

### 3.5.2 Interceptação, repetição e retransmissão

> Diferenciar *eavesdropping*, *replay* e *relay*. Não afirmar que toda captura pode ser simplesmente repetida: verificar os desafios e o estado do protocolo em cada caso. [CITAR]

### 3.5.3 Clonagem e emulação

> Definir os termos e explicar as condições em que a cópia de dados ou a emulação de uma credencial produz impacto real. Considerar sistemas com validação no servidor, contadores, listas de bloqueio e detecção de duplicidade.

### 3.5.4 Ataques por força bruta e dicionário

> Relacionar espaço de chaves, escolha de chaves fracas, conhecimento prévio e custo de tentativa. Não apresentar força bruta como equivalente às técnicas que exploram falhas criptográficas.

## 3.6 Implicações práticas

Organizar os impactos por propriedade e ativo afetado:

| Fragilidade ou cenário | Propriedade afetada | Consequência possível | Condição necessária | Controle existente |
|---|---|---|---|---|
| Chave de setor recuperada | Confidencialidade | Leitura indevida | Chave com permissão de leitura | Diversificação e redução de dados sensíveis |
| Escrita permitida à chave comprometida | Integridade | Alteração não autorizada | Bits de acesso permitem escrita | Validação na retaguarda e registros de auditoria |
| UID usado como única credencial | Autenticidade | Aceitação de credencial indevida | Aplicação confia somente no identificador | Autenticação e verificação no servidor |
| Alteração indevida do trailer do setor | Disponibilidade | Bloqueio ou indisponibilidade | Escrita permitida no bloco de controle | Personalização controlada e cópia de segurança |

## 3.7 Síntese dos trabalhos relacionados

| Autor(es) e ano | Objeto | Método | Principal contribuição | Limitação | Relação com este TCC |
|---|---|---|---|---|---|
| Garcia et al. (2009) | MIFARE Classic | Ataques com interação sem fio com o cartão | Explora paridade e autenticação aninhada | Depende das precondições e da revisão da amostra | Fundamenta os ensaios controlados planejados |

> Priorizar artigos científicos originais e documentação do fabricante. Usar páginas informais apenas como apoio, nunca como única evidência de uma afirmação técnica central.

---

# 4 METODOLOGIA

## 4.1 Classificação da pesquisa

Esta pesquisa é de natureza aplicada, pois busca produzir conhecimento útil à avaliação e ao tratamento de riscos em sistemas reais. Quanto aos objetivos, possui caráter exploratório e descritivo: explora a literatura sobre vulnerabilidades conhecidas e descreve sua manifestação em cenários controlados. A abordagem é predominantemente qualitativa, apoiada por medidas quantitativas simples, como tempo de execução, taxa de sucesso e quantidade de tentativas, quando aplicáveis. Os procedimentos incluem pesquisa bibliográfica, pesquisa documental e experimento em laboratório. [CITAR: referência metodológica adotada pelo curso.]

## 4.2 Etapas da pesquisa

1. Levantamento da literatura científica e da documentação técnica.
2. Definição do modelo de ameaça e dos critérios de seleção das vulnerabilidades.
3. Montagem e validação do ambiente experimental isolado.
4. Execução de ensaios previamente definidos e autorizados.
5. Registro, organização e análise dos resultados.
6. Elaboração de recomendações de mitigação e migração.

## 4.3 Estratégia de revisão bibliográfica e documental

Informar:

- bases consultadas: [IEEE Xplore, ACM Digital Library, Scopus, Google Scholar ou outras efetivamente utilizadas];
- termos de busca, em português e inglês: “MIFARE Classic security”, “Crypto1 cryptanalysis”, “RFID security”, “segurança MIFARE Classic” e combinações;
- período coberto pela busca: publicações centrais de 2008 a 2024, com obras de base anteriores quando pertinentes;
- data da última busca: não registrada nesta versão do texto-base;
- critérios de inclusão e exclusão: incluir artigos originais, datasheets, normas e guias técnicos pertinentes; excluir materiais sem procedência verificável ou que apenas reproduzam resultados;
- procedimento para remoção de duplicatas e seleção: seleção narrativa por relevância, sem protocolo sistemático de deduplicação;
- quantidade de documentos localizados, excluídos e analisados: não quantificada, pois não foi realizada revisão sistemática.

> Se não houver protocolo sistemático, denominar o procedimento “revisão narrativa” ou “revisão bibliográfica”, e não “revisão sistemática”.

## 4.4 Modelo de ameaça

O modelo de ameaça deve explicitar:

- quais ativos são protegidos: dados, saldo, identidade, permissão de acesso e disponibilidade;
- quais capacidades o agente hipotético possui: proximidade física, leitor próprio, acesso temporário ao cartão ou conhecimento de uma chave;
- quais capacidades estão fora do escopo: comprometimento do servidor, coerção de usuários, invasão física e acesso administrativo;
- quais controles são presumidos no sistema avaliado;
- quais resultados caracterizam sucesso ou falha em cada cenário.

## 4.5 Ambiente experimental

| Item | Identificação e versão | Finalidade | Origem/autorização |
|---|---|---|---|
| Cartão de teste | [MODELO/REVISÃO] | Alvo controlado | Propriedade do pesquisador |
| Leitor | Proxmark3 RDV4 (proposto) | Comunicação com o cartão | Propriedade ou autorização a confirmar |
| Computador | Notebook x86-64 com Ubuntu 24.04 LTS (proposto) | Execução e registro | Equipamento próprio ou autorizado, a confirmar |
| Software | Cliente Proxmark3 (proposto) | Ensaio autorizado | Versão e origem a registrar antes do teste |

> Fotografar ou diagramar a bancada. Registrar versões, configurações e identificadores necessários à reprodutibilidade, removendo dados que exponham credenciais reais.

## 4.6 Planejamento dos experimentos

Para cada experimento, utilizar a ficha abaixo.

### Experimento E[n] — [NOME]

- **Objetivo:** [qual vulnerabilidade ou propriedade será verificada].
- **Fundamentação:** [fontes que descrevem o fenômeno].
- **Hipótese operacional:** [resultado esperado].
- **Pré-condições:** [cartão, configuração, chave de teste e acesso necessário].
- **Variáveis controladas:** modelo e revisão do cartão, chaves de teste, configuração inicial e distância de leitura.
- **Variáveis observadas:** [tempo, sucesso, integridade dos dados etc.].
- **Procedimento:** [sequência reprodutível no laboratório, sem referência a sistemas de terceiros].
- **Critério de sucesso:** resultado observável definido para o ensaio e confirmado por evidência independente, como leitura autorizada de um bloco de teste.
- **Quantidade de repetições:** três por cenário como plano inicial; revisar a quantidade conforme duração e estabilidade da bancada.
- **Forma de registro:** [logs, capturas de tela, tabela, hash dos artefatos].
- **Procedimento de restauração:** [como devolver o cartão de teste ao estado inicial].
- **Risco e contenção:** alteração acidental do cartão de teste; manter imagem de referência e isolar a bancada de sistemas reais.

## 4.7 Coleta e análise dos dados

Os dados devem ser registrados em fichas padronizadas, contendo data, ambiente, versão das ferramentas, configuração do cartão, duração e resultado de cada repetição. A análise comparará os resultados observados com os resultados descritos na literatura, identificando convergências, divergências e fatores que afetem a reprodutibilidade.

Quando houver medidas quantitativas, apresentar unidade, número de repetições e estatísticas descritivas adequadas. Resultados malsucedidos também devem ser documentados, pois podem revelar limitações do método, diferenças de versão ou controles eficazes.

## 4.8 Validade, limitações e reprodutibilidade

Discutir pelo menos:

- tamanho e diversidade da amostra de cartões;
- dependência de versões específicas de hardware e software;
- efeito das configurações escolhidas;
- diferença entre a bancada e um sistema completo em produção;
- possibilidade de generalização dos resultados;
- medidas adotadas para permitir repetição independente.

## 4.9 Salvaguardas éticas e legais

Nenhum ensaio será conduzido contra cartões, leitores, redes ou sistemas de terceiros. Os dados utilizados serão sintéticos, e o ambiente não estará conectado a uma infraestrutura real de acesso ou pagamento. Caso sejam usadas ferramentas de auditoria, sua finalidade, versão e configuração serão documentadas exclusivamente no contexto da bancada autorizada. [VALIDAR com o(a) orientador(a) e com as regras institucionais a necessidade de termo de autorização ou avaliação ética.]

---

# 5 RESULTADOS E DISCUSSÃO

> Este capítulo somente deve afirmar resultados efetivamente observados. Separar evidência, interpretação e comparação com a literatura.

## 5.1 Caracterização da amostra e do ambiente

[RESULTADO: descrever cartões, versões, configuração, ferramentas e condições dos testes.]

## 5.2 Resultados do experimento E1

| Repetição | Condição inicial | Resultado | Tempo | Evidência | Observação |
|---|---|---|---|---|---|
| 1 | Cartão de teste ainda não caracterizado | Não executado no TCC 1 | — | — | Registro reservado para o TCC 2 |

**Interpretação.** [Explicar o que o resultado permite concluir e, igualmente, o que ele não permite concluir.]

**Comparação com a literatura.** [Relacionar o achado às fontes do Capítulo 3.]

## 5.3 Resultados do experimento E2

> Repetir a mesma estrutura para cada experimento.

## 5.4 Síntese dos resultados

| Objetivo específico | Evidência produzida | Resultado | Capítulo/seção |
|---|---|---|---|
| Descrever a arquitetura | Revisão técnica | [ATINGIDO/PARCIAL] | 2 |
| Classificar vulnerabilidades | Matriz de vulnerabilidades | [ATINGIDO/PARCIAL] | 3 |
| Demonstrar impacto | Experimentos E[n] | [ATINGIDO/PARCIAL] | 5 |
| Propor medidas | Matriz de recomendações | [ATINGIDO/PARCIAL] | 6 |

## 5.5 Discussão geral

Responder, com base nas evidências:

- quais vulnerabilidades foram confirmadas no ambiente estudado;
- quais propriedades de segurança foram afetadas;
- quais pré-condições limitaram ou ampliaram o impacto;
- em que medida os resultados confirmam a literatura;
- por que o resultado da bancada não pode ser automaticamente generalizado para todo sistema que usa MIFARE Classic;
- quais controles externos alterariam o risco observado.

---

# 6 MITIGAÇÃO E ESTRATÉGIAS DE MIGRAÇÃO

## 6.1 Medidas compensatórias para sistemas legados

Avaliar, conforme a arquitetura estudada:

- não utilizar UID como único fator de autenticação;
- evitar chaves padrão e compartilhadas por toda a base;
- adotar diversificação e gestão segura de chaves quando tecnicamente possível;
- reduzir a confiança em dados armazenados apenas no cartão;
- validar transações e permissões no sistema de retaguarda;
- empregar contadores, registros de auditoria e detecção de anomalias;
- segmentar leitores e proteger canais entre leitor e servidor;
- limitar privilégios e valores associados a uma única credencial;
- estabelecer bloqueio, revogação e resposta a incidentes;
- definir prazo e responsáveis pela desativação do legado.

> Cada recomendação deve informar eficácia esperada, dependências, limitações e custo relativo. Uma medida compensatória reduz risco, mas não corrige a cifra do cartão.

## 6.2 Critérios para escolha da tecnologia sucessora

A seleção não deve se limitar ao nome do produto. Considerar:

- algoritmos públicos e atuais;
- autenticação mútua e geração adequada de números aleatórios;
- proteção de integridade e confidencialidade da comunicação;
- diversificação, armazenamento e rotação de chaves;
- mecanismos contra repetição e clonagem;
- suporte do fabricante e ciclo de vida;
- certificações ou avaliações independentes pertinentes;
- compatibilidade com leitores, sistemas e requisitos de privacidade;
- custo total de migração e operação.

## 6.3 Plano de migração

Os responsáveis abaixo são papéis hipotéticos de uma implantação, não pessoas ou equipes já designadas.

| Etapa | Ação | Responsável | Risco tratado | Evidência de conclusão |
|---|---|---|---|---|
| Inventário | Mapear cartões, leitores, chaves e integrações | Equipe de infraestrutura da instituição | Ativos desconhecidos | Inventário aprovado |
| Priorização | Classificar aplicações por impacto | Gestão de riscos e segurança | Migração sem foco | Matriz de risco |
| Piloto | Validar tecnologia e integrações | Equipe técnica e fornecedor | Incompatibilidade | Relatório do piloto |
| Coexistência | Operar transição com prazo definido | Coordenação do projeto | Interrupção | Plano de transição |
| Substituição | Trocar credenciais e leitores | Equipe de operação | Legado vulnerável | Aceite técnico |
| Desativação | Revogar chaves e retirar o legado | Administração de chaves | Retorno indevido | Termo de desativação |

## 6.4 Matriz de recomendações

| Risco | Recomendação | Prioridade | Prazo | Limitação |
|---|---|---|---|---|
| Uso do UID como credencial | Adotar autenticação criptográfica e validação no servidor | Alta | Curto | Pode exigir troca de leitor/cartão |
| Chaves compartilhadas | Implantar gestão e diversificação de chaves | Alta | Curto/médio | Depende da plataforma existente |
| Confiança exclusiva no cartão | Manter estado e regras críticas na retaguarda | Alta | Médio | Requer conectividade e integração |
| Tecnologia sem suporte adequado | Migrar de forma faseada | Alta | Planejado | Exige orçamento e coexistência |

---

# 7 CONCLUSÃO

Este trabalho teve como objetivo analisar as vulnerabilidades de segurança do MIFARE Classic e suas implicações práticas, bem como propor medidas de mitigação e diretrizes de migração. Para isso, foram estudados os fundamentos de RFID, a arquitetura do cartão, o processo de autenticação e a cifra Crypto1; em seguida, as fragilidades documentadas foram relacionadas ao planejamento de demonstrações em ambiente controlado.

**[RESULTADO: responder diretamente ao problema de pesquisa após os ensaios.]** A revisão bibliográfica indica que **fragilidades do Crypto1, do protocolo e da gestão de chaves podem afetar a segurança sob precondições distintas**, enquanto os controles **de validação na retaguarda e gestão de chaves** reduzem **o alcance e o impacto de certos cenários**, mas não eliminam **as limitações estruturais do Crypto1**.

Uma conclusão experimental depende da análise dos ensaios no TCC 2. Para sistemas que não possam ser substituídos imediatamente, recomenda-se **inventariar ativos, eliminar chaves padrão, reforçar a validação na retaguarda e planejar a migração**. A migração deve ser orientada por análise de risco e considerar toda a arquitetura, e não apenas a troca do cartão.

As principais limitações da pesquisa foram **[AMOSTRA, VERSÕES, ESCOPO E RESTRIÇÕES EXPERIMENTAIS]**. Como trabalhos futuros, sugerem-se **[COMPARAÇÃO COM TECNOLOGIAS SUCESSORAS, AMPLIAÇÃO DA AMOSTRA, ANÁLISE DE RETAGUARDA OU OUTROS TÓPICOS REALMENTE DECORRENTES DOS RESULTADOS]**.

---

# REFERÊNCIAS

> Formatar todas as entradas conforme a norma e o manual institucional adotados pelo IFPI. Conferir autoria, título, edição, local, editora, DOI/URL e data de acesso diretamente nas fontes. A lista abaixo é um roteiro, não uma bibliografia pronta.

- [CITAR] Documentação técnica oficial da NXP para MIFARE Classic EV1 1K e EV1 4K.
- [CITAR] Norma aplicável a cartões de proximidade e à interface de radiofrequência utilizada.
- [CITAR] FINKENZELLER, Klaus. Obra de referência sobre RFID. Conferir edição efetivamente consultada.
- [CITAR] Artigo original sobre engenharia reversa do Crypto1.
- [CITAR] GARCIA, Flavio D. et al. Artigo sobre a segurança do MIFARE Classic. Conferir metadados completos na publicação original.
- [CITAR] Trabalhos primários correspondentes a cada classe de ataque discutida no Capítulo 3.
- [CITAR] Referência de metodologia científica utilizada para classificar a pesquisa.
- [CITAR] Norma ou guia de segurança e gestão de riscos adotado nas definições do Capítulo 2.

---

# APÊNDICE A — PROTOCOLOS EXPERIMENTAIS

> Incluir os protocolos produzidos pelo autor, removendo segredos e dados que permitam associar artefatos a sistemas reais.

# APÊNDICE B — FORMULÁRIO DE REGISTRO DOS ENSAIOS

| Campo | Registro |
|---|---|
| Identificador do experimento | Exemplo de código: E1-R01 |
| Data e hora | Não executado no TCC 1 |
| Responsável | Pedro Guilherme Leal de Araujo (proposto) |
| Cartão e configuração | Classic EV1 1K com dados sintéticos (proposto) |
| Leitor e firmware | Proxmark3 RDV4; firmware a registrar (proposto) |
| Software e versão | Cliente Proxmark3; versão a registrar (proposto) |
| Estado inicial | Imagem de referência a coletar antes do ensaio |
| Procedimento executado | Não executado no TCC 1 |
| Resultado observado | Não executado no TCC 1 |
| Duração | Não medida |
| Evidências associadas | Nenhuma; ensaio pendente |
| Estado após restauração | Não aplicável antes da execução |

# ANEXO A — DOCUMENTOS DE AUTORIZAÇÃO

> Incluir, se aplicável, termos de autorização emitidos por terceiros. Documentos produzidos pelo próprio autor pertencem aos apêndices; documentos de terceiros pertencem aos anexos.
