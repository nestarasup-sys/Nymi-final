# Formato experimental do ecossistema — Alpha 03

A biblioteca de personagens é independente do vídeo. WorkspaceStore persiste gerações JSON do domínio narrativo/cenas/mídia, com validação e recuperação; usa a raiz da biblioteca e mantém assets. Roteiros referenciam IDs persistentes; fichas mantêm identidade, personalidade, história, relações, estilo e regras. Seções contêm abertura/TikTok e linhas bilíngues, fala/pensamento, start/duration. Studio mantém cenas estáticas com snapshots dos personagens, transformações, fundo, objetos e legendas. O plano de produção preserva linhas temporizadas e referências de vídeos; a materialização atual é composição estática de imagens, não reprodução das linhas/clipes.

Import nativo e subset NYMI_EDITOR_V6_REACT_V1: formatos não suportados devem ser recusados ou preservados com aviso, não convertidos silenciosamente. Intro, beats e vídeos do portable import não são aceitos nesta implementação; raw original preservado. Import roster conserva ID, registro JSON original e subset de pose/modelo/gênero/proporção, não aparência completa. Recursos importados não substituem dados reais.

Vídeos: cópia local limitada, metadados e categorias, validação de tamanho, sem hash integral de vídeo. Probe/thumbnail experimental: executáveis ffprobe/ffmpeg selecionados, subprocessos limitados/timeout, protocolos file/pipe; ainda sem decode contínuo, clock de áudio ou encoder integrado. Biblioteca V6 lista/importa imagens compatíveis; GIF completo pendente.

Não presumir estabilidade de formato, compatibilidade de alphas, segurança integral contra corrupção ou recuperação de backup completo. Usar somente biblioteca descartável; testar conflitos, exclusões/referências e reabertura antes de migrar dados.

## Importação React V15.2 (Ciclo 07)
O importador aceita estrutura narrativa e preserva os bytes completos em `portableSource`. Campos visuais e temporais não convertidos (cast, layouts, beats, vídeos, intro e cards) são listados em `portableWarnings` e bloqueiam produção. `durationSeconds` entra no intervalo de seção. Exportar original devolve bytes exatos, não as edições do documento Nymi; export nativo mantém referência CAS e exige que o asset exista ao reimportar. Não constitui round-trip integral editável V15.2.
