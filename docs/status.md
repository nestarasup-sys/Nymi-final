# Estado vivo — retomada

## Ciclo 03 revisado (28/11/2026 UTC)

Aprovado e implementado nas cinco frentes, com gates de validação restantes. [Relatório](cycle-03.md), [formato](product-format.md), [ADR 0007](adr/0007-product-document.md), [resultados](../benchmarks/results/cycle03-windows.json). Referência d7266a28 intacta. Alvo exclusivo Windows x64 / 4600G / RX7600 / 16 GiB / SATA / Full HD. Núcleo de documento Rust, armazenamento CAS e gerações, importador subset Editor V6, avaliador compartilhado CPU/DX12, Alpha 01 egui nativo. Core 8 testes, seek 6000 frames e GUI smoke DX12 aprovados nas revisões indicadas no relatório. Locks publicados. CI final e oracle precisam de confirmação. Legado cached-atlas 6000 frames, 19,97 s, 2 workers, 76 transições, sem áudio; não Turbo de produção nem PC físico. Matriz 70 itens: 25 parciais, 45 não implementados, nenhuma paridade integral. Não alegar GPU física ou release final.

## Continuidade

Aguardar aprovação conjunta dos cinco passos do [Ciclo 04](cycle-04-proposed.md). Fechar gates do Ciclo 03, priorizar modelo/rig/Fabricador e Customizar, ampliar inventário e preservar fonte. Ver [roadmap 03–07](cycles-03-07.md). Histórico: [Ciclo 02](cycle-02.md), [preparação 03](pre-cycle-03.md), [diagnóstico legado](cycle02-legacy-failures.md), [perfil hardware](target-hardware.md). Não executar novas frentes sem autorização do conjunto.
