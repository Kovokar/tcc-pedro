<!--
VERSÃO INTERMEDIÁRIA DO TCC

Texto integrado a partir de tcc-base.md e refs.md.
Extensão planejada: aproximadamente 20 páginas quando diagramado em editor de texto
com papel A4, fonte de corpo 12, espaçamento 1,5 e margens definidas pelo Manual de
Normalização de Trabalhos Acadêmicos do IFPI (2024). A paginação exata depende da
diagramação, das figuras, dos quadros e das configurações do arquivo final.

Antes da entrega:
- confirmar os exemplos de planejamento e substituir as marcações [INSERIR];
- executar os experimentos e substituir o Capítulo 5 por resultados observados;
- revisar as citações diretamente nas fontes integrais;
- gerar sumário, listas e paginação automaticamente;
- conferir a versão vigente do manual institucional e das normas citadas.
-->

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

Os cartões MIFARE Classic permanecem presentes em aplicações de bilhetagem eletrônica, identificação e controle de acesso, embora pesquisas tenham demonstrado limitações em seus mecanismos de segurança. Este trabalho tem como objetivo analisar a arquitetura dessa tecnologia, com ênfase na organização da memória, no protocolo de autenticação e na cifra proprietária Crypto1, relacionando suas vulnerabilidades às propriedades de confidencialidade, integridade, autenticidade e disponibilidade. A pesquisa é de natureza aplicada, possui objetivos exploratórios e descritivos e adota procedimentos bibliográficos, documentais e experimentais. A revisão reúne documentação técnica do fabricante, normas aplicáveis e trabalhos científicos que descrevem a engenharia reversa e a criptoanálise do Crypto1. As demonstrações são planejadas para uma bancada isolada, composta apenas por cartões, leitores e dados próprios ou formalmente autorizados. A análise diferencia fragilidades criptográficas, limitações de protocolo e problemas de implantação, como reutilização de chaves e emprego do identificador do cartão como único fator de autenticação. Por fim, são discutidas medidas compensatórias para ambientes legados e critérios para migração a tecnologias com mecanismos criptográficos mais atuais. A pesquisa busca fornecer subsídios para decisões técnicas baseadas em risco, sem extrapolar os resultados do laboratório para sistemas com arquiteturas distintas.

**Palavras-chave:** MIFARE Classic; RFID; segurança da informação; Crypto1; vulnerabilidades.

---

# ABSTRACT

MIFARE Classic cards remain present in electronic ticketing, identification, and access-control applications, although research has demonstrated limitations in their security mechanisms. This study aims to analyze the architecture of this technology, emphasizing memory organization, the authentication protocol, and the proprietary Crypto1 cipher, and to relate its vulnerabilities to confidentiality, integrity, authenticity, and availability. The research is applied, exploratory, and descriptive and adopts bibliographic, documentary, and experimental procedures. The review brings together manufacturer documentation, applicable standards, and scientific studies describing the reverse engineering and cryptanalysis of Crypto1. Demonstrations are planned for an isolated test bench consisting solely of cards, readers, and data owned by the researcher or formally authorized. The analysis distinguishes cryptographic weaknesses, protocol limitations, and implementation problems, such as key reuse and the use of the card identifier as the sole authentication factor. Finally, the study discusses compensating controls for legacy environments and criteria for migrating to technologies with more current cryptographic mechanisms. The research seeks to support risk-based technical decisions without extrapolating laboratory results to systems with different architectures.

**Keywords:** MIFARE Classic; RFID; information security; Crypto1; vulnerabilities.

---

# LISTA DE FIGURAS

> [Gerar automaticamente após a inserção e a numeração das figuras.]

# LISTA DE QUADROS E TABELAS

> [Gerar automaticamente na versão diagramada.]

# LISTA DE ABREVIATURAS E SIGLAS

| Sigla | Significado |
|---|---|
| AES | *Advanced Encryption Standard* |
| CIA | Confidencialidade, integridade e disponibilidade |
| CMAC | *Cipher-based Message Authentication Code* |
| HF | *High Frequency* |
| LFSR | *Linear Feedback Shift Register* |
| MAC | *Message Authentication Code* |
| NFC | *Near Field Communication* |
| NUID | *Non-Unique Identifier* |
| PCD | *Proximity Coupling Device* |
| PICC | *Proximity Integrated Circuit Card* |
| PRNG | *Pseudo-Random Number Generator* |
| RFID | *Radio-Frequency Identification* |
| UID | *Unique Identifier* |

# SUMÁRIO

> [Gerar automaticamente depois da diagramação e da paginação.]

---

# 1 INTRODUÇÃO

A identificação automática tornou-se parte da infraestrutura cotidiana de organizações públicas e privadas. Catracas, validadores de transporte, credenciais institucionais, sistemas de inventário e terminais de atendimento dependem da associação entre um objeto físico e informações processadas por um sistema computacional. Nesse contexto, a Identificação por Radiofrequência (*Radio-Frequency Identification* — RFID) possibilita a troca de dados entre um leitor e uma etiqueta sem contato elétrico direto e sem exigir linha de visada, característica que favorece rapidez e conveniência em operações repetitivas (FINKENZELLER, 2010).

RFID não designa um único produto ou protocolo. A expressão abrange diferentes frequências, formas de alimentação, alcances, capacidades de memória e mecanismos de segurança. Uma etiqueta utilizada para inventário logístico, por exemplo, possui requisitos diferentes daqueles de uma credencial empregada para liberar uma porta ou descontar uma tarifa. Quando o dispositivo participa de uma decisão de autorização, o sistema precisa oferecer mais do que identificação: deve verificar se a credencial é autêntica, proteger dados relevantes e impedir que mensagens antigas ou conteúdos alterados sejam aceitos como válidos.

Entre as soluções RFID de alta frequência, a família MIFARE adquiriu importância histórica em aplicações de bilhetagem e controle de acesso. A NXP informa que os circuitos MIFARE Classic começaram a transformar o mercado de cartões sem contato em 1994 e ainda são empregados em diferentes aplicações (NXP SEMICONDUCTORS, [s.d.]). O MIFARE Classic opera a 13,56 MHz, utiliza interface baseada na ISO/IEC 14443 Type A e combina memória não volátil, divisão em setores, condições de acesso e autenticação por chaves. As variantes EV1 1K e 4K preservam uma arquitetura compatível com grande quantidade de leitores e sistemas existentes (NXP SEMICONDUCTORS, 2017; 2018a).

O mecanismo criptográfico do cartão é a cifra de fluxo proprietária Crypto1, associada a chaves de 48 bits. Durante anos, o caráter fechado do algoritmo limitou a avaliação pública de suas propriedades. Esse cenário foi alterado por trabalhos de engenharia reversa e criptoanálise publicados em 2008. Nohl et al. (2008) reconstruíram o funcionamento criptográfico a partir do circuito integrado e da análise do protocolo, mostrando que o custo de examinar uma implementação fechada não constituía uma barreira de segurança confiável. No mesmo período, de Koning Gans, Hoepman e Garcia (2008) exploraram fraquezas do gerador pseudoaleatório e a maleabilidade da cifra de fluxo em um ataque prático. Garcia et al. (2008) aprofundaram a descrição e a análise do Crypto1, enquanto Courtois, Nohl e O'Neil (2008) estudaram ataques algébricos contra a cifra.

Pesquisas posteriores ampliaram o modelo de ameaça. Garcia et al. (2009) apresentaram técnicas que dependem apenas de interação sem fio com o cartão em determinadas condições, incluindo explorações relacionadas aos bits de paridade e à autenticação aninhada. Anos depois, Meijer e Verdult (2015) analisaram cartões chamados endurecidos, nos quais problemas de aleatoriedade haviam sido modificados, e demonstraram que correções pontuais não eliminavam todas as fragilidades estruturais do Crypto1 e do protocolo. Em conjunto, esses trabalhos afastam a interpretação de que o problema se resume à capacidade computacional disponível para testar todas as chaves possíveis.

Apesar disso, afirmar apenas que “MIFARE Classic é inseguro” seria insuficiente para uma análise acadêmica e para a tomada de decisão. Um cartão é somente um componente de uma arquitetura maior. O impacto de uma chave recuperada ou de dados copiados depende do modo como leitores, terminais e servidores interpretam essas informações. Um sistema que usa a mesma chave em toda a base e aceita o conteúdo do cartão como única fonte de verdade apresenta exposição diferente de outro que diversifica chaves, valida transações na retaguarda, mantém registros de auditoria e possui mecanismos de bloqueio. A documentação de segurança em nível de sistema da NXP ressalta a importância de diversificação, renovação de chaves, detecção de fraude e análise de risco, ainda que seu escopo principal se concentre em produtos mais recentes (NXP SEMICONDUCTORS, 2020b).

Essa distinção é essencial porque três categorias de problema se sobrepõem no debate. A primeira reúne fragilidades internas da cifra, como propriedades que reduzem sua segurança efetiva. A segunda envolve decisões do protocolo, a exemplo do tratamento de desafios e de informações auxiliares durante a autenticação. A terceira corresponde à implantação: chaves padrão, chaves iguais em inúmeros cartões, armazenamento de decisões críticas exclusivamente na credencial e uso do UID como prova de identidade. As duas primeiras categorias pertencem ao desenho da tecnologia; a terceira depende de decisões do integrador. Todas podem coexistir, mas demandam evidências e respostas diferentes.

A permanência de uma base instalada amplia a relevância do tema. Trocar cartões, leitores, módulos de segurança, softwares e processos de emissão exige investimento, testes e um período de coexistência. A compatibilidade que reduz o custo inicial também pode prolongar a dependência de um mecanismo legado. A própria página atual do MIFARE Classic direciona aplicações relevantes para segurança às famílias MIFARE Plus e MIFARE DESFire (NXP SEMICONDUCTORS, [s.d.]). Esse direcionamento, contudo, não permite concluir que qualquer substituição seja suficiente. Uma migração segura precisa definir algoritmos, níveis de operação, gestão de chaves, validação de retaguarda e procedimento de desativação do legado.

Diante desse cenário, o presente trabalho organiza evidências técnicas e científicas sobre as vulnerabilidades do MIFARE Classic, propõe sua verificação em ambiente controlado e discute suas implicações para sistemas reais. A contribuição pretendida não é disponibilizar meios para acesso indevido, mas oferecer uma análise defensiva que conecte arquitetura, vulnerabilidade, precondição, impacto e controle. Essa abordagem também evita apresentar resultados de uma bancada como prova de comprometimento de toda implantação que utilize a mesma família de cartões.

## 1.1 Problema de pesquisa

Quais vulnerabilidades conhecidas do MIFARE Classic comprometem suas propriedades de segurança e quais medidas técnicas e organizacionais podem reduzir os riscos enquanto sistemas legados são migrados para tecnologias mais robustas?

