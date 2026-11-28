# Relatório da rodada 1.4 — Parte 4

## 7. Fase C — anatomia do FFmpeg

### Método e amostras

- [Executado] C1/C2 usaram FFmpeg empacotado resources/video-tools/ffmpeg.exe e amostras cruas dos quadros exatamente como recebidos no pipe: sem vídeo 150 quadros, 1920×1080 BGRA, 1.244.160.000 B, SHA-256 CC8D6308E7CFFD834B61A22698DC719792FC488D3554C233E1B25DAD8C56BC1E; com vídeo 150 quadros, 1920×2160 BGRA, 2.488.320.000 B, SHA-256 2DB2D7DE2BBED9AA2315F0D9456EC4887A1CEC15E2C6BD701BB8695B96A3881F.
- [Executado] Cada variante teve 3 repetições por braço, quatro FFmpeg concorrentes com 150 quadros cada, alternância A/B/A/B/A/B e descanso mínimo 61,317 s entre grupos. Foram 54/54 grupos válidos, 600 quadros somados por grupo, saída validada ou contagem de quadros validada em saída nula.
- [Executado] Resumo e argumentos: out/editor-v6-stress/round14-c-lab/round14-c2-summary.json (290.554 B; SHA-256 61018C4BAF2D8D6CB3BD0C78AEAE5CB50800060CBCE6DF022CC8D482EB849D84). O JSON conserva task, dataset, variante, braço, parede, CPU-s, FPS e arrays ffmpegArgs. Comando do runner completo: N/D, não foi registrado como argv único.

### C2 — v0 a v4, mediana/mínimo/máximo de 3 repetições

| Dados / variante e braço | Parede (ms), mediana / mín. / máx. | CPU (CPU-s), mediana / mín. / máx. | FPS mediano |
|---|---:|---:|---:|
| [Executado] Sem vídeo v0 produção | 2502,2763 / 2494,1675 / 2506,6400 | 17,548 / 16,468 / 17,562 | 239,781673990198 |
| [Executado] Sem vídeo v1 filtros, saída nula | 1317,1113 / 1316,1349 / 1335,8043 | 9,251 / 8,828 / 9,374 | 455,542367604013 |
| [Executado] Sem vídeo v2 encode de YUV pré-preparado | 2169,6974 / 2146,6688 / 2174,1164 | 15,594 / 14,955 / 16,078 | 276,536258005379 |
| [Não feito] Sem vídeo v3 threads 1/2/4 | N/D | N/D | N/D |
| [Não feito] Sem vídeo v4 bilinear/lanczos | N/D | N/D | N/D |
| [Executado] Com vídeo v0 produção | 6628,3355 / 6600,4689 / 6819,0346 | 61,626 / 61,014 / 63,500 | 90,5204632445054 |
| [Executado] Com vídeo v1 filtros, saída nula | 5855,4573 / 5572,0971 / 5976,5704 | 47,390 / 47,235 / 50,704 | 102,468512578855 |
| [Executado] Com vídeo v2 encode de YUV pré-preparado | 2489,1454 / 2335,0084 / 2565,8468 | 15,735 / 15,156 / 16,812 | 241,046585707689 |
| [Executado] Com vídeo v3 threads=1, controle v0 | 6990,9382 / 6537,1961 / 7330,2769 | 61,171 / 58,875 / 62,298 | 85,8253903603382 |
| [Executado] Com vídeo v3 threads=1, candidato | 6558,8512 / 6300,1078 / 6560,4006 | 42,610 / 42,015 / 42,953 | 91,4794346912459 |
| [Executado] Com vídeo v3 threads=2, controle v0 | 6582,4493 / 6404,8480 / 6737,7545 | 61,907 / 60,422 / 62,202 | 91,1514806502194 |
| [Executado] Com vídeo v3 threads=2, candidato | 6036,0858 / 5799,1950 / 6257,9203 | 57,905 / 56,687 / 59,234 | 99,4021655556984 |
| [Executado] Com vídeo v3 threads=4, controle v0 | 6776,3490 / 6713,7801 / 6819,6316 | 60,143 / 58,594 / 61,517 | 88,5432553724727 |
| [Executado] Com vídeo v3 threads=4, candidato | 6236,0943 / 6230,0021 / 6396,9310 | 57,736 / 56,312 / 58,779 | 96,2140678340929 |
| [Executado] Com vídeo v4 bilinear, controle v0 | 6663,6903 / 6574,4905 / 7087,6743 | 59,625 / 57,938 / 60,766 | 90,0401988969986 |
| [Executado] Com vídeo v4 bilinear, candidato | 6672,3826 / 6411,7980 / 6793,2577 | 59,453 / 58,733 / 61,813 | 89,9229010039083 |
| [Executado] Com vídeo v4 lanczos, controle v0 | 6845,4678 / 6703,6011 / 7065,5118 | 58,703 / 56,452 / 59,906 | 87,6492326791750 |
| [Executado] Com vídeo v4 lanczos, candidato | 6726,0367 / 6645,1700 / 6916,5679 | 59,484 / 59,157 / 59,546 | 89,2055792678027 |

