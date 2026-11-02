# Referências comentadas e contexto do TCC

Pesquisa de referências realizada em 4 de setembro de 2026 para apoiar o desenvolvimento de `tcc-base.md`.

> As referências estão apresentadas em um formato próximo ao padrão autor-data da ABNT, mas a versão entregue deve seguir o **Manual de Normalização de Trabalhos Acadêmicos do IFPI** e as normas indicadas pela instituição. Os textos em “Contribuição para o TCC” são notas de trabalho e não devem ser copiados como se fossem conclusões dos autores.

## 1. Resumo com o contexto do TCC

O trabalho investiga a segurança dos cartões MIFARE Classic, uma tecnologia RFID passiva de alta frequência utilizada em aplicações como bilhetagem eletrônica, identificação e controle de acesso. Embora seu baixo custo, sua memória setorizada e a compatibilidade com infraestruturas existentes tenham favorecido ampla adoção, pesquisas publicadas a partir de 2008 expuseram limitações na cifra Crypto1, no protocolo de autenticação e na geração de números pseudoaleatórios. Essas limitações podem viabilizar recuperação de chaves e comprometer a confidencialidade, a integridade e a autenticidade dos dados, conforme as condições de cada ataque e da implantação analisada.

O eixo central do TCC é distinguir três níveis que não devem ser confundidos: vulnerabilidades criptográficas do Crypto1; características do protocolo e do cartão; e falhas de implantação, como uso de chaves padrão, reutilização de chaves, autenticação baseada apenas no UID e confiança excessiva nos dados gravados no cartão. Essa separação permite evitar a conclusão simplista de que todo sistema baseado em MIFARE Classic possui exatamente o mesmo risco. O impacto depende também da arquitetura dos leitores, da gestão de chaves, da validação no sistema de retaguarda, do monitoramento e dos mecanismos de revogação.

Metodologicamente, a pesquisa combina revisão bibliográfica e documental com demonstrações experimentais em bancada isolada, utilizando somente cartões e equipamentos próprios ou formalmente autorizados. Os ensaios devem verificar vulnerabilidades selecionadas, registrar suas pré-condições e comparar os resultados observados com os estudos originais. Como o experimento ainda não foi executado e analisado, não há resultados que possam ser afirmados nesta etapa.

Ao final, o estudo deverá responder quais fragilidades são relevantes no ambiente avaliado, quais propriedades de segurança são afetadas e quais controles podem reduzir o risco durante a permanência do legado. Também deverá propor critérios de migração. MIFARE Plus EV2 e MIFARE DESFire EV3 aparecem como referências técnicas para comparação, não como recomendações automáticas: a escolha depende dos requisitos, do modelo de ameaça, da infraestrutura, da gestão de chaves e do custo total da transição.

### Questão de pesquisa consolidada

Quais vulnerabilidades conhecidas do MIFARE Classic comprometem suas propriedades de segurança e quais medidas técnicas e organizacionais podem reduzir os riscos enquanto sistemas legados são migrados para tecnologias mais robustas?

### Encadeamento da argumentação

1. Explicar RFID, ISO/IEC 14443 e a arquitetura do MIFARE Classic.
2. Descrever Crypto1, autenticação, memória, UID, chaves e condições de acesso.
3. Reconstruir a evolução pública das vulnerabilidades com fontes científicas primárias.
4. Separar falhas criptográficas, falhas de protocolo e falhas de implantação.
5. Reproduzir cenários selecionados somente em ambiente controlado e autorizado.
6. Relacionar evidências a impacto, risco, medidas compensatórias e migração.

## 2. Fontes prioritárias por parte do trabalho

| Parte do TCC | Fontes prioritárias |
| --- | --- |
| Normalização e metodologia | IFPI (2024); Prodanov e Freitas (2013) |
| Conceitos gerais de RFID | Finkenzeller (2010); ISO/IEC 14443-2 (2020) |
| Inicialização e anticolisão | ISO/IEC 14443-3 (2018); NXP AN10927 (2018) |
| Estrutura dos cartões 1K e 4K | NXP MF1S50YYX_V1 (2018); NXP MF1S70YYX_V1 (2017) |
| Engenharia reversa do Crypto1 | Nohl et al. (2008) |
| Protocolo, memória e ataque prático inicial | de Koning Gans, Hoepman e Garcia (2008) |
| Criptoanálise e recuperação de chaves | Garcia et al. (2008); Courtois, Nohl e O'Neil (2008) |
| Ataques com interação apenas com o cartão | Garcia et al. (2009) |
| Variantes endurecidas | Meijer e Verdult (2015) |
| Fundamentos de segurança e risco | Nieles, Dempsey e Pillitteri (2017); Ross (2012) |
| Gestão e diversificação de chaves | Barker (2020); NXP AN10922 (2019) |
| Medidas sistêmicas | NXP AN10969 (2020) |
| Comparação e migração | NXP MIFARE Plus EV2 (2020/2021); NXP MIFARE DESFire EV3 (2024) |

