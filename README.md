# Nymi

Aplicativo desktop inspirado no Gacha Life, criado pelo autor do Nymi, para criar, personalizar, gerenciar e animar personagens, com editor de vídeos profissional, nativo e profundamente integrado. O editor audiovisual é uma área do ecossistema, não sua finalidade única. Qualidade, estabilidade, fidelidade visual e desempenho medido em todas as áreas acima da preferência por tecnologia.

## Identidade e áreas do Nymi
Customizador · Personagens · Fabricador DEV · Roteiros · Studio · Editor de vídeos (Editor V6) · Bibliotecas/Base de Vídeos · Logs DEV. Personagens, recursos e roteiros existem independentemente de qualquer vídeo. A entrada privilegia Customizar/personagens. [Identidade normativa e jornadas](docs/product-identity.md) · [Arquitetura de domínios (ADR 0008)](docs/adr/0008-character-first-ecosystem.md).

## Referência oficial (imutável)
- ZIP: [d7266a28 — 27/11/2026](docs/native-gacha-editor-v6-source-d7266a28-20261127.zip), 1.739 arquivos; SHA-256 739dfced3cf9fcba0efeda1c4b081e4516b197ab2260db013d5fdf560fdcac5b.
- [Árvore expandida](reference/source/) com 1.725 arquivos e [manifesto](reference/source-manifest.json). Os 14 excluídos da expansão continuam no ZIP público enviado pelo usuário. Não duplicar credenciais, logs ou perfis reais. [Procedência e extração](reference/README.md). Não consultar Native-gacha desatualizado. A referência não é a nova implementação.

## Estado atual
Ciclo 06: Alpha 04 intermediária aprovada no Windows, exportação Full HD real CPU H.264/AAC 24/30 FPS, plano audiovisual, backup verificado, otimização de raster e ajustes visuais. [Relatório](docs/cycle-06.md) · [contrato AV](docs/av-format.md) · [pacote/testes](studio/alpha/README.md) · [Ciclo 07 proposto](docs/cycle-07-proposed.md). Última revisão visual em CI; sem paridade integral nem qualificação física RX7600.

Ciclo 05: Alpha 03 experimental com Roteiros/fichas independentes, Studio, catálogo de mídia, comandos estruturais do Editor, cabelo compartilhado e import roster subset. [Relatório](docs/cycle-05.md) · [Formato](docs/ecosystem-format.md) · [Pacotes/testes](studio/alpha/README.md) · [Próximos cinco passos](docs/cycle-06-proposed.md). 29 testes e smoke intermediário aprovados; última revisão em CI. Sem paridade integral, render audiovisual completo ou qualificação física.

Ciclo 04: biblioteca de personagens independente, catálogo, revisões, importação parcial Fabricador, roupa/pose, expressão, animação e shell com Customizar inicial. Alpha 02 intermediário com smoke Windows aprovado; gates de fidelidade, recursos e última revisão abertos. [Relatório](docs/cycle-04.md) · [Formato](docs/character-format.md) · [Alpha 02](studio/alpha/README.md) · [Próximos cinco passos](docs/cycle-05-proposed.md).

Ciclo 03 revisado: núcleo Rust de documentos de composição temporal persistentes, importação parcial Editor V6, avaliação por frame, Alpha 01 egui/DX12 (fatia experimental audiovisual, não o aplicativo completo). Core 9 testes, seek 6000 quadros, GUI Windows smoke e build locked aprovados na revisão ec69d580 ([CI](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46096223608)). Diagnóstico legado cached-atlas Full HD 6000 quadros concluído, não equivale ao Turbo de produção. GPU física, paridade e exportação de produção pendentes. [Relatório](docs/cycle-03.md) · [Formato](docs/product-format.md) · [Alpha 01](studio/alpha/README.md) · [Próximo ciclo](docs/cycle-04-proposed.md).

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

- [NMP2](contracts/NMP2.md) · [mídia](media/README.md) · [protótipos de interface](studio/README.md) · [ADR 0005](docs/adr/0005-rig-ui.md).

## Alvo exclusivo e próximos ciclos
Windows 11 x64, Ryzen 5 4600G, RX 7600 8 GiB, 16 GiB RAM, SSD SATA. Full HD 1920x1080, 30 FPS padrão/24 legado; sem 4K ou portabilidade como gate. [Perfil](docs/target-hardware.md), [ADR 0006](docs/adr/0006-windows-rx7600.md), [matriz](docs/parity/README.md), [planejamento 03–07](docs/cycles-03-07.md), [qualificação local](tools/windows/README.md). Exemplos históricos acima podem conter Linux, não são alvo de manutenção. CI atual Windows. Não há medição na RX7600 até teste físico. 

## Fidelidade ao design original
Preservar interfaces, navegação horizontal, paleta, ícones, disposição, dimensões e fluxo de cada área, além da paridade funcional. [Referências e protocolo visual](docs/visual/README.md). Nenhum redesign global; refinamentos locais justificados.