- [Executado] v1 vs v0: sem vídeo parede −47,3635%, CPU −47,2817%; com vídeo parede −11,6602%, CPU −23,1006%. A saída nula remove encode/arquivo e não representa um MP4 válido equivalente.
- [Executado] v2 com vídeo é somente encode de YUV preparado: parede −63,4604%, CPU −74,1320%. Sem vídeo, parede 2.503,7835→2.169,6974 ms e CPU 17,734→15,594. Não inclui decode, composição nem criação daquele YUV.
- [Executado] v3 com vídeo vs controle: threads 1 parede −6,1807%, CPU −30,3428%; threads 2 parede −8,3003%, CPU −6,4645%; threads 4 parede −7,9727%, CPU −4,0021%. Não mudou configuração padrão do export.
- [Executado] v4: bilinear parede +0,1304%, CPU −0,2884%; lanczos parede −1,7447%, CPU +1,3304%. SSIM 1,000000 e PSNR infinito nas comparações. Nenhum ganho útil foi demonstrado.

### C3 — custo isolado por estágio por 600 quadros

| Estágio, com vídeo | Controle → candidato: parede (ms) | Controle → candidato: CPU-s | Diferença e leitura |
|---|---:|---:|---|
| [Executado] Blend do overlay desligado | 5813,6579 → 5627,9912 | 47,532 → 46,531 | −3,1936% parede, −2,1059% CPU |
| [Executado] Decode/scale do vídeo removidos, composição mantida | 6063,0184 → 3759,1174 | 46,548 → 26,718 | −37,9992% parede, −42,6012% CPU |
| [Executado] Conversão BT.709/YUV substituída por RGBA para null | 5955,3214 → 6151,7948 | 47,046 → 49,703 | +3,2991% parede, +5,6477% CPU |
| [Executado] Filtros/composição completos → leitura raw | 5711,1119 → 1839,5665 | 47,703 → 6,797 | −67,7897% parede, −85,7514% CPU; conteúdo não equivalente |

- [Executado] Sem vídeo, remover conversão BT.709/YUV: parede 1464,4114→1471,5046 ms (+0,4844%); CPU 8,860→8,219 (−7,2348%). Filtros completos→raw: 1438,4187→912,2045 ms (−36,5828%); CPU 9,140→3,608 (−60,5252%).
- [Executado] Decode/scale evitado liberou 19,830 CPU-s / 600 quadros e reduziu 2.303,9010 ms nessa comparação laboratorial. É o maior estágio removível que ainda manteve composição; não prova que o vídeo possa ser omitido no produto.
- [Executado] C3: quatro FFmpeg concorrentes; sequência A/B/A/B/A/B; 24/24 medições válidas com vídeo e 12/12 sem vídeo. Uma tentativa foi excluída porque -v error suprimiu frames/bench exigido pelo runner; FFmpeg saiu 0. O runner foi corrigido para info. Isso foi falha do harness, não do produto. Resumos: out/editor-v6-stress/round14-c-lab/round14-c3-stage-summary.json (47.180 B, SHA-256 E122EF1AF33B10545F4B96918E40BC928B9B327C978B45C0E5072D71AE72454C) e round14-c3-no-video-stage-summary.json (22.564 B, SHA-256 0BD4246AA712DD297C8387F5A2E152BA84C7D431207332BFEE62BB07939FA084).

