# Estado vivo — retomada

## Ciclo 03 revisado (28/11/2026 UTC)

Aprovado e implementado nas cinco frentes, com gates de validação restantes. [Relatório](cycle-03.md), [formato](product-format.md), [ADR 0007](adr/0007-product-document.md), [resultados](../benchmarks/results/cycle03-windows.json). Referência d7266a28 intacta. Alvo exclusivo Windows x64 / 4600G / RX7600 / 16 GiB / SATA / Full HD. Núcleo de documento Rust, armazenamento CAS e gerações, importador subset Editor V6, avaliador compartilhado CPU/DX12, Alpha 01 egui nativo. Core 8 testes, seek 6000 frames e GUI smoke DX12 aprovados nas revisões indicadas no relatório. Locks publicados. CI final locked concluída: 9 testes do núcleo, seek e GUI DX12 com revisão salva 3 ([run 46096223608](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096223608)); oracle legado e cached-atlas ([run 46096134662](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096134662)) e qualificação Windows (46096223467) concluídos com sucesso. Hardware físico, durabilidade e paridade ainda pendentes. Legado cached-atlas 6000 frames, 19,97 s, 2 workers, 76 transições, sem áudio; não Turbo de produção nem PC físico. Matriz 70 itens: 25 parciais, 45 não implementados, nenhuma paridade integral. Não alegar GPU física ou release final.

## Revisão de identidade — antes do Ciclo 04

Autor esclareceu Nymi como ecossistema Gacha centrado em personagens, com editor de vídeos nativo integrado. [Identidade normativa](product-identity.md), [ADR 0008](adr/0008-character-first-ecosystem.md). O Document do 03 é temporal, Alpha 01 é fatia audiovisual. Biblioteca de personagens e shell multiárea sobem para o primeiro passo do 04; Roteiros tem domínio próprio, contrato no 04 e implementação dedicada antes de integração audiovisual no 05. Matriz atualizada: 79 itens, 25 parciais e 54 não implementados, 0 validados integralmente; contagem de 70 acima é histórica do 03. Nenhuma implementação do Ciclo 04 iniciada. A aprovação anterior não abrange este ciclo revisado.

## Continuidade

Aguardar aprovação conjunta dos cinco passos do [Ciclo 04](cycle-04-proposed.md). Fechar gates do Ciclo 03, priorizar fundação do ecossistema, biblioteca de personagens, Fabricador e Customizador, ampliar inventário e preservar fonte. Ver [roadmap 03–07](cycles-03-07.md). Histórico: [Ciclo 02](cycle-02.md), [preparação 03](pre-cycle-03.md), [diagnóstico legado](cycle02-legacy-failures.md), [perfil hardware](target-hardware.md). Não executar novas frentes sem autorização do conjunto.

## Referência visual antes do Ciclo 04
Autor exige fidelidade máxima às interfaces originais e preservação de todas as áreas. Uma captura recebida (NAV-REF-001, barra horizontal, 1155×62); cotejada com TopBar.tsx/CSS. [Protocolo e índice](visual/README.md). Capturas de conteúdo ainda não recebidas. Mockups de sidebar/tema escuro não são direção de design; roster dentro de Customizar. Sem alterações de código nem início do Ciclo 04.

## Ciclo 04 — rodada implementada, gates abertos
[Relatório](cycle-04.md) · [formato](character-format.md) · [matriz](parity/matrix.json) · [Alpha 02](../studio/alpha/README.md). 9+9 testes verificados no produto 4d3bd21c; GUI smoke aprovado aabebea8; 12 capturas legado geradas. Revisão ee14616c e runs posteriores a verificar; não concluir equivalência ou hardware físico. Substitui a espera de aprovação 04 acima (histórico): usuário autorizou e cinco frentes receberam implementação. Próximo: [cinco passos fechamento 04/05](cycle-05-proposed.md), aguardando aprovação.

