# ADR 0005 — rig afim e comparação de interfaces

Aceito no laboratório: Rust é implementação prioritária de NMP2, shader wgpu e CPU compartilham a mesma lista de comandos; Python compila o documento sintético, ainda não é o avaliador final. Q16 com verificação de faixa GPU i32 preserva igualdade de pixels nos fixtures; não promover nearest/alpha em espaço codificado para política de cor de produção sem goldens. Revision guard obrigatório para bakes assíncronos. NMP1 é mantido como comparação; não confundir formatos experimentais com persistência.

UI: protótipos Qt Widgets e egui/eframe são funcionalmente executáveis e passaram smoke Linux, mas não são equivalentes em IPC (Qt subprocess, Rust in-process). Qt Quick QQuickRenderControl/QQuickRenderTarget suporta render targets nativos; Slint documenta integração de texturas wgpu e rendering notifier; egui-wgpu registra texturas nativas. Documentações consultadas:
- https://doc.qt.io/qt-6/qquickrendercontrol.html
- https://doc.qt.io/qt-6/qquickrendertarget.html
- https://docs.slint.dev/latest/docs/rust/slint/wgpu_30/
- https://docs.rs/crate/egui-wgpu/latest/source/src/renderer.rs
As capacidades são documentadas, não testes de compartilhamento feitos no Nymi. O protótipo egui utiliza GL, não integração wgpu zero-copy. O renderer wgpu 24.0.5 não é automaticamente compatível com Slint wgpu 30. Avaliar atualização conjunta, docking, acessibilidade, IME, DPI, latência, distribuição e licenças; escolher só depois de vertical slice representativa. Não impor uma UI web nem excluí-la por dogma.

Mídia: FFmpeg em CLI é laboratório para sincronismo e integridade; decidir biblioteca/codec e distribuição depois de qualidade/interop hardware. Uso de libx264 no laboratório não autoriza distribuição GPL ou patente. Nenhuma alegação de desempenho GPU física.
