# Ciclo 02 — relatório de execução

Aprovado pelo usuário. Fonte única: ZIP d7266a28 e reference/source, sem alterar o legado. Cinco frentes executadas, com gates de produção ainda abertos.

## 1. Infraestrutura
- Cargo.lock do renderer versionado; testes com --locked. Referência intacta; CI Reference integrity aprovada.
- Windows Node 22.22.0, 584/586 testes do domínio legado, nenhuma dependência ausente. Falhas identificadas em [diagnóstico](cycle02-legacy-failures.md).
- Build Electron main/preload/renderer, instalação do runtime e rebuild SQLite, download/hash da ferramenta FFmpeg do manifesto e verificação libopenh264 concluídos no runner.
- Probe silencioso de 30 s bloqueado pela exigência de 20 transições (12 encontradas); 120 s chegou a 3600 quadros, 44 transições e dois workers planejados, mas falhou em prepareMotions porque personagem STRESS_Aurora não encontrado. Harness stressExport.electron.ts fornece getCharacters: async () => [] e bakeMotion que lança exceção. Não é benchmark bem-sucedido. Histórico de 200 s usa fixture de importação ausente do ZIP; não inventar resultado comparável.
- Nova primitiva Rust revision.rs protege publicação assíncrona com compare-and-swap por revisão e rejeita overflow; não integrada ainda ao armazenamento/editor. A referência antiga não foi alterada.

## 2. Rig e modelo
- NMP2 (contracts/NMP2.md) com hierarquia local, pivô, interpolação ease/ângulo curto, atlas, máscara, clipping, opacidade e composição afim Q16. Formato de laboratório, não formato legado.
- Rust CPU e shader wgpu com culling por tile. 60 frames de 320x240, 11 partes, 18.432.000 bytes idênticos, hash 50d32490205fb59f1c2f7c62b3db1edc889d4ae1e128161d3472aeafddc3c6b5; frame 30 isolado coincide com stream. [CI](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46093591763).
- 9 testes Python e 5 testes Rust no primeiro gate; depois dois testes de revisão adicionais. Regras de estado persistente e mídia vinculada são helpers isolados, não timeline completa. Sem deformação de malha/ponte, presets e importador do original.

## 3. Performance
- Buffer de conversão CPU fixo em 64 KiB, sem cópia de framebuffer inteira; culling 32x32, ordem preservada. NMP1 CPU/WGPU software Full HD com hash idêntico. Comparação na mesma máquina C++/Rust otimizado 1080p: 0,487171/0,453124 s, pico 11600/11228 KiB. 4K: 0,421509/0,384523 s, pico 35952/35512 KiB. Resultados [brutos](../benchmarks/results/cycle02-engine-first.json). CI do ciclo anterior foi outro runner, portanto não atribuir toda variação de tempo à otimização.
- Novo benchmark pareado antigo/novo no mesmo binário, flags --cpu-full-buffer e --gpu-naive; primeira compilação GPU do seletor falhou por assinatura trocada, corrigida em 453d1cc0. Resultados pareados finais ainda não confirmados no fechamento inicial.
- GPU por software llvmpipe é CPU, não hardware. Readback ainda síncrono, memória GPU real e device-loss não validados. Não proclamar vantagem de produção.

## 4. Mídia
- Rust NMP2 + vídeo decodificado a 24 FPS, áudio original 44,1 kHz, normalização 30 FPS/48 kHz, segunda faixa de voz, corte de 12 frames e composição de personagem transparente. H.264/AAC. 60 PTS de 1000 ticks a 1/30000, duração e áudio verificados.
- 4 quadros de preview antes de encode idênticos à composição sequencial. Primeiras repetições tiveram diferenças MP4 e vídeo decodificado; áudio idêntico. Não ocultar. Nova execução e configuração single-thread/bitexact passaram com MP4, vídeo e áudio idênticos, sem declarar determinismo universal.
- Overwrite, erro de input e cancelamento antes/depois de iniciar subprocessos verificados; nenhum candidato inválido publicado. [CI mídia](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46094020921). Teste sintético 320x240, não benchmark Turbo. Sem hardware encoder validado, sem mix interativo.

## 5. UI
- Rust egui/eframe in-process e Qt 6 Widgets/PySide6 via subprocesso, ambas com canvas, scrub, seleção de comando, opacidade e undo; Rust zoom, Qt dock. Não são editor final; alterações temporárias em comandos e Qt um override por quadro. Mesmo NMP2, não um avaliador duplicado.
- Primeiro build Rust compilou mas faltava biblioteca XKB X11; Qt faltava EGL. Pré-requisitos corrigidos. [CI 46093907186](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46093907186) passou nos dois: Qt offscreen, seek/opacity/undo e captura; Rust janela Xvfb, seek/edit/undo/texture. Qt uma medição 3,094 ms inclui subprocesso, não métrica comparável de UI ou teste humano.
- Build Windows do Rust UI concluído com sucesso em CI 46094020973; artefato rust-studio-lab-windows, ID 15242656085. Contém EXE, fixture NMP2 e lock. Compilação, não smoke gráfico no Windows. Sem shared GPU texture, IME, DPI e acessibilidade completos.
- Rust/wgpu permanece direção prioritária, não decisão definitiva de UI/media/persistência. Qt, egui e Slint têm mecanismos de integração, versões wgpu devem ser alinhadas e licenças avaliadas; fontes em ADR 0005.

## Fechamento
Cinco frentes produziram implementações e testes, mas não todos os gates: baseline integral legado, hardware GPU/VRAM, interface final, rig e mídia reais, contratos completos e estabilidade continuam abertos. Próximo ciclo prioriza vertical slice com formato legado e editor utilizável em Windows, não repetição infinita de microbenchmarks. [Próxima proposta](cycle-03-proposed.md).

## Fechamento pareado posterior (pré-Ciclo 03)
Run 46094078711 sucesso. [Resultado histórico](../benchmarks/results/cycle02-paired-final.json): buffer Full HD 0,770483->0,576822 s e pico RSS 19272->11160 KiB; shader naïve/tiled llvmpipe 5,680372->1,201938 s. Windows protótipo aprovado para compilação (sem lançamento Windows). O alvo agora é exclusivamente Windows x64/1080p; Linux e 4K são históricos.