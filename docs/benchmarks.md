# Benchmarks e critérios de qualidade

## Evidência histórica (relatada no ZIP, não reproduzida nesta sessão)
Fonte docs/editor-v6/atual/README.md, EXECUCAO-1.5.md, RELATORIO-PLANO-1.8-BASELINE-200S.md, RELATORIO-REGRESSAO-ANIMACAO-EXPORTACAO-1.9.md.
- 24/11: 200 s, 6000 quadros, mediana 158,484 s, transporte NUT + threads cap; ganho pareado 3,33%, PCM idêntico. Meta 90 s aberta.
- 25/11: uma execução 158,926 s; render/captura 108,475 s, preparação 31,220 s, RSS pico processo principal 4,13 GiB. Não é mediana. 1080p/30, H.264/AAC.
- Rodada 1.9: 16853 quadros 1080p/30, 347,157 s, preparação 60,654 s; pico agregado 11,4 GB working set e 13,6 GB privado. 241 transições preparadas; não há comparação de pixels com MP4 anterior indisponível.
- Golden v2: 135 quadros, histórico reporta zero pixels divergentes em scene/background/foreground, sem fallback. Preservar fixture após verificação de direitos.
Essas medições não são evidência de que Rust ou C++ vencerá. O compositor existente em C++/WIC não prova GPU nem paridade integral.

## Execução local atual
Linux, Node 22.16.0 (inferior ao mínimo declarado), FFmpeg e g++ presentes; sem Rust/Cargo, Qt, .NET ou GPU /dev/dri detectáveis, sem node_modules. Executada seleção de 8 arquivos node:test do stress profile: 19 resultados, 18 passaram e 1 arquivo falhou ao carregar; investigar ambiente/imports. Não houve build desktop, benchmark GPU nem export real. A referência Windows requer CI/hardware e dependências.

## Protocolo
- Fixtures versionadas sintéticas com hashes, 20/40/200 s 1080p30 e projeto grande; adicionais 4K, texto bilíngue, alfa, máscara, zoom, pose+expressão+boca simultâneos, vídeo/áudio, intro/cards/GIF, repetição e muitos layers.
- Mesma máquina, GPU/driver, SO, power plan, resolução, fontes, build release, codec/qualidade, input, perfil e contagem de quadros. Medir pelo menos 5 pares alternados aquecidos e partidas frias separadas, mediana, mínimo, p95, dispersão, tempos por fase, picos RSS de toda árvore, memória privada, VRAM, CPU/GPU, latência de input, frames perdidos, I/O e bytes copiados.
- Isolar avaliar cena, draw, upload, decode, readback, encoder e mux; medir também ponta a ponta. Comparar GPU e CPU; não contar async dispatch como conclusão. Verificar capacidade real de GPU/encoder e fallback.
- Gate: 6000 quadros, duração, áudio/PTS, emendas, ordem, poses, dimensões, alpha e cor; goldens exatos quando mesmo caminho, tolerância aprovada e inspeção visual focalizada quando renderer diferente; SSIM isolado não prova fidelidade. PCM idêntico quando mesma cadeia; tolerâncias de áudio justificadas. Sem assets/efeitos omitidos. Stress, cancelamento e falha de processo; original intacto.
- Meta histórica 90 s / 200 s e melhoria material sobre baseline, sem promessa. Meta de UI p95 16,7 ms em 60 Hz; orçamento de memória após baseline. Não promover diferenças dentro do ruído ou regressão visual.
- Registrar código/commit, comandos, hardware, versões, saída e hashes, falhas e motivo de rejeição. Somente métricas sintéticas e redigidas públicas.

## Atualização da sessão — execução efetiva
Reexecutados os mesmos 8 arquivos com `node --experimental-strip-types --test` (flag necessária para Node 22.16): 23/23 testes passaram, zero falhas. O erro anterior era ERR_UNKNOWN_FILE_EXTENSION para .ts, não defeito funcional comprovado. A versão de Node ainda está abaixo da requerida; a suite completa não foi executada.

Laboratório inicial: `python benchmarks/media_smoke.py` gerou três vídeos sintéticos de 2 s em 1080p30, H.264/AAC estéreo 48 kHz, 60 quadros cada, validou duração e formato e removeu os temporários. Mediana encoding+validação 1,0445 s, FFmpeg 7.1.5 Linux. [Dados](../benchmarks/results/media-smoke-linux.json). É teste de infraestrutura CPU, não benchmark do Nymi, nem comparação Rust/C++, nem previsão de export real. Nenhum projeto ou ativo do usuário foi usado.

