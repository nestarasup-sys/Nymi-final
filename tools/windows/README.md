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

## Fixture audiovisual longo do Ciclo 07
Com FFmpeg local pinado e checkout da branch de revisão, gerar apenas dados sintéticos em pasta nova:
```powershell
cargo build --locked --release --features gpu --manifest-path product/Cargo.toml --target x86_64-pc-windows-msvc --bin project-cli
$ff = 'C:\caminho\ffmpeg.exe'
& $ff -n -v error -f lavfi -i 'testsrc2=size=640x360:rate=30:duration=200' -f lavfi -i 'sine=frequency=440:sample_rate=48000:duration=200' -c:v libopenh264 -pix_fmt yuv420p -c:a aac -ac 2 fixture-200s.mp4
if ($LASTEXITCODE -ne 0) { throw 'fixture generation failed' }
$cli = 'product/target/x86_64-pc-windows-msvc/release/project-cli.exe'
& $cli av-stress-demo fixture-200s fixture-200s.mp4
if ($LASTEXITCODE -ne 0) { throw 'fixture project failed' }
.\tools\windows\qualify-export.ps1 -Project fixture-200s -FFmpeg $ff -OutputDirectory results-30 -Fps 30 -Runs 5
```
Repita a 24 FPS em outra pasta. Reserve espaço de armazenamento para as quinze saídas por execução. A qualificação exige Ryzen 4600G e RX7600, amostragem de working set do processo e descendentes (soma aproximada), uso DXGI LOCAL dentro do processo Nymi quando disponível, SSIM/PSNR comparando decodes com CPU. Não representa VRAM do FFmpeg/AMF nem comparação Turbo real. Não publicar logs brutos sem revisão.
