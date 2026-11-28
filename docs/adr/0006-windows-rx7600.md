# ADR 0006 — Windows 11 / RX 7600 / 1080p

Aceita a plataforma exclusiva e a resolução de qualificação. Supersede a política de portabilidade e 4K dos ADRs anteriores, não apaga resultados. Mantemos Rust/wgpu como base de implementação (paridade e buffers já validados), DX12 como backend primário explícito, Vulkan comparador e D3D12 direto como candidato de escape apenas se profiling revelar limites de interop/filas. Wgpu não é WebView. CPU Rust e C++ continuam oracles/fallback explícito. Seletor rejeita iGPU/CPU e exige vendor AMD + discrete + RX 7600; erro claro, nenhum fallback disfarçado. Capacidade física não validada. Qt, egui, Slint, WinUI 3/DirectComposition e WPF host nativo são candidatos de shell; escolher pelo slice real no Windows, integração de superfícies, docking/texto/IME/undo e licensing. Não investir em múltiplos shells completos. DirectWrite/Direct2D podem servir texto/vetores, não é necessário motor de jogo generalista. C#/C++ apenas onde benefício comprovado, sem reescrever motor já testado por dogma.

Pipeline candidato: domínio Rust -> avaliação temporal -> render graph/atlas -> GPU DX12 -> preview swapchain e composição NV12 para encode AMD AMF. D3D11VA/Media Foundation e FFmpeg como controles de decode; AMF suporta interop DX11/DX12/Vulkan; zero-copy é objetivo, não implementação pronta. Testar se wgpu consegue exposição de textura/interop segura; se não, comparar camada estreita D3D12 via windows-rs ou C++ com fronteira segura, sem criar dois avaliadores. Não misturar devices/adapter LUID por acidente. Não usar ROCm/HIP para composição 2D sem benefício demonstrado. APIs de hardware e ferramentas de profiling:
- AMD 4600G: https://www.amd.com/en/support/downloads/drivers.html/processors/ryzen/ryzen-4000-series/amd-ryzen-5-4600g.html
- AMD RX7600: https://www.amd.com/en/products/graphics/desktops/radeon/7000-series/amd-radeon-rx-7600.html
- AMF: https://gpuopen.com/advanced-media-framework/
- AMF API: https://github.com/GPUOpen-LibrariesAndSDKs/AMF/blob/master/amf/doc/AMF_API_Reference.md
- DXGI budget: https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/ns-dxgi1_4-dxgi_query_video_memory_info
- D3D12 memory: https://learn.microsoft.com/en-us/windows/win32/direct3d12/memory-management
- Fences: https://learn.microsoft.com/en-us/windows/win32/direct3d12/fence-based-resource-management
- MF D3D11 decode: https://learn.microsoft.com/en-us/windows/win32/medfound/supporting-direct3d-11-video-decoding-in-media-foundation
- D3D12 video: https://learn.microsoft.com/en-us/windows/win32/medfound/direct3d-12-video-overview
- PIX: https://learn.microsoft.com/windows/pix
- RGP: https://gpuopen.com/rgp/

Limite: ferramentas de orçamento e workers inicialmente são primitivas, não scheduler/cache integrado. Probe separado não mede VRAM do app. Sem GPU física no runner; não alegar AMF/zero-copy/60 FPS confirmado. [Metas](../target-hardware.md).