## Baseline oficial confirmado
Usar perfil [legacy-turbo.json](../benchmarks/profiles/legacy-turbo.json); compositor C++ experimental desligado. A medição sintética anterior em libx264 não é baseline do aplicativo. FFmpeg local não oferece libopenh264; não substituir encoder silenciosamente. O relatório 1.8 confirma perfil real CPU/libopenh264. Testes locais nesta rodada: 20 aprovados, 1 arquivo bloqueado por zod ausente; 5/5 testes de contrato Turbo e 5/5 testes do auditor. Executar a partir da raiz extraída: `node --experimental-strip-types --import ./scripts/testing/register-typescript-extensions.mjs --test /caminho/Nymi-final/benchmarks/contracts/turbo_contract.test.mjs`; `node --experimental-strip-types --import ./scripts/testing/register-typescript-extensions.mjs --test tests/editor-v6-export-*.test.mjs`. Auditor: `cd tools && python -m unittest -v test_reference_audit.py`. Nenhum render real nesta rodada.

## Núcleo executável novo
[Resultados do cursor](../benchmarks/results/core-reference-linux.json): 5 amostras, mediana 0,991084 ms para 6000 consultas sequenciais e 10000 clips, somando tamanhos de conjuntos ativos. Não inclui construção do índice, iteração dos sprites, render, GPU, encoder, I/O. CTest passou em Release e ASan/UBSan. Não comparar este número ao tempo de exportação Turbo. Ver core/README.md.

## Ciclo 01 — comparação executada
[Dados](../benchmarks/results/cycle01-render-parity.json), [CI](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46092412079). Fixture 320x180, 12 frames, 2.764.800 bytes idênticos C++ CPU/Rust CPU/wgpu. Medianas da rodada Linux com os três: 3,175 ms C++, 4,490 ms Rust, 47,718 ms llvmpipe; primeira execução wgpu 2,56251 s. Windows CPU: 10,255 ms C++, 9,783 ms Rust. Inclui processo/pipe; software Vulkan CPU, não GPU física. Não comparar runners ou extrapolar para produção. [Demo documento](../benchmarks/results/cycle01-native-demo.json): dois MP4 idênticos 1080p30 60 frames, 48 entidades, C++ local 1,5352 e 1,4784 s. [Legado](../benchmarks/results/cycle01-legacy-local.json) 500 pass/12 fail/3 skip. Pendente: workloads reais, memória, VRAM, hardware GPU, codec comparável e UI.

## Validação estendida em CI
[Resultados](../benchmarks/results/cycle01-extended-ci.json). 1080p 60 frames e 4K 12 frames com hashes C++/Rust idênticos. Pico RSS C++ 11644/35960 KiB e Rust 18436/66956 KiB. Medianas C++/Rust 0,55935/0,576866 s e 0,479957/0,516457 s. Inclui pipe e SHA-256, não codec ou carga real. Document integration: dois MP4 C++/Rust iguais. Windows legado 584/586, zero módulos ausentes, 2 falhas não classificadas. Não extrapolar.

## Ciclo 02
[Comparação otimizada](../benchmarks/results/cycle02-engine-first.json) e [rig/mídia/UI](../benchmarks/results/cycle02-rig-media-ui.json). 1080p C++/Rust 0,487171/0,453124 s e pico 11600/11228 KiB; 4K 0,421509/0,384523 s, pico 35952/35512 KiB. NMP1 hashes iguais, software Vulkan também Full HD. NMP2 60 frames 320x240 CPU/software GPU idênticos. Mídia 24->30 FPS, 48 kHz, 4 frames de preview iguais antes do encode, repetição e cancelamento verificados; não comparar a Turbo. Falhas iniciais de determinismo registradas. Baseline Windows 200s pendente (fixture exata ausente e harness sintético bloqueado). Hardware GPU/VRAM e latência UI real não medidos. Ver docs/cycle-02.md.

## Mudança de alvo
Não executar 4K nem Linux como gate de produto; dados anteriores são históricos. [Resultados pareados finais](../benchmarks/results/cycle02-paired-final.json) e [perfil Windows Full HD](target-hardware.md). [Qualificação física](../tools/windows/README.md). Medir no mesmo RX7600/4600G, sem misturar hosted CI com máquina real.
