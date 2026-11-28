# Nymi

Editor desktop profissional de personagens, animação 2D, composição de cenas, timeline e produção audiovisual. Qualidade, estabilidade, fidelidade visual e desempenho medido acima da preferência por tecnologia.

## Referência oficial (imutável)
- ZIP: [d7266a28 — 27/11/2026](docs/native-gacha-editor-v6-source-d7266a28-20261127.zip), 1.739 arquivos; SHA-256 739dfced3cf9fcba0efeda1c4b081e4516b197ab2260db013d5fdf560fdcac5b.
- [Árvore expandida](reference/source/) com 1.725 arquivos e [manifesto](reference/source-manifest.json). Os 14 excluídos da expansão continuam no ZIP público enviado pelo usuário. Não duplicar credenciais, logs ou perfis reais. [Procedência e extração](reference/README.md). Não consultar Native-gacha desatualizado. A referência não é a nova implementação.

## Estado atual
Ciclo 01: núcleo experimental de referência em C++20, candidato Rust CPU e wgpu, plano de desenho NMP1, documento animado e exportação sintética. Paridade byte a byte dos três renderizadores em fixture pequeno, Linux software Vulkan e CPU Windows. Hardware GPU e equivalência integral ainda abertos. Rust/wgpu é direção prioritária de experimentação, não seleção final de stack. Windows é plataforma primária de validação.

## Executar a demonstração nativa
```sh
cmake -S core -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build --config Release
ctest --test-dir build -C Release --output-on-failure
python fixtures/generate_demo.py demo.json
python benchmarks/export_document.py --document demo.json --renderer build/nymi_plan_render --output demo.mp4
```
Comandos acima para Linux single-config; no Windows use o executável build/Release/nymi_plan_render.exe. Requer FFmpeg/ffprobe para exportar. Não é ainda o aplicativo desktop.

## Organização
- [core](core/README.md): oracle C++.
- [render-rs](render-rs/README.md): candidato Rust CPU/wgpu.
- [contracts](contracts/README.md): formato de desenho e avaliador de laboratório.
- [fixtures](fixtures/): dados sintéticos.
- [benchmarks](benchmarks/README.md): testes e medições.
- [tools](tools/): segurança e referência.
- [docs/status](docs/status.md): retomada e pendências.
- [Relatório ciclo 01](docs/cycle-01.md), [matriz funcional](docs/contracts-functional.md), [ADR 0004](docs/adr/0004-cycle01-selection.md), [roadmap](docs/roadmap.md), [baseline legado](docs/baseline-turbo.md), [protocolo](docs/benchmarks.md).

Trabalhar por ciclos de cinco passos aprovados, com autonomia nas subtarefas. Registrar resultados, commits, limites, testes e próximos cinco para aprovação. Não declarar desempenho sem medições comparáveis; não migrar dados reais in-place. Preservar contratos funcionais, não restrições tecnológicas.
