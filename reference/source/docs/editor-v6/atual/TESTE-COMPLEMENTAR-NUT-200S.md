# Teste complementar NUT — 200 s

**Separado da Rodada 1.5. Decisão: não adotar NUT; CFR continua como caminho normal.** Este lote verificou se transportar somente corridas de quadros idênticos ganha escala no corte integral de 6.000 frames.

## Integridade e protocolo

- [Executado] Branch `Dev-V2`, código-base `074d867beffed4dcc84942cf1913e65b029624d2`. Backup autorizado `408a77d1-d964-4c04-a66b-f4e9fcfeee46`: `verify-authorized-project-backup.cjs` aprovou 3.687 arquivos / 966.335.489 B. O SHA-256 do `backup-manifest.json` foi `F5933C4C9E34DA058C67FD12ABD20510147DA998C89EFC7D84DD438912B40B6A`, igual à execução 1.4. A nota anterior com `65EDA...` não se reproduziu; nenhum arquivo do backup foi alterado.
- [Executado] Preset 2 SHA-256 `27B9E1647F1590324C81FFE628E8B0B6C82F88075C722DAFCB91D6DE72E125D8`; cache-fonte vazio. Build único para os braços válidos; ordem `CFR1/NUT1R/CFR2/NUT2/CFR3/NUT3`, pausa de 60 s entre jobs, export serial, perfil UI, 4 workers, boca lote 600, cabelo Preset 2, transições, áudio e efeitos ativos. Cada job usou saída isolada e perfil frio.
- [Executado] A primeira tentativa NUT1 completou o export, mas o serializador principal não incluiu `nutUniqueInput` no relatório. Preservei seus arquivos e excluí esse braço. Corrigi só a telemetria experimental, reconstruí e repeti como NUT1R; os seis resultados abaixo têm contadores NUT confirmados. O patch experimental aplicado foi salvo em `out/editor-v6-stress/round15-nut-200s/nut-integration.patch` e removido do código ao fim.
- [Executado] FFmpeg empacotado `n8.1.3-27-g8dca1586f4-20261031`; SHA-256 `04D0C351E53DDE1CC45BA437C28D20A0B382DF2798999DEF5D4110E23D74E62C`. FFprobe SHA-256 `48D6297C8E6538CA8C351300E80EA3FF67A4F0C54337F653F8DF7D687AE0AFBB`. O NUT usou syncpoints padrão; não removi indexação/syncpoints.
- [Executado] A documentação oficial descreve NUT como contêiner genérico de baixo overhead e alerta que `syncpoints=none` reduz pouco o overhead, remove busca e aumenta fragilidade. [FFmpeg: formatos e muxers](https://ffmpeg.org/ffmpeg-formats.html#nut).

## Medições

Todos os seis braços passaram a validação de export. Cada MP4 tem 6.000 frames, 1920×1080, 30/1 FPS, 200 s, H.264/AAC, 10 partes, nove emendas decodificadas e nenhum erro de limpeza. Início e fim dos streams de vídeo e áudio: 0 e 200 s. Os seis PCM decodificados têm 38.400.000 B e SHA-256 idêntico `778AFA3A2BA29FBCAAB0F7FE5DF401F3907AC1AC875E4268F296BCCBF5961C6C`. PTS de cada par permaneceu alinhado e monotônico.

| Par | Braço | Parede clique→MP4 (ms) | CPU-s | Pico FFmpeg (RSS amostrado) | MP4 (B) |
| --- | --- | ---: | ---: | ---: | ---: |
| 1 | CFR1 | 168.851,962 | 901,444 | 386.043.904 | 108.109.251 |
| 1 | NUT1R | 164.660,525 | 849,433 | 828.133.376 | 108.104.761 |
| 2 | CFR2 | 166.395,828 | 910,470 | 362.950.656 | 108.104.625 |
| 2 | NUT2 | 163.000,375 | 824,878 | 723.759.104 | 108.104.078 |
| 3 | CFR3 | 168.357,224 | 909,650 | 351.055.872 | 108.104.065 |
| 3 | NUT3 | 163.173,363 | 864,550 | 783.794.176 | 108.104.311 |

- [Executado] Ganho por par: `2,482%`, `2,041%`, `3,079%`. Mediana CFR `168.357,224 ms`; mediana NUT `163.173,363 ms`, ganho `3,079%`. Ganho mínimo pareado `2,041%`; amplitude entre os pares `1,038 p.p.`. O gate de velocidade exige mediana e mínimo de pelo menos 5%; falhou.
- [Executado] Cada execução NUT contou 1.654 frames de corrida únicos e 4.346 repetidos. O pipe transportou `26.193.761.389 B` NUT contra `94.556.160.000 B` lógicos, redução de `72,3%` nos bytes, sem ganho de parede suficiente para adoção.
- [Executado] Pico FFmpeg subiu em todos os pares: NUT/CFR `2,15×`, `1,99×`, `2,23×`. A regressão repetível de memória também falha o gate.

## Qualidade e decisão

- [Executado] Decodifiquei os 36.000 frames dos seis MP4s e comparei hashes de imagem, PTS e PCM. Variação entre controles CFR: `1.442`, `423` e `1.391` frames diferentes. Nos pares CFR↔NUT: `1.956`, `1.013` e `746`; as diferenças incluem variação de captura entre execuções e não podem ser atribuídas só ao contêiner.
- [Executado] Comparei RGB pixel a pixel em fluxo nos seis pares de controle e correspondentes, registrando contagem, delta máximo e região de cada frame divergente. O máximo nos controles foi delta `103`; nos pares NUT foi `250`, `81` e `71`. Na amostra BGRA do frame 599, NUT2 e NUT3 repetiram diferença de 28 pixels, delta `2`, enquanto CFR2↔CFR3 teve piso zero nessa amostra. No MP4, o frame 599 NUT2/NUT3 teve 364 pixels diferentes, delta máximo `5`; a região ficou limitada, mas o desvio repetido excedeu o piso daquele controle.
- [Executado] Todos passaram quadros, duração, FPS, resolução, áudio, nove emendas, sincronismo e limpeza. Isso não supera os gates de velocidade, memória e variação visual.
- [Executado] **Descartar NUT e manter CFR.** O ganho mediano ficou abaixo de 5%, o mínimo também, o RSS do FFmpeg quase dobrou de forma consistente e houve diferença repetível na borda da primeira parte. Não integrar como opt-in nem promover ao caminho normal.

## Artefatos e verificações

- Série: `out/editor-v6-stress/runs/round15-nut-200s/series-result.json`, SHA-256 `E5E371EBE6DD36EF519C1D376C8938F910D011B83A8BA42C4672DF02C208C311`. Preserva também a tentativa NUT1 sem telemetria, todos os seis MP4s válidos, relatórios, checkpoints e hashes dos artefatos.
- Comparação integral: `out/editor-v6-stress/round15-nut-200s/quality-report.json`, SHA-256 `2355B0BA7117A49A35EC69124B33B8057E53D9F9171761465F42C9C50696DCF8`. Scripts, vetores de hashes e comparações RGB ficam na mesma pasta; nenhum vídeo/dump foi adicionado ao Git.
- [Executado] Testes focados do modo experimental: 39/39; replay do writer NUT com FFmpeg: 9/9; `npm run typecheck`, `npm run audit:architecture` e `npm run build` passaram. O build foi refeito depois da correção de telemetria. A integração e a telemetria experimentais foram revertidas; o código CFR do produto não recebeu NUT.

Plano da Rodada 1.5: [RODADA-1.5-PLANO.md](RODADA-1.5-PLANO.md) · [Verificador do backup](../../../scripts/editor-v6/verify-authorized-project-backup.cjs) · [Relatório NUT de 40 s](RELATORIO-RETORNO-RODADA-1.4-PARTE-6.md).
