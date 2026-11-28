# Relatório da rodada 1.4 — Parte 10

## 18. Dados brutos — resumos e alterações de produção

- [Executado] Os JSON abaixo resumem campos lidos sem recalcular das execuções originais. Os arquivos originais, seus tamanhos e SHA-256 estão na Parte 9. Os JSONL C4 mais abaixo são cópias literais das linhas de série preservadas em out/.

### B1. Seis jobs do A/B de diagnóstico

    [Executado] [
      {"run":"r1-off","passed":true,"frames":6000,"parts":10,"encoder":"libopenh264","clickToValidatedWallMs":168797.23589999962,"mainExportWallMs":153118.1359,"cpuSeconds":937.892},
      {"run":"r1-on","passed":true,"frames":6000,"parts":10,"encoder":"libopenh264","clickToValidatedWallMs":170681.14870000037,"mainExportWallMs":155173.7487,"cpuSeconds":927.204},
      {"run":"r2-off","passed":true,"frames":6000,"parts":10,"encoder":"libopenh264","clickToValidatedWallMs":168953.73119999925,"mainExportWallMs":153676.5312,"cpuSeconds":928.703},
      {"run":"r2-on","passed":true,"frames":6000,"parts":10,"encoder":"libopenh264","clickToValidatedWallMs":169980.13950000075,"mainExportWallMs":154773.8395,"cpuSeconds":921.562},
      {"run":"r3-off","passed":true,"frames":6000,"parts":10,"encoder":"libopenh264","clickToValidatedWallMs":168667.292,"mainExportWallMs":153353.792,"cpuSeconds":914.218},
      {"run":"r3-on","passed":true,"frames":6000,"parts":10,"encoder":"libopenh264","clickToValidatedWallMs":170804.20529999927,"mainExportWallMs":155538.00530000002,"cpuSeconds":922.906}
    ]

### A2. FFmpeg antigo e empacotado

    [Executado] [
      {"run":"A1","binaryArm":"PATH FFmpeg 8.1.2","selectedEncoder":"libx264","clickToValidatedWallMs":184155.7579,"frames":6000,"passed":true},
      {"run":"B1","binaryArm":"packaged FFmpeg 8.1.3","selectedEncoder":"libopenh264","clickToValidatedWallMs":174742.4552,"frames":6000,"passed":true},
      {"run":"A2","binaryArm":"PATH FFmpeg 8.1.2","selectedEncoder":"libx264","clickToValidatedWallMs":166434.5047,"frames":6000,"passed":true},
      {"run":"B2","binaryArm":"packaged FFmpeg 8.1.3","selectedEncoder":"libopenh264","clickToValidatedWallMs":168539.7836,"frames":6000,"passed":true},
      {"run":"A3","binaryArm":"PATH FFmpeg 8.1.2","selectedEncoder":"libx264","clickToValidatedWallMs":166016.6709,"frames":6000,"passed":true},
      {"run":"B3","binaryArm":"packaged FFmpeg 8.1.3","selectedEncoder":"libopenh264","clickToValidatedWallMs":167332.6185,"frames":6000,"passed":true}
    ]

- [Lido] Os reports A2 não guardam caminho absoluto do executável por job. Os braços acima reproduzem labels e encoders observados, não demonstram um teste isolado de versão.