## 3. Normalização e metodologia científica

### [IFPI2024] Manual institucional

INSTITUTO FEDERAL DE EDUCAÇÃO, CIÊNCIA E TECNOLOGIA DO PIAUÍ. **Manual de normalização de trabalhos acadêmicos do IFPI**. Teresina: IFPI, 2024. Disponível em: <https://www.ifpi.edu.br/area-do-estudante/bibliotecas/MANUALDETRABALHOSACADMICOS2024.pdf/@@download/file/MANUALDETRABALHOSACADMICOS2024.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** fonte normativa institucional para capa, folha de rosto, resumo, sumário, seções, citações, referências, figuras, tabelas, apêndices e anexos.
- **Onde usar:** em toda a preparação formal do trabalho; não precisa ser necessariamente citada no desenvolvimento, mas deve orientar a versão diagramada.
- **Observação:** a página oficial do IFPI identifica essa edição como “Manual de Normalização de Trabalhos Acadêmicos do IFPI — 2024”.

### [PRODANOV2013] Metodologia

PRODANOV, Cleber Cristiano; FREITAS, Ernani Cesar de. **Metodologia do trabalho científico: métodos e técnicas da pesquisa e do trabalho acadêmico**. 2. ed. Novo Hamburgo: Feevale, 2013. 276 p. ISBN 978-85-7717-158-3. Disponível em: <https://www.feevale.br/Comum/midias/0163c988-1f5d-496f-b118-a6e009a7a2f9/E-book%20Metodologia%20do%20Trabalho%20Cientifico.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** oferece base para classificar a pesquisa quanto à natureza, aos objetivos, à abordagem e aos procedimentos.
- **Onde usar:** Seção 4.1, justificando a classificação como pesquisa aplicada, exploratória e descritiva, com procedimentos bibliográficos, documentais e experimentais.
- **Cuidado:** a classificação final deve refletir o que foi efetivamente executado; não chamar a revisão de “sistemática” sem protocolo compatível.

## 4. Fundamentos de RFID, cartões sem contato e NFC

### [FINKENZELLER2010] Fundamentos de RFID

FINKENZELLER, Klaus. **RFID handbook: fundamentals and applications in contactless smart cards, radio frequency identification and near-field communication**. 3. ed. Chichester: John Wiley & Sons, 2010. DOI: <https://doi.org/10.1002/9780470665121>. ISBN 978-0-470-69506-7.

- **Contribuição para o TCC:** fundamenta princípios de RFID, alimentação de etiquetas passivas, faixas de frequência, acoplamento, componentes e aplicações.
- **Onde usar:** Seções 2.1.1 a 2.1.4.
- **Cuidado:** dados de mercado e exemplos históricos do livro são de 2010; para estado atual de produtos, preferir documentação recente do fabricante.

### [ISO14443-2-2020] Potência e interface de radiofrequência

INTERNATIONAL ORGANIZATION FOR STANDARDIZATION; INTERNATIONAL ELECTROTECHNICAL COMMISSION. **ISO/IEC 14443-2:2020: cards and security devices for personal identification — contactless proximity objects — Part 2: radio frequency power and signal interface**. 4. ed. Geneva: ISO, 2020. Disponível em: <https://www.iso.org/standard/73597.html>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** define as características do campo usado para alimentação e comunicação bidirecional entre leitor (PCD) e cartão (PICC).
- **Onde usar:** Seções 2.1.2, 2.1.3, 2.1.4 e 2.2.2.
- **Limite:** a página pública fornece resumo e metadados; o texto integral da norma é comercial.

### [ISO14443-3-2018] Inicialização e anticolisão

