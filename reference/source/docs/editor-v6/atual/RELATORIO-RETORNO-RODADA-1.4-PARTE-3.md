# Relatório da rodada 1.4 — Parte 3

## 5. Fase B — para onde vão os ~169 s

### Método, origem e relógios

- [Executado] B1 foi uma bateria de 3 pares A/B/A/B/A/B (6 exports) do corte de 200 s / 6.000 quadros. A = GACHA_EDITOR_V6_PHASE2_DIAGNOSTICS desligada; B = ligada. Projeto e preset eram cópias verificadas; cada saída passou com 6.000 quadros, 10 partes e áudio.
- [Lido] Runner: scripts/editor-v6/benchmark-project-export.cjs. Relatórios completos: out/editor-v6-stress/runs/round14-r{1,2,3}-{off,on}/stress-export-validation.json; monitores: out/editor-v6-stress/round14-monitor/r{1,2,3}-{off,on}.process-monitor.json.
- [Não feito] Os argumentos exatos de CLI não foram persistidos nos JSONs; caminho e settings do runner estão identificados, mas reconstituir uma linha de comando não armazenada seria suposição. Commits do método: b273f0f3 e ad85912a; fonte do relatório em ad85912a8089f2cf41ba9264558f3129432610b0.
- [Lido] clickToValidatedWallMs começa no comando UI e termina com status final/arquivo publicado. mainExportWallMs mede o job depois do preparo prévio. O harness externo inicia antes do clique, mas não faz uma validação extra depois do job; não há tempo de ffprobe pós-export separado.

| Execução | Diagnóstico | Clique→arquivo (ms) | Job (ms) | Espera antes do job (ms) | CPU total (CPU-s) | Parede externa do harness (s) |
|---|---|---:|---:|---:|---:|---:|
| [Executado] r1-off | desligado | 168.797,2359 | 153.118,1359 | 15.679,1 | 937,892 | 184,489 |
| [Executado] r1-on | ligado | 170.681,14870000037 | 155.173,7487 | 15.507,4 | 927,204 | 191,746 |
| [Executado] r2-off | desligado | 168.953,73119999925 | 153.676,5312 | 15.277,199999999255 | 928,703 | 183,982 |
| [Executado] r2-on | ligado | 169.980,13950000075 | 154.773,8395 | 15.206,300000000745 | 921,562 | 187,797 |
| [Executado] r3-off | desligado | 168.667,292 | 153.353,792 | 15.313,5 | 914,218 | 182,899 |
| [Executado] r3-on | ligado | 170.804,20529999927 | 155.538,00530000002 | 15.266,199999999255 | 922,906 | 186,815 |

- [Executado] Mediana clique→arquivo: off 168.797,2359 ms; on 170.681,14870000037 ms; diferença +1,1160803611244052%. Mediana do job: off 153.353,792 ms; on 155.173,7487 ms; diferença +1,1867699365399442%. CPU mediana: off 928,703; on 922,906 CPU-s; diferença −0,6242038628065272%.
- [Executado] Mediana do relógio externo do harness off: 183,982 s. A diferença de 15,1847641 s para o clique→arquivo mediano inclui preparação até o clique; não é validação posterior do MP4.
- [Executado] Diagnóstico ligado ficou 1,8839123 s mais lento na mediana clique→arquivo (1,1160803611%). Com apenas 3 pares, sem mudança de CPU equivalente, isso não prova overhead do coletor; classificado como inconclusivo e coleta permanece opt-in.

### B1. Etapas de parede

- [Executado] Valores a seguir são medianas das 3 execuções com diagnóstico ligado. Os relatórios individuais preservam tempo total por execução; o resumo final não preserva todas as divisões de cada etapa em cada repetição.

| Etapa | Parede mediana (ms) | Mín./máx. entre repetições |
|---|---:|---|
| [Executado] Preparo antes do job (inclui cabelo) | 15.266,199999999255 | N/D por repetição nesta tabela |
| [Executado] Cabelo, dentro do preparo acima | 13.840,900000000373 | 13.795 / 14.230,400000000373 |
| [Executado] Preparo de movimento | 31.577,95 | N/D por repetição nesta tabela |
| [Executado] Probe do encoder | 108,43 | N/D por repetição nesta tabela |
| [Executado] Setup e preparação de personagens | 4,09 combinados | setup 2,41; personagens 1,68 |
| [Executado] Render total | 119.471,86 | N/D por repetição nesta tabela |
| [Executado] Finalização (mux/validação/publicação conforme relatório) | 3.550,66 | N/D por repetição nesta tabela |
| [Executado] Limpeza isolada | N/D | Não há cronômetro individual; erros de limpeza 0 |

- [Executado] As 10 partes têm medianas de parede, em ms: parte 0 31.312,4; 1 32.829,6; 2 37.955,2; 3 37.664,9; 4 30.657,9; 5 40.649,3; 6 41.826,2; 7 41.757,4; 8 28.161,9; 9 23.228,6.
- [Não feito] Parede exata por worker, workerId e divisão individual por parte para cada uma das 3 repetições: N/D, pois o resumo agrega as partes e não identifica os workers.
- [Lido] Finalização é feita em exportFinalization.ts:131–157; inclui mux, sonda de pacotes, decodificação de emendas e invariantes. O runner publica depois de validar e aguarda limpeza em finally.

### B2. CPU e memória