O problema contém duas dimensões complementares. A primeira é analítica: identificar quais características do cartão e do protocolo foram efetivamente examinadas pela literatura e quais resultados podem ser reproduzidos em laboratório. A segunda é aplicada: interpretar o que essas fragilidades representam em uma arquitetura de uso e selecionar respostas proporcionais ao risco. A conexão entre as dimensões impede tanto a descrição puramente teórica quanto a formulação de recomendações sem relação com evidências.

## 1.2 Pressuposto de pesquisa

Parte-se do pressuposto de que os mecanismos nativos do MIFARE Classic, quando usados como principal ou única barreira de proteção, não fornecem garantias adequadas diante das técnicas publicamente conhecidas. Admite-se, ao mesmo tempo, que o risco de uma instalação não deriva apenas do cartão. Controles externos podem reduzir probabilidade, alcance ou impacto de determinados cenários, embora não corrijam a estrutura do Crypto1.

Esse pressuposto será examinado por meio de fontes independentes, documentação do fabricante e ensaios controlados. Assim, uma demonstração de recuperação de chave não será automaticamente interpretada como clonagem bem-sucedida de um sistema completo. Será necessário indicar o que a chave protege, quais dados foram alcançados, quais validações externas existem e como a aplicação reage a inconsistências.

## 1.3 Justificativa

A relevância técnica da pesquisa decorre da coexistência entre uma tecnologia legada, vulnerabilidades amplamente documentadas e custos reais de substituição. Organizações podem manter cartões antigos porque a operação permanece funcional e porque incidentes não foram observados. Ausência de detecção, entretanto, não equivale a ausência de risco. Quando o mecanismo usado para autenticar ou proteger dados não oferece mais a resistência presumida no projeto original, decisões baseadas somente no histórico operacional podem sustentar um falso senso de segurança.

Do ponto de vista acadêmico, o tema integra conteúdos do curso de Análise e Desenvolvimento de Sistemas. A avaliação exige compreender comunicação sem fio, estruturas de dados, autenticação, criptografia, arquitetura cliente-servidor, testes, documentação e gestão de riscos. Também permite discutir um princípio recorrente na segurança da informação: um componente não deve depender do segredo de seu algoritmo para permanecer seguro. A engenharia reversa descrita por Nohl et al. (2008) transforma esse princípio em um caso concreto envolvendo hardware de baixo custo e ampla implantação.

Há também relevância metodológica. Notícias e demonstrações públicas frequentemente reduzem ataques distintos à palavra “clonagem”, sem explicitar acesso necessário, versão afetada, tempo, conhecimento prévio ou papel da retaguarda. Ao retornar às fontes primárias, este trabalho busca organizar uma terminologia mais precisa. Recuperar uma chave, ler um setor, alterar um bloco, copiar uma imagem de memória, emular uma credencial e obter autorização em um sistema são resultados relacionados, porém não equivalentes.

Finalmente, a pesquisa pode apoiar decisões de transição. A migração pode ser inviável de forma imediata, mas isso não elimina a necessidade de inventário, priorização e prazo de desativação. Documentos sobre MIFARE Plus EV2 apresentam compatibilidade com a estrutura legada e migração para autenticação baseada em AES-128, enquanto o MIFARE DESFire EV3 adota outra organização, mensageria segura e mecanismos criptográficos públicos (NXP SEMICONDUCTORS, 2020a; 2021; 2024). A comparação dessas capacidades ajuda a formular critérios, sem transformar o capítulo em publicidade ou prescrição de um produto único.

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

O objeto principal é o MIFARE Classic, sobretudo as variantes 1K e 4K e os mecanismos relacionados à memória, às chaves setoriais, à autenticação e ao Crypto1. Produtos MIFARE Plus e MIFARE DESFire são tratados somente como referências de comparação e migração. O estudo não avalia toda a família MIFARE como se seus integrantes compartilhassem a mesma arquitetura de segurança.

Os experimentos serão realizados com cartões e leitor de propriedade do pesquisador, cuja aquisição será confirmada antes dos ensaios. Dados, chaves, UIDs de referência e conteúdos gravados serão sintéticos. Não serão executados testes contra catracas, validadores, sistemas de transporte, instalações corporativas ou credenciais de terceiros. Também não fazem parte do escopo o desenvolvimento de firmware ofensivo, a alteração de equipamentos em produção ou a distribuição de segredos pertencentes a uma implantação real.

A descrição acadêmica buscará oferecer reprodutibilidade suficiente para validar os resultados no ambiente autorizado, mas evitará direcionamento a um alvo específico. Logs e imagens deverão ser revisados antes da publicação para remover chaves, identificadores ou informações que possam ser confundidas com dados operacionais. Caso a instituição exija termo de autorização ou outro procedimento, essa documentação deverá ser incluída em anexo.

## 1.6 Organização do trabalho

O Capítulo 2 apresenta os fundamentos de RFID, as normas de comunicação, a arquitetura do MIFARE Classic e os conceitos de segurança usados na análise. O Capítulo 3 organiza a evolução das pesquisas, classifica as vulnerabilidades e discute suas implicações. O Capítulo 4 descreve a metodologia, o modelo de ameaça e os critérios de seleção dos ensaios. O Capítulo 5 estabelece o protocolo experimental e o plano para apresentação dos resultados, que deverão ser preenchidos após a execução. O Capítulo 6 discute medidas compensatórias e critérios de migração. O Capítulo 7 reúne as considerações desta etapa e indica as atividades necessárias para a conclusão da pesquisa.

---

# 2 FUNDAMENTAÇÃO TEÓRICA

## 2.1 Identificação por radiofrequência

### 2.1.1 Conceito e funcionamento geral

RFID é uma forma de identificação automática baseada em comunicação por radiofrequência. Em sua configuração mais simples, um leitor produz um campo, uma etiqueta situada na área de operação responde e uma aplicação interpreta o identificador ou os dados recebidos. Essa definição ampla inclui sistemas com propriedades muito diferentes. Finkenzeller (2010) apresenta RFID como um campo interdisciplinar que envolve radiofrequência, circuitos integrados, protocolos, armazenamento de dados e segurança.

Um sistema RFID não se encerra na interface aérea. A etiqueta pode estar associada a uma pessoa ou objeto; o leitor converte sinais em comandos e respostas digitais; um controlador aplica regras locais; e uma retaguarda armazena cadastros, eventos e políticas. A utilidade surge da integração entre esses componentes. Pela mesma razão, a segurança precisa ser avaliada de ponta a ponta: proteger a transmissão não impede que um servidor aceite uma regra incorreta, e proteger o servidor não torna confiável uma credencial que possa ser reproduzida sem detecção.

O alcance depende de frequência, potência, antenas, sensibilidade, ambiente e regulamentação. Assim, não é adequado estabelecer uma distância universal para “RFID”. No caso de cartões de proximidade em alta frequência, a transferência de energia e dados ocorre tipicamente por acoplamento indutivo. A ISO/IEC 14443-2 especifica características do campo fornecido pelo dispositivo de acoplamento e da comunicação bidirecional com o cartão, sem determinar por si só toda a aplicação (ISO; IEC, 2020).

### 2.1.2 Componentes de um sistema RFID

O primeiro componente é a etiqueta ou transponder. Ela contém uma antena e um circuito integrado e pode possuir apenas um identificador simples ou incluir memória, lógica de controle e funções criptográficas. Em um MIFARE Classic, o chip gerencia a comunicação, organiza os dados em setores e blocos, verifica condições de acesso e executa autenticação com Crypto1.

O segundo componente é o leitor, também denominado PCD no vocabulário das normas de cartões de proximidade. Ele gera o campo que alimenta o cartão passivo, inicia a seleção, envia comandos e interpreta respostas. Em uma instalação, o leitor pode executar parte da autenticação localmente ou encaminhar operações a um controlador. O lugar em que chaves são armazenadas é particularmente importante: uma chave protegida em módulo dedicado possui exposição diferente daquela gravada diretamente em software ou firmware sem proteção apropriada.

A antena forma a interface física. Sua geometria e ajuste influenciam energia, distância e estabilidade da comunicação. Embora o alcance reduzido possa dificultar alguns cenários, proximidade não deve ser tratada como controle criptográfico. Pesquisas sobre ataques com interação sem fio demonstram que um agente capaz de aproximar equipamento compatível do cartão pode iniciar comunicação em determinadas condições (GARCIA et al., 2009).

O sistema de retaguarda completa a arquitetura. Ele pode manter saldo, direitos de acesso, histórico, listas de bloqueio, contadores e sinais de fraude. Quando todos os dados de negócio estão somente no cartão e são aceitos sem verificação adicional, a alteração da memória tende a produzir impacto direto. Quando a retaguarda conserva o estado autoritativo e verifica consistência, a mesma alteração pode ser rejeitada ou detectada. A decisão entre operação *online* e *offline* envolve disponibilidade, latência e custo, mas precisa aparecer explicitamente no modelo de ameaça.

### 2.1.3 Etiquetas passivas, semipassivas e ativas

Etiquetas passivas não possuem bateria para sustentar continuamente seus circuitos. Elas obtêm energia do campo gerado pelo leitor e respondem enquanto permanecem adequadamente acopladas. Essa característica reduz tamanho e manutenção e é compatível com cartões de uso cotidiano. MIFARE Classic é um dispositivo passivo de alta frequência, operando a 13,56 MHz (NXP SEMICONDUCTORS, 2017; 2018a).

Etiquetas ativas possuem fonte própria e podem alcançar distâncias e funcionalidades diferentes, enquanto etiquetas semipassivas usam bateria para alimentar funções internas, mas ainda podem depender da interação do leitor para comunicação. Essas categorias ajudam a organizar o estudo de RFID, porém não determinam o nível de segurança. Um dispositivo ativo pode usar um protocolo fraco, e um dispositivo passivo pode implementar autenticação e mensageria robustas. Alimentação e segurança são dimensões distintas.

### 2.1.4 Frequências e padronização

Sistemas RFID são comumente agrupados em baixa frequência, alta frequência e ultra-alta frequência. A classificação auxilia a comparar formas de acoplamento e aplicações, mas os valores exatos e as condições de operação devem ser obtidos nas normas e regulamentações aplicáveis. Para este TCC, a faixa relevante é HF, porque os cartões analisados utilizam 13,56 MHz e interface Type A (NXP SEMICONDUCTORS, 2018a).

| Grupo | Característica geral | Forma de interação predominante | Exemplos de aplicação | Relação com o TCC |
|---|---|---|---|---|
| LF | Frequência relativamente baixa | Acoplamento de campo próximo | Identificação animal e controle simples | Contextualização |
| HF | Inclui sistemas em 13,56 MHz | Acoplamento indutivo | Cartões, bibliotecas e NFC | Faixa do MIFARE Classic |
| UHF | Frequências superiores e maior dependência de propagação | Retroespalhamento em muitas aplicações | Logística e inventário | Fora do objeto principal |

