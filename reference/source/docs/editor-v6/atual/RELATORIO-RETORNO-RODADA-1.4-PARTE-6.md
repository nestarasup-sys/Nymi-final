# Relatório da rodada 1.4 — Parte 6

## 9. Fases D1 e D2 — NUT

### D1. Replay CFR × NUT

- [Executado] Replay isolado em cópia verificada do projeto 408a77d1-d964-4c04-a66b-f4e9fcfeee46: 1.200 quadros / 40 s, partes [0,600) sem vídeo e [600,1200) com vídeo, 1920×1080 e 1920×2160 BGRA, respectivamente; 2 workers. CFR/NUT/CFR/NUT, quatro replay outputs.
- [Executado] Critério pré-registrado em docs/editor-v6/atual/RODADA-1.4-PLANO.md:165–169: NUT↔CFR idêntico ao piso CFR↔CFR (zero se o encoder for determinístico) é transporte neutro; piso zero e NUT↔CFR diferente de zero é bug de transporte; piso acima de zero passa somente se máximo e distribuição não excederem o piso.
- [Executado] Decodificação RGB24 de 1.200 quadros: CFR1↔CFR2, NUT1↔CFR1, NUT2↔CFR2 e NUT1↔NUT2 tiveram 0 quadros diferentes, 0 pixels diferentes, delta máximo 0. Portanto o piso CFR↔CFR foi 0 e ambas as comparações NUT↔CFR foram 0.

| Quadro de borda | Posição na série | CFR↔CFR | NUT↔CFR | Resultado |
|---:|---|---|---|---|
| [Executado] 0 | Primeiro da parte 1 | 0 pixels alterados | 0 pixels alterados | Idêntico |
| [Executado] 599 | Último da parte 1 | 0 pixels alterados | 0 pixels alterados | Idêntico |
| [Executado] 600 | Primeiro da parte 2 | 0 pixels alterados | 0 pixels alterados | Idêntico |
| [Executado] 1199 | Último da parte 2 | 0 pixels alterados | 0 pixels alterados | Idêntico |

- [Executado] Os quatro MP4s finais tinham 40 s, 1.200 quadros, 1920×1080, 30/1 FPS, 12.171.900 B e SHA-256 3de78fd311da1be6483d0996266c26f428e9402ef2c82a6f170034a3037ce726. Partes também coincidiram byte a byte: sem vídeo 3.417.504 B / SHA-256 c66ea490e18287452fcb6dc5a53d1a4ee36b8e8e1f9a9fcf3c9e50a99665f303; com vídeo 8.754.600 B / SHA-256 9bb215b9038610a0890a3f6e776fc624b22479889e5578ad91b1aff09e029db7.
- [Não feito] D1 não incluiu áudio, sincronismo A/V, cancelamento, 24 FPS, emendas do export de 10 partes ou memória comparável. Os tempos CFR1/2/NUT1/2 não permitem A/B: CFR1 não tem relógio; CFR2 43,589 s, NUT1 15,002 s, NUT2 14,889 s envolveram escrita/leitura de arquivos e carga diferentes.
- [Executado] D1 cumpriu o gate de equivalência e autorizou o piloto D2; não autorizou promoção ao produto.

### D2. A/B integrado de 40 s

- [Executado] Fonte c06d7227, flag temporária GACHA_EDITOR_V6_NUT_UNIQUE_FRAMES durante o piloto, alternância CFR1/NUT1/CFR2/NUT2/CFR3/NUT3, descanso 60.000 ms, 1.200 quadros/40 s/1920×1080/30 FPS, H.264+AAC, 2 workers, cópia verificada e preset 2. Todos os MP4s passaram validação.

| Braço/repetição | Parede (ms) | CPU-s | Pico de RSS somado amostrado (B) | Pico RSS FFmpeg (B) |
|---|---:|---:|---:|---:|
| [Executado] CFR1 | 40.390,5231 | 124,967689 | 6.370.041.856 | 195.444.736 |
| [Executado] CFR2 | 40.588,7562 | 131,378412 | 6.466.887.680 | 218.955.776 |
| [Executado] CFR3 | 39.947,2764 | 123,209163 | 6.413.684.736 | 240.013.312 |
| [Executado] NUT1 | 39.710,9417 | 125,869292 | 6.862.868.480 | 587.595.776 |
| [Executado] NUT2 | 38.849,1143 | 116,992357 | 6.760.480.768 | 427.728.896 |
| [Executado] NUT3 | 39.065,2229 | 117,582763 | 7.102.349.312 | 448.917.504 |