INTERNATIONAL ORGANIZATION FOR STANDARDIZATION; INTERNATIONAL ELECTROTECHNICAL COMMISSION. **ISO/IEC 14443-3:2018: cards and security devices for personal identification — contactless proximity objects — Part 3: initialization and anticollision**. 4. ed. Geneva: ISO, 2018. Disponível em: <https://www.iso.org/standard/73598.html>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** fundamenta polling, formato inicial das mensagens, seleção de cartões e anticolisão para dispositivos Type A e Type B.
- **Onde usar:** Seções 2.2.2, 2.2.5 e 2.2.6.
- **Observação temporal:** em 4 de setembro de 2026, esta ainda aparece como edição publicada, mas está em processo de revisão e possui emenda. Conferir novamente antes da entrega.

### [ISO18092-2023] NFC

INTERNATIONAL ORGANIZATION FOR STANDARDIZATION; INTERNATIONAL ELECTROTECHNICAL COMMISSION. **ISO/IEC 18092:2023: telecommunications and information exchange between systems — Near Field Communication Interface and Protocol 1 (NFCIP-1)**. 3. ed. Geneva: ISO, 2023. Disponível em: <https://www.iso.org/standard/82095.html>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** define modos ativos e passivos de NFCIP-1, a 13,56 MHz, além de modulação, codificação, taxas, quadros e inicialização.
- **Onde usar:** Seção 2.1.5, para explicar que NFC e RFID são conceitos relacionados, mas não sinônimos.

## 5. Documentação primária do MIFARE Classic

### [NXP1K2018] MIFARE Classic EV1 1K

NXP SEMICONDUCTORS. **MIFARE Classic EV1 1K: mainstream contactless smart card IC for fast and easy solution development**. Rev. 3.2. [S. l.]: NXP, 23 maio 2018. Product data sheet MF1S50YYX_V1. Disponível em: <https://www.nxp.com/docs/en/data-sheet/MF1S50YYX_V1.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** fonte primária para frequência de 13,56 MHz, comunicação Type A, memória de 1 kB, setores, blocos, *sector trailer*, chaves A/B, condições de acesso, autenticação e comandos.
- **Onde usar:** Seções 1, 2.1.2 e 2.2.1 a 2.2.7.
- **Cuidado:** o datasheet descreve o produto e suas funções; a avaliação independente da segurança deve ser sustentada pelos artigos científicos.

### [NXP4K2017] MIFARE Classic EV1 4K

NXP SEMICONDUCTORS. **MIFARE Classic EV1 4K: mainstream contactless smart card IC for fast and easy solution development**. Rev. 3.2. [S. l.]: NXP, 23 nov. 2017. Product data sheet MF1S70YYX_V1. Disponível em: <https://www.nxp.com/docs/en/data-sheet/MF1S70YYX_V1.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** documenta a variante de 4 kB e permite comparar sua distribuição de setores e blocos com a variante 1K.
- **Onde usar:** Seções 2.2.1 e 2.2.3, especialmente no quadro comparativo 1K × 4K.

### [NXPUID2018] UID e seleção de cartões

NXP SEMICONDUCTORS. **MIFARE product and handling of UIDs**. Rev. 4.1. [S. l.]: NXP, 5 jul. 2018. Application note AN10927. Disponível em: <https://www.nxp.com/docs/en/application-note/AN10927.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** diferencia UID de 4, 7 e 10 bytes, RID e identificadores não únicos; relaciona UID, anticolisão, MIFARE Classic e diversificação de chaves.
- **Onde usar:** Seções 2.2.5 e 2.2.6 e discussão sobre o risco de usar o UID como credencial.
- **Ponto importante:** o documento registra que certos identificadores de 4 bytes podem ser não únicos ou reutilizados. Isso sustenta que o UID não deve ser tratado, isoladamente, como prova criptográfica de identidade.

### [NXPCLASSIC-WEB] Posicionamento atual do produto

NXP SEMICONDUCTORS. **MIFARE Classic**. [S. l.]: NXP, [s. d.]. Disponível em: <https://www.nxp.com/products/rfid-nfc/mifare-hf/mifare-classic:MC_41863>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** a página oficial situa o início da família em 1994, identifica o suporte até a camada 3 da ISO/IEC 14443 Type A e direciona aplicações relevantes para segurança às famílias MIFARE DESFire e MIFARE Plus.
- **Onde usar:** Introdução, Justificativa e Capítulo 6.
- **Cuidado:** por ser uma página comercial atualizável, registrar a data de acesso e usar o datasheet para afirmações técnicas estáveis.

