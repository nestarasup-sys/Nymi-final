# Fidelidade visual do Nymi — requisito normativo antes do Ciclo 04

O autor solicita máxima fidelidade à interface original que refinou para seu fluxo de trabalho, além da paridade funcional. Reconstruir tecnologia não autoriza redesign. Preservar identidade clara/pastel, disposição, proporções, agrupamentos, texto, ícones, menus, submenus, painéis, inspetores, controles, estados e padrões de navegação conforme cada área real. Não impor tema escuro, sidebar global, novo layout ou remover/mover controles por conveniência. Refinamentos localizados permitidos se preservarem fluxo e forem documentados com antes/depois e motivo. Mudança substancial de design requer aprovação do autor. Cada área é necessária; não confundir prioridade de implementação com dispensabilidade.

## Evidência recebida
NAV-REF-001: captura recortada 1155×62, Customizar ativo, três grupos horizontais pastel. [Índice de referência](reference-index.json) contém hash, escopo e tokens CSS confirmados. Apenas esta imagem chegou nesta mensagem; nenhuma captura do conteúdo de cada área recebida. Não presumir DPI/resolução total nem afirmar inspeção visual de telas ausentes. Imagem não republicada no GitHub; registrar metadados, solicitar capturas restantes. O código oficial d7266a28 permanece fonte funcional e visual complementar.

| Grupo | Ordem e rótulos exatos |
|---|---|
| Produção (rosa) | Customizar, Roteiros, Editor V6, Base de vídeos |
| Studio e biblioteca (violeta) | Studio, Biblioteca V6 |
| Desenvolvimento (azul) | Logs Dev, Fabricador Dev |

Fontes: `src/renderer/src/ui/components/TopBar.tsx`, `TopBar.css`, `src/shared/applicationRoutes.ts`, `src/renderer/src/ui/App.tsx`. O último grupo alinha à direita; botão ativo branco com sublinhado 2px, ícone e cor de grupo, sombra discreta; foco visível, hover, overflow horizontal responsivo, flush de saves antes de navegar. CSS inclui min-height de barra 67px e botão 38px; não equivalem a dimensão do recorte. Marca e utilidades existem no código, mas não aparecem no recorte; avaliar com captura completa. Biblioteca de personagens permanece domínio independente internamente e fluxo dentro de Customizar conforme legado; não acrescentar nona aba principal por decisão unilateral. Home redireciona a Customizar.

## Subnavegações confirmadas pelo código (não por screenshots)
- Customizar: Modelos, Corpo, Cabeça, Roupas, Outros, Perfil. Cabeça: Cabelo, Olhos, Rosto, Extras, Ajustar. Roupas: Chapéus, Acess., Superior, Inferior, Outros, Extra, Ajustar. Outros: Extra, Extra 2, Ocultar, Texto, Pets, Objetos. Fonte `features/customizer/customizerNavigation.tsx`; presença de rótulo não prova funcionalidade completa, classificar cada estado.
- Fabricador Dev: Modelos Dev, Poses Dev, Roupas Dev, Olhos Dev, Rosto Dev, Preset Expressão Dev, Animador Rosto Dev, Cabeças extra dev, Cabelos Dev, Animação Cabelo Dev, Animador Dev, Design Dev, na ordem definida em `features/fabricator/FabricatorSectionNavigation.tsx`; recuperação pendente desabilita seções exceto Modelos.
- Demais áreas: revisar capturas completas, componentes, CSS global e específico, contratos e execução. Não inferir layout de painéis a partir de navegação.

## Protocolo de paridade visual por área (a implementar)
1. Catalogar captura por área/seção/estado, resolução real, escala Windows, viewport, revisão, fixture e hash; redigir dados e imagens privadas antes de publicação. Associar IDs da matriz a componentes, estilos, posições, ações e estados.
2. Extrair tokens tipográficos, espaçamentos, cores, ícones, tamanhos, divisores, grids, scroll, docking, estados hover/focus/active/disabled/loading/error e overlays. Comparar código e captura; divergência documentada, não inventada.
3. Implementar com toolkit selecionado por capacidade de reproduzir a UI real e integração GPU. Preservar atalhos, fluxo, ordem, densidade, layouts por área e salvamento. Evitar reconstruir duas interfaces completas. Não reutilizar assets privados sem verificação.
4. Capturar legado e novo app em Windows 1920×1080, mesma escala/DPI, tamanho de janela, fonte, fixture, estado, posição de scroll; testar 100% e escala usada pelo autor quando conhecida. Comparar imagens lado a lado, geometria de elementos e diff mascarando conteúdo volátil. Métricas de pixel/SSIM são auxiliares; fonte/antialias podem divergir entre toolkits. Definir tolerâncias por tela depois de baseline, nunca aprovar só por score. Verificar contraste, foco, legibilidade e clipping.
5. Gate: ordem, rótulos, visibilidade, acesso, interação e geometria fiel em todos os estados relevantes; testes funcionais por ID, comparação visual revisada, diferenças justificadas. Sem captura ou execução: pendente, não marcar validado. Integrar aos ciclos 04–07, não deixar reconstrução visual inteira para o final.

## Capturas restantes
Customizar (incluindo roster e abas), Roteiros (fichas/configurações/edição), Editor V6 (timeline, menus/inspetores/export), Base de vídeos, Studio, Biblioteca V6, Logs Dev, Fabricador Dev (12 seções e submenus). Capturas podem chegar em lotes. Não exigir todas para trabalho independente, mas não concluir fidelidade sem evidência suficiente.

## Ciclo 04 — captura automática
[Run Windows 46097641877](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097641877) aprovado. O harness oficial fabricator/capture-real-ui.cjs --synthetic-complete executa em perfil descartável, 12 capturas, duas poses e reabertura. [Artefato](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097641877/artifacts/15243962415). Não foram inspecionados os PNGs via conector nem comparados com o Alpha. Layout novo ancorado também em CSS (coleção 218 px, módulos 352 px, Fabricador 238 px); fidelidade não aprovada. As outras áreas precisam de captura própria.

## Ciclo 05
Catálogo de Roteiros em cartões e três subáreas ancorados em fonte original. Harness de sete capturas nativas adicionado; [CI](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080932). Ainda sem comparação de PNGs correspondentes, fixtures/DPI pareados ou aprovação visual. Não solicitar novas capturas do usuário como requisito para começar engenharia; usar referência publicada e harnesses.

## Ciclo 06 — inspeção de runtime
Capturas automatizadas reais de legado e Alpha 03 baixadas e inspecionadas (Customizar, Studio, Fabricador). Customizar: lista e preview pequeno no nativo vs cartões e preview alto no legado; Studio: elenco e ferramentas invertidos vs original; Fabricador: montagem e slots ausentes. Correções parciais ca71813d/67ce1616. Dimensões e fixtures diferentes; não declarar igualdade pixel a pixel. Capturas da revisão corrigida ainda a comparar. Ver [índice](reference-index.json) e [relatório](../cycle-06.md).
