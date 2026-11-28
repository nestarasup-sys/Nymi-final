# Estado vivo — retomada

## Ciclo 02 (27–28/11/2026 UTC)
Usuário aprovou as cinco frentes, executadas com gates restantes. Fonte oficial intacta. Ver [relatório](cycle-02.md), [ADR 0005](adr/0005-rig-ui.md), [diagnóstico legado](cycle02-legacy-failures.md). NMP2 CPU e wgpu software passaram 60 frames byte a byte; rig hierárquico, affine, máscara, atlas. Rust conversão 64 KiB e culling tiled; comparativo inicial aprovado; seletor de benchmark pareado corrigido e CI final a verificar. Cargo.lock renderer pinado. Mídia real sintética + duas faixas, preview 4 frames exatos, PTS e duração, determinismo observado após falhas iniciais, cancelamento durante execução aprovado. Qt e Rust UI smoke Linux aprovados; build Windows do protótipo aprovado (artefato 15242656085; sem smoke gráfico Windows). Não afirmar hardware GPU ou produção pronta.

Legado Windows: 584/586 testes, dois identificados; bundles, runtime, SQLite e FFmpeg pinado compilados/instalados. Harness 30 s falhou por 12/20 transições, 120 s por ausência de personagem na preparação, sem export validado. Exato baseline histórico 200 s não reproduzido, fixture não inclusa. Não modificar referência. Nova primitiva revision guard testada, integração com documento pendente. Resultados em benchmarks/results/cycle02-*.json.

## Continuidade
Aguardar aprovação de [Ciclo 03](cycle-03-proposed.md). Verificar runs pendentes antes de afirmar sucesso. Priorizar importação de subset real, núcleo de documento e editor Windows, paridade e GPU física quando disponível. Os cinco passos novos exigem autorização de conjunto, não de subtarefas.