Fonte: elaborado pelo autor com base em Finkenzeller (2010).

O conjunto ISO/IEC 14443 trata de cartões e objetos de proximidade. A Parte 2 descreve potência e sinal de radiofrequência; a Parte 3 cobre inicialização, formato inicial de quadros, seleção e anticolisão. A edição de 2018 da ISO/IEC 14443-3 aplica-se a dispositivos Type A e Type B e remete protocolos de camadas superiores à Parte 4 (ISO; IEC, 2018). O MIFARE Classic implementa a interface e os procedimentos pertinentes até a camada descrita pela Parte 3, mas utiliza comandos e mecanismos próprios depois da seleção. Portanto, afirmar apenas “compatível com ISO/IEC 14443” sem indicar parte e tipo pode induzir à ideia incorreta de conformidade integral com a Parte 4.

### 2.1.5 Relação entre RFID e NFC

NFC é uma tecnologia de comunicação de curto alcance relacionada ao universo RFID, mas não é sinônimo de RFID. A ISO/IEC 18092:2023 define modos ativos e passivos para NFCIP-1, operando com acoplamento indutivo na frequência central de 13,56 MHz, além de modulação, codificação, taxas e procedimentos de inicialização (ISO; IEC, 2023). RFID, por sua vez, inclui outros intervalos de frequência e arquiteturas que não pertencem ao NFC.

Um dispositivo móvel com NFC pode interagir com determinadas tecnologias de cartões quando possui hardware, modo de operação e software compatíveis. Essa possibilidade não significa suporte universal a todo cartão RFID nem acesso automático a áreas protegidas. No caso do MIFARE Classic, também existem limitações decorrentes do suporte do controlador NFC e da disponibilidade do protocolo proprietário. A diferenciação é relevante para que o texto não atribua a “NFC” vulnerabilidades específicas do Crypto1.

## 2.2 Fundamentos do MIFARE Classic

### 2.2.1 Origem, variantes e aplicações

O MIFARE Classic foi concebido para transações rápidas e armazenamento setorizado em aplicações como bilhetagem e controle de acesso. O baixo custo, o tempo reduzido de interação e a base de leitores contribuíram para sua disseminação. A linha EV1 representa a evolução compatível da família Classic e é oferecida em capacidades de 1 kB e 4 kB (NXP SEMICONDUCTORS, [s.d.]).

A designação MIFARE não deve ser usada como se correspondesse a um único mecanismo criptográfico. MIFARE Classic emprega Crypto1; MIFARE Plus pode operar em níveis legados e em níveis baseados em AES; MIFARE DESFire adota arquitetura e comandos diferentes e oferece mecanismos criptográficos públicos. Consequentemente, uma vulnerabilidade demonstrada contra o Classic não pode ser automaticamente atribuída às demais famílias.

### 2.2.2 Interface de comunicação e seleção

Quando um cartão passivo entra no campo, recebe energia e participa do procedimento de inicialização. O leitor identifica cartões presentes, resolve colisões e seleciona um PICC para comunicação. A ISO/IEC 14443-3 descreve o processo de seleção e os tamanhos de identificador usados em diferentes níveis de cascata (ISO; IEC, 2018). A nota AN10927 da NXP detalha o tratamento de UIDs de 4, 7 e 10 bytes e sua relação com produtos MIFARE (NXP SEMICONDUCTORS, 2018b).

Após a seleção, o leitor envia comandos específicos do MIFARE Classic. Antes de ler ou escrever uma área protegida, deve autenticar-se no setor correspondente com uma das chaves autorizadas. O fluxo pode ser representado da seguinte forma:

1. o leitor produz o campo e detecta cartões;
2. leitor e cartão executam inicialização e anticolisão;
3. o leitor seleciona um cartão;
4. o leitor solicita autenticação em um setor, usando chave A ou B;
5. cartão e leitor trocam desafios e respostas associados ao Crypto1;
6. após autenticação, comandos permitidos são executados no setor;
7. uma nova autenticação pode ser necessária para outro setor ou contexto.

Esse fluxo demonstra por que o UID e a autenticação não são equivalentes. O UID participa da seleção e também pode entrar em cálculos do protocolo, mas sua leitura não prova que a entidade possui uma chave secreta válida. Autenticar uma chave, por outro lado, não garante que a aplicação de retaguarda autorizará toda operação.

### 2.2.3 Organização da memória

O MIFARE Classic organiza a memória em blocos de 16 bytes agrupados em setores. Em cada setor, o último bloco é o *sector trailer*, que contém as chaves e os bits que expressam condições de acesso. Os demais blocos podem armazenar dados gerais ou valores com operações específicas. A variante 1K possui 16 setores com quatro blocos cada; a variante 4K amplia a capacidade e usa setores de tamanhos distintos em parte de sua organização (NXP SEMICONDUCTORS, 2017; 2018a).

| Característica | MIFARE Classic EV1 1K | MIFARE Classic EV1 4K |
|---|---:|---:|
| Memória nominal | 1 kB | 4 kB |
| Tamanho do bloco | 16 bytes | 16 bytes |
| Quantidade de setores | 16 | 40 |
| Setores menores | 16 setores de 4 blocos | 32 setores de 4 blocos |
| Setores maiores | Não se aplica | 8 setores de 16 blocos |
| Bloco final do setor | *Sector trailer* | *Sector trailer* |

Fonte: elaborado pelo autor com base em NXP Semiconductors (2017; 2018a).

A capacidade nominal não corresponde integralmente a dados livres para a aplicação. Blocos de fabricante e *sector trailers* possuem funções específicas, e as condições de acesso podem restringir leitura ou escrita. Essa distinção deve aparecer quando o texto comparar capacidade anunciada e espaço disponível ao usuário.

### 2.2.4 Chaves A e B e condições de acesso

Cada setor dispõe de duas posições de chave, convencionalmente denominadas chave A e chave B. As condições de acesso definem quais operações são permitidas após autenticação com cada uma delas. Esse mecanismo possibilita separar papéis, como leitura em um contexto e atualização em outro. A existência de duas chaves, no entanto, não cria separação real se ambas forem iguais, previsíveis ou reutilizadas por toda a instalação.

Os bits de acesso são armazenados de forma redundante no *sector trailer*. Sua configuração determina permissões de leitura, escrita, incremento e decremento sobre blocos. Uma configuração incorreta pode expor operações além do pretendido ou tornar dados inacessíveis. Por isso, a segurança do setor depende tanto da resistência criptográfica quanto da personalização coerente do cartão (NXP SEMICONDUCTORS, 2017; 2018a).

Outro ponto é o domínio de comprometimento. Se todos os cartões e setores compartilham a mesma chave, a exposição de uma única credencial pode afetar grande parte da base. Quando chaves são diversificadas, a perda tende a ser limitada ao cartão correspondente, desde que o segredo mestre e o processo de derivação estejam protegidos. A NXP descreve diversificação baseada em CMAC para famílias que utilizam AES ou TDEA, recomendando dados de entrada específicos por cartão (NXP SEMICONDUCTORS, 2019). Essa técnica não corrige o Crypto1, mas ilustra uma arquitetura contemporânea de redução do domínio de comprometimento.

### 2.2.5 Identificadores UID, NUID e RID

UID é o identificador utilizado durante seleção e anticolisão. A documentação da NXP registra tamanhos de 4, 7 e 10 bytes previstos pelo procedimento e diferencia identificadores únicos, aleatórios e não únicos. A nota também explica que determinados identificadores de quatro bytes podem ser fixos, mas não únicos, ou reutilizados, de modo que um sistema não deve assumir unicidade em todos os casos (NXP SEMICONDUCTORS, 2018b).

Mesmo quando um UID é único, unicidade não equivale a segredo. O identificador é transmitido para permitir que o leitor selecione o cartão e, portanto, não foi concebido como fator secreto de autenticação. Uma arquitetura que abre uma porta ou concede benefício apenas porque recebeu um valor de UID conhecido transforma um identificador em credencial copiável. O controle adequado deve empregar prova criptográfica e validações de contexto, respeitando o modelo de risco da aplicação.

O UID pode ser usado como um dos elementos de diversificação de chave, desde que o método criptográfico seja apropriado e a chave mestre permaneça protegida. Nesse caso, o identificador não precisa ser secreto: a segurança deriva da chave mestre e da função de derivação. Essa diferença entre “usar UID como credencial” e “usar UID como dado de diversificação” deve ser mantida ao longo do trabalho.

### 2.2.6 Autenticação mútua

O objetivo declarado da autenticação é permitir que cartão e leitor verifiquem o conhecimento da chave do setor antes da operação protegida. O protocolo utiliza desafios e o estado do Crypto1 para produzir respostas. Em um desenho ideal, desafios imprevisíveis evitam que uma resposta observada anteriormente possa ser reutilizada diretamente. Também é necessário que a construção não revele material suficiente para deduzir o estado interno ou a chave.

As pesquisas mostraram que a realização concreta desses objetivos é mais fraca do que a descrição abstrata sugere. de Koning Gans, Hoepman e Garcia (2008) exploraram o gerador pseudoaleatório e a maleabilidade da cifra. Garcia et al. (2009) demonstraram como características de paridade e autenticações aninhadas fornecem informação útil a ataques. Portanto, o capítulo de vulnerabilidades precisa analisar o protocolo implementado, e não concluir segurança apenas a partir do uso das expressões “desafio” ou “autenticação mútua”.

### 2.2.7 A cifra Crypto1

Crypto1 é uma cifra de fluxo proprietária associada a uma chave de 48 bits. Cifras de fluxo geram uma sequência que é combinada com os dados, normalmente por operação XOR. Quando usadas corretamente, podem oferecer confidencialidade; porém, reutilização de fluxo, previsibilidade e ausência de proteção de integridade criam oportunidades de análise e manipulação.

Nohl et al. (2008) reconstruíram o algoritmo a partir de imagens do circuito e comportamento do protocolo. O trabalho mostrou que o tamanho nominal da chave não expressava toda a segurança efetiva, pois outras propriedades permitiam estratégias melhores que a busca exaustiva simples. Garcia et al. (2008) apresentaram uma descrição aprofundada do Crypto1 e ataques relacionados à recuperação de chaves e à análise de comunicações. Courtois, Nohl e O'Neil (2008) examinaram relações algébricas da cifra.

Um elemento central é o registrador de deslocamento com realimentação linear, ou LFSR, combinado a uma função de filtragem não linear. A análise completa das equações ultrapassa o nível necessário para descrever o risco aplicado, mas alguns aspectos devem ser preservados: o estado possui relação com a chave e as entradas do protocolo; a saída não oferece a resistência esperada; e propriedades do protocolo fornecem informação que reduz o trabalho de recuperação. Assim, não é correto afirmar apenas que uma chave de 48 bits é fraca “porque computadores ficaram mais rápidos”. A vulnerabilidade decorre da combinação entre espaço de chave, construção criptográfica, geração de desafios e protocolo.

