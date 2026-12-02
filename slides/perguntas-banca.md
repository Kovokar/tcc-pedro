# Perguntas e respostas para a banca — TCC 1

**Tema:** Segurança em cartões MIFARE Classic: análise das vulnerabilidades e de suas implicações.

Estas são respostas curtas para treino oral, alinhadas ao texto atual do TCC 1. Os ensaios estão **planejados para o TCC 2**; não apresente resultados experimentais como se já tivessem sido obtidos.

## 1. O que são Type A e Type B?

**Resposta:** Type A e Type B são duas modalidades de interface de cartões de proximidade definidas na família ISO/IEC 14443. Elas diferem em aspectos da comunicação por radiofrequência e dos procedimentos de inicialização e seleção. O MIFARE Classic estudado utiliza **ISO/IEC 14443 Type A**. Isso não significa que ele implemente integralmente a Parte 4 da norma: depois da seleção, emprega comandos e autenticação próprios. Também não se deve confundir *Type A/B* com as **chaves A e B** de um setor MIFARE, nem com as **políticas A e B** da aplicação simulada no meu método. São três distinções diferentes.

## 2. O que é MIFARE Classic e por que foi escolhido?

**Resposta:** É uma família de cartões sem contato da NXP que opera em 13,56 MHz, organiza a memória em setores e usa chaves e a cifra Crypto1 para controlar o acesso. Escolhi o Classic porque suas fragilidades foram documentadas em pesquisas originais e ainda são relevantes para avaliar riscos de sistemas legados. As conclusões sobre ele não se estendem automaticamente a todos os produtos da marca MIFARE.

## 3. RFID e NFC são a mesma coisa?

**Resposta:** RFID é uma categoria ampla de identificação por radiofrequência, com diferentes frequências e aplicações. NFC é um conjunto de tecnologias de comunicação de curta distância que pode interagir com algumas tecnologias de cartão sem contato. O objeto deste trabalho é o **MIFARE Classic**, e a interface relevante é a ISO/IEC 14443 Type A; “RFID” ou “NFC” sozinhos seriam descrições amplas demais para definir seu modelo de segurança.

## 4. Qual parte da ISO/IEC 14443 se aplica ao cartão?

**Resposta:** A Parte 2 trata da interface de radiofrequência e a Parte 3 trata da inicialização, anticolisão e seleção. O Classic segue o procedimento Type A nessa etapa. Depois da seleção, utiliza comandos próprios; por isso, eu especifico “ISO/IEC 14443-3 Type A” em vez de sugerir conformidade integral com a Parte 4.

## 5. O que é o UID? Ele prova que o cartão é autêntico?

**Resposta:** O UID é um identificador apresentado durante a seleção do cartão. Ele ajuda o leitor a distinguir cartões presentes, mas **não é, sozinho, uma prova criptográfica de autenticidade**. Uma aplicação que libera acesso apenas porque reconheceu um UID confunde identificação com autenticação. A nota técnica da NXP também mostra que há formatos e casos de identificadores não necessariamente únicos.

## 6. O que são as chaves A e B?

**Resposta:** São chaves de acesso associadas a cada setor do MIFARE Classic. O leitor autentica-se com a chave adequada, e os bits de acesso do setor determinam quais operações serão permitidas. As chaves A/B não têm relação com os tipos de interface Type A/B da ISO/IEC 14443.

## 7. O que é o Crypto1? Por que o tamanho de 48 bits não resume o problema?

**Resposta:** Crypto1 é a cifra de fluxo proprietária usada pelo Classic na autenticação e proteção da comunicação. Suas chaves têm 48 bits, mas a análise de segurança não se reduz a contar combinações possíveis. Os estudos examinaram propriedades da cifra e do protocolo, além de desafios previsíveis em certas revisões, que podem diminuir o esforço necessário para recuperar chaves sob precondições específicas.

## 8. Qual a diferença entre falha da cifra, falha do protocolo e erro de implantação?

**Resposta:** Uma falha da cifra é uma fragilidade do Crypto1; uma falha do protocolo está no modo como a autenticação usa desafios, paridade e outras informações; um erro de implantação decorre de escolhas do sistema, como chaves padrão, mesma chave em muitos cartões ou autorização baseada só no UID. A distinção importa porque trocar uma chave padrão pode corrigir aquela configuração, mas não modifica o desenho do Crypto1.

## 9. O que é um PRNG e por que ele importa aqui?

**Resposta:** O PRNG é o gerador pseudoaleatório usado para produzir desafios durante a autenticação. Se esses valores forem previsíveis em uma revisão vulnerável, o atacante pode obter informação útil para determinadas técnicas. **Encontrar um comportamento do PRNG não comprova, por si só, a recuperação de uma chave**; a técnica, a revisão do cartão e o resultado precisam ser verificados separadamente.

## 10. Qual a diferença entre Darkside, Nested e Hardnested?