## 6. Trabalhos científicos primários sobre vulnerabilidades

### [NOHL2008] Engenharia reversa do Crypto1

NOHL, Karsten; EVANS, David; STARBUG; PLÖTZ, Henryk. **Reverse-engineering a cryptographic RFID tag**. In: USENIX SECURITY SYMPOSIUM, 17., 2008, San Jose. *Proceedings [...]*. Berkeley: USENIX Association, 2008. p. 185–193. Disponível em: <https://www.usenix.org/event/sec08/tech/full_papers/nohl/nohl.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** apresenta a reconstrução do Crypto1 a partir de análise do circuito e do protocolo, questionando a dependência de criptografia proprietária secreta.
- **Onde usar:** Introdução, Seção 2.2.7 e início da linha do tempo da Seção 3.1.
- **Cuidado:** usar o artigo para as propriedades que ele efetivamente analisa; ataques posteriores possuem condições e resultados diferentes.

### [KONINGGANS2008] Ataque prático e protocolo

DE KONING GANS, Gerhard; HOEPMAN, Jaap-Henk; GARCIA, Flavio D. **A practical attack on the MIFARE Classic**. In: GRIMAUD, Gilles; STANDAERT, François-Xavier (ed.). *Smart Card Research and Advanced Applications: CARDIS 2008*. Berlin: Springer, 2008. p. 267–282. (Lecture Notes in Computer Science, v. 5189). DOI: <https://doi.org/10.1007/978-3-540-85893-5_20>. Manuscrito disponível em: <https://arxiv.org/abs/0803.2285>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** descreve a arquitetura e o protocolo e explora fraqueza do gerador pseudoaleatório e maleabilidade da cifra de fluxo para leitura e modificação em condições determinadas.
- **Onde usar:** Seções 2.2.3, 2.2.6, 3.2, 3.3 e 3.5.
- **Cuidado:** preservar no texto as precondições de cada resultado; o artigo não sustenta a afirmação genérica de que qualquer cartão pode ser integralmente alterado sem conhecimento ou acesso prévio.

### [GARCIA2008] Criptoanálise completa e escuta da comunicação

GARCIA, Flavio D.; DE KONING GANS, Gerhard; MUIJRERS, Ruben; VAN ROSSUM, Peter; VERDULT, Roel; WICHERS SCHREUR, Ronny; JACOBS, Bart. **Dismantling MIFARE Classic**. In: JAJODIA, Sushil; LOPEZ, Javier (ed.). *Computer Security — ESORICS 2008*. Berlin: Springer, 2008. p. 97–114. (Lecture Notes in Computer Science, v. 5283). DOI: <https://doi.org/10.1007/978-3-540-88313-5_7>. Texto disponível em: <https://pure.tue.nl/ws/files/2899857/Metis217928.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** formaliza componentes do Crypto1 e apresenta ataques que relacionam escuta, recuperação de chaves, decifração de sessões e possíveis efeitos sobre clonagem ou restauração de estado.
- **Onde usar:** Seções 2.2.7, 3.1, 3.2, 3.5.1, 3.5.2 e 3.5.3.
- **Cuidado:** distinguir o acesso a uma comunicação legítima das técnicas que exigem somente interação com o cartão.

### [COURTOIS2008] Ataques algébricos

COURTOIS, Nicolas T.; NOHL, Karsten; O'NEIL, Sean. **Algebraic attacks on the Crypto-1 stream cipher in MiFare Classic and Oyster Cards**. Cryptology ePrint Archive, Paper 2008/166, 2008. Disponível em: <https://eprint.iacr.org/2008/166>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** examina o Crypto1 sob a perspectiva de criptoanálise algébrica e discute recuperação da chave de 48 bits com informação conhecida.
- **Onde usar:** Seções 2.2.7, 3.1, 3.2 e 3.5.1.
- **Cuidado:** o próprio manuscrito se apresenta como anúncio inicial de pesquisa em andamento. Usá-lo como fonte primária específica, em conjunto com trabalhos revisados por pares, e não como única sustentação de uma conclusão geral.