## 2.3 Fundamentos de segurança da informação

### 2.3.1 Confidencialidade, integridade e disponibilidade

Segurança da informação busca proteger informações e sistemas contra acesso, uso, divulgação, modificação, interrupção ou destruição não autorizados. Confidencialidade, integridade e disponibilidade formam um conjunto clássico de propriedades para organizar objetivos e controles (NIELES; DEMPSEY; PILLITTERI, 2017).

No MIFARE Classic, confidencialidade pode ser afetada quando dados de um setor são lidos sem autorização. Integridade é comprometida quando blocos, valores ou condições são alterados de maneira não autorizada. Disponibilidade pode ser atingida se uma configuração ou escrita torna a credencial inutilizável ou se o sistema precisa suspender um serviço após comprometimento. A gravidade depende do conteúdo: ler um número de teste não produz o mesmo impacto que expor dados pessoais ou segredos operacionais.

### 2.3.2 Autenticidade, autenticação e autorização

Autenticidade corresponde à confiança de que uma entidade ou informação é o que declara ser. Autenticação é o processo que produz essa confiança, enquanto autorização decide quais ações a entidade autenticada pode executar. Em um sistema de cartões, detectar um UID identifica um valor; autenticar uma chave comprova conhecimento de um segredo dentro dos limites do protocolo; autorizar uma passagem ou abertura de porta é decisão da aplicação.

A separação revela duas falhas comuns. A primeira é usar o UID como se fosse autenticação. A segunda é presumir que toda entidade capaz de autenticar em um setor deva receber todo privilégio de negócio. Uma arquitetura robusta associa autenticação a regras, contexto, validade, estado e auditoria.

### 2.3.3 Ameaça, vulnerabilidade, impacto e risco

Vulnerabilidade é uma fraqueza que pode ser explorada; ameaça é uma circunstância ou agente capaz de explorar uma fraqueza; impacto é a consequência adversa; e risco relaciona probabilidade e impacto no contexto analisado. O NIST SP 800-30 organiza avaliações a partir de fontes de ameaça, eventos, vulnerabilidades, condições predisponentes, probabilidade e impacto (ROSS, 2012).

Aplicar essa estrutura impede que vulnerabilidade e risco sejam tratados como sinônimos. Crypto1 pode possuir uma vulnerabilidade conhecida, mas o risco para uma aplicação depende da capacidade exigida, dos ativos protegidos e dos controles existentes. Ao mesmo tempo, baixo impacto em um cartão de teste não reduz o impacto potencial em um sistema que associe a mesma falha a dinheiro, identidade ou acesso físico.

### 2.3.4 Gestão de chaves e defesa em profundidade

Criptografia depende da proteção das chaves durante geração, distribuição, armazenamento, uso, rotação, revogação e descarte. Barker (2020) reúne princípios gerais para gestão de material criptográfico e destaca que algoritmos e chaves precisam ser considerados dentro de um ciclo de vida. Em sistemas de cartões, também é necessário controlar quem personaliza credenciais, onde chaves mestres residem, como leitores recebem permissões e o que ocorre após suspeita de comprometimento.

Defesa em profundidade significa não depender de uma única barreira. Mesmo que um cartão utilize criptografia atual, a retaguarda deve detectar inconsistências e limitar privilégios. Em sentido inverso, bons controles de servidor reduzem consequências, mas não tornam desejável conservar indefinidamente um mecanismo criptográfico quebrado. O objetivo é combinar prevenção, detecção, contenção e recuperação.

---
# 3 VULNERABILIDADES E TRABALHOS RELACIONADOS

## 3.1 Evolução pública da análise de segurança

O estudo público do MIFARE Classic avançou rapidamente a partir de 2008. Essa evolução não representa o surgimento das falhas naquele ano, mas o momento em que pesquisadores documentaram e demonstraram propriedades já presentes no desenho. A distinção é importante: uma vulnerabilidade pode permanecer desconhecida durante anos sem que sua exploração seja impossível.

O trabalho de de Koning Gans, Hoepman e Garcia (2008) apresentou uma análise prática da arquitetura e do protocolo. Ao explorar o gerador pseudoaleatório e propriedades de uma cifra de fluxo maleável, os autores mostraram leitura e modificação de memória sob precondições determinadas. A contribuição é relevante porque conecta uma fraqueza protocolar a consequências observáveis, em vez de limitar-se à avaliação abstrata do tamanho da chave.

Nohl et al. (2008) reconstruíram o Crypto1 por engenharia reversa do circuito. O resultado enfraqueceu a suposição de que um algoritmo implementado apenas em hardware permaneceria desconhecido devido ao custo. A partir da reconstrução, a comunidade científica pôde examinar a estrutura da cifra, testar hipóteses e desenvolver criptoanálises reproduzíveis. O episódio exemplifica o princípio de que a segurança deve depender da proteção das chaves, e não do segredo do algoritmo.

Garcia et al. (2008) sistematizaram a cifra, o protocolo e ataques que permitem analisar comunicações e recuperar chaves em diferentes cenários. Courtois, Nohl e O'Neil (2008), por sua vez, investigaram ataques algébricos contra o Crypto1. Embora o manuscrito do Cryptology ePrint Archive se apresente como anúncio inicial de pesquisa, ele ajuda a mostrar que o problema não se limita ao gerador de números pseudoaleatórios: a própria estrutura da cifra admite análise especializada.

Em 2009, Garcia et al. ampliaram o cenário ao demonstrar ataques que exigiam somente interação sem fio com o cartão, sem acesso contínuo a um leitor legítimo. Os autores analisaram o tratamento de paridade e a autenticação aninhada, obtendo informação para recuperação de chaves em condições específicas. Esse resultado é particularmente relevante em modelos nos quais o cartão fica temporariamente acessível a um agente, mesmo sem uso em uma catraca ou terminal real.

Uma reação possível a ataques baseados em aleatoriedade fraca é melhorar o gerador pseudoaleatório e preservar compatibilidade. Meijer e Verdult (2015) estudaram cartões endurecidos dessa forma e mostraram que a correção não eliminava todas as possibilidades de criptoanálise. Seu ataque de texto cifrado explora características obrigatórias da autenticação e problemas do Crypto1, reduzindo o espaço de busca sob a precondição de conhecimento de ao menos uma chave. O estudo demonstra por que a variante exata do cartão precisa ser registrada e por que uma correção local não deve ser descrita como solução integral.

| Ano | Pesquisa | Contribuição principal | Implicação para o TCC |
|---:|---|---|---|
| 2008 | de Koning Gans, Hoepman e Garcia | Ataque prático associado ao PRNG e à maleabilidade | Relaciona protocolo a leitura e modificação sob condições definidas |
| 2008 | Nohl et al. | Engenharia reversa do Crypto1 | Permite análise pública do algoritmo proprietário |
| 2008 | Garcia et al. | Descrição e criptoanálise abrangentes | Fundamenta recuperação de chaves e análise de sessões |
| 2008 | Courtois, Nohl e O'Neil | Ataques algébricos | Mostra outra linha de análise da cifra |
| 2009 | Garcia et al. | Ataques com interação apenas com o cartão | Amplia o modelo de ameaça |
| 2015 | Meijer e Verdult | Ataque a cartões endurecidos | Expõe limites de correções centradas no PRNG |

Fonte: elaborado pelo autor com base nos trabalhos citados.

## 3.2 Segurança por obscuridade e engenharia reversa

Algoritmos proprietários não são necessariamente inseguros apenas porque não são públicos. O problema aparece quando o segredo do desenho é tratado como barreira indispensável. Um produto distribuído em grande escala coloca implementações físicas à disposição de pesquisadores e potenciais adversários. Circuitos podem ser fotografados, sinais podem ser observados e respostas podem ser comparadas. O tempo necessário para reconstrução pode variar, mas não existe garantia de sigilo permanente.

Nohl et al. (2008) combinaram análise de imagens do circuito e comportamento do protocolo para reconstruir o componente criptográfico. A importância do método vai além do MIFARE Classic: demonstra que restrições de custo e complexidade podem ser superadas e que a revisão independente precisa ser considerada no projeto. Depois que o Crypto1 se tornou conhecido, a análise deixou de depender de inferências incompletas de entrada e saída e passou a explorar diretamente suas funções.

Para este trabalho, “segurança por obscuridade” será usada em sentido restrito: dependência da não divulgação do algoritmo para manter as garantias. Não se pretende afirmar que todo detalhe interno de um sistema precise ser publicado, nem que documentação pública elimine a necessidade de proteger configurações. Chaves, credenciais administrativas e dados pessoais continuam secretos. O que deve permanecer seguro mesmo após divulgação é a arquitetura criptográfica, desde que as chaves permaneçam protegidas.

## 3.3 Fragilidades da cifra Crypto1

Uma chave de 48 bits já oferece margem limitada quando comparada a padrões contemporâneos. Entretanto, os estudos mostram que avaliar apenas `2^48` possibilidades não descreve a segurança efetiva. Relações internas da cifra, informação conhecida do protocolo, vieses e estados observáveis permitem estratégias que evitam percorrer todo o espaço de maneira ingênua (NOHL et al., 2008; GARCIA et al., 2008).

Como cifra de fluxo, o Crypto1 gera uma sequência combinada com o texto. Cifras dessa classe são sensíveis a reutilização de fluxo e maleabilidade quando não acompanhadas de autenticação robusta da mensagem. A maleabilidade significa que alterações controladas no texto cifrado podem produzir alterações relacionadas no texto claro, ainda que o agente não conheça inicialmente todo o conteúdo. de Koning Gans, Hoepman e Garcia (2008) exploraram essa propriedade em conjunto com fraquezas do protocolo.

Garcia et al. (2008) descrevem funções e relações que sustentam ataques mais amplos, inclusive análise de sessões capturadas. Courtois, Nohl e O'Neil (2008) estudam a cifra como sistema de relações algébricas. Meijer e Verdult (2015) demonstram que, mesmo com melhoria da aleatoriedade em variantes endurecidas, características da cifra e da autenticação continuam permitindo redução significativa do problema sob certas precondições.

Esses resultados justificam classificar a fragilidade do Crypto1 como estrutural, não somente operacional. Alterar uma chave padrão por outra aleatória é necessário para evitar ataques triviais, mas não transforma o algoritmo em mecanismo moderno. De modo semelhante, melhorar o PRNG remove ou dificulta técnicas dependentes da previsibilidade, porém não corrige todas as relações exploráveis da cifra.

## 3.4 Aleatoriedade e autenticação

Desafios aleatórios, frequentemente chamados *nonces*, são usados para impedir que uma transação anterior possa ser repetida como prova atual. Se o cartão produz valores previsíveis ou repetidos, o agente pode antecipar estados, alinhar observações ou reaproveitar material obtido anteriormente. de Koning Gans, Hoepman e Garcia (2008) exploraram fraquezas do gerador do MIFARE Classic para obter sequência de chave e analisar memória.

