# Identidade do produto — Nymi (normativa)

Decisão explícita do autor antes do Ciclo 04: Nymi é um aplicativo inspirado no Gacha Life, de criação, personalização, gerenciamento e animação de personagens, com editor de vídeos profissional, nativo e integrado para facilitar a produção de conteúdo. Não é um editor de vídeo com personagens acoplados. Não implica recriar o Gacha Life, seus ativos ou mecânicas não solicitadas. A referência funcional continua d7266a28.

## Áreas de primeira classe

| Área | Responsabilidade |
|---|---|
| Customizador (Customizar) | Criar e personalizar a aparência individual; modelo/pose, proporções, cores, roupas, cabelo, rosto, expressões, extras e overrides. Não edita a fonte do catálogo. |
| Personagens | Biblioteca persistente de personagens criados: criação, seleção, organização, edição de metadados e exclusão segura, miniaturas, identidade reutilizável e acesso ao Customizador. Independe de qualquer cena ou roteiro. |
| Fabricador DEV | Ambiente do autor para desenvolver e administrar recursos reutilizáveis: modelos, Design, Poses, roupas, olhos, rosto, cabeças extras, cabelos, presets e animadores; publicação e revisão de catálogo. |
| Roteiros | Criar, organizar, editar e reutilizar roteiros, elenco por ID, fichas dos personagens, relações, contexto, falas bilíngues, referências de vídeo, intercâmbio e conversão para produção. Não depende de existir timeline. |
| Editor de vídeos (Editor V6) | Compor, animar, editar, sincronizar mídia/áudio, exportar com qualidade profissional; reutiliza personagens e recursos. Instâncias e ajustes locais não alteram catálogo nem personagem global implicitamente. |
| Studio | Composição de cenas, poses, expressão, elenco, fundos/objetos, texto/balões, prints e demais funções do legado, independentemente de exportar vídeo. |
| Bibliotecas / Base de Vídeos | Recursos gráficos e audiovisuais, referências e organização reutilizável em roteiros e cenas. |
| Logs DEV / manutenção | Diagnóstico, segurança de dados, backups, recuperação e ferramentas de administração. |

A área de personagens é domínio de produto explícito; na referência, o roster aparece dentro de Customizar, sem rota canônica exclusiva. Preservar gerenciamento dentro de Customizar conforme legado e referência de navegação; não criar nona aba principal sem aprovação. Entregar gerenciamento completo, não apenas um seletor de elenco de vídeo. Página inicial deve privilegiar personagens/Customizador (preservar padrão do legado até decisão explícita). Fabricador, Roteiros, Studio, bibliotecas e editor devem ser acessíveis diretamente, sem criar projeto audiovisual como pré-requisito.

## Jornadas essenciais (gates independentes)

- J1 — abrir Nymi, criar personagem, personalizar, salvar, fechar/reabrir e encontrá-lo na biblioteca, sem cena ou vídeo.
- J2 — adicionar recurso no Fabricador, editar modelo/pose/componente, publicar revisão validada, usar no Customizador; não mudar personagens alheios ou poses históricas silenciosamente.
- J3 — organizar personagens, renomear/selecionar, controlar exclusão e referências; duas instâncias de um personagem em cenas diferentes mantêm ajustes locais independentes.
- J4 — criar roteiro e fichas, associar elenco e mídia, editar texto/relações, salvar/reabrir sem abrir editor. Depois importar/converter para cena ou timeline com rastreabilidade.
- J5 — criar composição no Studio com personagem existente, posar/expressar e salvar/gerar print; editor de vídeo reutiliza as mesmas capacidades de aparência.
- J6 — criar vídeo usando catálogo, personagens e roteiro; edição profissional, preview, sincronização, exportação Full HD 24/30 FPS, recuperação/cancelamento e fidelidade.

A aceitação exige todas as jornadas, com testes por área e de integração; exportar rápido não compensa perder capacidades de criação. Qualidade visual, integridade, acessibilidade e estabilidade são gates de todas as áreas. Manter o alvo Windows 11 x64/4600G/RX7600/16 GiB/Full HD; medir na máquina física, sem impor dimensão de saída aos recursos de autoria.

## Evidência do snapshot oficial

- [App.tsx](../reference/source/src/renderer/src/ui/App.tsx) redireciona home a Customizar; [TopBar](../reference/source/src/renderer/src/ui/components/TopBar.tsx) separa produção, Studio/biblioteca e desenvolvimento.
- [customizer.ts](../reference/source/src/shared/customizer.ts) define referências somente leitura ao Fabricador e overrides por personagem; [repository](../reference/source/electron/domains/customizer/repository.ts) mantém biblioteca independente; [roster](../reference/source/src/renderer/src/features/customizer/useCustomizerCharacterRoster.ts) carrega e restaura seleção.
- [characterSourceContinuity](../reference/source/src/shared/characterSourceContinuity.ts) preserva snapshots de poses e detecta incompatibilidades de anexos.
- [roteiros.ts](../reference/source/src/shared/roteiros.ts) define documentos, IDs do elenco, fichas e relacionamentos, seções e falas; [RoteirosPage](../reference/source/src/renderer/src/features/roteiros/RoteirosPage.tsx) carrega personagens e biblioteca sem depender de timeline.

Esta revisão fixa direção de produto e critérios, não afirma implementação. [ADR 0008](adr/0008-character-first-ecosystem.md) e [roadmap](cycles-03-07.md) regem a próxima etapa.

## Fidelidade visual
Todas as oito áreas da navegação original e seus fluxos são necessários. Preservar design real do legado; não impor sidebar ou tema escuro. [Requisitos visuais](visual/README.md).
