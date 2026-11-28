# Auditoria inicial — 27/11/2026

Escopo: inventário integral de arquivos e varredura textual automatizada, leitura dirigida de módulos centrais, contratos e relatórios. Não é revisão linha a linha nem validação visual integral. Snapshot Dev-V2 d7266a28, 1739 arquivos, 1728 decodificáveis UTF-8, 479 arquivos com .test. no nome. CRC íntegro. O README legado descreve Video Studio removido; Editor V6 existe e é ativo. O manifesto atual (não os handoffs mais antigos) declara Electron ^45.1.0, React ^19.2.0, better-sqlite3 ^13.0.3, sharp ^0.35.5, Zod, Zustand, Immer e Node >=22.22.0.

## Inventário funcional e destino
| Sistema | Referências no original | Estratégia |
|---|---|---|
| Editor V6 | src/shared/editorV6*, features/editorV6 (230 arquivos), electron/domains/editorV6 | manter semântica de quadros, histórico, edição, tracks, efeitos e snapshots; separar avaliação e render |
| Fabricador DEV / Poses DEV | features/fabricator (215 arquivos; face, models, wardrobe, hair-animation), electron/domains/fabricator | manter catálogo autoritativo, rig, ancoragem, vestuário e editores; revalidar ferramentas |
| Customizador | features/customizer, shared/customizer*, renderer/src/characters | manter instâncias, overrides, tint, máscaras e continuidade sem modificar fonte |
| Studio principal | features/studio, electron/domains/studio, shared/studio* | manter composição, seleção, ordem, histórico e imagens |
| Expressões / poses / boca / cabelo | shared/portableExpression, modelRig, hairMotionEngine, editorV6Motion*, editorV6FaceSchedule, features/editorV6/motion | portar contratos e golden tests; corrigir geometria e atlas, avaliar em conjunto |
| Roteiros JSON | shared/editorV6ReactImport, editorV6ReactExport, editorV6Schema; docs/editor-v6/schema; features/roteiros | compatibilidade V15.2, validações semânticas e round-trip, intro bilíngue, GIF, cards, balões |
| Mídia | baseVideos, mediaLibrary, editorV6/mediaLibrary.ts, mediaReferences.ts | IDs canônicos, evitar duplicar blobs, proteção contra exclusão referenciada |
| Persistência | documentPersistence, storage, dataPlatform, dataMigration, dataBackups, SQLite e journals | preservar formatos, backups, recovery, escrita atômica e migrações versionadas |
| Diagnósticos | application, Logs DEV, scripts/diagnostics, ipcPerformance | telemetria local redigida, cancelamento, backpressure, profiling |

## Caminho de exportação
exportRunner / exportAttemptRenderer -> exportPartRenderer -> exportFramePipeline / exportFrameCapture -> FFmpeg / finalização. Preview usa SceneSurface; export usa workers, planos, captura e composição; há renderer alternativo Windows em native/editor-v6-renderer/main.cpp (C++20/WIC, pixels BGRA premultiplicados, protocolo V6NR v3, limite cache 512 MiB), orquestrado por nativeRendererProcess.ts. É CPU, não um motor GPU completo. O handoff antigo sugere C++ mas não é uma decisão vinculante. O custo de captura e transporte, preparação de atlas e pressão de memória são hipóteses prioritárias sustentadas pelos relatórios; não atribuir todo o tempo ao Electron.

## Riscos / publicação
Varredura UTF-8 por padrões de chaves privadas, tokens GitHub/AWS/OpenAI/Google: zero correspondências desses padrões. Houve 12 caminhos de perfil local, 5 padrões de e-mail e 4 URLs com userinfo; podem ser fixtures, mas não publicar valores. Há 8 logs, 11 arquivos binários (imagens, GIF, ícone e golden compactados) e relatórios JSON grandes. Nenhum arquivo LICENSE identificado. Licenças de ativos e direitos de publicação não verificados. Não enviar ZIP ou código integral ao repositório público até revisão por arquivo e proveniência. Preservar ZIP intacto com SHA no README; não confundir backup local de sessão com armazenamento remoto durável. Não divulgar nomes, IDs de projetos reais ou caminhos privados.

## Correção de escopo do compositor
O usuário confirmou que usa Turbo CPU/libopenh264, 1080p30, quatro renderizadores, e não usa a opção experimental C++. Verificação no código e no relatório histórico em [baseline-turbo.md](baseline-turbo.md). Auditoria reproduzível em [reference-security.md](reference-security.md).
