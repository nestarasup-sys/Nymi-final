# Relatório da rodada 1.4 — Parte 2

## 4. Fase A — higiene e ambiente

### A1. Peso do Git e arquivos grandes

- [Executado] Em HEAD daaec8449acb530b1fc1e4bc6bf46acf60015139, git count-objects -vH reportou 222 objetos soltos / 1,43 MiB, 27.357 objetos empacotados em 5 packs / 25,11 MiB, garbage 0 B. docs/editor-v6/atual/dados/ tinha 52 arquivos / 34.819.923 B.
- [Executado] Consulta de blobs por git rev-list --objects --all e git cat-file --batch-check produziu estes 10 maiores blobs versionados:

| Evidência | Tamanho (B) | SHA-1 Git | Caminho |
|---|---:|---|---|
| [Executado] | 6.247.794 | b87ed1c1a7a71fb2ca79df0f0c997558579f1a0c | video-studio-diagnostico-interrompido.zip |
| [Executado] | 4.315.322 | 91a62f4614a7c853e0a4bd519315d8b6a26c5244 | docs/editor-v6/atual/dados/RODADA-1.3-B/round13-b-write-2.json |
| [Executado] | 4.191.596 | 27bfab01790971d9d8d7a277667b51eaacdfe349 | docs/editor-v6/atual/dados/RODADA-1.3-B/round13-b-write-4.json |
| [Executado] | 4.188.364 | c42757bdbe6c0a21a824440a0415d22262aa97ea | docs/editor-v6/atual/dados/RODADA-1.3-B/round13-b-write-5.json |
| [Executado] | 4.175.335 | 12c71fa19dc074dcd37ae3eb5abbde40df377ebf | docs/editor-v6/atual/dados/RODADA-1.3-B/round13-b-write-3.json |
| [Executado] | 3.842.269 | c48b66d26f23fea825a3f5d8901460167a297fde | docs/editor-v6/atual/dados/RODADA-1.3-C1/round13-c1-3.json |
| [Executado] | 3.824.378 | 5e05d31dcd49427da062aa6787ddf930c4f1f33d | docs/editor-v6/atual/dados/RODADA-1.3-C1/round13-c1-1.json |
| [Executado] | 3.815.672 | 855ec38c96a19661f6dc83aa6fb4be738010413b | docs/editor-v6/atual/dados/RODADA-1.3-C1/round13-c1-2.json |
| [Executado] | 3.563.064 | 0acb1aec1bf3a06f6dc83aa6fb4be738010413b | docs/editor-v6/atual/dados/RODADA-1.3-B/round13-b-write-1.json |
| [Executado] | 1.864.340 | 62058c8f179687334a4ccf8676f9a0f384efea2f | Native-gacha-GitHub-pronto-2026-10-22.zip |

- [Lido] Uma redução histórica sem execução seria criar primeiro um mirror local verificável, guardar um bundle/backup com hash e só então, se aprovado pelo dono, usar git filter-repo sobre uma cópia para retirar reports grandes do histórico. Não executar filter-repo diretamente na branch de trabalho nem fazer force-push nesta rodada.
- [Não feito] Nenhum blob foi apagado e nenhum histórico foi reescrito. [Não feito] Não foi tomada decisão sobre o destino do ZIP histórico de SHA-256 B9A5D49F9447C46FC86CAD297F89718FF6B8D95F39D539D5B6A629EB9224CC2F.
- [Executado] O commit 3cb72c6d carregou 12 arquivos de evidência D3 da rodada 1.3, total de 9.737 linhas adicionadas e 79 removidas; f086d80d adicionou 984.152 B de fixture sintética. Os dumps brutos da rodada 1.4 descritos na Parte 9 ficaram em out/ e não foram adicionados ao Git.

### A2. Proveniência do FFmpeg e controle de versão

- [Lido] O caminho de desenvolvimento do app resolve o executável empacotado resources/video-tools/ffmpeg.exe (electron/main.ts:1505–1519). A versão reportada é n8.1.3-27-g8dca1586f4-20261031, build GCC 16.2.0, com libopenh264 e AMF habilitados e libx264 desabilitado.
- [Executado] O binário em PATH é Gyan FFmpeg 8.1.2-full_build-www.gyan.dev, GCC 16.1.0, com libx264. Foi usado como braço antigo numa comparação em seis cortes de 200 s / 6.000 quadros, alternados A/B/A/B/A/B, com pausas superiores a 60 s.
- [Executado] Ordem cronológica da comparação, 23/11/2026 BRT: A1 01:02:24; B1 01:09:31; A2 01:15:19; B2 01:19:50; A3 01:24:31; B3 01:29:14. Cada job reportou passed=true, 6.000 quadros e 10 partes.