É necessário, entretanto, evitar duas generalizações. Primeiro, versões diferentes podem utilizar geradores com comportamento distinto. Segundo, corrigir o gerador não torna automaticamente seguro o restante do protocolo. Meijer e Verdult (2015) analisaram cartões com aleatoriedade endurecida e construíram um ataque que depende de outras características. Por isso, cada experimento deve registrar modelo, revisão e comportamento da amostra, em vez de presumir que “todo MIFARE Classic usa o mesmo nonce fraco”.

Também não se deve chamar qualquer ataque de repetição. Um *replay* estrito reapresenta uma mensagem válida anterior. Alguns ataques contra o Classic usam mensagens escolhidas, erros, paridade, autenticações aninhadas ou material conhecido para deduzir o estado e a chave. Embora uma captura possa participar do processo, o mecanismo não é necessariamente a simples retransmissão da sessão inteira.

## 3.5 Paridade, autenticação aninhada e vazamento de informação

Protocolos possuem informações auxiliares destinadas a detecção de erros e sincronização. Se essas informações forem calculadas ou protegidas de modo inadequado, podem funcionar como canal lateral. Garcia et al. (2009) estudaram o tratamento dos bits de paridade pelo MIFARE Classic e mostraram como respostas observáveis ajudam a testar hipóteses sobre o estado criptográfico.

A autenticação aninhada ocorre quando, após autenticar um setor, o leitor inicia autenticação em outro contexto sob comunicação já cifrada. Informações conhecidas ou previsíveis nessa transição podem ser aproveitadas para recuperar outras chaves. O impacto é ampliado em instalações que usam uma chave conhecida ou padrão em algum setor, pois esse ponto inicial pode auxiliar a expansão para setores adicionais.

Para o modelo de ameaça, isso significa que “conhecimento de uma chave” precisa ser especificado. A chave pode ter sido fornecida pelo proprietário da bancada, ser deliberadamente padrão, pertencer a um setor de teste ou resultar de etapa anterior. Sem essa informação, tempos e resultados de recuperação não são comparáveis.

## 3.6 Gestão inadequada de chaves

Falhas de gestão não são propriedades obrigatórias do MIFARE Classic, mas podem agravar sua exposição. Chaves divulgadas como padrão são úteis na fabricação e no desenvolvimento, porém não devem permanecer em produção. Se um setor aceita uma chave amplamente conhecida, qualquer pessoa com equipamento compatível pode tentar autenticar sem explorar o Crypto1. Esse cenário deve ser classificado como falha de configuração, não como resultado de criptoanálise.

Reutilizar a mesma chave em todos os cartões cria um domínio de comprometimento amplo. Uma chave obtida em uma amostra pode ser testada em outras credenciais. A documentação de segurança sistêmica da NXP utiliza justamente o exemplo de chaves iguais em toda uma instalação para demonstrar como o comprometimento pode escalar (NXP SEMICONDUCTORS, 2020b). Diversificação limita esse efeito ao associar chaves diferentes a cada cartão ou aplicação.

A diversificação precisa ser acompanhada de proteção da chave mestre. Se leitores distribuídos armazenam o segredo mestre sem proteção, o furto de um terminal pode expor toda a base. Módulos seguros, separação de papéis, renovação e inventário reduzem esse risco. O NIST SP 800-57 apresenta o gerenciamento de chaves como ciclo de vida, incluindo geração, armazenamento, uso, substituição e tratamento de comprometimento (BARKER, 2020).

No Classic, controles de gestão reduzem ataques oportunistas e o alcance de uma chave comprometida, mas não eliminam a fragilidade estrutural da cifra. Essa limitação deve aparecer nas recomendações: diversificação é medida compensatória importante, não justificativa para manutenção indefinida da tecnologia.

## 3.7 Classes de ataque e diferenças conceituais

### 3.7.1 Escuta passiva

Escuta consiste em observar a comunicação entre cartão e leitor legítimo sem alterar diretamente a sessão. Se a criptografia fosse adequada, uma captura não deveria revelar texto nem chave em tempo viável. Garcia et al. (2008) mostram que propriedades do Crypto1 permitem analisar e decifrar comunicações em cenários descritos pelos autores. A viabilidade física da captura depende de equipamento, antena, posição e ambiente, aspectos que precisam ser separados da criptoanálise posterior.

### 3.7.2 Repetição e retransmissão

Repetição reapresenta mensagens obtidas em uma sessão anterior. Retransmissão, ou *relay*, cria um canal entre cartão e leitor legítimos que estão fisicamente separados, encaminhando mensagens em tempo real. Esse último ataque pode afetar até protocolos criptograficamente fortes quando não há limite de tempo ou verificação de proximidade. Logo, trocar Crypto1 por AES não resolve automaticamente todo cenário de relay.

O presente TCC não realizará retransmissão contra sistemas reais. A classe será tratada conceitualmente para não confundir riscos. Documentação mais recente apresenta recursos como temporizadores e verificação de proximidade em produtos sucessores, mas a eficácia depende da configuração completa (NXP SEMICONDUCTORS, 2021; 2024).

### 3.7.3 Recuperação de chaves

Recuperar uma chave permite autenticar e, conforme os bits de acesso, executar operações no setor associado. Os trabalhos revisados usam diferentes fontes de informação: comunicação capturada, fraqueza do PRNG, conhecimento de texto, paridade, autenticação aninhada ou relações do próprio Crypto1. Por isso, a expressão “o ataque recupera a chave em determinado tempo” só é academicamente útil se vier acompanhada de hardware, versão, precondição e etapa computacional medida.

A recuperação de uma chave não equivale necessariamente à recuperação de todas as chaves. Setores podem usar valores diferentes, e o ataque pode precisar de um ponto inicial. Também é necessário distinguir uma chave fornecida pelo experimento de uma chave efetivamente desconhecida pelo pesquisador durante a execução.

### 3.7.4 Força bruta e dicionário

Força bruta testa sistematicamente possibilidades do espaço de chave. Ataque de dicionário prioriza valores prováveis, padrões e chaves conhecidas. Ambos diferem de uma criptoanálise que reduz o espaço por propriedades matemáticas ou vazamentos do protocolo. No ambiente experimental, testar primeiro chaves padrão serve para identificar configuração; não demonstra quebra do Crypto1.

Essa distinção é relevante para recomendações. Substituir chaves padrão por valores aleatórios reduz a eficácia do dicionário, mas não impede técnicas que exploram o algoritmo e o protocolo. Da mesma forma, aumentar a capacidade computacional de busca não é a única evolução relevante desde a criação do cartão.

### 3.7.5 Cópia de memória, emulação e clonagem

Cópia de memória é a obtenção do conteúdo lógico de blocos. Emulação é o uso de outro dispositivo para responder como uma credencial. Clonagem, em sentido amplo, busca produzir uma entidade aceita como equivalente à original. Esses termos não devem ser intercambiados sem explicação.

Mesmo uma cópia completa de dados pode falhar se o destino não reproduzir características esperadas ou se a retaguarda detectar duplicidade. Em sentido inverso, um sistema que usa apenas UID pode aceitar uma emulação sem que áreas protegidas sejam copiadas. A análise deve definir sucesso pelo efeito na aplicação, e não somente pela semelhança entre duas imagens de memória.

## 3.8 Implicações para as propriedades de segurança

| Fragilidade ou cenário | Propriedade afetada | Consequência possível | Condição relevante | Controle relacionado |
|---|---|---|---|---|
| Chave de setor recuperada | Confidencialidade | Leitura de blocos protegidos | Permissão de leitura para a chave | Diversificação e redução de dados sensíveis |
| Maleabilidade e escrita autorizada pela chave | Integridade | Alteração de dados ou valores | Bits de acesso permitem escrita | MAC, validação na retaguarda e logs |
| UID usado como credencial | Autenticidade | Aceitação de identificador reproduzido | Ausência de prova criptográfica | Autenticação forte e verificação no servidor |
| Mesma chave em toda a base | Confidencialidade e integridade | Escala do comprometimento | Reutilização sistêmica | Diversificação e proteção da chave mestre |
| Ausência de revogação | Disponibilidade e controle de acesso | Persistência de credencial comprometida | Sistema não atualiza listas ou chaves | Bloqueio, expiração e renovação |
| Alteração indevida de condições de acesso | Disponibilidade | Setor inacessível ou cartão inutilizável | Escrita no *sector trailer* | Personalização controlada e cópia de segurança |

Fonte: elaborado pelo autor a partir de Nieles, Dempsey e Pillitteri (2017), Ross (2012), NXP Semiconductors (2020b) e dos trabalhos de criptoanálise revisados.

## 3.9 Síntese dos trabalhos relacionados

| Trabalho | Objeto | Método | Contribuição | Limitação para este TCC |
|---|---|---|---|---|
| Nohl et al. (2008) | Crypto1 em silício | Engenharia reversa de circuito e protocolo | Reconstrução do algoritmo | Não representa sozinho todas as classes posteriores |
| de Koning Gans, Hoepman e Garcia (2008) | Cartão e protocolo | Ataque prático | PRNG, maleabilidade, leitura e modificação | Resultados possuem precondições específicas |
| Garcia et al. (2008) | Crypto1 e sessões | Criptoanálise | Recuperação de chaves e análise de comunicação | Exige separar os cenários descritos |
| Courtois, Nohl e O'Neil (2008) | Crypto1 | Ataque algébrico | Redução do esforço de recuperação | Manuscrito inicial; usar com fontes revisadas por pares |
| Garcia et al. (2009) | Interação com cartão | Ataques ativos sem leitor legítimo | Paridade e autenticação aninhada | Tempos dependem do ambiente e da precondição |
| Meijer e Verdult (2015) | Cartões endurecidos | Criptoanálise de texto cifrado | Ataque independente de PRNG fraco | Requer conhecimento prévio de uma chave |

A lacuna que este trabalho pretende abordar não é a criação de um novo ataque. A contribuição consiste em reunir fontes dispersas, classificar corretamente as precondições e relacionar as evidências a um modelo de risco e a decisões de migração. A demonstração prática terá função didática e de validação, não de inovação ofensiva.

---

# 4 METODOLOGIA

## 4.1 Classificação da pesquisa

Quanto à natureza, a pesquisa é aplicada, pois utiliza conhecimento de criptografia, RFID e segurança para apoiar avaliação de risco e decisões em sistemas legados. Quanto aos objetivos, possui caráter exploratório e descritivo. É exploratória porque busca aumentar a compreensão do problema e organizar diferentes classes de vulnerabilidade; é descritiva porque registra arquitetura, precondições e resultados dos cenários selecionados (PRODANOV; FREITAS, 2013).

