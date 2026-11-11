# TCC 1 — Segurança em cartões MIFARE Classic

Artigo adaptado de `../tcc-middle.md`, preservando o conteúdo relevante da versão intermediária. O Markdown original e a pasta `../TCC/` não foram modificados.

## Documento e edição

O arquivo principal é **`documento.tex`**. O corpo do TCC 1, incluído por `estrutura/textual.tex`, compreende introdução, fundamentação teórica, vulnerabilidades e trabalhos relacionados e metodologia. Após a metodologia, a seção Pesquisa futura no TCC 2 reúne as atividades previstas para a próxima etapa. Os arquivos detalhados de planejamento experimental, mitigação, considerações finais e ficha de ensaios foram preservados para reaproveitamento no TCC 2, mas não são incluídos no PDF atual.

Os resumos estão em `pre-textual/`; as referências efetivamente citadas, em `bibliografia.bib`. Autor, título, curso e instituição foram transcritos do texto-base. Os metadados pessoais e acadêmicos são editados em `configuracoes/metadados.tex`.

O documento usa A4, Helvetica como aproximação à Arial, tamanho 12, espaçamento simples, recuo de 1,25 cm e margens superior/esquerda de 3 cm e inferior/direita de 2 cm. Os quadros usam fonte menor e podem continuar em outra página. O sumário está ativado após os resumos, enquanto as listas permanecem desativadas. A normalização segue as orientações locais do modelo; não foi realizada auditoria de conformidade com o manual vigente do IFPI.

## Compilação

Execute a partir desta pasta, com uma distribuição LaTeX contendo `abntex2`, `abntex2cite` e os pacotes declarados no preâmbulo:

```sh
latexmk -pdf -interaction=nonstopmode -halt-on-error documento.tex
```

Alternativamente, use `pdflatex documento.tex`, `bibtex documento`, e mais duas passagens de `pdflatex documento.tex`. O Tectonic também pode montar o documento e executar BibTeX automaticamente com `tectonic --reruns 3 documento.tex`.

## Situação acadêmica e pendências

Este é um **TCC 1 com resultados bibliográficos e planejamento experimental**. Os quatro ensaios não foram executados. O quadro da bancada contém exemplos hipotéticos de equipamentos e software, identificados como propostos; sua disponibilidade, versões e autorização ainda precisam ser confirmadas. Chaves, tempos, taxas de sucesso e resultados experimentais não foram inventados. A execução experimental, a análise dos resultados e a consolidação das recomendações ficam para o TCC 2.

Antes da entrega, confirmar:

- examinadores e data de defesa;
- necessidade da folha de aprovação nesta etapa, conforme orientação institucional;
- modelos e revisões dos cartões, leitor, sistema e programas; aquisição dos cartões e do leitor pelo pesquisador;
- técnica de recuperação compatível com a amostra e quantidade de repetições;
- leitura das fontes integrais ainda pendentes e normalização exigida pelo curso.

Nenhum agradecimento ou termo de autorização fictício foi incluído. Anexos e conteúdo ilustrativo não entram no documento montado.

## Conferência das fontes — 2 de novembro de 2026

A conferência foi direcionada às afirmações centrais; acesso a um documento não significa revisão exaustiva de todo o seu conteúdo.

| Fontes | Conferência nesta adaptação |
| --- | --- |
| Nohl et al. (2008), de Koning Gans, Hoepman e Garcia (2008), Garcia et al. (2008; 2009), Meijer e Verdult (2015) | Textos acessíveis em USENIX, arXiv e páginas acadêmicas ou dos autores; conferidos os mecanismos e as precondições centrais. Preservada a necessidade de chave inicial no cenário de 2015. |
| Classic EV1 1K/4K, DESFire EV3, AN10927, AN10922 e AN10969 | Documentos oficiais acessíveis; conferidas características centrais de memória, identificadores, diversificação e limites dos controles sistêmicos. |
| Folha pública do Plus EV2 de 2020 | Conferidas compatibilidade e migração para autenticação e mensageria AES. |
| Datasheet Plus EV2 de 2021 | Metadados e capacidades na página oficial conferidos; o download do texto integral não foi acessível. Não se afirma validação detalhada de todas as configurações. |
| Courtois, Nohl e O'Neil (2008) | Resumo e metadados no ePrint conferidos; PDF não acessível. Utilizado como referência complementar de ataques algébricos, sem importar tempos publicados. |
| ISO/IEC 14443-2, 14443-3 e 18092 | Consultados resumos e metadados oficiais. Textos integrais não consultados; não se afirma conformidade normativa integral. |
| NIST SP 800-12, SP 800-30 e SP 800-57 | Textos oficiais acessíveis; conferidos conceitos centrais de segurança, avaliação de risco e gestão de chaves. A autoria da SP 800-30 foi corrigida para Joint Task Force Transformation Initiative, conforme a publicação. |
| Prodanov e Freitas (2013) | Livro disponível na Feevale; conferida a classificação da pesquisa. |
| Finkenzeller (2010) | Mantida a referência do texto-base; o texto integral não foi acessível nesta adaptação. Requer conferência antes da versão final. |

As afirmações históricas dependentes da página genérica do Classic foram retiradas ou substituídas por características sustentadas pelos datasheets consultados, pois o conteúdo daquela página não ficou disponível. O manual institucional, sem citação no corpo do texto adaptado, não foi incluído na bibliografia do artigo. As datas de consulta registradas no texto-base não foram apresentadas como consultas realizadas nesta adaptação.

## Validação do recorte para TCC 1

O PDF atual foi recompilado com latexmk, pdfLaTeX e BibTeX e contém 33 páginas, incluindo duas páginas de sumário após os resumos. O desenvolvimento possui quatro seções, seguidas de Pesquisa futura no TCC 2. Os capítulos detalhados posteriores à metodologia e o apêndice não entram nesta versão. Foram conferidos os arquivos incluídos, os resumos, as citações e as referências cruzadas. A compilação terminou sem erros, citações indefinidas ou texto ultrapassando as caixas; permanecem avisos da classe memoir sobre pacotes do template. Os ensaios não foram executados e a conformidade integral com o manual institucional não foi auditada.