- [Executado] Mediana CFR 40.390,5231 ms; mediana NUT 39.065,2229 ms; ganho mediano 3,28121574%. Mínimo CFR 39.947,2764 ms; mínimo NUT 38.849,1143 ms; ganho mínimo-a-mínimo 2,74902872%. Gate pré-definido: ganho ≥5% repetível tanto na mediana quanto no mínimo. Não passou.
- [Executado] Mediana CPU CFR 124,967689 CPU-s; NUT 117,582763 CPU-s, queda 5,909468%. NUT diminuiu payload escrito de 14.929.920.000 B para 3.931.554.556 B (3.931.554.556 B efetivamente no contêiner NUT), evitando 10.998.365.444 B lógicos / 73,66660668%. Foram 320 quadros únicos, 880 repetidos e 322 pacotes incluindo terminais.
- [Executado] RSS total amostrado ficou maior em NUT nos três pares; o maior foi 7.102.349.312 B. O pico de RSS do processo FFmpeg também foi maior em NUT nos três pares. RSS somado pode contar páginas compartilhadas e não equivale a RAM física exclusiva.
- [Executado] Cada MP4: 40,000 s, 1.200 quadros, 30/1 FPS, AAC estéreo 48 kHz; drift A/V final 0 ms; PCM 7.680.000 B com SHA-256 comum 4d44261930603c91ff433a0a545bd7efb641cd521e30fb03de2c0d62056e1ab5. Um corte de 40 s contém 1 emenda, validada; não contém as 9 emendas do corte de 200 s.
- [Executado] CFR1=CFR3 no piso; CFR2 diferiu em timeline 599 por 188 pixels, máximo 3/canal. NUT2 diferiu em 6 amostras BGRA (0,29,30,149,259,300), 1.764 pixels por amostra, delta máximo 72, bbox x=91–245/y=238–275, na região dos olhos. Frame MP4 amostrado 300 diferiu em 589.595 pixels, delta máximo 71. Causa não identificada.
- [Não feito] A/B de 200 s, validação de 9 emendas, cancelamento, 24 FPS, golden F1 em ambos braços e amostras detalhadas do primeiro/último quadro por saída não foram executados; D2 falhou o gate de velocidade, memória e qualidade antes dessas fases.
- [Executado] Em 40 s, temporários reportaram 0 erros de limpeza. A métrica de limpeza isolada em segundos: N/D. D1 verificou endpoints de duas partes, mas isso não substitui endpoints de D2.

### D3, decisão e estado do código

- [Executado] Parede caiu 1.325,3002 ms na mediana, CPU-s caiu 7,384926 CPU-s. Isso prova redução de CPU acumulada neste piloto, não prova que a queda de parede veio de menos espera: a espera/backpressure não foi medida durante a comparação D2.
- [Não feito] Recurso específico “liberado” pela integração NUT: N/D. A hipótese de redução de espera não foi testada por decomposição temporal; nenhuma alegação de throughput escalável é feita.
- [Executado] Decisão: integração removida em 812e0c2b porque o ganho ficou abaixo de 5%, memória aumentou em 3/3 pares e NUT2 ultrapassou o piso visual. O writer puro isolado de D1 permanece em electron/domains/editorV6/nutRawVideoWriter.ts. No HEAD atual a flag de integração não existe, portanto não há modo opt-in de NUT no produto; CFR continua padrão.
- [Executado] Série: out/editor-v6-stress/runs/round14-d2-40s-series-05/series-result.json, 62.408 B, SHA-256 D5049915CD9F0D9890CE60445E1879557E62AE01C5439CADD513938B3B0CCA67; qualidade: quality-comparison.json, 33.885 B, SHA-256 9A09087943157C7D1F7F1545C4D47A00577D341C06B7887781AFC220C3890E6C; pares: 53.090 B, SHA-256 674EB9379CFC76FEC4DB3361BF8C0136D78A1ED23EEF54727985B1C527826504.

## 10. Fase E — WebCodecs

- [Não feito] Não foram executados app.getGPUFeatureStatus(), app.getGPUInfo('complete') nem teste em Electron isolado de OffscreenCanvas → VideoFrame → VideoEncoder com 600 quadros.
- [Não feito] FPS sustentado, CPU-s por 600 quadros, memória, fila do encoder, bytes, qualidade e backend real para prefer-hardware e prefer-software: N/D, sem medição.
- [Lido] A rodada 1.2 só confirmou que avc1.64001f configurou em modo prefer-hardware e prefer-software para 60 quadros 320×180; não confirma backend, cor, AAC, memória nem desempenho real.
- [Não feito] Comparação com consumidor FFmpeg de produção e decisão do Gate E permanecem abertas. Gate proposto: ≥2× a taxa de consumidor com 4 concorrentes ou CPU-s/quadro ≤50% do FFmpeg. O ponto de comparação da 1.3 era 105,6 FPS com vídeo e 4 concorrentes; a 1.4 não o repetiu em um benchmark WebCodecs comparável.
