# Preparação anterior ao Ciclo 03 — relatório

Autorização específica do usuário para atualizar, pesquisar, construir e testar antes de aprovar o ciclo 03. Novo alvo exclusivo Windows 11 x86-64, Ryzen 5 4600G, RX7600, 16 GiB, SSD SATA, Full HD. Espaço livre atual não limita arquitetura, 4K e portabilidade fora da qualificação. Não alterar hardware/OS do usuário. [Perfil](target-hardware.md), [ADR 0006](adr/0006-windows-rx7600.md), [perfil JSON](../config/target-hardware.json).

## Implementações e commits
- 2568af4a: perfil, backend DX12 padrão/Vulkan explícito, seleção wgpu da RX7600 dedicada sem fallback oculto, orçamento/worker helpers, scanner lexical do ZIP, índice de 1725 arquivos, workflow Windows x64, 12 workflows antigos arquivados. Preserva ferramentas/código histórico, não mantém Linux/4K como alvo.
- 30d23a03: probe DXGI de VRAM 64-bit e budget local do processo, script PowerShell de qualificação física local, perfil e ADR. Probe não mede consumo de outro processo; integração de budget no renderer/scheduler pendente.
- ac1bd751: matriz inicial 60 famílias, todas com caminho real do snapshot, 43 não implementadas/17 parciais/0 paridade validada; prompt para Codex legado. Não confundir famílias/ocorrências JSX com controles semanticamente inventariados.
- 5211684e: validador de matriz, testes de IDs e evidência, cinco ciclos detalhados, AGENTS/README/status/roadmap atualizados. Última CI final ainda em execução no momento desta anotação, primeiras etapas de inventário/contratos aprovadas.

## Resultados confirmados
[Primeira CI Windows 46094420635](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46094420635): concluída sucesso. 1725 blobs verificados. Scanner ZIP: 1739 entradas de arquivo, 1679 arquivos texto, 957 linhas candidatas JSX, 980 handlers, 671 estados/condições, 870 metadata, 47 teclado, 254 IPC, 559 schema. Valores sobrepostos e heurísticos, não denominador de paridade. 14 testes ferramentas + 9 contratos Python + 9 Rust aprovados; C++ CTest e build wgpu DX12/Vulkan Windows aprovados. Hashes NMP1 CPU iguais. 1080p 60 frames C++ 0,787336 s/Rust 0,916105 s no mesmo runner; teste pareado Rust buffer antigo/novo 1,087825/0,901873 s. Medição wall time inclui startup/pipe/hash, nenhuma RAM Windows medida. [Dados](../benchmarks/results/windows-target-initial.json).

Rodada pareada histórica do Ciclo 02 recuperada: 1080p buffer 0,770483->0,576822 s, peak RSS 19272->11160 KiB; llvmpipe naïve/tiled 5,680372->1,201938 s, mesma saída. Linux/software CPU histórico, não hardware target; 4K preservado apenas como dado histórico. [Dados](../benchmarks/results/cycle02-paired-final.json).

## Limites e próximos gates
Sem acesso ao computador real. Nenhuma afirmação de velocidade AMF, zero-copy, RAM/VRAM real, fluidez 75Hz ou ganho contra Turbo. DX12/Vulkan compilados, seleção real da placa ainda requer teste físico. Ainda há 2 falhas de legado, baseline 6000 frames não reproduzido e paridade detalhada não concluída. Codex pode inventariar versão real, controles dinâmicos, dados/schemas e históricos; exigir delta e evidência. Não depender da resposta para tarefas independentes. Não publicar credenciais/recursos privados. [Prompt](parity/codex-inventory-prompt.md).

## Continuidade
[Planejamento 03–07](cycles-03-07.md) substitui proposta antiga. Cinco passos por ciclo; aprovação de Ciclo 03 revisado antes de sua execução. Próximo foco documento Rust, importação somente leitura, editor Windows e validação por contratos. A etapa de preparação não conta como aprovação do Ciclo 03.

## Verificação adicional no fechamento
CI Windows 46094486325 (commit 30d23a03) concluída com sucesso, inclusive compilação do probe DXGI e GPU wgpu, Full HD CPU e artefatos. CI 46094654880 (5211684e): inventário, validador de matriz, contratos e build/execução do probe DXGI com JSON aprovado; etapa Rust/Full HD ainda em execução na última consulta. Nenhum teste de RX7600 física realizado. [Execução concluída](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46094486325), [execução adicional](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46094654880).