### D0, D1 e D2. Repetições de imagem e transporte

    [Executado] D0 [
      {"run":1,"frames":600,"durationSeconds":20,"wallSeconds":123.7467499,"sha256":"37e48ec1eb69639efaead8278bc9d7b3a5fbdc6c0ccf89e32df228d85d4ae2bf","differentFramesVsRun1":0},
      {"run":2,"frames":600,"durationSeconds":20,"wallSeconds":261.3031226,"sha256":"647a42a925bb3aaf15947667f21d553d11c7f4b19d1c0602f5b128eb74ea331c","differentFramesVsRun1":1,"differentPixels":18,"maxDeltaPerChannel":1,"bbox":"x=260..493,y=1782..2096"},
      {"run":3,"frames":600,"durationSeconds":20,"wallSeconds":298.3207953,"sha256":"37e48ec1eb69639efaead8278bc9d7b3a5fbdc6c0ccf89e32df228d85d4ae2bf","differentFramesVsRun1":0}
    ]

    [Executado] D1 [
      {"arm":"CFR1","frames":1200,"durationSeconds":40,"wallSeconds":null,"decodedDifferentFrames":0,"sha256":"3de78fd311da1be6483d0996266c26f428e9402ef2c82a6f170034a3037ce726"},
      {"arm":"NUT1","frames":1200,"durationSeconds":40,"wallSeconds":15.002,"decodedDifferentFramesVsCFR1":0,"sha256":"3de78fd311da1be6483d0996266c26f428e9402ef2c82a6f170034a3037ce726"},
      {"arm":"CFR2","frames":1200,"durationSeconds":40,"wallSeconds":43.589,"decodedDifferentFramesVsCFR1":0,"sha256":"3de78fd311da1be6483d0996266c26f428e9402ef2c82a6f170034a3037ce726"},
      {"arm":"NUT2","frames":1200,"durationSeconds":40,"wallSeconds":14.889,"decodedDifferentFramesVsCFR2":0,"sha256":"3de78fd311da1be6483d0996266c26f428e9402ef2c82a6f170034a3037ce726"}
    ]

    [Executado] D2 [
      {"run":"CFR1","wallMs":40390.5231,"cpuSeconds":124.967689,"frames":1200,"fps":"30/1","durationSeconds":40,"driftMs":0},
      {"run":"NUT1","wallMs":39710.9417,"cpuSeconds":125.869292,"frames":1200,"fps":"30/1","durationSeconds":40,"driftMs":0},
      {"run":"CFR2","wallMs":40588.7562,"cpuSeconds":131.378412,"frames":1200,"fps":"30/1","durationSeconds":40,"driftMs":0},
      {"run":"NUT2","wallMs":38849.1143,"cpuSeconds":116.992357,"frames":1200,"fps":"30/1","durationSeconds":40,"driftMs":0,"qualityOutlier":true},
      {"run":"CFR3","wallMs":39947.2764,"cpuSeconds":123.209163,"frames":1200,"fps":"30/1","durationSeconds":40,"driftMs":0},
      {"run":"NUT3","wallMs":39065.2229,"cpuSeconds":117.582763,"frames":1200,"fps":"30/1","durationSeconds":40,"driftMs":0}
    ]

### C4. Série literal dos monitores

- [Executado] Os blocos seguintes copiam linha a linha os arquivos round14-monitor/c4-100s-series.jsonl (9 linhas) e c4-200s-series.jsonl (6 linhas). Esses relatórios incluem cada repetição, parede, CPU-s por papel, RSS, encoder, saída, limpeza e validação.