### [GARCIA2009] Ataques com interação direta com o cartão

GARCIA, Flavio D.; VAN ROSSUM, Peter; VERDULT, Roel; WICHERS SCHREUR, Ronny. **Wirelessly pickpocketing a MIFARE Classic card**. In: IEEE SYMPOSIUM ON SECURITY AND PRIVACY, 30., 2009, Oakland. *Proceedings [...]*. Los Alamitos: IEEE Computer Society, 2009. p. 3–15. DOI: <https://doi.org/10.1109/SP.2009.6>. Texto disponível em: <https://www.cs.ru.nl/~rverdult/Wirelessly_Pickpocketing_a_Mifare_Classic_Card-SNP_2009.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** apresenta ataques baseados em interação sem fio com o cartão, incluindo o papel de bits de paridade e autenticações aninhadas.
- **Onde usar:** Seções 3.1, 3.3, 3.5.1 e 3.5.3.
- **Cuidado:** não resumir todos os métodos do artigo como “replay”; classificar cada técnica conforme sua precondição e a informação explorada.

### [MEIJER2015] Variantes endurecidas

MEIJER, Carlo; VERDULT, Roel. **Ciphertext-only cryptanalysis on hardened Mifare Classic cards**. In: ACM SIGSAC CONFERENCE ON COMPUTER AND COMMUNICATIONS SECURITY, 22., 2015, Denver. *Proceedings [...]*. New York: ACM, 2015. p. 18–30. DOI: <https://doi.org/10.1145/2810103.2813641>. Texto disponível em: <https://www.cs.ru.nl/~rverdult/Ciphertext-only_Cryptanalysis_on_Hardened_Mifare_Classic_Cards-CCS_2015.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** mostra que corrigir problemas de geração de números aleatórios não elimina as fragilidades estruturais do Crypto1 e do protocolo; apresenta ataque de texto cifrado contra cartões endurecidos.
- **Onde usar:** Seções 3.1, 3.2, 3.3 e na discussão dos limites de medidas paliativas.
- **Cuidado:** deixar explícita a necessidade de conhecer previamente ao menos uma chave no cenário descrito e não generalizar tempos experimentais para todo hardware.

## 7. Segurança da informação, risco e gestão de chaves

### [NIST800-12] Propriedades de segurança

NIELES, Michael; DEMPSEY, Kelley; PILLITTERI, Victoria. **An introduction to information security**. Gaithersburg: National Institute of Standards and Technology, 2017. (NIST Special Publication 800-12, Revision 1). DOI: <https://doi.org/10.6028/NIST.SP.800-12r1>.

- **Contribuição para o TCC:** oferece terminologia para confidencialidade, integridade, disponibilidade, autenticação e controles de segurança.
- **Onde usar:** Seções 2.3.1 e 2.3.2 e matriz de impactos da Seção 3.6.

### [NIST800-30] Avaliação de risco

ROSS, Ron. **Guide for conducting risk assessments**. Gaithersburg: National Institute of Standards and Technology, 2012. (NIST Special Publication 800-30, Revision 1). DOI: <https://doi.org/10.6028/NIST.SP.800-30r1>.

- **Contribuição para o TCC:** estrutura a avaliação por ameaças, vulnerabilidades, condições predisponentes, probabilidade, impacto e risco.
- **Onde usar:** Seção 2.3.3, modelo de ameaça da Seção 4.4, discussão e priorização das recomendações.
- **Cuidado:** adaptar o método ao escopo acadêmico; não afirmar conformidade integral com o NIST se apenas alguns conceitos forem utilizados.

### [NIST800-57] Gestão de chaves

BARKER, Elaine. **Recommendation for key management: Part 1 — General**. Gaithersburg: National Institute of Standards and Technology, 2020. (NIST Special Publication 800-57 Part 1, Revision 5). DOI: <https://doi.org/10.6028/NIST.SP.800-57pt1r5>.

- **Contribuição para o TCC:** fundamenta ciclo de vida, proteção, inventário, uso, comprometimento, substituição e demais funções de gestão de material criptográfico.
- **Onde usar:** Seção 2.3.4, Seção 3.4 e Capítulo 6.
- **Cuidado:** as recomendações algorítmicas do NIST não transformam o Crypto1 em algoritmo aprovado; a fonte serve para princípios gerais e comparação com práticas contemporâneas.