A abordagem é predominantemente qualitativa, apoiada por medidas quantitativas. A interpretação qualitativa relacionará falhas, ativos, ameaças e controles. Tempos, quantidade de tentativas e taxa de sucesso serão registrados quando aplicáveis, mas não serão usados para produzir inferências estatísticas sobre toda a população de cartões. Os procedimentos incluem pesquisa bibliográfica, pesquisa documental e experimento de laboratório.

## 4.2 Revisão bibliográfica e documental

A revisão utiliza duas categorias de fonte. Fontes documentais primárias incluem datasheets, notas de aplicação do fabricante, normas ISO/IEC e guias do NIST. Elas sustentam características de produto, interface, terminologia e princípios de gestão. Fontes científicas primárias incluem os artigos que descrevem engenharia reversa e ataques contra o Crypto1. Trabalhos secundários podem apoiar localização e contexto, mas não devem substituir o artigo original em uma afirmação central.

Foram definidos os seguintes termos de busca: “MIFARE Classic security”, “Crypto1 cryptanalysis”, “MIFARE Classic practical attack”, “MIFARE Classic hardened cards”, “MIFARE Classic EV1 datasheet”, “MIFARE UID”, “RFID security”, “ISO/IEC 14443”, “MIFARE key diversification” e combinações equivalentes em português. A busca preliminar foi realizada em páginas oficiais da NXP, ISO, NIST, USENIX, ACM, IEEE, Springer e repositórios institucionais dos autores.

Foram incluídos documentos que atendem a ao menos um dos seguintes critérios:

- descrevem tecnicamente o MIFARE Classic ou padrão diretamente relacionado;
- apresentam ataque original, engenharia reversa ou criptoanálise relevante;
- estabelecem conceitos de segurança, risco ou gestão de chaves usados no trabalho;
- documentam mecanismos de mitigação ou migração aplicáveis ao problema.

Foram excluídos textos sem autoria ou procedência verificável, páginas comerciais de terceiros, tutoriais direcionados a sistemas reais e materiais que apenas repetem resultados sem remeter às fontes. A revisão é classificada como narrativa e orientada ao problema, pois não foi executado protocolo completo de revisão sistemática com avaliação formal de todas as bases e estudos.

## 4.3 Etapas da pesquisa

1. Identificação do problema, dos objetivos e da delimitação ética.
2. Levantamento e leitura de documentação técnica e artigos originais.
3. Construção da linha do tempo e da taxonomia de vulnerabilidades.
4. Definição do modelo de ameaça e dos critérios de sucesso.
5. Montagem e validação da bancada controlada.
6. Execução repetida dos ensaios selecionados.
7. Registro de evidências, limitações e resultados malsucedidos.
8. Comparação com a literatura e análise de risco.
9. Formulação de medidas compensatórias e diretrizes de migração.

## 4.4 Modelo de ameaça

O agente hipotético possui acesso físico temporário a um cartão de teste e equipamento de leitura compatível. Dependendo do cenário, pode observar uma comunicação produzida na própria bancada, conhecer uma chave deliberadamente fornecida ou interagir diretamente com o cartão. Essas capacidades serão declaradas em cada ensaio.

Os ativos são: conteúdo dos blocos, chaves setoriais, integridade das condições de acesso, autenticidade da credencial, disponibilidade do cartão e decisões simuladas de autorização. O modelo considera como impactos leitura indevida, escrita não autorizada, expansão de comprometimento entre setores ou cartões, aceitação de identificador reproduzido e indisponibilidade causada por alteração de configuração.

Ficam fora do escopo o comprometimento do sistema operacional de leitores, a extração física de chave de módulos seguros, ataques à rede corporativa, engenharia social, violação de instalações e qualquer teste em infraestrutura de terceiros. Essa exclusão não indica que os cenários sejam irrelevantes; apenas delimita o que pode ser concluído a partir do experimento.

## 4.5 Ambiente experimental

A bancada será isolada de sistemas de acesso, transporte ou pagamento. Os cartões conterão dados sintéticos e valores sem utilidade externa. Os cartões e o leitor previstos serão adquiridos pelo pesquisador. O quadro a seguir contém uma configuração proposta, a confirmar antes dos ensaios.

| Item | Modelo ou versão | Função | Origem ou registro |
|---|---|---|---|
| Cartão 1 | Classic EV1 1K (proposto) | Amostra MIFARE Classic 1K | Aquisição própria prevista |
| Cartão 2 | Classic 1K de outra revisão (proposto) | Amostra alternativa/endurecida, se disponível | Aquisição própria prevista |
| Leitor | Proxmark3 RDV4 (proposto) | Comunicação e captura em bancada | Aquisição própria prevista |
| Computador | Notebook x86-64 (proposto) | Execução e registro | Ambiente local isolado |
| Sistema operacional | Ubuntu 24.04 LTS (proposto) | Plataforma de teste | Versão a registrar |
| Software | Cliente Proxmark3 (proposto) | Leitura e ensaio autorizado | Versão e origem a registrar |

Antes de cada execução, será criada uma imagem de referência da memória permitida, e os artefatos receberão identificação por experimento e repetição. Quando possível, hashes serão usados para demonstrar integridade dos arquivos de evidência. Depois do ensaio, o cartão será restaurado ao estado inicial ou separado para evitar uso acidental.

## 4.6 Variáveis e critérios de análise

As variáveis independentes incluem modelo do cartão, configuração das chaves, tipo de PRNG, presença de chave conhecida e método selecionado. As variáveis observadas incluem êxito ou falha, tempo de interação, tempo de processamento, quantidade de tentativas, chave recuperada, blocos acessíveis e integridade do conteúdo depois do ensaio.

O sucesso criptográfico será definido como recuperação confirmada da chave de teste. O sucesso de acesso será a leitura ou escrita de um bloco previamente definido e permitido pela autorização da bancada. O sucesso de cópia não será chamado de “clonagem do sistema” sem que uma aplicação simulada aceite a segunda credencial sob critério especificado. Essa separação reduz ambiguidades.

## 4.7 Tratamento dos dados

Cada repetição terá data, duração, hardware, software, configuração inicial, saída relevante e observações. Os tempos serão apresentados com unidade e separados entre interação com o cartão e processamento posterior. Para cada cenário, planejam-se inicialmente três repetições, quantidade a confirmar conforme duração, estabilidade e risco de desgaste da amostra.

Resultados malsucedidos serão preservados. Uma falha pode decorrer de versão diferente, configuração incorreta, incompatibilidade de leitor, proteção adicional ou comportamento não previsto. Excluir essas ocorrências produziria uma visão distorcida da reprodutibilidade. Na discussão, será feita comparação entre mediana, intervalo observado e valores descritos na literatura, sem presumir equivalência de hardware.

## 4.8 Validade e limitações

A validade interna depende de controlar configuração e confirmar que o resultado deriva do mecanismo avaliado. Por exemplo, recuperar uma chave que já constava em um dicionário não valida um ataque criptográfico. A validade externa será limitada pela quantidade de cartões e versões. Uma amostra pequena permite demonstração de existência, mas não estima a frequência de vulnerabilidade em toda a base mundial.

Também existe diferença entre cartão isolado e sistema em produção. O laboratório pode demonstrar leitura ou alteração de memória, mas não observará necessariamente validação em servidor, detecção de fraude, listas de bloqueio ou controles físicos. Todas as conclusões devem ser condicionadas ao modelo testado.

## 4.9 Salvaguardas éticas

Os ensaios serão executados somente em ativos próprios ou formalmente autorizados, sem dados pessoais e sem conexão com infraestrutura real. Os resultados serão apresentados para fins acadêmicos e defensivos. Identificadores, chaves e capturas que possam ser confundidos com credenciais reais serão substituídos por valores sintéticos ou parcialmente omitidos.

O estudo não disponibilizará procedimento dirigido à evasão de controles de uma instituição. A descrição se concentrará nas propriedades necessárias à reprodução em bancada. Eventual descoberta não descrita nas fontes e capaz de afetar produto atual deverá ser comunicada de forma responsável ao fabricante e à instituição antes da divulgação.

---

# 5 PROTOCOLO EXPERIMENTAL E PLANO DE ANÁLISE

> Este capítulo representa o estado intermediário da pesquisa. Na versão final, deve ser renomeado para “Resultados e discussão” e conter somente dados efetivamente observados.

## 5.1 Experimento E1 — caracterização do cartão e da memória

O primeiro experimento estabelecerá a linha de base. O cartão será identificado quanto a tecnologia, capacidade declarada, UID apresentado, setores, blocos e condições de acesso visíveis. Em seguida, uma carga sintética será gravada em blocos autorizados. O objetivo não é demonstrar vulnerabilidade, mas confirmar que o ambiente lê e restaura corretamente a amostra.

O resultado esperado do planejamento é uma ficha técnica e uma imagem de referência. Na análise final, a organização observada será comparada aos datasheets 1K ou 4K (NXP SEMICONDUCTORS, 2017; 2018a). Divergências deverão ser investigadas antes dos ataques, pois cartões compatíveis ou emulados podem responder de forma diferente.

## 5.2 Experimento E2 — exposição por chave padrão

Um setor de teste será deliberadamente configurado com chave padrão conhecida, enquanto outro utilizará chave aleatória controlada. O ensaio verificará se a autenticação trivial alcança apenas o setor configurado e registrará as permissões resultantes. Esse cenário evidencia falha de personalização e fornece contraste para os experimentos criptográficos.

O sucesso será a autenticação no setor com chave padrão e a execução de operação previamente permitida. O resultado não será apresentado como quebra do Crypto1. Na discussão, será relacionado à gestão de chaves e ao domínio de comprometimento.

## 5.3 Experimento E3 — recuperação controlada de chave

Será selecionada uma técnica documentada compatível com a revisão do cartão e com o equipamento disponível. A chave desconhecida para a etapa operacional será gerada e registrada por um responsável ou procedimento separado, permitindo confirmar o resultado sem fornecê-la ao processo testado. O ensaio medirá interação, processamento e taxa de sucesso em repetições controladas.

A técnica, o software e a versão deverão ser identificados na versão final. A seleção será fundamentada em Garcia et al. (2009) ou Meijer e Verdult (2015), conforme o comportamento do PRNG e a disponibilidade de uma chave inicial. As precondições serão descritas antes do resultado, evitando comparação entre métodos diferentes.

## 5.4 Experimento E4 — impacto lógico e controle compensatório

Depois da recuperação autorizada de uma chave, será verificado quais blocos e operações ficam acessíveis segundo as condições do setor. Uma aplicação simulada comparará dois modelos: aceitação baseada somente em dado do cartão e aceitação com estado de referência na retaguarda. O objetivo é demonstrar que a mesma fragilidade do cartão pode produzir consequências diferentes conforme a arquitetura.

Não será usada infraestrutura real. A aplicação conterá identificadores e registros sintéticos. O critério de sucesso da mitigação será a detecção ou rejeição da inconsistência criada no cartão de teste. Esse cenário conectará a evidência criptográfica às recomendações de validação, auditoria e bloqueio.