#### round14-monitor/c4-100s-series.jsonl
    {"label":"c4-100s-w2-r1","stage":"100s","repetition":1,"workers":2,"startedAtUtc":"2026-11-23T09:25:51.6591541+00:00","endedAtUtc":"2026-11-23T09:27:43.9988791+00:00","durationSeconds":100,"frames":3000,"passed":true,"processTreeWallSeconds":112.34,"mainExportWallMs":85584.3462,"clickToValidatedWallMs":97626.94619999776,"exportMilliseconds":85437.26569999999,"cpuSeconds":408.328,"cpuSecondsByRole":[{"role":"ffmpeg","processes":7,"cpuSeconds":208.75,"peakRssBytes":239783936},{"role":"renderer","processes":12,"cpuSeconds":76.781,"peakRssBytes":2413035520},{"role":"harness-node","processes":1,"cpuSeconds":8.469,"peakRssBytes":83103744},{"role":"other-child","processes":10,"cpuSeconds":6.922,"peakRssBytes":89845760},{"role":"utility-process","processes":1,"cpuSeconds":0.703,"peakRssBytes":65261568},{"role":"gpu-process","processes":1,"cpuSeconds":40.812,"peakRssBytes":852066304},{"role":"electron-main","processes":1,"cpuSeconds":65.891,"peakRssBytes":2119421952}],"partCount":6,"audioOutput":true,"audioClips":3,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54732959744,"processSamples":88,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-100s-w2-r1.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-100s-w2-r1\\stress-export-validation.json","processExitCode":null,"validationEvidence":"report passed=true; ffprobe: 3000 frames/100.000000 s; completion log present; work copy cleaned; external process exit code N/D","reclassificationReason":"Runner-only check returned null for Process.ExitCode after the benchmark emitted successful report. MP4 validation and cleanup succeeded; no product failure."}
    {"label":"c4-100s-w3-r1","stage":"100s","repetition":1,"workers":3,"startedAtUtc":"2026-11-23T09:32:55.5109743+00:00","endedAtUtc":"2026-11-23T09:34:42.0747857+00:00","durationSeconds":100,"frames":3000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":106.564,"mainExportWallMs":79744.428,"clickToValidatedWallMs":91221.72800000074,"exportMilliseconds":79676.97260000001,"cpuSeconds":420.392,"cpuSecondsByRole":[{"role":"ffmpeg","processes":7,"cpuSeconds":211.766,"peakRssBytes":220848128},{"role":"renderer","processes":12,"cpuSeconds":79.719,"peakRssBytes":2215038976},{"role":"other-child","processes":10,"cpuSeconds":7.969,"peakRssBytes":89968640},{"role":"electron-main","processes":1,"cpuSeconds":68.438,"peakRssBytes":2389860352},{"role":"gpu-process","processes":1,"cpuSeconds":42.891,"peakRssBytes":1018413056},{"role":"harness-node","processes":1,"cpuSeconds":8.984,"peakRssBytes":83189760},{"role":"utility-process","processes":1,"cpuSeconds":0.625,"peakRssBytes":65294336}],"partCount":6,"audioOutput":true,"audioClips":3,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54725001216,"processSamples":81,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-100s-w3-r1.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-100s-w3-r1\\stress-export-validation.json"}
    {"label":"c4-100s-w4-r1","stage":"100s","repetition":1,"workers":4,"startedAtUtc":"2026-11-23T09:34:42.2876216+00:00","endedAtUtc":"2026-11-23T09:36:35.8431989+00:00","durationSeconds":100,"frames":3000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":113.556,"mainExportWallMs":80634.0016,"clickToValidatedWallMs":91683.10159999777,"exportMilliseconds":80537.5361,"cpuSeconds":423.219,"cpuSecondsByRole":[{"role":"other-child","processes":10,"cpuSeconds":8.031,"peakRssBytes":89153536},{"role":"renderer","processes":12,"cpuSeconds":80.844,"peakRssBytes":2078887936},{"role":"harness-node","processes":1,"cpuSeconds":10.219,"peakRssBytes":83304448},{"role":"ffmpeg","processes":7,"cpuSeconds":212.422,"peakRssBytes":262524928},{"role":"gpu-process","processes":1,"cpuSeconds":42.922,"peakRssBytes":1242198016},{"role":"utility-process","processes":1,"cpuSeconds":0.484,"peakRssBytes":65171456},{"role":"electron-main","processes":1,"cpuSeconds":68.297,"peakRssBytes":2038427648}],"partCount":6,"audioOutput":true,"audioClips":3,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54495477760,"processSamples":88,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-100s-w4-r1.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-100s-w4-r1\\stress-export-validation.json"}
    {"label":"c4-100s-w2-r2","stage":"100s","repetition":2,"workers":2,"startedAtUtc":"2026-11-23T09:36:35.9561964+00:00","endedAtUtc":"2026-11-23T09:38:27.2094827+00:00","durationSeconds":100,"frames":3000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":111.253,"mainExportWallMs":81129.48550000001,"clickToValidatedWallMs":92179.58549999777,"exportMilliseconds":80878.33,"cpuSeconds":395.14,"cpuSecondsByRole":[{"role":"renderer","processes":12,"cpuSeconds":72.328,"peakRssBytes":2002509824},{"role":"other-child","processes":10,"cpuSeconds":6.781,"peakRssBytes":89923584},{"role":"ffmpeg","processes":7,"cpuSeconds":204.125,"peakRssBytes":261734400},{"role":"harness-node","processes":1,"cpuSeconds":8.016,"peakRssBytes":83939328},{"role":"electron-main","processes":1,"cpuSeconds":64.062,"peakRssBytes":2678210560},{"role":"utility-process","processes":1,"cpuSeconds":0.672,"peakRssBytes":65110016},{"role":"gpu-process","processes":1,"cpuSeconds":39.156,"peakRssBytes":916066304}],"partCount":6,"audioOutput":true,"audioClips":3,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54488485888,"processSamples":89,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-100s-w2-r2.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-100s-w2-r2\\stress-export-validation.json"}
    {"label":"c4-100s-w3-r2","stage":"100s","repetition":2,"workers":3,"startedAtUtc":"2026-11-23T09:38:27.3501079+00:00","endedAtUtc":"2026-11-23T09:40:09.9995333+00:00","durationSeconds":100,"frames":3000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":102.649,"mainExportWallMs":77650.0981,"clickToValidatedWallMs":88610.99810000224,"exportMilliseconds":77695.9849,"cpuSeconds":422.764,"cpuSecondsByRole":[{"role":"gpu-process","processes":1,"cpuSeconds":43.312,"peakRssBytes":1011232768},{"role":"renderer","processes":12,"cpuSeconds":79.781,"peakRssBytes":1996255232},{"role":"other-child","processes":10,"cpuSeconds":7.672,"peakRssBytes":91242496},{"role":"ffmpeg","processes":7,"cpuSeconds":214.953,"peakRssBytes":226033664},{"role":"utility-process","processes":1,"cpuSeconds":0.703,"peakRssBytes":65007616},{"role":"electron-main","processes":1,"cpuSeconds":67.781,"peakRssBytes":2898006016},{"role":"harness-node","processes":1,"cpuSeconds":8.562,"peakRssBytes":83968000}],"partCount":6,"audioOutput":true,"audioClips":3,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54484475904,"processSamples":78,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-100s-w3-r2.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-100s-w3-r2\\stress-export-validation.json"}
    {"label":"c4-100s-w4-r2","stage":"100s","repetition":2,"workers":4,"startedAtUtc":"2026-11-23T09:40:10.1009109+00:00","endedAtUtc":"2026-11-23T09:41:58.7126521+00:00","durationSeconds":100,"frames":3000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":108.612,"mainExportWallMs":80631.26920000001,"clickToValidatedWallMs":91936.36919999777,"exportMilliseconds":80677.8707,"cpuSeconds":427.828,"cpuSecondsByRole":[{"role":"renderer","processes":12,"cpuSeconds":80.578,"peakRssBytes":1901084672},{"role":"utility-process","processes":1,"cpuSeconds":0.656,"peakRssBytes":64995328},{"role":"other-child","processes":10,"cpuSeconds":8.25,"peakRssBytes":90337280},{"role":"ffmpeg","processes":7,"cpuSeconds":218.375,"peakRssBytes":233873408},{"role":"harness-node","processes":1,"cpuSeconds":7.562,"peakRssBytes":83496960},{"role":"gpu-process","processes":1,"cpuSeconds":44.469,"peakRssBytes":1218822144},{"role":"electron-main","processes":1,"cpuSeconds":67.938,"peakRssBytes":2685870080}],"partCount":6,"audioOutput":true,"audioClips":3,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54488023040,"processSamples":83,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-100s-w4-r2.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-100s-w4-r2\\stress-export-validation.json"}
    {"label":"c4-100s-w2-r3","stage":"100s","repetition":3,"workers":2,"startedAtUtc":"2026-11-23T09:41:58.8324575+00:00","endedAtUtc":"2026-11-23T09:43:52.3241083+00:00","durationSeconds":100,"frames":3000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":113.492,"mainExportWallMs":81547.30320000001,"clickToValidatedWallMs":92999.80320000001,"exportMilliseconds":81586.5793,"cpuSeconds":396.515,"cpuSecondsByRole":[{"role":"renderer","processes":12,"cpuSeconds":72.859,"peakRssBytes":1998671872},{"role":"ffmpeg","processes":8,"cpuSeconds":207.359,"peakRssBytes":228462592},{"role":"other-child","processes":10,"cpuSeconds":7.062,"peakRssBytes":89206784},{"role":"utility-process","processes":1,"cpuSeconds":0.531,"peakRssBytes":65155072},{"role":"gpu-process","processes":1,"cpuSeconds":38.891,"peakRssBytes":900452352},{"role":"electron-main","processes":1,"cpuSeconds":60.672,"peakRssBytes":2723393536},{"role":"harness-node","processes":1,"cpuSeconds":9.141,"peakRssBytes":83308544}],"partCount":6,"audioOutput":true,"audioClips":3,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54489407488,"processSamples":90,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-100s-w2-r3.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-100s-w2-r3\\stress-export-validation.json"}
    {"label":"c4-100s-w3-r3","stage":"100s","repetition":3,"workers":3,"startedAtUtc":"2026-11-23T09:43:52.4466107+00:00","endedAtUtc":"2026-11-23T09:45:38.5120177+00:00","durationSeconds":100,"frames":3000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":106.065,"mainExportWallMs":78070.48169999999,"clickToValidatedWallMs":89296.8816999985,"exportMilliseconds":78088.5796,"cpuSeconds":425.218,"cpuSecondsByRole":[{"role":"other-child","processes":10,"cpuSeconds":7.484,"peakRssBytes":89653248},{"role":"renderer","processes":12,"cpuSeconds":81.094,"peakRssBytes":1894158336},{"role":"gpu-process","processes":1,"cpuSeconds":43.625,"peakRssBytes":1051611136},{"role":"utility-process","processes":1,"cpuSeconds":0.562,"peakRssBytes":65150976},{"role":"harness-node","processes":1,"cpuSeconds":8.125,"peakRssBytes":83218432},{"role":"ffmpeg","processes":7,"cpuSeconds":217.125,"peakRssBytes":210264064},{"role":"electron-main","processes":1,"cpuSeconds":67.203,"peakRssBytes":3635802112}],"partCount":6,"audioOutput":true,"audioClips":3,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54492909568,"processSamples":81,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-100s-w3-r3.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-100s-w3-r3\\stress-export-validation.json"}
    {"label":"c4-100s-w4-r3","stage":"100s","repetition":3,"workers":4,"startedAtUtc":"2026-11-23T09:45:38.6277362+00:00","endedAtUtc":"2026-11-23T09:47:32.1540960+00:00","durationSeconds":100,"frames":3000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":113.526,"mainExportWallMs":77463.24549999999,"clickToValidatedWallMs":89153.94549999924,"exportMilliseconds":77519.4788,"cpuSeconds":418.609,"cpuSecondsByRole":[{"role":"other-child","processes":11,"cpuSeconds":7.953,"peakRssBytes":89346048},{"role":"renderer","processes":12,"cpuSeconds":78.984,"peakRssBytes":1905213440},{"role":"ffmpeg","processes":8,"cpuSeconds":212.922,"peakRssBytes":228622336},{"role":"utility-process","processes":1,"cpuSeconds":0.5,"peakRssBytes":65056768},{"role":"gpu-process","processes":1,"cpuSeconds":42.609,"peakRssBytes":1214107648},{"role":"harness-node","processes":1,"cpuSeconds":8.844,"peakRssBytes":83165184},{"role":"electron-main","processes":1,"cpuSeconds":66.797,"peakRssBytes":2978635776}],"partCount":6,"audioOutput":true,"audioClips":3,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54487285760,"processSamples":89,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-100s-w4-r3.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-100s-w4-r3\\stress-export-validation.json"}

#### round14-monitor/c4-200s-series.jsonl

    {"label":"c4-200s-w3-r1","stage":"200s","repetition":1,"workers":3,"startedAtUtc":"2026-11-23T09:49:06.2822473+00:00","endedAtUtc":"2026-11-23T09:52:34.1771065+00:00","durationSeconds":200,"frames":6000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":207.895,"mainExportWallMs":171205.1312,"clickToValidatedWallMs":187603.03120000224,"exportMilliseconds":171118.7652,"cpuSeconds":921.109,"cpuSecondsByRole":[{"role":"ffmpeg","processes":11,"cpuSeconds":512.156,"peakRssBytes":346189824},{"role":"renderer","processes":16,"cpuSeconds":156.172,"peakRssBytes":2098515968},{"role":"other-child","processes":14,"cpuSeconds":15.984,"peakRssBytes":88797184},{"role":"gpu-process","processes":1,"cpuSeconds":86.219,"peakRssBytes":1052606464},{"role":"harness-node","processes":1,"cpuSeconds":9.438,"peakRssBytes":83283968},{"role":"utility-process","processes":1,"cpuSeconds":0.812,"peakRssBytes":68829184},{"role":"electron-main","processes":1,"cpuSeconds":140.328,"peakRssBytes":3365367808}],"partCount":10,"audioOutput":true,"audioClips":6,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54492733440,"processSamples":156,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-200s-w3-r1.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-200s-w3-r1\\stress-export-validation.json"}
    {"label":"c4-200s-w4-r1","stage":"200s","repetition":1,"workers":4,"startedAtUtc":"2026-11-23T09:52:34.4068834+00:00","endedAtUtc":"2026-11-23T09:56:00.7057209+00:00","durationSeconds":200,"frames":6000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":206.299,"mainExportWallMs":169676.0988,"clickToValidatedWallMs":186486.1988000015,"exportMilliseconds":169581.513,"cpuSeconds":964.314,"cpuSecondsByRole":[{"role":"renderer","processes":18,"cpuSeconds":167.641,"peakRssBytes":2108391424},{"role":"other-child","processes":14,"cpuSeconds":18.141,"peakRssBytes":89800704},{"role":"ffmpeg","processes":11,"cpuSeconds":538.641,"peakRssBytes":381005824},{"role":"harness-node","processes":1,"cpuSeconds":10.719,"peakRssBytes":83374080},{"role":"gpu-process","processes":1,"cpuSeconds":88.078,"peakRssBytes":1147301888},{"role":"electron-main","processes":1,"cpuSeconds":139.953,"peakRssBytes":2754813952},{"role":"utility-process","processes":1,"cpuSeconds":1.141,"peakRssBytes":66912256}],"partCount":10,"audioOutput":true,"audioClips":6,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54487117824,"processSamples":150,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-200s-w4-r1.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-200s-w4-r1\\stress-export-validation.json"}
    {"label":"c4-200s-w3-r2","stage":"200s","repetition":2,"workers":3,"startedAtUtc":"2026-11-23T09:56:03.0004784+00:00","endedAtUtc":"2026-11-23T09:59:26.1315946+00:00","durationSeconds":200,"frames":6000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":203.131,"mainExportWallMs":168770.13700000002,"clickToValidatedWallMs":184553.2370000015,"exportMilliseconds":168532.5943,"cpuSeconds":921.001,"cpuSecondsByRole":[{"role":"renderer","processes":16,"cpuSeconds":157.531,"peakRssBytes":2071003136},{"role":"utility-process","processes":1,"cpuSeconds":0.938,"peakRssBytes":68935680},{"role":"other-child","processes":15,"cpuSeconds":15.75,"peakRssBytes":89325568},{"role":"ffmpeg","processes":12,"cpuSeconds":517.344,"peakRssBytes":334274560},{"role":"electron-main","processes":1,"cpuSeconds":134.297,"peakRssBytes":2835488768},{"role":"gpu-process","processes":2,"cpuSeconds":85.438,"peakRssBytes":1090334720},{"role":"harness-node","processes":1,"cpuSeconds":9.703,"peakRssBytes":83922944}],"partCount":10,"audioOutput":true,"audioClips":6,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54489317376,"processSamples":153,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-200s-w3-r2.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-200s-w3-r2\\stress-export-validation.json"}
    {"label":"c4-200s-w4-r2","stage":"200s","repetition":2,"workers":4,"startedAtUtc":"2026-11-23T09:59:26.2943124+00:00","endedAtUtc":"2026-11-23T10:02:47.9615619+00:00","durationSeconds":200,"frames":6000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":201.667,"mainExportWallMs":167973.41259999998,"clickToValidatedWallMs":183751.51260000147,"exportMilliseconds":167869.6143,"cpuSeconds":960.827,"cpuSecondsByRole":[{"role":"renderer","processes":18,"cpuSeconds":170.609,"peakRssBytes":2110201856},{"role":"other-child","processes":15,"cpuSeconds":17.203,"peakRssBytes":89296896},{"role":"ffmpeg","processes":13,"cpuSeconds":533.656,"peakRssBytes":363204608},{"role":"gpu-process","processes":1,"cpuSeconds":89.875,"peakRssBytes":1173794816},{"role":"harness-node","processes":1,"cpuSeconds":8.578,"peakRssBytes":83116032},{"role":"electron-main","processes":1,"cpuSeconds":139.953,"peakRssBytes":3059228672},{"role":"utility-process","processes":1,"cpuSeconds":0.953,"peakRssBytes":63447040}],"partCount":10,"audioOutput":true,"audioClips":6,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54483111936,"processSamples":146,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-200s-w4-r2.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-200s-w4-r2\\stress-export-validation.json"}
    {"label":"c4-200s-w3-r3","stage":"200s","repetition":3,"workers":3,"startedAtUtc":"2026-11-23T10:02:48.1251220+00:00","endedAtUtc":"2026-11-23T10:06:18.0287484+00:00","durationSeconds":200,"frames":6000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":209.904,"mainExportWallMs":171821.41379999998,"clickToValidatedWallMs":188108.01380000147,"exportMilliseconds":171673.9847,"cpuSeconds":931,"cpuSecondsByRole":[{"role":"ffmpeg","processes":13,"cpuSeconds":520.469,"peakRssBytes":326393856},{"role":"harness-node","processes":1,"cpuSeconds":9.656,"peakRssBytes":83308544},{"role":"other-child","processes":14,"cpuSeconds":16.156,"peakRssBytes":89690112},{"role":"gpu-process","processes":1,"cpuSeconds":88.344,"peakRssBytes":1136726016},{"role":"renderer","processes":16,"cpuSeconds":158.078,"peakRssBytes":2129547264},{"role":"electron-main","processes":1,"cpuSeconds":137.391,"peakRssBytes":3779448832},{"role":"utility-process","processes":1,"cpuSeconds":0.906,"peakRssBytes":68935680}],"partCount":10,"audioOutput":true,"audioClips":6,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54244298752,"processSamples":157,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-200s-w3-r3.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-200s-w3-r3\\stress-export-validation.json"}
    {"label":"c4-200s-w4-r3","stage":"200s","repetition":3,"workers":4,"startedAtUtc":"2026-11-23T10:06:18.1814614+00:00","endedAtUtc":"2026-11-23T10:09:40.0437882+00:00","durationSeconds":200,"frames":6000,"passed":true,"processExitCode":null,"validationEvidence":"benchmark report passed=true and completion log references stress-export-validation.json","processTreeWallSeconds":201.862,"mainExportWallMs":168223.5476,"clickToValidatedWallMs":184655.4475999985,"exportMilliseconds":168114.3695,"cpuSeconds":952.655,"cpuSecondsByRole":[{"role":"ffmpeg","processes":11,"cpuSeconds":533.859,"peakRssBytes":385888256},{"role":"renderer","processes":16,"cpuSeconds":161.75,"peakRssBytes":2134134784},{"role":"other-child","processes":14,"cpuSeconds":18,"peakRssBytes":88530944},{"role":"electron-main","processes":1,"cpuSeconds":139.312,"peakRssBytes":2945290240},{"role":"harness-node","processes":1,"cpuSeconds":9.375,"peakRssBytes":83320832},{"role":"utility-process","processes":1,"cpuSeconds":0.625,"peakRssBytes":67178496},{"role":"gpu-process","processes":1,"cpuSeconds":89.734,"peakRssBytes":1176453120}],"partCount":10,"audioOutput":true,"audioClips":6,"selectedEncoder":"libopenh264","cleanupErrors":[],"freeSpaceBytesAtStart":54246924288,"processSamples":146,"monitorPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\round14-monitor\\c4-200s-w4-r3.process-monitor.json","reportPath":"C:\\TRABALHO 2\\OUTROS\\GACHA EM C++\\out\\editor-v6-stress\\runs\\round14-c4-200s-w4-r3\\stress-export-validation.json"}

### Diff completo do intervalo

- [Executado] Saída literal resumida de git diff --stat 860b8da6..HEAD:
     docs/editor-v6/atual/EXECUCAO-1.3.md               |   16 +-
     docs/editor-v6/atual/EXECUCAO-1.4.md               |  239 +++
     docs/editor-v6/atual/EXPERIMENTOS.md               |   58 +
     docs/editor-v6/atual/README.md                     |    5 +
     .../atual/RELATORIO-RETORNO-RODADA-1.3.md          |  201 ++-
     docs/editor-v6/atual/RODADA-1.4-PLANO.md           |  250 ++++
     .../A1-stress-export-validation.json               | 1528 ++++++++++++++++++++
     .../A2-stress-export-validation.json               | 1528 ++++++++++++++++++++
     .../A3-stress-export-validation.json               | 1528 ++++++++++++++++++++
     .../B1-stress-export-validation.json               | 1528 ++++++++++++++++++++
     .../B2-stress-export-validation.json               | 1528 ++++++++++++++++++++
     .../B3-stress-export-validation.json               | 1528 ++++++++++++++++++++
     .../atual/dados/RODADA-1.3-D3-40s/SHA256SUMS.txt   |    8 +
     .../git-diff-stat-2e928956-to-860b8da6.txt         |   62 +
     .../RODADA-1.3-D3-40s/round13-d3-40s-summary.json  |  360 +++++
     electron/domains/editorV6/exportFinalization.ts    |   47 +-
     electron/domains/editorV6/exportPartRenderer.ts    |   27 +-
     electron/domains/editorV6/exportReport.ts          |    2 +
     electron/domains/editorV6/exportRunner.ts          |    4 +-
     electron/domains/editorV6/pipeRawCaptureWindow.ts  |   41 +
     electron/main.ts                                   |   12 +-
     package.json                                       |    1 +
     scripts/editor-v6/benchmark-project-export.cjs     |    6 +-
     scripts/editor-v6/check-golden-export.cjs          |   61 +
     .../EditorV6SelectedElementPropertyPanel.tsx       |    3 +-
     .../src/features/editorV6/SceneSurface.tsx         |    7 +-
     .../src/features/editorV6/SceneTextContent.tsx     |  153 +-
     .../features/editorV6/editorV6NativeFramePlan.tsx  |    9 +-
     .../editorV6/editorV6TextElementCommand.ts         |    1 +
     .../src/features/editorV6/sceneLayerMemo.ts        |   10 +-
     .../src/features/editorV6/sceneTextLayout.ts       |   53 +-
     .../src/features/editorV6/speechBalloonPath.ts     |  229 ++-
     src/shared/editorV6.ts                             |   14 +-
     src/shared/editorV6LinkedBalloonLayout.ts          |   40 +
     src/shared/editorV6Schema.ts                       |    1 +
     src/shared/editorV6TimelineScene.ts                |   42 +-
     tests/editor-v6-export-finalization.test.mjs       |   32 +
     tests/editor-v6/SceneTextContent.test.ts           |   31 +-
     tests/editor-v6/editorV6Timeline.test.ts           |    3 +
     tests/editor-v6/exportPartRenderer.test.ts         |   26 +
     .../fixtures/golden-export-v1/background.bgra.gz   |  Bin 0 -> 10113 bytes
     .../fixtures/golden-export-v1/foreground.bgra.gz   |  Bin 0 -> 492082 bytes
     .../fixtures/golden-export-v1/golden.json          |  212 +++
     .../fixtures/golden-export-v1/scene.bgra.gz        |  Bin 0 -> 469709 bytes
     tests/editor-v6/goldenExport.electron.ts           |  328 +++++
     tests/editor-v6/sceneTextLayout.test.ts            |   13 +-
     tests/editor-v6/speechBalloonPath.test.ts          |   64 +-
     47 files changed, 11586 insertions(+), 253 deletions(-)

### [Lido] speechBalloonPath.ts — 40 linhas iniciais (HEAD; texto literal)

    export type BalloonSide = 'top' | 'right' | 'bottom' | 'left'
    export type BalloonKind = 'speech' | 'thought'
    export type BalloonRect = { left: number; top: number; right: number; bottom: number }
    export type ThoughtBalloonDot = { x: number; y: number; radius: number }

    export type BalloonGeometry = {
      side: BalloonSide
      body: BalloonRect
      text: BalloonRect
      thoughtDots: ThoughtBalloonDot[]
    }

    function clamp(value: number, minimum: number, maximum: number): number {
      return Math.max(minimum, Math.min(maximum, value))
    }

    function safeDimension(value: number): number {
      return Number.isFinite(value) ? Math.max(1, value) : 1
    }

    function targetUnit(targetX: number, targetY: number): { x: number; y: number } {
      const x = Number.isFinite(targetX) ? targetX : 0
      const y = Number.isFinite(targetY) ? targetY : -1
      const length = Math.hypot(x, y)
      return length < 0.001 ? { x: 0, y: -1 } : { x: x / length, y: y / length }
    }

    function sideForTarget(width: number, height: number, x: number, y: number): BalloonSide {
      const horizontal = Math.abs(x) / width
      const vertical = Math.abs(y) / height
      if (horizontal > vertical) return x < 0 ? 'left' : 'right'
      return y < 0 ? 'top' : 'bottom'
    }

    /** Computes the balloon body and a protected text area in the element's local SVG coordinates. */
    export function getBalloonGeometry(
      kind: BalloonKind,
      inputWidth: number,
      inputHeight: number,
      targetX = 0,

### [Lido] SceneTextContent.tsx — 40 linhas iniciais (HEAD; texto literal)

    import { useMemo } from 'react'
    import type { EditorV6SceneElement } from '../../../../shared/editorV6'
    import { createSpeechBalloonPath, createThoughtBalloonPath, getBalloonGeometry } from './speechBalloonPath'
    import { fitSceneText, wrapSceneText } from './sceneTextLayout'

    const BODY_FONT = 'Arial, sans-serif'
    const SPEAKER_FONT = 'Georgia, serif'
    const BALLOON_FILL = '#ffffff'
    const DEFAULT_OUTLINE = '#624d5b'

    function clamp(value: number, minimum: number, maximum: number): number {
      return Math.max(minimum, Math.min(maximum, value))
    }

    type SceneTextProps = {
      element: EditorV6SceneElement
      width: number
      height: number
    }

    /** Draws the same SVG in the preview and in export. */
    export function SceneTextContent({ element, width, height }: SceneTextProps) {
      if (element.englishText === undefined) return <BalloonText element={element} width={width} height={height} />
      const gap = Math.min(6, height * 0.05)
      const panelHeight = (height - gap) / 2
      const offset = (panelHeight + gap) / 2
      return <>
        <g lang="en" transform={`translate(0 ${-offset})`}>
          <BalloonText element={{
            ...element, id: `${element.id}-english`, text: element.englishText,
            speakerAnchorY: element.speakerAnchorY === undefined ? -1 : element.speakerAnchorY + offset
          }} width={width} height={panelHeight} />
        </g>
        <g lang="pt" transform={`translate(0 ${offset})`}>
          <BalloonText element={{ ...element, speakerAnchorX: 0, speakerAnchorY: -1 }} width={width} height={panelHeight} />
        </g>
      </>
    }

    function BalloonText({ element, width, height }: SceneTextProps) {

### [Lido] sceneTextLayout.ts — 40 linhas iniciais (HEAD; texto literal)

    const FONT = 'Arial, sans-serif'
    let measurement: CanvasRenderingContext2D | null = null

    export type SceneTextFont = { family?: string; weight?: number }
    export type FittedSceneText = { fontSize: number; lines: string[] }

    function wrapSceneTextDetailed(text: string, width: number, fontSize: number, maxLines: number, font: SceneTextFont): { lines: string[]; overflow: boolean } {
      const lines: string[] = []
      let overflow = false
      const push = (line: string) => { if (lines.length < maxLines) lines.push(line); else overflow = true }
      for (const paragraph of text.replace(/\r/g, '').split('\n')) {
        let line = ''
        for (const word of paragraph.split(/\s+/).filter(Boolean)) {
          if (line && measure(`${line} ${word}`, fontSize, font) <= width) { line += ` ${word}`; continue }
          if (line) { push(line); line = '' }
          for (const character of Array.from(word)) {
            if (line && measure(line + character, fontSize, font) > width) { push(line); line = '' }
            line += character
          }
        }
        push(line)
      }
      return { lines, overflow }
    }

    function measure(text: string, fontSize: number, font: SceneTextFont = {}): number {
      if (typeof document === 'undefined') return Array.from(text).length * fontSize * .55
      if (!measurement) measurement = document.createElement('canvas').getContext('2d')
      if (!measurement) return Array.from(text).length * fontSize * .55
      measurement.font = `${font.weight ?? 600} ${fontSize}px ${font.family ?? FONT}`
      return measurement.measureText(text).width
    }

    /** All wrapping is explicit SVG text, so preview and captured frames have identical layout. */
    export function wrapSceneText(text: string, width: number, fontSize: number, maxLines: number, font: SceneTextFont = {}): string[] {
      const { lines, overflow } = wrapSceneTextDetailed(text, width, fontSize, maxLines, font)
      if (overflow && lines.length) {
        let last = lines[lines.length - 1]
        while (last && measure(`${last}…`, fontSize, font) > width) last = Array.from(last).slice(0, -1).join('')
        lines[lines.length - 1] = `${last}…`