### [NXPKEYDIV2019] Diversificação de chaves

NXP SEMICONDUCTORS. **Symmetric key diversifications**. Rev. 2.2. [S. l.]: NXP, 2 jul. 2019. Application note AN10922. Disponível em: <https://www.nxp.com/docs/en/application-note/AN10922.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** descreve diversificação baseada em CMAC para chaves AES e TDEA nas famílias atuais da NXP e recomenda dados de diversificação específicos por cartão.
- **Onde usar:** Seções 2.3.4, 3.4, 6.1 e 6.2.
- **Cuidado:** o procedimento principal do documento se destina a AES/TDEA e não deve ser apresentado como correção do Crypto1. Serve como referência de arquitetura de chaves e para tecnologias sucessoras.

### [NXPSYSTEM2020] Segurança em nível de sistema

NXP SEMICONDUCTORS. **System level security measures for MIFARE installations**. Rev. 2.1. [S. l.]: NXP, 22 abr. 2020. Application note AN10969. Disponível em: <https://www.nxp.com/docs/en/application-note/AN10969.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** discute diversificação, detecção de fraude, listas de bloqueio e permissão, MAC sobre conteúdo e UID, renovação de chaves, SAM, relay, privacidade, retaguarda e análise de risco.
- **Onde usar:** distinção entre cartão e sistema na Introdução, Seção 3.4, modelo de ameaça e Capítulo 6.
- **Cuidado:** o escopo principal são instalações com MIFARE Plus e DESFire; o documento declara que algumas considerações também se aplicam a outros produtos e remete o Classic a material separado. Usar como referência de princípios sistêmicos, deixando esse limite explícito.

## 8. Referências para comparação e migração

### [NXPPLUSEV2-2021] MIFARE Plus EV2

NXP SEMICONDUCTORS. **MIFARE Plus EV2**. Rev. 3.1. [S. l.]: NXP, 9 ago. 2021. Product data sheet MF1P(H)x2. Página e documentação disponíveis em: <https://www.nxp.com/products/MFPEV2>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** documenta AES-128, mensagens protegidas, níveis de segurança, estrutura em setores, compatibilidade legada e recursos de apoio à migração.
- **Onde usar:** Seções 6.2 e 6.3.
- **Cuidado:** operar em modo de compatibilidade Crypto1 mantém exposição legada. A segurança superior depende da migração efetiva ao nível e à configuração baseados em AES.

### [NXPPLUSEV2-2020] Folha de migração do Plus EV2

NXP SEMICONDUCTORS. **NXP MIFARE Plus EV2: seamless deployment of security upgrades for contactless services**. [S. l.]: NXP, 23 jun. 2020. Fact sheet MFPLUSEV2LF. Disponível em: <https://www.nxp.com/docs/en/fact-sheet/MFPLUSEV2LF.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** resume o caminho de atualização de infraestruturas MIFARE Classic, a compatibilidade retroativa e a transição de Crypto1 para AES-128.
- **Onde usar:** plano faseado da Seção 6.3.
- **Cuidado:** é material comercial resumido; confirmar decisões e limitações no datasheet e no desenho real do sistema.

### [NXPDESFIREEV3-2024] MIFARE DESFire EV3

NXP SEMICONDUCTORS. **MIFARE DESFire EV3 contactless multi-application IC**. Rev. 3.1. [S. l.]: NXP, 11 jan. 2024. Product short data sheet MF3D(H)x3. Disponível em: <https://www.nxp.com/docs/en/data-sheet/MF3D_H_X3_SDS.pdf>. Acesso em: 4 set. 2026.

- **Contribuição para o TCC:** apresenta uma arquitetura sucessora com suporte à ISO/IEC 14443-4, mecanismos criptográficos públicos, AES, mensageria segura, proteção transacional e certificação Common Criteria declarada pelo fabricante.
- **Onde usar:** Seção 6.2, como parâmetro de comparação de capacidades.
- **Cuidado:** certificação do chip e disponibilidade de recursos não garantem, isoladamente, uma implantação segura. Configuração, chaves, leitores, retaguarda e operação continuam dentro do modelo de risco.

## 9. Linha do tempo bibliográfica recomendada

