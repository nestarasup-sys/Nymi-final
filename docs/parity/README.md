# Paridade funcional — rastreabilidade

A matriz inicial tem 60 famílias funcionais com localização real no snapshot, 17 parciais e 43 não implementadas; nenhuma foi declarada paridade validada. Uma família não equivale a um controle. O índice lista 1725 arquivos publicados; o scanner lê todos os 1739 do ZIP original e registra linhas candidatas de UI/IPC/schema/atalhos. Inclui comentários e controles dinâmicos exigem revisão humana/semântica; não é contagem de controles. O Codex do legado é solicitado para inventário complementar com dados de runtime/histórico e detalhes que faltam no snapshot. Não bloquear engenharia independente.

[JSON matriz](matrix.json) · [índice de fontes](source-index.json) · [prompt Codex](codex-inventory-prompt.md). Estado permitido: not_implemented, partial, investigate, implemented_unvalidated, validated, superseded_validated. Para validated/superseded_validated exigir referências de teste, execução, resultado, versão, fixture, critérios e aprovação de equivalência (especialmente UX). Funcionalidade experimental deve ser classificada separadamente, nunca apagada por conveniência. Não declarar percentagem de paridade até inventário completo e denominador revisado. Revisar todo arquivo (inclusive componentes reutilizados, loops dinâmicos, menus, CSS conditional, main/preload, tests/docs) e reconciliar inventário por ID; registrar arquivos sem função com justificativa. Tratar 4K como fora do escopo autorizado, manter 24 FPS Full HD e todos controles relevantes; não remover recursos de autoria de alta resolução.

## Famílias inicialmente mapeadas
- Global: 1
- Fabricador: 13
- Customizar: 5
- Estúdio: 4
- Editor V6: 15
- Exportação: 5
- Roteiros: 3
- Base de Vídeos: 3
- Logs DEV: 3
- Persistência: 4
- Timeline: 1
- Render: 2
- Mídia: 1

## Regra de saída
Toda capacidade ativa identificada deve estar validada ou substituída com equivalência demonstrada. Sem pendências "investigate" não explicadas; experimental/placeholder separado com motivo e decisão. Testes unitários isolados ou igualar sprites sintéticos não demonstram paridade total. Inspeção de runtime Windows e workflows reais com projetos descartáveis antes de release. Não copiar dados pessoais/ativos privados para repositório público.

## Primeira varredura executada
[CI Windows](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46094420635): 1739 arquivos do ZIP, 1679 textos, 957 linhas candidatas JSX, 980 handler, 671 condition, 870 metadata, 47 keyboard, 254 IPC, 559 schema. Categorias sobrepostas e heurísticas; artefato inventory.json com caminhos, hashes e números de linha, sem trechos. [Relatório](../pre-cycle-03.md).
## Ciclo 03
70 entradas iniciais (60 famílias + 10 controles/regras granulares), 25 parciais e 45 não implementadas. Nenhuma paridade integral validada. Núcleo/importação subset e Alpha dão evidência de implementação, não equivalência semântica total. Inventário Codex complementar ainda não recebido.

## Revisão de identidade antes do Ciclo 04
79 entradas: 25 parciais, 54 não implementadas, 0 paridade integral validada. Novos IDs CHAR-001–005, NAV-002–003 e RO-004–005 ancorados em fontes oficiais inspecionadas. Biblioteca de personagens é domínio explícito, não apenas elenco de cena; legado gerencia roster em Customizar, sem rota exclusiva. Roteiros independente da timeline. Critérios de aceitação por área e jornadas J1–J6 em [identidade](../product-identity.md). A matriz não é inventário exaustivo nem percentual de produto. Nenhuma implementação nova declarada.

## Dimensão visual
[Protocolo visual](../visual/README.md) e índice de capturas. NAV-REF-001 confirma a barra recortada; nenhum workspace foi visto nas imagens ainda. A validação por ID precisa incluir evidência visual quando houver controle/interface. Presença de rótulos de abas não prova implementação funcional. Não alterar os estados da matriz sem testes.

## Ciclo 04
79 entradas: 45 parciais, 34 não implementadas, zero paridade integral validada. Atualizações apontam para [relatório](../cycle-04.md), não equivalência com o legado. Não contar placeholders como função. Capturas do legado geradas em Windows; comparação do novo app pendente.

## Ciclo 05
79 entradas: 63 parciais, 16 não implementadas, 0 validadas integralmente. Evidências e limites por ID em cycle05_evidence e [relatório](../cycle-05.md). Contagem histórica de famílias, não percentual de paridade.

## Ciclo 06
79 famílias, 64 parciais, 15 não implementadas, nenhuma validada integralmente. Evidência por família em cycle06_evidence; exportação curta e smoke não equivalem a paridade. Ver [relatório](../cycle-06.md).