### AMF e encoder atual

- [Executado] Comparação AMF da 1.4 mudou o encoder, mantendo restantes argumentos do teste: h264_amf foi 2,8240% mais rápido que libopenh264 na amostra; 3 pares tiveram sinais mistos; arquivo 1,615× maior; SSIM 0,985803; PSNR 42,794838 dB. Não promovido.
- [Lido] Comparação separada da 1.3 tinha mediana AMF apenas 1,035% mais rápida, SSIM 0,987858 e PSNR 43,705003 dB. Resultados não são idênticos entre rodadas/protocolos; ambos indicam ganho pequeno e custo de qualidade/tamanho.
- [Suposição] O encoder é apenas parte do tempo total: B2 mediu 119,47186 s de render, C3 isolou 19,830 CPU-s/600 quadros de decode/scale de vídeo e C2 mostrou diferença ao retirar filtros. Isso explica por que trocar encoder isoladamente não transfere o ganho laboratorial para a parede total, mas não prova a causa da variação entre 1,035% e 2,824%.
- [Executado] O export real continuou com libopenh264. Não foi alterado encoder padrão.

### C4 — quantidade de workers em export real

- [Executado] Runner scripts/editor-v6/benchmark-project-export.cjs, projeto/preset/cópia constantes; 100 s: 2, 3 e 4 workers, 3 execuções por configuração (9 exports), A/B alternado, pausa mínima 102,75 s; 200 s: 3 e 4 workers, 3 execuções cada (6 exports), alternados, pausa mínima 201,831 s. Todos MP4s passaram validação de duração, FPS, quadros, áudio, emendas e limpeza.

| Corte/workers | Parede mediana; mín.–máx. (ms) | CPU-s nas 3 execuções; mediana |
|---|---|---|
| [Executado] 100 s / 2 | 81.547,3032; 81.129,4855–85.584,3462 | 408,328 / 395,140 / 396,515; 396,515 |
| [Executado] 100 s / 3 | 78.070,4817; 77.650,0981–79.744,4280 | 420,392 / 422,764 / 425,218; 422,764 |
| [Executado] 100 s / 4 | 80.631,2692; 77.463,2455–80.634,0016 | 423,219 / 427,828 / 418,609; 423,219 |
| [Executado] 200 s / 3 | 171.205,1312; 168.770,1370–171.821,4138 | 921,109 / 921,001 / 931,000; 921,109 |
| [Executado] 200 s / 4 | 168.223,5476; 167.973,4126–169.676,0988 | 964,314 / 960,827 / 952,655; 960,827 |

- [Executado] Em 200 s, quatro workers venceram 3/3 pares; três workers ficaram 1,7724% mais lentos pela mediana e usaram 4,1337% menos CPU-s. A mediana clique→MP4 favoreceu quatro workers em 1,5963%. Em 100 s, três workers venceram a mediana; não foi generalizado.
- [Executado] Cada corte de 100 s teve 3.000 quadros e 6 partes; cada corte de 200 s teve 6.000 quadros e 10 partes. processExitCode=null no monitor externo em todos; código de saída externo N/D, sucesso sustentado por passed=true, ffprobe, log do job e limpeza.
- [Suposição] Recomendação baseada no corte longo: manter 4 workers, sem alteração de produto; a vantagem mediana foi 1,7724% contra 3 workers e a amostra curta favoreceu 3.