## 5.5 Modelo de apresentação dos resultados

| Experimento | Repetição | Precondição | Interação | Processamento | Resultado | Evidência |
|---|---:|---|---:|---:|---|---|
| E1 | 1 | Cartão de teste próprio, após aquisição | — | — | Não executado no TCC 1 | — |
| E2 | 1 | Chave padrão deliberada em cartão de teste | — | — | Não executado no TCC 1 | — |
| E3 | 1 | Amostra e técnica compatíveis, a confirmar | — | — | Não executado no TCC 1 | — |
| E4 | 1 | Aplicação simulada com dados sintéticos | — | — | Não executado no TCC 1 | — |

Para cada experimento, a discussão seguirá quatro perguntas: o que foi observado; quais precondições foram necessárias; como o resultado se compara à fonte original; e o que ele permite concluir sobre o risco. Afirmações que ultrapassem essas quatro dimensões deverão ser removidas ou sustentadas por evidência adicional.

---
# 6 MITIGAÇÃO E ESTRATÉGIAS DE MIGRAÇÃO

## 6.1 Tratamento do risco em sistemas legados

Uma vulnerabilidade pode ser tratada por redução, transferência, aceitação ou eliminação do risco. No contexto estudado, eliminar a exposição significa retirar o MIFARE Classic da função relevante; reduzir significa adicionar controles que diminuam probabilidade ou impacto; aceitar exige decisão documentada e compatível com o apetite de risco. A ausência de orçamento imediato não deve ser confundida com aceitação consciente.

O tratamento deve começar pelo inventário de cartões, leitores, chaves, integrações e regras de negócio. Sem esse mapa, a organização pode substituir credenciais e conservar leitores em modo legado, ou migrar o cartão sem alterar a confiança indevida no UID. Ross (2012) recomenda que a análise considere ameaça, vulnerabilidade, probabilidade e impacto, estrutura que permite priorizar sistemas com dados sensíveis, valor financeiro ou acesso físico crítico.

## 6.2 Medidas compensatórias de curto prazo

A primeira medida é eliminar chaves padrão e identificar chaves repetidas. Quando a plataforma permitir, a diversificação reduz o domínio de comprometimento, pois uma chave extraída não se aplica automaticamente a toda a base. A chave mestre deve permanecer fora de dispositivos expostos e possuir processo de substituição. Os princípios de ciclo de vida de chaves apresentados por Barker (2020) ajudam a estruturar inventário, armazenamento, distribuição, rotação e resposta ao comprometimento.

O UID não deve ser usado como único fator de autenticação. Além de não ser secreto, nem todo identificador de quatro bytes é necessariamente único, conforme a documentação da NXP (NXP SEMICONDUCTORS, 2018b). Sistemas que dependem desse valor precisam introduzir autenticação criptográfica e validação de estado. Se a substituição não puder ocorrer imediatamente, privilégios associados ao UID devem ser reduzidos e monitorados.

Dados críticos não devem residir exclusivamente no cartão sem mecanismo de verificação. A retaguarda pode conservar o estado autoritativo, conferir contadores, verificar MACs quando suportados, detectar uso simultâneo e bloquear credenciais inconsistentes. A documentação de segurança sistêmica da NXP reúne diversificação, detecção de fraude, listas de bloqueio, renovação de chaves e proteção de terminais como controles complementares (NXP SEMICONDUCTORS, 2020b).

Também é necessário limitar impacto. Credenciais podem ter validade menor, limites de valor, permissões mínimas e revogação rápida. Logs devem relacionar leitor, horário, transação e resultado, respeitando privacidade e retenção necessária. Essas medidas não corrigem o Crypto1, mas reduzem o benefício de uma credencial comprometida e melhoram a capacidade de resposta.

## 6.3 Proteção de leitores e retaguarda

Leitores distribuídos constituem pontos de exposição. Se contêm chaves compartilhadas ou mestres em memória desprotegida, o comprometimento de um terminal pode ultrapassar o cartão individual. Uma arquitetura mais segura utiliza módulos apropriados, separa chaves por aplicação e leitor e limita comandos disponíveis. A comunicação entre terminal e servidor deve possuir autenticação, confidencialidade e integridade independentes do protocolo do cartão.

A retaguarda deve desconfiar de entradas recebidas do cartão e do leitor. Validações incluem formato, faixa, sequência, estado anterior e coerência temporal. Alertas podem ser gerados para duplicidade, frequência incompatível, saldo impossível ou tentativas repetidas. Em operação offline, é preciso definir quais decisões podem ocorrer localmente e por quanto tempo, além de sincronizar listas e eventos quando a conexão retornar.

## 6.4 Critérios para a tecnologia sucessora

A escolha de um sucessor deve partir dos requisitos, não apenas da compatibilidade comercial. São critérios relevantes: algoritmo criptográfico público e atual; autenticação mútua; proteção de integridade das mensagens; desafios adequados; diversificação e renovação de chaves; armazenamento seguro; prevenção ou detecção de repetição; mecanismos transacionais; suporte do fabricante; avaliação independente; interoperabilidade; privacidade; desempenho e custo total.

MIFARE Plus EV2 foi projetado para facilitar atualização de infraestruturas Classic. Sua documentação apresenta estrutura em setores, modo de compatibilidade e níveis que permitem transição para AES-128 e mensageria segura (NXP SEMICONDUCTORS, 2020a; 2021). A compatibilidade é útil para implantação faseada, mas cria um ponto de atenção: enquanto a operação permanecer em Crypto1, a exposição legada não foi removida.

MIFARE DESFire EV3 utiliza estrutura de aplicações e arquivos, suporta ISO/IEC 14443-4 e oferece AES, proteção transacional e outros mecanismos declarados pelo fabricante (NXP SEMICONDUCTORS, 2024). A arquitetura pode ser apropriada para novas instalações que exijam múltiplas aplicações e segurança superior, porém demanda avaliação de leitores, software e gestão operacional. Certificação do circuito não assegura que uma implantação com chaves fracas ou retaguarda vulnerável seja segura.

| Critério | MIFARE Classic EV1 | MIFARE Plus EV2 | MIFARE DESFire EV3 |
|---|---|---|---|
| Mecanismo principal | Crypto1 | Crypto1 legado e AES-128 conforme nível | AES e outros mecanismos documentados |
| Organização | Setores e blocos | Setores e blocos compatíveis | Aplicações e arquivos |
| Migração de infraestrutura Classic | Produto de origem | Foco em transição gradual | Exige integração mais ampla |
| Mensageria segura atual | Limitada pelo Crypto1 | Disponível em níveis AES | Disponível conforme configuração |
| Uso recomendado no TCC | Objeto da análise | Alternativa para migração compatível | Referência para nova arquitetura |

Fonte: elaborado pelo autor com base em NXP Semiconductors (2018a; 2020a; 2021; 2024).

O quadro não constitui comparação exaustiva nem recomendação de compra. Antes de uma decisão, a organização deve verificar datasheets completos, versões ativas, certificações vigentes, disponibilidade de leitores e requisitos próprios.

## 6.5 Plano de migração

Uma migração controlada pode ser organizada em seis etapas. Primeiro, inventariar ativos, chaves, fluxos e dependências. Segundo, classificar aplicações por impacto e identificar exposições que exijam ação imediata. Terceiro, selecionar a arquitetura sucessora por requisitos e executar um piloto. Quarto, planejar coexistência com prazo, evitando que o modo legado se torne permanente. Quinto, substituir credenciais e atualizar leitores e retaguarda. Sexto, revogar chaves, remover aceitação do protocolo antigo e registrar a desativação.

| Etapa | Entrega | Critério de conclusão |
|---|---|---|
| Inventário | Relação de cartões, leitores, chaves e sistemas | Cobertura aprovada pelo responsável |
| Avaliação | Matriz de risco e prioridade | Riscos críticos possuem tratamento |
| Piloto | Relatório técnico e de interoperabilidade | Requisitos funcionais e de segurança atendidos |
| Coexistência | Plano, prazo e monitoramento | Legado limitado e mensurável |
| Substituição | Credenciais, leitores e integrações atualizados | Aceite técnico e operacional |
| Desativação | Revogação e retirada do modo antigo | Classic não é mais aceito na função migrada |

Durante a coexistência, o sistema tende a herdar a segurança do modo mais fraco aceito. Se uma nova credencial pode voltar a operar em modo Classic sem controle, o benefício do AES pode ser contornado. Testes de regressão devem verificar *downgrade*, emissão, bloqueio, recuperação e atualização de chaves.

## 6.6 Matriz de recomendações

| Risco identificado | Recomendação | Prioridade | Limitação |
|---|---|---|---|
| UID como credencial | Adotar autenticação e validação no servidor | Alta | Pode exigir troca de cartão e leitor |
| Chaves padrão | Personalizar imediatamente e auditar a base | Alta | Não corrige fragilidades do Crypto1 |
| Chave única para todos | Diversificar e proteger a chave mestre | Alta | Depende de suporte e gestão segura |
| Estado crítico apenas no cartão | Manter referência e detectar inconsistências na retaguarda | Alta | Requer integração e, em alguns casos, conectividade |
| Ausência de revogação | Criar expiração, bloqueio e renovação | Alta | Listas precisam ser distribuídas e monitoradas |
| Leitores com segredos expostos | Usar armazenamento protegido e privilégios mínimos | Alta | Pode exigir atualização de hardware |
| Dependência indefinida do Classic | Aprovar plano de migração com prazo | Alta | Exige orçamento e governança |
| Adoção de sucessor em modo legado | Planejar ativação efetiva do nível AES | Alta | Coexistência prolongada mantém exposição |

---

# 7 CONSIDERAÇÕES FINAIS DA VERSÃO INTERMEDIÁRIA

Esta versão organizou o referencial necessário para analisar a segurança do MIFARE Classic. A literatura examinada demonstra que o Crypto1 e o protocolo de autenticação foram submetidos a engenharia reversa e a diferentes formas de criptoanálise. Os trabalhos não descrevem um único ataque universal: variam quanto a captura de comunicação, acesso ao cartão, conhecimento de chave, comportamento do PRNG e revisão do hardware. Preservar essas precondições é indispensável para uma conclusão válida.

Também foi estabelecido que vulnerabilidade do cartão e risco do sistema não são equivalentes. Chaves padrão, reutilização, confiança no UID e ausência de validação ampliam a exposição, enquanto diversificação, retaguarda, detecção e revogação podem reduzir consequências. Tais controles não restauram a segurança estrutural do Crypto1 e, por isso, devem acompanhar um plano de migração.

O problema de pesquisa ainda não pode ser integralmente respondido porque os ensaios não foram executados. A próxima etapa consiste em identificar as amostras, finalizar a bancada, selecionar técnica compatível, realizar repetições e preencher o Capítulo 5 com evidências. Somente então será possível declarar quais vulnerabilidades foram confirmadas no ambiente, seus tempos, limitações e impacto simulado.

