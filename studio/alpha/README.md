# Nymi Alpha 04 — Windows x64 (experimental)

[Pacote intermediário aprovado e7669f1a](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099988399/artifacts/15245112553). [CI última revisão visual 67ce1616](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46100172721). [Relatório](../../docs/cycle-06.md). [Exportações reais de teste](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099988404/artifacts/15244664863), revisão e7669f1a.

Extrair ZIP, abrir EXE e usar biblioteca descartável, nunca pasta real do legado. Fluxo Customizar/Fabricador, Roteiros, Studio e Editor; Exportar permite selecionar FFmpeg local, faixa 24/30 e codificador CPU OpenH264/AMF experimental. AMF e RX7600 físicos não verificados. Preview e Print de legendas compartilhados; áudio contínuo no editor, recursos temporais e autoria completos ainda pendentes. Logs Dev oferece backup da raiz e restauração em pasta nova. Pacote intermediário inclui snapshots faciais e de movimento, mas não os commits visuais posteriores. Sem estabilidade de formato entre alphas; não usar para produção.

Qualificação física: tools/windows/qualify-export.ps1, ver relatório. Não confundir seek 6000 frames com exportação 6000 frames.

## Branch de desenvolvimento Ciclo 07
Edição versionada de conjuntos e bake cíclico experimental de cabelo pequeno em revisão. Não é pacote Alpha 05 aprovado. Ver [relatório](../../docs/cycle-07.md) e [procedimento físico](../../tools/windows/README.md). Para backup de raiz de projeto externa, use `project-cli backup-create <projeto> <destino-novo>`, `backup-verify <backup>`, `backup-restore <backup> <destino-novo>`.
