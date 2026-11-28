# Dados brutos — rodada 1.2

[Executado] Evidências de medição e inspeção utilizadas pelo relatório. Os valores são transcritos sem arredondamento quando os arquivos-fonte os preservam. Alguns arquivos completos de execução permanecem em `out/editor-v6-stress/runs/` (diretório ignorado localmente); esta síntese torna o conteúdo essencial revisável.

## Execuções de controle de 200 s

[Executado] Fonte: `out/editor-v6-stress/runs/phase2-control-{1c,2,3}-20261121/stress-export-validation.json`.

```json
[
  {"id":"phase2-control-1c-20261121","wallMs":169370.14030000038,"durationFrames":6000,"durationSeconds":200,"fps":"30/1","passed":true},
  {"id":"phase2-control-2-20261121","wallMs":169435.01230000038,"durationFrames":6000,"durationSeconds":200,"fps":"30/1","passed":true},
  {"id":"phase2-control-3-20261121","wallMs":170353.00549999927,"durationFrames":6000,"durationSeconds":200,"fps":"30/1","passed":true}
]
```

[Executado] Ordenação: mínimo `169370.14030000038 ms`; mediana `169435.01230000038 ms`; máximo `170353.00549999927 ms`; amplitude `982.86519999889 ms`; amplitude / mediana × 100 = percentual exato expresso pela fração `(170353.00549999927-169370.14030000038)/169435.01230000038*100`. A interação humana com seletor de arquivo não está incluída; harness começou com saída isolada pré-selecionada.

## Diagnóstico 6.000 quadros

[Executado] Fonte: `out/editor-v6-stress/runs/phase2-diagnostics-full2-20261121/stress-export-validation.json` e `docs/editor-v6/atual/EXECUCAO-1.2.md`, seção 2A. Perfil: 6.000 quadros, 200 s, 1920×1080, 30/1, 4 workers, 10 trechos de 600 quadros. Totais: 1.654 capturas renderizadas, 4.346 quadros reutilizados, 6.000 chamadas de escrita. Bytes brutos `94,556,160,000`; bytes evitáveis estimados mantendo um bitmap por corrida `68,520,038,400`. Percentual é a fração exata `68,520,038,400 / 94,556,160,000 × 100`; não houve otimização aplicada.

| Trecho | Quadros | vídeo | Corridas | média | mediana | máximo | elegíveis | bytes escritos | evitáveis |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 0 | 600 | não | 169 | 3.55 | 2 | 36 | 431 | 4,976,640,000 | 3,574,886,400 |
| 1 | 600 | sim | 151 | 3.974 | 1 | 44 | 449 | 9,953,280,000 | 7,448,371,200 |
| 2 | 600 | sim | 180 | 3.333 | 1 | 32 | 420 | 9,953,280,000 | 6,967,296,000 |
| 3 | 600 | sim | 173 | 3.468 | 1 | 31 | 427 | 9,953,280,000 | 7,083,417,600 |
| 4 | 600 | sim | 127 | 4.724 | 2 | 30 | 473 | 9,953,280,000 | 7,846,502,400 |
| 5 | 600 | sim | 180 | 3.333 | 2 | 37 | 420 | 9,953,280,000 | 6,967,296,000 |
| 6 | 600 | sim | 196 | 3.061 | 1 | 39 | 404 | 9,953,280,000 | 6,701,875,200 |
| 7 | 600 | sim | 160 | 3.75 | 1.5 | 54 | 440 | 9,953,280,000 | 7,299,072,000 |
| 8 | 600 | sim | 141 | 4.255 | 1 | 36 | 459 | 9,953,280,000 | 7,614,259,200 |
| 9 | 600 | sim | 177 | 3.39 | 1 | 53 | 423 | 9,953,280,000 | 7,017,062,400 |

[Executado] Totais com vídeo: 5.400 quadros, 1.485 corridas, 708 corridas repetidas, 3.915 elegíveis, `89,579,520,000` bytes escritos, `64,945,152,000` evitáveis.

## Pipe e processos

[Executado] No diagnóstico, parede total `172725.1939 ms`; união dos intervalos bloqueados de pipe `79154.87859999976 ms`; união bloqueada por quadros repetidos `69453.4143999998 ms`. União / parede = `69453.4143999998 / 172725.1939 × 100`. Isso é parede de intervalos unidos, não soma de bloqueios por worker. Tempo de CPU/ocupação por worker e por etapa não foi persistido.

[Executado] Picos de CPU percentuais por amostras: FFmpeg `557.1075883575884%`; renderer de export `207.07831325301206%`; processo principal `142.68602029312288%`. Não representam duração de CPU nem média. O texto da execução 1.2 também registra outra coleta como `815.9%` para pico FFmpeg; metodologia/coleta correspondente não foi localizada, então esse valor não é consolidado neste relatório.

## Perfis de interface

[Executado] `heavy-memo-on-phase2-ui-profiler-60s.json`: duração medida `60042.2 ms`; RAF `60`; DOM `29.98`; p95 frame `16.8 ms`; gaps `[]`. Contagens Profiler: page `3611`, scene `3603`, timeline `1811`, surface `1803`, playback-audio `1803`, tool-rail `3`, export-panel `3`. Média por rota em ms: page `.83`, scene `.29`, timeline `1.06`, surface `.33`, audio `.02`, rail `1.9`, export `.2`. Contagem inclui commits descendentes e não equivale a commits próprios de filho.

[Executado] Drag `medium-memo-on-phase5-toolrail-after.json`: duração `30079 ms`, movimentos `548`; trilho pós `554` notificações e `.02 ms` medidos. Registro prévio no relatório de execução: `534` notificações, `1.05 ms`. O harness não fornece atribuição suficiente para taxa de commits desnecessários ou de cada filho direto; essa porcentagem é N/D.

## Índices e WebCodecs

[Executado] Fixture em `tests/editor-v6/editorV6Scene.test.ts`: quatro edições (mover bloco, pose, fundo, adicionar áudio); índices background-clips e video-clips reconstruídos `4` vezes cada. Não testou balão vinculado nem índice de movimento.

[Executado] Spike `scripts/editor-v6/webcodecs-capability-spike.cjs`: `avc1.64001f`, preferências `prefer-hardware` e `prefer-software`, 60 quadros 320×180 por execução, bytes de saída `249997` e `38045`, sem erros. Não identifica encoder realmente usado.

## Estatísticas do intervalo Git

[Executado] Saída sem edição em `RODADA-1.2-GIT-DIFF-STAT.txt`: 155 arquivos; 5,098 inserções; 17,288 remoções.

## Trechos de produção

[Executado] Os arquivos `RODADA-1.2-TRECHO-*.txt` preservam os primeiros 40 linhas dos três arquivos de produção mais alterados por inserções no intervalo: `exportPartRenderer.ts`, `EditorV6Page.tsx` e `exportFramePipeline.ts`. Em cada trecho foi mantida a ordem original; não é um patch.


