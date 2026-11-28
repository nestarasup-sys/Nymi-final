# Baseline oficial de produção: Turbo

Confirmado pelo usuário e verificado no snapshot d7266a28. **O compositor experimental C++ está desativado no perfil de uso real.** Ele não será o baseline nem é evidência de desempenho em produção. O relatório histórico RELATORIO-PLANO-1.8-BASELINE-200S.md confirma explicitamente Turbo 1080p30, CPU/libopenh264, quatro renderizadores, 6000 quadros, boca em lote 600, cabelo Preset 2, piscadas/transições e áudio, sem renderer nativo.

## Contrato verificado
- src/shared/editorV6Export.ts: defaults Turbo, 1920x1080, CPU, forceTurbo1080, singleWorker false, boca ativa, reação de cabelo posterior; nativeRenderer não habilitado.
- src/shared/editorV6Timing.ts: 30 FPS, áudio 48 kHz (1600 amostras/quadro).
- resources/video-tools.manifest.json: variante Windows LGPL do FFmpeg, hash fixado, requer libopenh264 e AAC; configurações GPL/nonfree proibidas pelo manifesto. Não significa que a distribuição está juridicamente liberada.
- exportEncoderSelection.ts: CPU tenta libx264 antes de libopenh264 quando ambos existem. Portanto o benchmark deve exigir libopenh264 efetivo, não aceitar silenciosamente x264.
- exportFallbackStrategy.ts: limite CPU Turbo 4, GPU 2; Turbo obrigatório falha explicitamente, sem fallback silencioso.
- exportPlanning.ts: dois intervalos base; fala vinculada divide em trechos de até 600 quadros. Para fixture de 6000 quadros com fala: dez partes. exportAttemptRenderer.ts limita concorrência ao número de partes válidas; quatro é teto, não garantia para qualquer projeto.
- exportEncoding.ts: 12 Mbps, rc quality, sem skip, yuv420p, BT.709 limited, high 4.1, GOP 60, sem B-frames, timebase 1/30000. Thread cap depende da chamada e ambiente. Não confundir quatro renderizadores com threads do encoder.
- exportPartRenderer.ts: NUT de quadros únicos ligado por padrão; manter timestamps, quadro final e CFR. Não desativar esse ganho para favorecer o candidato.

## Pipeline legado e contrato de comparação
Avaliação da timeline / preparação de atlas e movimentos -> workers Electron desenham a cena e capturam BGRA (camadas quando necessárias) -> transporte NUT -> FFmpeg por trecho -> concatenação e áudio -> validação de mídia -> publicação de candidato temporário. Preservar cancelamento, integridade, contagem de quadros, silêncio/mixagem, ordem de layers, timing e cor. Medir cada fase e ponta a ponta. Comparar com a mesma fixture e codec; comparação de hardware encoding deve ser experimento separado, com controle de qualidade.

[Perfil legível por máquina](../benchmarks/profiles/legacy-turbo.json). Os testes de contrato exercitam funções originais, não reproduzem o renderer, FFmpeg ou UI completa. Sem libopenh264 no FFmpeg local, GPU ou Windows; baseline ponta a ponta ainda não executado.
