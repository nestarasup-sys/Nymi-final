# Ciclo 03 revisado — fundação do produto Windows

Aprovado pelo usuário. Alvo exclusivo Windows 11 x64, Ryzen 4600G, RX7600, 16 GiB, SATA, 1920x1080; referência d7266a28 preservada. Não usar resultados de runner como desempenho do PC-alvo.

## Cinco frentes e entregas

1. **Documento e persistência:** crate product, validação de hierarquia, IDs, keyframes, intervalos, comandos undo/redo, revisões, CAS SHA-256, gerações imutáveis, guarda otimista e recuperação por hash. Limites atuais 256 partes, 200 trilhas, 10 mil keys/parte e 1 milhão de frames; não são especificações definitivas. Teste de energia/concorrência entre processos ainda necessário, stale lock requer recuperação explícita.
2. **Importação:** manifestos Editor V6, imagens em disco/data URL, objetos/characters snapshots, transformação, ordem, background e persistência temporal. Cópia sem alterar fonte e relatório de incompatibilidades. Fixture sintética com schema e oracle original, nove testes previstos; oito confirmados na revisão a60f25bd, nono e revisão bloqueada por locks em CI. Não importa catálogo Fabricador, mídia integral, animação facial/cabelo ou todos estados.
3. **Preview e GPU:** avaliador por frame, NMP2 compartilhado CPU/DX12; GPU opcional com seleção RX7600 estrita, orçamento DXGI local, cache atlas e worker com filas limitadas e rejeição de resultado obsoleto. Ainda há readback/upload, atlas de laboratório com limite explícito, orçamento não integrado a eviction/scheduler de produção. Não há GPU física testada.
4. **Alpha 01:** eframe/egui Rust nativo com diálogo de abertura/importação, preview, seleção, inspetor, timeline, cursor, edição keyframe, move/trim, drag e undo/redo/save. OpenGL compilou mas smoke Windows falhou; DX12 smoke passou em 33e980d5 e conferiu revisão 3. Versão posterior ainda em CI. Escolha UI provisória, sem comparação final com Qt/WinUI.
5. **Qualificação e paridade:** CI Windows, locks Cargo publicados, integridade da referência, diagnóstico do exportador legado concluído com 6.000 quadros e 76 transições. Matriz 70 itens (25 parciais, 45 não implementados, 0 paridade integral validada); itens são capacidades/grupos, não percentual de conclusão do app. Complemento Codex ainda não fornecido. Documentação e proposta do próximo ciclo atualizadas.

## Evidência confirmada

- [Core 8 testes + seek Full HD](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46095949803), job product concluído com sucesso, quadros 0 e 5999 com 8.294.400 bytes cada e hashes distintos. [Artefato CLI](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46095949803/artifacts/15243398844).
- [Alpha GUI DX12](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46095846328) aprovado em Windows hospedado; edit/undo/redo persistidos, revisão 3. [Artefato Alpha 01](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46095846328/artifacts/15242478555) da revisão 33e980d5, não build final de main.
- [Legado cached-atlas](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096039181) aprovado: 6000 frames, 200 s de vídeo, 1080p30, 4 atores, 76 transições visíveis, 2 workers, libopenh264, 19.9666059 s. RSS pico do processo medido 381747200 bytes, não RAM total. Uma execução sintética sem áudio, com preparação já feita, não o Turbo de produção de quatro workers. Primeira execução chegou à validação e falhou na coleta idle; argumento corrigido. Não comparar com benchmark nativo até workload equivalente.
- [Qualificação Windows](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46095949770), [integridade](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096223455), [locks](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096070827) aprovados.

## Gates restantes

[Build locked mais recente](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096223608), [oracle legado](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096134662), [qualificação final](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096223467) ainda em execução na consulta de fechamento. Conferir antes de promover artefato. RX7600 física, durabilidade/concorrência, render/codec de produção e paridade completa pendentes. Não declarar aplicativo final ou Ciclo 03 integralmente validado.

[Formato](product-format.md) · [ADR 0007](adr/0007-product-document.md) · [resultados](../benchmarks/results/cycle03-windows.json) · [Ciclo 04](cycle-04-proposed.md). Próximo ciclo depende de aprovação conjunta dos cinco passos.

## Confirmação posterior, durante a revisão de identidade
CI locked [46096223608](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096223608) concluída com sucesso (9 testes Rust, seek, GUI DX12 smoke e revisão 3 persistida). [Alpha 01](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096223608/artifacts/15243850237) da revisão ec69d580; [oracle legado e cached-atlas](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096134662) e [qualificação Windows](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096223467) concluídos com sucesso. Resultado não prova RX7600 física, durabilidade integral ou paridade. [Identidade normativa](product-identity.md) e [ADR 0008](adr/0008-character-first-ecosystem.md) esclarecem que Alpha 01 e Document são subsistema audiovisual, não aplicativo completo. Nenhuma implementação do Ciclo 04 iniciada.