### Atualização de evidência
- 2fa4dc2b, 4d3bd21c e 87507824: ambos jobs product e alpha aprovados. [Run 46097829566](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097829566): 2 testes de cabelo + 9 de personagens + 9 de documento = 20, todos passaram; GPU build e GUI smoke aprovados. [Pacote Alpha 02 testado mais recente nesta consulta](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097829566/artifacts/15244700422), revisão 87507824. Não inclui mesh UI/presets faciais e últimas operações de modelo.
- [Run 46097901824](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097901824), 983befe4: job product aprovado, 2+10+9=21 testes; GUI ainda em execução. ee14616c ainda em execução. Não promover pacote final sem ambos jobs aprovados.

## Ciclo 05 — rodada autorizada e publicada
[Relatório](cycle-05.md) · [formato](ecosystem-format.md) · [Alpha 03](../studio/alpha/README.md). Revisão 04 ee14616c aprovada. 468b593a: 29 testes e smoke editor/personagem aprovados; novas revisões integradas e mídia em CI. Matriz 79: 63 parciais / 16 não implementadas / 0 integrais. Gates de fidelidade, animação/áudio/export, hardware físico e migração ainda abertos. [Próximos cinco passos](cycle-06-proposed.md), aguardando aprovação.

## Atualização de evidência
- [30a98afa](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098868736): product e alpha aprovados, 29 testes, smoke integrado de personagem/roteiro/ficha/Studio/reabertura/plano de 90 frames, além dos smokes anteriores. [Alpha 03](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098868736/artifacts/15245015802), 5.583.978 bytes. SHA-256 do ZIP informado pelo upload: 058b22e637096954719ac287d3881d31b595223e10143ca3e4876ff59ec1f6b9.
- [Mídia f7038ff9](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080935): aprovada com FFmpeg legado fixado e hash verificado, clipe H.264 sintético 640×360/30 FPS, 60 frames/2 s; frames 0 e 30, 921600 bytes RGBA cada, hashes distintos. [Resultado](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080935/artifacts/15245010748). Não é reprodução contínua, áudio ou exportação Full HD de produção.
- [46098974580](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098974580): alpha=in_progress, product=success.
- [46099080932](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080932): product=in_progress, alpha=in_progress.
- [46099080933](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080933): windows=in_progress.

## Ciclo 06 — rodada implementada, gates abertos
[Relatório](cycle-06.md) · [contrato AV](av-format.md) · [Alpha 04](../studio/alpha/README.md). Exportação Full HD H.264/AAC 24/30 e faixa curta aprovada em 46099988404; Alpha 04 intermediária e7669f1a aprovada em 46099988399, posterior à ec73d562; último código 67ce1616 em CI 46100172721. Backup verificado, snapshots e melhorias visuais com captura legado inspecionada. Matriz 64 parciais/15 ausentes, nenhuma paridade integral. Hardware físico, migração completa, autoria/controles e fidelidade temporal/visual continuam abertos. Próximos cinco passos: [Ciclo 07](cycle-07-proposed.md), aguardando aprovação.

## Ciclo 07 — implementação incremental (branch de revisão)
Autorizado pelo pedido de continuidade. [Relatório](cycle-07.md). Duplicação independente de personagem, preflight de vestuário, cancelamento de probes de exportação, regressões temporais e roteiro de qualificação física repetida. CI e hardware físico ainda não verificados nesta rodada; não promover Alpha 05. Matriz mantém estados anteriores. [Próximos cinco passos](cycle-08-proposed.md), sujeitos a aprovação e fechamento dos gates 07.

### Continuidade do 07
468cc5da aprovado no CI Windows e export curto. 63b74540 e 77ab861d adicionam autoria de conjuntos, recuperação com digest e cabelo temporal limitado; CI longo preparado. Não promover Alpha 05 antes da revisão atual e gates de aceitação. [Relatório atualizado](cycle-07.md).

### Evidência adicional do 07 — 28/11/2026
255ace4c: [exportação longa 200 s / 6000 frames Full HD 30 FPS](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46101506871) aprovada, com áudio, validação de MP4 e restauração de backup. ab023cba, f5827643 e e47e3cd4 acrescentam importação V15.2 parcial com preservação da fonte, sobreposição de mídia e boca/piscar determinísticos. CI da revisão final de código ainda em execução na consulta; referência íntegra. Hardware físico, paridade, migração e gates funcionais continuam abertos. PR #1 rascunho, main preservada; não promover Alpha 05 nem iniciar 08. [Evidências e lacunas](cycle-07.md).
