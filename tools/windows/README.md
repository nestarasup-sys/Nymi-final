# Qualificação local Windows 11 / RX 7600

Ferramentas de diagnóstico não executadas no PC do usuário por ChatGPT. O runner hospedado não representa esse hardware. O probe DXGI enumera adaptadores, VRAM dedicada 64-bit, memória compartilhada e orçamento/uso LOCAL do **processo de diagnóstico**, sem LUID, serial, nome da máquina, usuário, MAC ou caminhos de perfil. Para medir VRAM do Nymi, integrar QueryVideoMemoryInfo no próprio processo (pendente).

No checkout Nymi-final, em PowerShell (Python e ferramentas de compilação já configuradas ou usar os EXEs da CI):
```powershell
cmake -S core -B build -A x64
cmake --build build --config Release
cargo build --locked --release --features gpu --manifest-path render-rs/Cargo.toml --target x86_64-pc-windows-msvc
.\tools\windows\qualify.ps1 -Renderer .\render-rs\target\x86_64-pc-windows-msvc\release\nymi-render-lab.exe -Cpp .\build\Release\nymi_plan_render.exe -DxgiProbe .\build\Release\nymi_dxgi_probe.exe
```
Repetir com -Backend vulkan -Output nymi-target-vulkan somente como comparador. Sem upload, sem alterar driver, sem self-hosted runner público. Relatório GPU só passa se seletor confirmar RX 7600 dedicada. RSS Linux histórico não é comparação target; Windows memória por processo/VRAM do app e latência por frame serão integradas ao harness. Não confundir capacidade de hardware com teste real. Não é necessário rodar agora para continuar o desenvolvimento.