Como direção preliminar, a migração deve considerar autenticação e mensageria baseadas em algoritmos atuais, gestão de chaves, validação de retaguarda e desativação verificável do modo legado. MIFARE Plus EV2 e MIFARE DESFire EV3 oferecem capacidades relevantes para comparação, mas a escolha final precisa decorrer dos requisitos e da avaliação de risco, e não da adoção isolada de um nome de produto.

---

# REFERÊNCIAS

BARKER, Elaine. **Recommendation for key management: Part 1 — General**. Gaithersburg: National Institute of Standards and Technology, 2020. (NIST Special Publication 800-57 Part 1, Revision 5). DOI: <https://doi.org/10.6028/NIST.SP.800-57pt1r5>.

COURTOIS, Nicolas T.; NOHL, Karsten; O'NEIL, Sean. **Algebraic attacks on the Crypto-1 stream cipher in MiFare Classic and Oyster Cards**. Cryptology ePrint Archive, Paper 2008/166, 2008. Disponível em: <https://eprint.iacr.org/2008/166>. Acesso em: 4 set. 2026.

DE KONING GANS, Gerhard; HOEPMAN, Jaap-Henk; GARCIA, Flavio D. A practical attack on the MIFARE Classic. In: GRIMAUD, Gilles; STANDAERT, François-Xavier (ed.). **Smart Card Research and Advanced Applications: CARDIS 2008**. Berlin: Springer, 2008. p. 267–282. (Lecture Notes in Computer Science, v. 5189). DOI: <https://doi.org/10.1007/978-3-540-85893-5_20>.

FINKENZELLER, Klaus. **RFID handbook: fundamentals and applications in contactless smart cards, radio frequency identification and near-field communication**. 3. ed. Chichester: John Wiley & Sons, 2010. DOI: <https://doi.org/10.1002/9780470665121>.

GARCIA, Flavio D.; DE KONING GANS, Gerhard; MUIJRERS, Ruben; VAN ROSSUM, Peter; VERDULT, Roel; WICHERS SCHREUR, Ronny; JACOBS, Bart. Dismantling MIFARE Classic. In: JAJODIA, Sushil; LOPEZ, Javier (ed.). **Computer Security — ESORICS 2008**. Berlin: Springer, 2008. p. 97–114. (Lecture Notes in Computer Science, v. 5283). DOI: <https://doi.org/10.1007/978-3-540-88313-5_7>.

GARCIA, Flavio D.; VAN ROSSUM, Peter; VERDULT, Roel; WICHERS SCHREUR, Ronny. Wirelessly pickpocketing a MIFARE Classic card. In: IEEE SYMPOSIUM ON SECURITY AND PRIVACY, 30., 2009, Oakland. **Proceedings [...]**. Los Alamitos: IEEE Computer Society, 2009. p. 3–15. DOI: <https://doi.org/10.1109/SP.2009.6>.

INSTITUTO FEDERAL DE EDUCAÇÃO, CIÊNCIA E TECNOLOGIA DO PIAUÍ. **Manual de normalização de trabalhos acadêmicos do IFPI**. Teresina: IFPI, 2024. Disponível em: <https://www.ifpi.edu.br/area-do-estudante/bibliotecas/MANUALDETRABALHOSACADMICOS2024.pdf/@@download/file/MANUALDETRABALHOSACADMICOS2024.pdf>. Acesso em: 4 set. 2026.

INTERNATIONAL ORGANIZATION FOR STANDARDIZATION; INTERNATIONAL ELECTROTECHNICAL COMMISSION. **ISO/IEC 14443-2:2020: cards and security devices for personal identification — contactless proximity objects — Part 2: radio frequency power and signal interface**. 4. ed. Geneva: ISO, 2020. Disponível em: <https://www.iso.org/standard/73597.html>. Acesso em: 4 set. 2026.

INTERNATIONAL ORGANIZATION FOR STANDARDIZATION; INTERNATIONAL ELECTROTECHNICAL COMMISSION. **ISO/IEC 14443-3:2018: cards and security devices for personal identification — contactless proximity objects — Part 3: initialization and anticollision**. 4. ed. Geneva: ISO, 2018. Disponível em: <https://www.iso.org/standard/73598.html>. Acesso em: 4 set. 2026.

INTERNATIONAL ORGANIZATION FOR STANDARDIZATION; INTERNATIONAL ELECTROTECHNICAL COMMISSION. **ISO/IEC 18092:2023: telecommunications and information exchange between systems — Near Field Communication Interface and Protocol 1 (NFCIP-1)**. 3. ed. Geneva: ISO, 2023. Disponível em: <https://www.iso.org/standard/82095.html>. Acesso em: 4 set. 2026.

MEIJER, Carlo; VERDULT, Roel. Ciphertext-only cryptanalysis on hardened Mifare Classic cards. In: ACM SIGSAC CONFERENCE ON COMPUTER AND COMMUNICATIONS SECURITY, 22., 2015, Denver. **Proceedings [...]**. New York: ACM, 2015. p. 18–30. DOI: <https://doi.org/10.1145/2810103.2813641>.

NIELES, Michael; DEMPSEY, Kelley; PILLITTERI, Victoria. **An introduction to information security**. Gaithersburg: National Institute of Standards and Technology, 2017. (NIST Special Publication 800-12, Revision 1). DOI: <https://doi.org/10.6028/NIST.SP.800-12r1>.

NOHL, Karsten; EVANS, David; STARBUG; PLÖTZ, Henryk. Reverse-engineering a cryptographic RFID tag. In: USENIX SECURITY SYMPOSIUM, 17., 2008, San Jose. **Proceedings [...]**. Berkeley: USENIX Association, 2008. p. 185–193. Disponível em: <https://www.usenix.org/event/sec08/tech/full_papers/nohl/nohl.pdf>. Acesso em: 4 set. 2026.

NXP SEMICONDUCTORS. **MIFARE Classic**. [S. l.]: NXP, [s. d.]. Disponível em: <https://www.nxp.com/products/rfid-nfc/mifare-hf/mifare-classic:MC_41863>. Acesso em: 4 set. 2026.

NXP SEMICONDUCTORS. **MIFARE Classic EV1 1K: mainstream contactless smart card IC for fast and easy solution development**. Rev. 3.2. [S. l.]: NXP, 23 maio 2018a. Product data sheet MF1S50YYX_V1. Disponível em: <https://www.nxp.com/docs/en/data-sheet/MF1S50YYX_V1.pdf>. Acesso em: 4 set. 2026.

NXP SEMICONDUCTORS. **MIFARE Classic EV1 4K: mainstream contactless smart card IC for fast and easy solution development**. Rev. 3.2. [S. l.]: NXP, 23 nov. 2017. Product data sheet MF1S70YYX_V1. Disponível em: <https://www.nxp.com/docs/en/data-sheet/MF1S70YYX_V1.pdf>. Acesso em: 4 set. 2026.

NXP SEMICONDUCTORS. **MIFARE DESFire EV3 contactless multi-application IC**. Rev. 3.1. [S. l.]: NXP, 11 jan. 2024. Product short data sheet MF3D(H)x3. Disponível em: <https://www.nxp.com/docs/en/data-sheet/MF3D_H_X3_SDS.pdf>. Acesso em: 4 set. 2026.

NXP SEMICONDUCTORS. **MIFARE Plus EV2**. Rev. 3.1. [S. l.]: NXP, 9 ago. 2021. Product data sheet MF1P(H)x2. Disponível em: <https://www.nxp.com/products/MFPEV2>. Acesso em: 4 set. 2026.

NXP SEMICONDUCTORS. **MIFARE product and handling of UIDs**. Rev. 4.1. [S. l.]: NXP, 5 jul. 2018b. Application note AN10927. Disponível em: <https://www.nxp.com/docs/en/application-note/AN10927.pdf>. Acesso em: 4 set. 2026.

NXP SEMICONDUCTORS. **NXP MIFARE Plus EV2: seamless deployment of security upgrades for contactless services**. [S. l.]: NXP, 23 jun. 2020a. Fact sheet MFPLUSEV2LF. Disponível em: <https://www.nxp.com/docs/en/fact-sheet/MFPLUSEV2LF.pdf>. Acesso em: 4 set. 2026.

NXP SEMICONDUCTORS. **Symmetric key diversifications**. Rev. 2.2. [S. l.]: NXP, 2 jul. 2019. Application note AN10922. Disponível em: <https://www.nxp.com/docs/en/application-note/AN10922.pdf>. Acesso em: 4 set. 2026.

NXP SEMICONDUCTORS. **System level security measures for MIFARE installations**. Rev. 2.1. [S. l.]: NXP, 22 abr. 2020b. Application note AN10969. Disponível em: <https://www.nxp.com/docs/en/application-note/AN10969.pdf>. Acesso em: 4 set. 2026.

PRODANOV, Cleber Cristiano; FREITAS, Ernani Cesar de. **Metodologia do trabalho científico: métodos e técnicas da pesquisa e do trabalho acadêmico**. 2. ed. Novo Hamburgo: Feevale, 2013. 276 p. Disponível em: <https://www.feevale.br/Comum/midias/0163c988-1f5d-496f-b118-a6e009a7a2f9/E-book%20Metodologia%20do%20Trabalho%20Cientifico.pdf>. Acesso em: 4 set. 2026.

ROSS, Ron. **Guide for conducting risk assessments**. Gaithersburg: National Institute of Standards and Technology, 2012. (NIST Special Publication 800-30, Revision 1). DOI: <https://doi.org/10.6028/NIST.SP.800-30r1>.

---

# APÊNDICE A — FICHA DE REGISTRO DOS ENSAIOS

| Campo | Registro |
|---|---|
| Identificador do experimento | Exemplo de código: E1-R01 |
| Data e hora | Não executado no TCC 1 |
| Responsável | Pedro Guilherme Leal de Araujo (proposto) |
| Cartão, modelo e revisão | Classic EV1 1K; revisão a registrar (proposto) |
| Leitor e firmware | Proxmark3 RDV4; firmware a registrar (proposto) |
| Sistema e software | Ubuntu 24.04 LTS e cliente Proxmark3 (propostos) |
| Estado inicial | Imagem de referência a coletar antes do ensaio |
| Precondição | Cartão próprio, após aquisição, com dados sintéticos |
| Procedimento executado | Não executado no TCC 1 |
| Resultado observado | Não executado no TCC 1 |
| Duração de interação | Não medida |
| Duração de processamento | Não medida |
| Evidências | Nenhuma; ensaio pendente |
| Estado após restauração | Não aplicável antes da execução |

# ANEXO A — DOCUMENTOS DE AUTORIZAÇÃO

> [Inserir, se aplicável, termos emitidos por terceiros. Documentos produzidos pelo autor devem permanecer nos apêndices.]
