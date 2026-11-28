# Estado vivo — retomada

## Ciclo 01 (27–28/11/2026 UTC)
Usuário aprovou os cinco passos. Referência original oficial d7266a28: ZIP público fornecido e 1725 arquivos expandidos (14 excluídos da cópia por logs/perfis/padrões); importação 38751803. 33 duplicatas removidas após igualdade de blobs. Workflow Reference integrity passou. Nenhum repositório antigo utilizado neste ciclo.

Commits principais: bcb37267 consolidação, contratos, C++ draw plan e laboratório; d78eac6f Rust/wgpu e paridade. Run 46092412079 sucesso Windows CPU e Linux C++/Rust/Vulkan llvmpipe. 12 frames 320x180 idênticos, 2.764.800 bytes. C++ Release/ASan/UBSan e 2 Rust unit tests passaram. 515 testes legados locais: 500 pass, 12 fail (11 deps ausentes, 1 asserção de composição), 3 skipped. Sem UI/desktop legado completo. 34 casos de interpolação do legado comparados. Documento JSON v1 e demo de 48 entidades: dois MP4 sintéticos 1080p30, 60 quadros, mesmo SHA-256; falha/sobrescrita rejeitadas.

Veja [relatório](cycle-01.md) e [ADR](adr/0004-cycle01-selection.md). Não declarar GPU física validada nem stack definitiva. O ciclo foi executado com gates restantes explícitos: baseline Windows legado, licenças para distribuição, UI nativa, hardware GPU, VRAM, interop encoder, color/text, rig/poses/face/hair, importação/persistência e projeto real. Node local 22.16 abaixo do mínimo, sem dependências do legado.

## Continuidade
Aguardar aprovação do próximo conjunto de cinco passos, não de subtarefas. Próximo foco: fechar baseline e ambiente, ampliar plano para transformações/máscaras e personagens, otimizar GPU e medir em hardware, pipeline de mídia/preview, selecionar UI com protótipo e evidência. Ver docs/roadmap.md. Toda decisão e resultado verificável em commits e documentação; não prometer tempos sem prova.

## Resultado remoto final
Document integration sucesso (46092702134), MP4 C++ e Rust CPU idênticos. Stress Linux CPU 1080p/4K passou, C++ tem menor RSS nesta implementação, investigar buffer Rust. Windows Node v22.22.0 e instalação sem lifecycle scripts bem-sucedidos; 584/586 testes selecionados passaram, 2 falharam, zero módulos ausentes. Job legado falhou, não ocultar. Identidade das falhas não está disponível no relatório agregado. [Dados](../benchmarks/results/cycle01-extended-ci.json). Aguardar aprovação de [Ciclo 02](cycle-02-proposed.md). Nenhum hardware GPU físico ou build desktop legado validado.