| Papel (mediana dos jobs com diagnóstico) | CPU-s | Fração de 922,906 CPU-s | Maior RSS de processo individual (B) |
|---|---:|---:|---:|
| [Executado] FFmpeg | 524,641 | 56,8466% | 411.140.096 |
| [Executado] Renderers | 153,188 | 16,5984% | 2.298.515.456 |
| [Executado] Electron main | 135,906 | 14,7259% | 4.252.516.352 |
| [Executado] Processo GPU | 85,656 | 9,2811% | 1.273.466.880 |
| [Executado] Outros filhos | 14,344 | 1,5542% | 89.169.920 |
| [Executado] Node do harness | 8,359 | 0,9057% | 83.693.568 |
| [Executado] Utility | 0,781 | 0,0846% | 69.042.176 |

| Etapa | Parede mediana (s) | CPU mediana (CPU-s) | Threads lógicas médias ocupadas | CPU por papel (CPU-s) |
|---|---:|---:|---:|---|
| [Executado] Movimento | 31,578 | 54,578 | 1,728 | renderer 35,047; GPU 13,786; main 5,534; utility 0,104 |
| [Executado] Render | 119,472 | 830,080 | 6,946 | FFmpeg 531,656; main 120,244; renderer export 83,974; GPU 69,146; renderer harness 24,799; utility 0,489 |
| [Executado] Finalização | 3,551 | 0,298 | 0,084 | main 0,243; GPU 0,046; renderer harness 0,006; demais 0 |

- [Executado] RSS por fase é soma amostrada dos processos de cada papel a cada ~1 s; papéis podem atingir máximo em instantes diferentes. Preparo: main 1.481.555.968 B, GPU 507.707.392 B, renderer harness 2.772.676.608 B, utility 60.198.912 B. Render: main 4.310.765.568 B, GPU 1.280.221.184 B, renderer harness 1.083.940.864 B, FFmpeg 998.281.216 B, renderer export 7.113.674.752 B, utility 69.042.176 B. Finalização: main 1.691.377.664 B, GPU 577.212.416 B, renderer harness 646.602.752 B, FFmpeg 7.364.608 B, utility 68.677.632 B.
- [Não feito] CPU-s e RSS de cada FFmpeg/renderer numerados separadamente por worker e por cada repetição: N/D; o JSON agrupa parte dos processos por papel. CPU por fase é soma de trabalho, não tempo de parede.

### B3/B4. Sobreposição e orçamento

- [Executado] Eficiência calculada com tetos laboratoriais de C3 e C2: E = (61,65128 s + 56,831574 s) / 119,47186 s = 0,991721849814676. Numerador é soma dos tetos isolados; denominador é parede real do render. E próximo de 1 é compatível com quase nenhuma sobreposição útil, mas não identifica sozinho a causa de cada espera.
- [Executado] Soma de medianas do preparo pré-job e movimento: 15.266,199999999255 + 31.577,95 = 46.844,149999999255 ms. Render 119.471,86 ms; finalização 3.550,66 ms. São medianas separadas, por isso a soma não precisa coincidir com uma execução individual.
- [Suposição] Um orçamento ilustrativo para 90 s é preparo 25 s (redução 21.844,149999999255 ms), render 60 s (redução 59.471,86 ms) e finalização até 5 s. Esse alvo exige reduzir as duas etapas grandes; nenhuma medição demonstra que tais cortes são realizáveis.

## 6. Fase P — preparo global

- [Executado] Cabelo: 13.840,900000000373 ms de parede (mín. 13.795 ms, máx. 14.230,400000000373 ms). Contadores internos que podem se sobrepor: prepareCharacterRenderers 5.590,900000002235 ms; renderHairlessFaceTarget 6.508,100000014529 ms; measureFaceModeCrop 6.775,0999999996275 ms; serializeFaceSurface 2.694,600000023842 ms; prepareHairLayers 521,3000000007451 ms.
- [Executado] Movimento: parede mediana 31.576,6597 ms; rig 18.477,900000002235 ms; geometria de endpoints 12.773,200000012293 ms; detecção de crop 16.557,30000001937 ms; IPC round-trip agregado 51.738,70500000002 ms. Esses contadores internos somam trabalho e podem se sobrepor.
- [Executado] Boca: 36 atlas; preparação 71.925,1964 ms; bake 81.196,80000000633 ms; espera de fila 43.226,82599999998 ms. São medidas agregadas, sobrepostas entre as partes, não parede sequencial.
- [Executado] Startup somado nas 10 partes: 35.102,38 ms, incluindo prontidão pós-navegação 32.745,66 ms; criação de janela 112,09 ms; navegação 2.230,88 ms; snapshots 29,22 ms. Preparação de assets somada nas partes: 20.913,7 ms; valores já dentro do render, não adicionar ao total.
- [Executado] Projeto, manifesto e preset foram idênticos nas execuções; identidade no nível de arquivo/manifesto 100%.
- [Não feito] Fração de operações/subetapas com entradas idênticas: N/D, pois não há hash por operação. Decode, normalização individual de assets e fontes também N/D porque assetPreparation agrega.
- [Lido] exportRunner.ts:142 aguarda prepareEditorV6ExportReadiness antes de iniciar encoder/render; exportReadiness.ts:97 espera as transições preparadas. O agendamento de partes acontece depois dessa barreira em exportAttemptRenderer.ts.
- [Executado] Número que decidiu P: preparo pré-job + movimento = 46.844,149999999255 ms, acima do gatilho de 30 s/15%; P foi medida. Teto aritmético bruto de sobreposição seria esse tempo todo, mas ganho seguro N/D sem separar dependências por transição.
- [Suposição] Abrir janelas antes do bake poderia esconder parte dos 35.102,38 ms de startup; não há evidência de economia segura de 10 s. P3 ficou inconclusiva e não gerou alteração.
