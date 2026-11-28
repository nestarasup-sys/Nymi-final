# Estado vivo / retomada

27/11/2026 — fase 0 iniciada. README inicial criado; inventário, leitura dirigida, pesquisa de documentação oficial, decisão de modularidade e plano registrados. A revisão de cada função, paridade visual, importação de fonte e benchmarks comparativos ainda não terminaram. Não executar scripts de publicação ou migração do legado; não usar projetos pessoais nos testes. O ZIP original é fonte imutável; referência declarada no README, sem cópia pública. A sessão local não é backup permanente. 

## Próximas tarefas ordenadas
1. Inventário de licenças/ativos, revisão de logs e paths, segredos e documentação; definir cópia de referência durável não pública ou importação higienizada por manifesto.
2. Restaurar ambiente Node >=22.22 em Windows; reproduzir gates do legado e capturar baseline sintética. Investigar erro de carregamento da suíte local.
3. Contrato de cena e harness de comparação; construir protótipos Rust/wgpu, C++/Qt ou Skia e controles Electron/Tauri; validar integração GPU/encoder, UI e texto.
4. ADR de stack, implementar por módulos e publicar relatórios de testes. Atualizar este arquivo em cada marco.
 
## Regra de continuidade
Ler README, ADR, audit, roadmap e benchmarks; conferir HEAD/status; identificar tarefas abertas; registrar fatos, hipóteses, comandos, limites e evidências. Não marcar como feito por mera proposta. O responsável técnico decide escolhas de engenharia sem depender de aprovação rotineira, mas não publica segredos ou recursos sem direitos verificados.

Atualização: 23/23 testes selecionados passaram com flag experimental de TypeScript. Harness sintético FFmpeg implementado, executado e versionado; três saídas validadas, não é teste do renderer. Ver docs/benchmarks.md. Próximo gate: ambiente Windows e protótipos GPU comparáveis.

## Continuação fase 00
Perfil de produção confirmado com usuário e código: Turbo CPU/libopenh264 1080p30, até quatro renderizadores, compositor C++ experimental desligado. Dois ZIPs idênticos; auditor reproduzível e resultados agregados versionados. 20 testes export aprovados, um arquivo bloqueado por dependência zod ausente; 5/5 contrato Turbo e 5/5 auditor. CI para auditor criada, execução remota ainda não verificada. Fase 00 continua aberta: [gates](phase-00-gates.md), [referência e segurança](reference-security.md), [baseline](baseline-turbo.md). Não publicar original nem iniciar reescrita prematuramente.

## Avanço concreto
Importação parcial de 13 arquivos originais em reference/legacy, por hash Git normalizado LF. Revisão exata do ZIP indisponível no remoto anterior; sem push direto do filesystem local, DNS GitHub indisponível; conector permite arquivos/commits. Não publicar recursos privados. Core C++20 novo compilado localmente em Release e Debug ASan/UBSan, CTest 1/1 nos dois, incluindo 2000 seeks contra oracle e paridade de pixels sintéticos. Demo PPM e teste de cursor 6000 quadros/10000 clips; não é benchmark de render. CI Linux/Windows criada, resultado remoto não verificado. Fase 00 não concluída, implementação da referência em paralelo autorizada. Próximo: ampliar importação segura, contrato serializado, benchmark GPU e candidato Rust, sem travar por falta de baseline Windows.