| Braço e repetição | Clique→arquivo validado (ms) | Encoders selecionados |
|---|---:|---|
| [Executado] A1 antigo | 184.155,7579 | libx264 |
| [Executado] A2 antigo | 166.434,5047 | libx264 |
| [Executado] A3 antigo | 166.016,6709 | libx264 |
| [Executado] B1 empacotado | 174.742,4552 | libopenh264 |
| [Executado] B2 empacotado | 168.539,7836 | libopenh264 |
| [Executado] B3 empacotado | 167.332,6185 | libopenh264 |

- [Executado] Medianas: antigo 166.434,5047 ms; empacotado 168.539,7836 ms; braço novo +1,2649293509%. Frente à referência histórica 163.760 ms, mediana antiga +1,6331856%; mediana nova +2,9187736%. A diferença histórica não foi explicada.
- [Lido] O A/B não isolou a versão do FFmpeg: o braço antigo selecionou libx264 e o braço novo selecionou libopenh264. Além disso, o relatório do job não persiste o caminho absoluto do executável filho; a correspondência entre braço e binário é sustentada pelo monitor/script de execução e não pode ser provada por campo do JSON individual.
- [Não feito] O comando completo com todos os argumentos de cada job não foi serializado nos relatórios. O runner foi scripts/editor-v6/benchmark-project-export.cjs; os settings e labels estão nos JSONs. Não inventar os argumentos que não ficaram registrados.

### A3. Checklist de ambiente por bateria

| Bateria | Energia/suspensão | Defender/processos | Frequência/temperatura | Disco |
|---|---|---|---|---|
| [Executado] M0 pré-bateria | Ryzen High Performance; sleep e hibernate 0 s em AC/DC | Defender AntivirusEnabled=True e RealTimeProtectionEnabled=True; processos em 5 s: msedgewebview2 0,66 CPU-s, Chrome 0,61 CPU-s, msedgewebview2 0,52 CPU-s, Codex 0,03 CPU-s e outros 6 listados 0,00 CPU-s | frequência 3.701 MHz em uma amostra; temperatura N/D, WMI retornou 0 amostras | C: NTFS, SSD SATA MCR-RPRS-480, saúde Healthy, livre 59.197.665.280 B |
| [Executado] B1 exportação | Mesmos valores; sleep/hibernate 0 s | Defender ligado; node 3,48 CPU-s, ChatGPT 1,69 CPU-s, pwsh 0,08 CPU-s em 5 s; sem outro benchmark V6 | 202 amostras, todas 3.701 MHz; temperatura 0 amostras | Livre mínimo antes dos seis jobs 58.769.625.088 B |
| [Executado] A2 FFmpeg antigo/novo | Energia igual conforme checklist pré-bateria | Nenhuma configuração alterada; processo exato por amostra N/D | 200 amostras no total; cada braço ficou em 3.701 MHz; temperatura 0 amostras | Valores livres por início no diário da 1.4; o mínimo da bateria B1 acima não deve ser atribuído a A2 |
| [Não feito] C2/C3/D0/D1/D2 | Não há checklist completo persistido para cada job | N/D por job | C4 WMI de frequência/temperatura teve 0 amostras; outras baterias sem coletor correspondente | Livre foi verificado antes de dumps; valores individuais só onde constam no diário |

- [Não feito] Get-MpPreference recusou listar exclusões porque exige administrador. Nenhuma exclusão foi criada ou removida.
- [Executado] Disco C: é NTFS em SSD SATA. No início da 1.4 havia 59.197.665.280 B livres; imediatamente antes da bateria B1 o mínimo registrado foi 58.769.625.088 B; na checagem posterior de 23/11 havia 7.597.674.496 B livres. Temperatura não disponível e não há base para afirmar ausência de throttling.

### A4. Inventário de experimentos

- [Executado] docs/editor-v6/atual/EXPERIMENTOS.md contém 50 linhas de experimento com ID (50 experimentos), dos quais 6 têm prefixo 1.4: B/P, C, D0, F1, D1 e D2.
- [Lido] O inventário é um resumo das rodadas 1.1–1.4; nem todos os testes nele foram reexecutados em 1.4. A Parte 1 lista commits e estados dos marcos da rodada atual.
