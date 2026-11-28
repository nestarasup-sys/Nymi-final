# ADR 0001 — Motor independente de interface

> Histórico: arquitetura gráfica continua aplicável; critérios globais de seleção e identidade foram revisados no [ADR 0008](0008-character-first-ecosystem.md). Não usar os pesos históricos centrados em exportação como critério atual.

Estado: aceita a direção modular; escolha de linguagem e toolkit ainda experimental. Windows primeiro, núcleo portável, sem pressupor que outros sistemas sejam requisito imediato.

## Decisão
Construir contrato de cena, relógio por quadro inteiro, render graph e serviços de mídia independentes da UI; preview e export consomem o mesmo avaliador/compositor. Primeira hipótese a prototipar: Rust seguro + wgpu (DX12/Vulkan) para sprites/mesh/alpha/texturas, texto por biblioteca madura (Skia/alternativa com shaping), FFmpeg para codecs e áudio; comparar diretamente C++/Qt/Skia/D3D com as mesmas fixtures. Não escolher por microbenchmark de linguagem. Rust nativo pode usar GPU sem WebView; Tauri só troca shell, não corrige captura/renderização automaticamente. Não impor reescrita de UI antes de medir.

| Alternativa | Forças | Riscos |
|---|---|---|
| Electron + núcleo nativo | preserva UI, Chromium consistente, offscreen shared texture possível | runtime pesado, IPC, integração GPU e captura |
| Tauri + núcleo nativo | shell compacto, permissões, Rust | WebView e IPC continuam; diferenças entre plataformas; preview de textura nativa precisa prova |
| Rust + wgpu + Iced/Slint/egui | memória segura, controle GPU e sem browser | maturidade de widgets/IME/acessibilidade, docking, texto, compartilhamento com encoder; licença Slint |
| C++20 + Qt Quick/Widgets + Skia/QRhi/D3D | ecossistema maduro, integração offscreen/interop e ferramentas | segurança de memória, licenças Qt, risco de dois caminhos de composição |
| C# WinUI 3 + Direct2D/D3D/Win2D | integração Windows, acessibilidade, ferramentas | Windows-only, GC/interop, controle de swapchain e export |
| C# Avalonia + Skia | desktop multiplataforma, UI madura | GC/interop, headless GPU e paridade precisam teste |
| C++/Rust direto Win32 + D3D12 | controle máximo | widgets, acessibilidade, device lost, texto, plataforma e manutenção |
| Godot/Bevy/Unity/Unreal | motores e ferramentas de animação | editor de produção não é jogo, overhead de runtime, licenças, UI desktop, export determinístico |
| WebGPU no browser / WASM | mantém interface e reduz CPU para composição | dependência de browser/interop e suporte a codecs |

Candidatos principais: Rust/wgpu e C++/Qt ou C++/Skia/D3D; controle: Electron legado, Electron com shared GPU texture e Tauri como shell alternativo. C# e toolkits nativos são candidatos de UI, não precisam decidir motor. Qt RenderControl permite alvo offscreen; WGPU nativo usa DX12/Vulkan/Metal; hardware codec depende de dispositivo e integração de superfícies; não presumir zero-copy. Prototipar texturas persistentes, atlas limitados, máscaras, cor, texto, frame timing, readback assíncrono e encoder. Preferir processo de exportação isolado, filas limitadas, cancelamento e recuperação. Usar FFmpeg CPU como referência e aceleração por hardware como opção validada. C++ via FFI somente quando houver vantagem medida. Não escrever codecs ou toolkit completo do zero.

## Critérios de decisão
Primeiro gates eliminatórios: paridade visual/temporal, integridade, acessibilidade, estabilidade e licença/distribuição. Depois ponderar (proposta): render/export 35%, memória/estabilidade 25%, UI 20%, manutenção/segurança 15%, distribuição 5%. Sem pontuação numérica até dados reais. Se os candidatos empatarem em desempenho, priorizar robustez e manutenção. Interface e motor podem usar linguagens diferentes. Registrar ADR separado ao selecionar stack.

## Fontes técnicas consultadas
- https://v2.tauri.app/concept/architecture/
- https://www.electronjs.org/docs/latest/tutorial/offscreen-rendering/
- https://wgpu.rs/doc/wgpu/enum.Backend.html
- https://doc.qt.io/qt-6/qquickrendercontrol.html
- https://doc.qt.io/qt-6/qtquick-visualcanvas-scenegraph.html
- https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers/
- https://learn.microsoft.com/en-us/windows/apps/develop/composition/composition-native-interop
- https://docs.avaloniaui.net/docs/graphics-animation/custom-rendering
- https://skia.org/docs/
- https://ffmpeg.org/ffmpeg-codecs.html
- https://ffmpeg.org/legal.html
- https://www.qt.io/development/open-source-lgpl-obligations

Documentação confirma capacidades, não benchmarks comparáveis ao Nymi. Não há evidência de vencedor integral nesta etapa.
