# Relatório da rodada 1.4 — Parte 5

## 8. Fases D0 e F — determinismo e teste dourado

### D0. Captura repetida de 20 s

- [Executado] Foram comparadas 3 capturas da mesma parte [600,1200): 600 quadros / 20 s, 1920×2160 BGRA, saída em 2 workers. Run1 e run3 são idênticos; run1↔run2 e run2↔run3 diferem em 1/600 quadro, local 294 / timeline 894.
- [Executado] A diferença envolve 18 pixels, delta máximo [1,1,1,1] em BGRA, bounding box x=260–493, y=1782–2096. A metade foreground difere; metade background/vídeo tem 0 pixels divergentes.
- [Não feito] Camada interna responsável (cabelo, boca, personagem, texto) não foi isolada; o recorte só localiza a diferença no foreground. [Suposição] O padrão é compatível com arredondamento de rasterização/composição, mas causa raiz não comprovada.
- [Executado] Interpretação de produto: severidade baixa, porém relevante para uma referência determinística; a diferença é de 18 pixels, intensidade máxima por canal 1 e não perceptível na comparação visual registrada.
- [Executado] Parede dos jobs: run1 123,7467499 s; run2 261,3031226 s; run3 298,3207953 s. São execuções com captura/dump diagnóstico, não baseline de desempenho.
- [Executado] Cada dump bruto: 9.953.280.000 B. run1 SHA-256 37e48ec1eb69639efaead8278bc9d7b3a5fbdc6c0ccf89e32df228d85d4ae2bf; run2 647a42a925bb3aaf15947667f21d553d11c7f4b19d1c0602f5b128eb74ea331c; run3 igual ao run1. Pastas: out/editor-v6-stress/dumps/round14-d0-run{1,2,3}-w2/frames-with-video.bgra.

### F1. Teste dourado

- [Lido] Teste: tests/editor-v6/goldenExport.electron.ts; comando: npm run test:editor-v6:golden-export; script: scripts/editor-v6/check-golden-export.cjs; fixture versionada: tests/editor-v6/fixtures/golden-export-v1/.
- [Executado] Fixture sintética: 90 quadros / 3 s / 30 FPS / 320×180; 0–44 sem vídeo, 45–89 com vídeo; fala 22–61; troca de personagem no quadro 30; cabelo animado; duas partes Turbo com emenda no quadro 45. Teste levou 7,221565 s incluindo build.
- [Executado] Resultado: 135 bitmaps BGRA comparados, 0 quadros divergentes, 0 pixels divergentes, delta máximo 0. MP4 validado com 90 quadros, 30/1 e emenda verificada; decodificou 15.552.000 B RGB24.
- [Executado] Limite pré-registrado a partir do D0: até 1/90 quadro foreground diferente, até 18 pixels no quadro, delta máximo 1 por canal; background deve ter 0 divergência. O critério é um teto projetado do ruído de 1/600 quadro observado em D0; projeção e cobertura estão documentadas como hipótese conservadora.
- [Não feito] Golden de pixels do H.264 decodificado: não existe. A validação do MP4 cobriu contagem, resolução, FPS e emenda, não igualdade de pixels comprimidos.
- [Executado] A referência comprimida soma 984.152 B (≤ 5.000.000 B). Manifesto golden.json SHA-256 837742bc0300a79f015eb51d02d411813d0ed33c75a4b16175446b5bdf9da4dc; scene.bgra.gz 469.709 B, SHA-256 35dc4fd430e6c77d8f97aa5756a45863377b60cfded351655473de8b3dac331e; background.bgra.gz 10.113 B, SHA-256 f0b19a399dadf3094e457937101837323d008550bda097d626def854c8df04bf; foreground.bgra.gz 492.082 B, SHA-256 eac89f9aa027c1f8e7dc1aea12d6c59e1a7dbb2824ecc87e0d91dbee899fdf33.
- [Executado] Resultados externos em out/editor-v6-stress/runs/round14-f1-cfr/editor-v6-golden-export/result.json e round14-f1-nut/editor-v6-golden-export/result.json. O golden foi gerado em fonte f99d9b05692f9336c0da180e66dd09124de36da9.
- [Executado] Resultado serializado dos comparadores: CFR SHA-256 3BDEA9161A086CCE3124F6DCFDBAF165F871155A38B204E5D8295585A5968AD7; NUT 54F4D73B33C0D7A4F993590077AFBC9E699AFD5A0591E4107B6C6F6C05DB200D. [Não feito] golden.json não serializa nutUniqueInput; o resumo isolado não prova qual ramo NUT foi comparado.
- [Executado] Quatro tentativas iniciais revelaram defeitos no harness/fixture: bake sem faceAsset, métrica de cabelo dependente da flag diagnóstica, forma da captura sem vídeo diferente da captura com vídeo e candidata incompleta sem a cena única. O gravador recusou sobrescrever a candidata incompleta e concluiu a referência final; não foi falha do produto.

### F2. Perfis adicionais

| Perfil solicitado | Parede | CPU-s | Corridas idênticas / bytes evitáveis | Estado |
|---|---:|---:|---|---|
| [Não feito] Sem vídeo, ~200 s | N/D | N/D | N/D | Não houve 3 exports alternados desse perfil |
| [Não feito] Longo, ~10 min / 30 partes | N/D | N/D | N/D | Não executado; write UNKNOWN não foi testado neste perfil |
| [Executado] Controle atual, 200 s com vídeo | clique→arquivo mediana 168.797,2359 ms; mín. 168.667,292 ms; máx. 168.953,73119999925 ms | mediana 928,703; lista 937,892 / 928,703 / 914,218 CPU-s | corridas e bytes evitáveis em 6.000 quadros N/D nesta bateria | 3 execuções sem diagnóstico; bateria B1, não o A/B F2 completo |

- [Executado] Em amostra diferente de 40 s usada em D1, houve 320 quadros únicos de 1.200, 880 repetidos, 11.023.257.600 B evitáveis de 14.929.920.000 B (73,8333333333%). Essa amostra não substitui F2 de 200 s.
- [Lido] A rodada 1.2 havia medido 72,5% / 68,52 GB evitáveis no corte de 200 s. É evidência histórica em outro snapshot/protocolo, não resultado F2 da rodada 1.4.
- [Executado] A rodada 1.3 não reproduziu write UNKNOWN em 5 exports diagnósticos de 6.000 quadros. [Não feito] A rodada 1.4 não fez export de ~10 min; portanto não há conclusão sobre o perfil longo.