**Resposta:** São técnicas de recuperação de chaves com precondições distintas. **Darkside** investiga a primeira chave em cartões cujo comportamento permite essa abordagem. **Nested** parte de uma chave de setor já conhecida e exige cartão compatível. **Hardnested** também parte de uma chave conhecida, mas foi desenvolvido para cartões com gerador de desafios endurecido. No experimento, a técnica será escolhida somente depois de caracterizar a amostra; não afirmo que todas se aplicam a qualquer cartão.

## 11. Se uma chave é previamente conhecida, o ataque não fica trivial?

**Resposta:** A chave conhecida é a **chave inicial de outro setor**, usada quando a técnica a exige. A **chave-alvo** permanecerá oculta ao procedimento e será conhecida pelo pesquisador apenas para conferir o resultado. Registrarei essa diferença; caso contrário, um teste com chave padrão ou um simples acesso autorizado poderia ser descrito incorretamente como recuperação criptográfica.

## 12. Testar chaves padrão é o mesmo que demonstrar criptoanálise?

**Resposta:** Não. Descobrir que uma chave de fábrica ou conhecida ainda está configurada demonstra uma exposição de implantação. Recuperar uma chave-alvo desconhecida por uma técnica compatível é outro resultado. Meu método prevê registrar os dois cenários separadamente e usar um setor com chave não padrão para a comparação.

## 13. Recuperar uma chave significa clonar o cartão ou invadir o sistema?

**Resposta:** Não automaticamente. Uma chave recuperada pode permitir autenticação no setor correspondente; leitura e escrita ainda dependem das permissões configuradas. Copiar dados ou reproduzir o comportamento de uma credencial é uma etapa adicional. Para falar em comprometimento da aplicação, é preciso mostrar que ela **aceitou** a credencial ou o dado reproduzido, segundo um critério explícito.

## 14. Quais propriedades de segurança o trabalho avalia?

**Resposta:** Confidencialidade, integridade, autenticidade e disponibilidade. A leitura não autorizada atinge a confidencialidade; a alteração de memória, a integridade; a aceitação de uma credencial reproduzida, a autenticidade. Alterações de configuração que inutilizem o cartão podem afetar a disponibilidade. A relação precisa ser demonstrada em cada cenário, sem presumir que uma única falha comprometa todas as propriedades.

## 15. Qual é a pergunta de pesquisa?

**Resposta:** “Quais vulnerabilidades conhecidas do MIFARE Classic comprometem suas propriedades de segurança e quais medidas técnicas e organizacionais podem reduzir os riscos enquanto sistemas legados são migrados para tecnologias mais robustas?” A pergunta conecta evidência técnica, consequência para a aplicação e decisão de mitigação ou migração.

## 16. Qual é a contribuição se os ataques já são conhecidos?

**Resposta:** Não proponho uma nova técnica de ataque. A contribuição é organizar as evidências primárias por mecanismo, precondição e consequência; planejar uma verificação controlada; e ligar os resultados a medidas de arquitetura e migração. Isso ajuda a evitar conclusões vagas, como chamar qualquer recuperação de chave de “clonagem do sistema”.

## 17. O que já foi feito no TCC 1 e o que fica para o TCC 2?

**Resposta:** No TCC 1 foram desenvolvidos o referencial teórico, a análise da literatura, a delimitação do problema e o plano metodológico. A aquisição e caracterização dos equipamentos, a execução dos ensaios, os resultados observados e a consolidação das recomendações pertencem ao TCC 2. As conclusões desta etapa são bibliográficas e parciais.

## 18. Por que a revisão é narrativa e não sistemática?

**Resposta:** A revisão foi orientada pelo problema e priorizou documentação técnica e estudos originais pertinentes. Foram definidos termos de busca e critérios de inclusão e exclusão, mas não foi executado um protocolo completo de revisão sistemática, com triagem exaustiva e avaliação formal de todas as bases. Por isso, eu a classifico como **revisão narrativa**, sem alegar cobertura total da literatura.

## 19. Qual será o modelo de ameaça dos experimentos?

**Resposta:** O agente hipotético terá acesso temporário a um cartão de teste e a um leitor compatível. Conforme o cenário, poderá observar uma comunicação em bancada ou conhecer uma chave deliberadamente fornecida. Não considero comprometimento de servidor, rede corporativa, leitores em produção ou credenciais de terceiros. Declarar essas capacidades evita atribuir ao ataque resultados que dependem de outro acesso.

## 20. Por que apenas uma amostra mínima e três repetições?

**Resposta:** O cartão Classic 1K é a amostra mínima proposta, e três repetições válidas por cenário executável servem para verificar a consistência **na configuração testada**. Esse tamanho não permite estimar uma taxa populacional nem generalizar resultados para todos os cartões, revisões ou sistemas 4K. O modelo, a revisão, o leitor, o software, as falhas e os tempos serão registrados para que os limites fiquem claros.

## 21. O que acontece se a amostra não permitir Darkside, Nested ou Hardnested?

