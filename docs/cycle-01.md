# Ciclo 01 — relatório de execução

Aprovado pelo usuário (cinco passos). Resultados publicados em main.

1. **Consolidação** — concluída no escopo de referência e infraestrutura: 1725 blobs importados diretamente do ZIP verificados por workflow; 33 duplicatas idênticas removidas, manifesto histórico mantido. Laboratório de exportação publicado. CI C++ Release Linux/Windows e ASan/UBSan Linux aprovadas.
2. **Contratos** — matriz de 12 contratos rastreáveis, 515 resultados de testes legados locais: 500 aprovados, 12 falhas (11 dependências indisponíveis, uma asserção de composição), 3 ignorados. 34 casos de movimento comparados ao TypeScript original. Ainda não há engenharia reversa integral, todos os contratos completos ou UI equivalente.
3. **Laboratório** — C++ CPU e Rust CPU Linux/Windows compilados e testados. wgpu Vulkan por software compilado e executado. Mesmos 2.764.800 bytes em todos os backends no fixture 320x180, 12 frames, SHA-256 fccaddc9e11e99baeb9f718cd878ccc6c43e9695dd175f53d32693324ca5bbd1. Rejeição de truncamento e bytes adicionais. CI run 46092412079 concluída com sucesso. Sem GPU física, teste Qt/Slint de UI, memória/VRAM ou baseline real.
4. **Decisão** — ADR 0004: Rust/wgpu prioritário, C++ oracle, arquitetura modular aceita; seleção final de stack de produção/UI/media bloqueada por evidência insuficiente, não por aprovação.
5. **Núcleo integrado** — documento JSON v1, keyframes, camadas e texturas sintéticas -> NMP1 -> compositor -> MP4 H.264/AAC. C++ local: dois vídeos 1080p30, 60 frames, 48 entidades, hashes MP4 iguais; 1.5352 e 1.4784 s incluindo geração de plano, render, encode e validação. Proteção contra sobrescrita e falha do renderer verificadas; ASan/UBSan e 5 testes Python passaram (um contém 34 casos). CI documento integra C++ e Rust CPU; ver execução remota. Não há ainda UI, rig, mídia real ou preview interativo.

## Referências
- [Matriz de contratos](contracts-functional.md)
- [ADR 0004](adr/0004-cycle01-selection.md)
- [Resultados CPU/GPU software](../benchmarks/results/cycle01-render-parity.json)
- [Exportação sintética](../benchmarks/results/cycle01-native-demo.json)
- [Testes legado](../benchmarks/results/cycle01-legacy-local.json)
- [CI comparação](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46092412079)

O ciclo foi executado até onde a evidência permite; gates restantes permanecem abertos. Não declarar produção pronta. O vídeo sintético não representa a qualidade ou desempenho do aplicativo original.

## Validação remota final
- Reference integrity: 1725 arquivos verificados, 1001 com normalização CRLF/LF; nenhuma divergência arbitrária.
- Document integration 46092702134: sucesso; MP4 C++ e Rust CPU idênticos (511722 bytes, SHA d35d2188...), 1,2012 e 1,1521 s no mesmo runner, sem alegar superioridade estatística.
- Extended validation 46092820097: stress CPU aprovado, 1080p e 4K com hashes iguais. Mediana C++/Rust: 0,559350/0,576866 s e 0,479957/0,516457 s. RSS máximo C++/Rust: 11644/18436 KiB e 35960/66956 KiB. A conversão Rust words_bytes aloca buffer adicional por frame; hipótese a medir, não desvantagem inerente da linguagem.
- Windows legado: Node v22.22.0, npm ci --ignore-scripts sucesso; 104 arquivos, 586 resultados, 584 aprovados, 2 falhas, zero módulos ausentes. Job falhou corretamente. Relatório agrega contagens e não identifica falhas; reproduzir com diagnóstico seguro. Build desktop e baseline de produção ainda não realizados.
- [Resultados estendidos](../benchmarks/results/cycle01-extended-ci.json), [execução](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46092820097). O próximo ciclo é proposto em [cycle-02-proposed.md](cycle-02-proposed.md).