| Ano | Fonte | Contribuição à narrativa |
| --- | --- | --- |
| 1994 | Página atual da NXP sobre MIFARE Classic | Marco histórico informado pelo fabricante |
| 2008 | de Koning Gans, Hoepman e Garcia | Ataque prático explorando PRNG e maleabilidade |
| 2008 | Nohl et al. | Engenharia reversa do Crypto1 |
| 2008 | Courtois, Nohl e O'Neil | Perspectiva de criptoanálise algébrica |
| 2008 | Garcia et al. | Descrição e criptoanálise abrangentes do Crypto1 |
| 2009 | Garcia et al. | Ataques com interação direta com o cartão |
| 2015 | Meijer e Verdult | Ataque contra variantes endurecidas |
| 2017–2018 | Datasheets EV1 4K e 1K | Estado documentado das variantes atuais do Classic |
| 2020–2024 | NXP Plus EV2, AN10969 e DESFire EV3 | Medidas sistêmicas e opções de migração/comparação |

> A data de descoberta pública de uma vulnerabilidade não é a data em que a falha passou a existir. Na redação, preferir “foi divulgada/demonstrada em...” a “surgiu em...”.

## 10. Cobertura das lacunas de citação do `tcc-base.md`

| Lacuna ou afirmação | Referência sugerida |
| --- | --- |
| Definição e componentes de RFID | FINKENZELLER2010 |
| Etiquetas passivas e acoplamento em HF | FINKENZELLER2010; ISO14443-2-2020 |
| Operação a 13,56 MHz | NXP1K2018; NXP4K2017 |
| Diferença entre RFID e NFC | ISO18092-2023; FINKENZELLER2010 |
| Origem, versões e aplicações do Classic | NXPCLASSIC-WEB; NXP1K2018; NXP4K2017 |
| Limite de compatibilidade com ISO/IEC 14443 | ISO14443-2-2020; ISO14443-3-2018; NXP1K2018 |
| Memória, setores, blocos e *sector trailer* | NXP1K2018; NXP4K2017 |
| Chaves A/B e bits de acesso | NXP1K2018; NXP4K2017 |
| UID, NUID e RID | NXPUID2018 |
| Fluxo de autenticação | NXP1K2018; KONINGGANS2008; GARCIA2008 |
| Estrutura do Crypto1 | NOHL2008; GARCIA2008 |
| Tríade de segurança | NIST800-12 |
| Ameaça, vulnerabilidade, impacto e risco | NIST800-30 |
| Aleatoriedade e autenticação | NOHL2008; KONINGGANS2008; GARCIA2009; MEIJER2015 |
| Recuperação de chaves e criptoanálise | GARCIA2008; COURTOIS2008; GARCIA2009; MEIJER2015 |
| Interceptação e decifração de sessões | GARCIA2008 |
| Clonagem e emulação | GARCIA2008; GARCIA2009, sempre com as precondições explícitas |
| Gestão e diversificação de chaves | NIST800-57; NXPKEYDIV2019; NXPSYSTEM2020 |
| Controles sistêmicos e análise de risco | NXPSYSTEM2020; NIST800-30 |
| Migração para MIFARE Plus | NXPPLUSEV2-2021; NXPPLUSEV2-2020 |
| Comparação com MIFARE DESFire | NXPDESFIREEV3-2024 |

## 11. Critérios para uso das fontes

- Usar **datasheets e normas** para frequência, memória, comandos, organização, interface e terminologia.
- Usar **artigos científicos originais** para vulnerabilidades, precondições, complexidade e resultados experimentais.
- Usar **documentação do fabricante e guias do NIST** para mitigação, gestão de chaves, risco e migração.
- Não usar páginas de Wikipédia, blogs, vídeos ou lojas como sustentação de afirmações técnicas centrais.
- Não transportar tempos de ataque publicados em 2008 ou 2015 diretamente para 2026 sem explicar hardware, versão do cartão, ferramenta, precondições e ambiente.
- Não tratar MIFARE Classic, MIFARE Plus e MIFARE DESFire como se implementassem o mesmo protocolo de segurança.
- Não afirmar que “RFID é inseguro” a partir de falhas específicas do Crypto1.
- Não concluir que um sistema foi comprometido apenas porque utiliza MIFARE Classic; analisar a arquitetura completa e os controles compensatórios.
- Para qualquer citação indireta, ler a seção relevante da fonte original em vez de depender do resumo ou de uma fonte que apenas a menciona.