**Resposta:** O cenário de recuperação será registrado como **não aplicável à amostra**, com a razão observada. Um teste de chave padrão não será usado como substituto, porque responderia a outra pergunta. Esse resultado também é útil: mostra que a seleção da técnica depende de precondições e impede uma demonstração artificial.

## 22. O que são as políticas A e B da aplicação simulada?

**Resposta:** A **política A** aceita o direito de acesso lido no cartão; a **política B** consulta o direito autoritativo mantido na aplicação simulada. Depois de uma alteração controlada no valor do cartão, compararei as decisões com o estado originalmente autorizado. O ensaio avalia o risco de confiar no dado local; ele **não demonstra**, por si, resistência a emulação de UID ou segurança de uma instalação real.

## 23. A retaguarda resolve as falhas do MIFARE Classic?

**Resposta:** A retaguarda pode reduzir alguns impactos ao conferir direitos, bloquear credenciais, registrar eventos e detectar inconsistências. Ela não corrige o Crypto1. A proteção efetiva depende de como o leitor autentica, quais dados são confiados ao cartão, como as chaves são geridas e como a aplicação toma a decisão final.

## 24. Trocar o Classic por MIFARE Plus ou DESFire basta?

**Resposta:** A troca física isolada não basta. É preciso definir o modo de segurança usado, o algoritmo, a gestão e diversificação de chaves, a validação na aplicação, a compatibilidade dos leitores e o desligamento do caminho legado. Plus e DESFire são referências para comparar opções de migração; a escolha depende dos requisitos e da arquitetura da instalação.

## 25. Como os ensaios serão conduzidos eticamente?

**Resposta:** Usarei apenas cartões e leitor próprios ou formalmente autorizados, em bancada isolada, com dados sintéticos e sem conexão com sistemas reais. Registrarei configurações e resultados necessários à verificação acadêmica, preservando falhas e limitações. Não testarei catracas, bilhetagem, controle de acesso ou credenciais de terceiros.

## Fontes principais para conferir respostas

- [Texto do TCC 1 — Introdução](../Template_Artigo___IFPI/capitulos/introducao.tex), [Fundamentação](../Template_Artigo___IFPI/capitulos/fundamentacao.tex), [Vulnerabilidades](../Template_Artigo___IFPI/capitulos/vulnerabilidades.tex) e [Metodologia](../Template_Artigo___IFPI/capitulos/metodologia.tex).
- [ISO/IEC 14443-3:2018 — inicialização e anticolisão](https://www.iso.org/standard/73598.html).
- [NXP — página da família MIFARE Classic](https://www.nxp.com/products/rfid-nfc/mifare-hf/mifare-classic%3AMC_41863).
- [NXP — datasheet do MIFARE Classic EV1 1K](https://www.nxp.com/docs/en/data-sheet/MF1S50YYX_V1.pdf).

## Explicação para a banca: o que é a ISO/IEC 14443?

A **ISO/IEC 14443** é um conjunto de normas internacionais para a comunicação com cartões e outros objetos de proximidade sem contato. Ela organiza requisitos físicos e etapas da comunicação entre o **leitor** e o **cartão**. O número 14443 identifica a família da norma; cada parte cobre um assunto diferente:

| Parte | O que descreve | Em palavras simples |
| --- | --- | --- |
| [14443-1](https://www.iso.org/standard/73596.html) | Características físicas | Como é o objeto de proximidade. |
| [14443-2](https://www.iso.org/standard/73597.html) | Alimentação e sinais de radiofrequência | Como leitor e cartão trocam energia e sinais. |
| [14443-3](https://www.iso.org/standard/73598.html) | Inicialização e anticolisão | Como o leitor encontra e seleciona um cartão, mesmo com vários no campo. |
| [14443-4](https://www.iso.org/standard/73599.html) | Protocolo de transmissão | Como ocorre a troca de blocos de dados na camada seguinte. |

As modalidades **Type A** e **Type B** são variantes da interface e dos procedimentos iniciais da norma. Não são versões de segurança nem têm relação com as *chaves A e B* armazenadas nos setores do MIFARE Classic. O Classic estudado neste TCC usa a interface **Type A** e os procedimentos de seleção pertinentes à Parte 3. Depois da seleção, utiliza comandos e autenticação próprios, associados ao **Crypto1**; por isso, dizer apenas que o cartão “segue a ISO/IEC 14443” pode sugerir incorretamente que ele implementa também o protocolo da Parte 4. [Datasheet da NXP](https://www.nxp.com/docs/en/data-sheet/MF1S50YYX_V1.pdf); [Garcia et al., 2009](https://cs.ru.nl/~rverdult/Wirelessly_Pickpocketing_a_Mifare_Classic_Card-SNP_2009.pdf).

**Resposta curta para a banca:** “A ISO/IEC 14443 padroniza diferentes etapas da comunicação por proximidade. O MIFARE Classic usa a interface Type A até a seleção do cartão, mas, depois disso, emprega comandos próprios e o Crypto1. Compatibilidade com a interface não significa que a norma garanta a segurança da aplicação.”

