# Roadmap revisado — Windows 11 x64 / RX 7600 / Full HD

Substitui as propostas anteriores do Ciclo 03. Cinco ciclos com cinco etapas por aprovação. Os escopos dependem dos contratos e inventário do legado; absorver controles descobertos sem suprimir funcionalidades. Metas e critérios são condições para promoção, não promessa de que todos caberão em uma interação. Não iniciar Ciclo 03 sem aprovação do conjunto; a preparação prévia foi autorizada. Fonte d7266a28 até delta confirmado. Não investir em Linux/macOS/4K. Gate final na máquina-alvo, CI Windows apenas valida compilação e correção.

## Ciclo 03 — Fundação de produto: documento, importação e editor Windows

Objetivo: abrir, editar, salvar, reabrir e visualizar um documento representativo em um executável Windows, com dados legados somente leitura, sem NMP limitado a 600 quadros como formato final. Dependências: referência oficial, inventário inicial e contratos dos ciclos anteriores.

1. **Inventário e baseline.** Reconciliar Codex quando disponível, decompor famílias em IDs de controles, revisar handlers, IPC e schemas, mapear ausência de recursos. Corrigir harness de export em cópia descartável com personagens/bake; reproduzir 6000 frames Full HD sintéticos com Turbo e registrar workers/codec/qualidade. Se fixture histórica faltar, distinguir teste novo. Gate: rastreabilidade e relatório de diferenças, benchmark validado ou falha concreta.
2. **Documento e armazenamento Rust.** Domínio versionado, IDs, tempo inteiro e áudio por amostra, tracks, estado persistente, intervalos vinculados, undo/redo por comandos, revisão/bake CAS, asset store por hash, transações temporárias, save/recovery; importação somente leitura dos schemas V6 e catálogo, preservar campos desconhecidos ou rejeitar com relatório. Gate: round-trip, fixtures do legado, crash simulado, não alterar fontes, não descartar campos.
3. **Avaliador Rust e integração DX12.** Extrair avaliação hoje Python para biblioteca, render por frame/janelas sem pré-gerar projeto inteiro, NMP1/2 como testes, cache por revisão, seleção RX7600/DX12, pool 4/8 ajustável, orçamento DXGI no processo, CPU oracle. Comparar raster de sprites com compute tiled; medir CPU/GPU/VRAM e upload, sem copiar framebuffer para UI. Gate: goldens, limites, invalidação, fila e testes Windows, probe físico quando disponível.
4. **Escolha de shell e editor vertical.** Candidato Rust/egui evoluído para GPU; comparar Qt Quick ou alternativa nativa (WinUI/Slint) só se oferecer ganho em docking, texto/IME/DPI/interop. Usar canvas, timeline multi-track, zoom/snap, seleção/drag, inspetor, undo/redo, abrir/salvar por GUI. Não criar dois editores completos. Gate: fluxo de documento, teclado, fonte, latência, DPI e escolha ADR com evidência.
5. **Entrega Alpha 01.** Integrar importador representativo, cena de teste, execução e documentação Windows; build portátil, logging redigido, benchmark 1080p, regressões, relatório de lacunas. Gate: abrir/editar/salvar/reabrir/renderizar fixture sem terminal e confirmar hash/estado, erros claros, sem afirmar paridade completa.

Sistemas: domínio, persistência, biblioteca, Editor V6 subset, render, shell. Resolve acoplamento ao plano de laboratório e edição temporária, previne perda de dados. Entregáveis: núcleo Rust, importador, app Alpha 01, matriz refinada, ADR UI e resultados. Benefício: base reutilizável para todos módulos.

## Ciclo 04 — Fabricador DEV, Poses DEV e Customizar

Objetivo: preservar autoria e aparência dos personagens, núcleo compartilhado com todos editores. Pré-requisito: documento/asset store do 03 e inventário das 12 áreas.

1. **Modelos e Design Dev.** Slots/duplicação, importação de partes/recortes, rig anatômico, pivôs, ordem, tons, contorno, proporções, edição de modelo. Gate: fixtures de modelos, round-trip e controles/defaults/limites revisados.
2. **Poses e roupa.** Poses por slot/categoria, transições, ponte de pele, visibilidade e camadas, grade/pares, cortes, cola/magnetismo, ajustes e auditoria de roupa por pose. Gate: goldens de junções, matriz de poses, testes de âncora e roupa sem gaps indevidos.
3. **Olhos/rosto/cabeças extras e presets.** Catálogo de componentes, pares/pupilas/alinhamento, extras, expressões/coleções, transformações, idle/blink/talk, import e preset round-trip. Gate: pixel tests, estado, padrões e exceções do catálogo, UI de todos os controles verificados.
4. **Cabelos e animadores.** Cabelos Dev e Animação Cabelo Dev, import/grid, categorias e camadas, mesh/warp, animação por keyframes, Animator Dev e Face Animator. Integrar bake revision-safe, precompute seletivo GPU. Gate: comparação de transições, pivôs, cabelo frente/trás, repetição e memória de presets.
5. **Customizador completo e biblioteca de personagem.** Todas abas, seleção de modelo/pose, cor e contorno, proporções, ajuste roupa/cabeça, catálogos e overrides, continuidade entre ferramentas, thumbnails e salvar/restaurar. Gate: fluxos end-to-end, histórico/revisões, round-trip, equivalência por ID e testes de assets.

Sistemas: 12 workspaces do Fabricador, Customizar, rig, animação e asset store. Resolve falta de personagens reais e inconsistência de aparência. Entregáveis: autoria completa no escopo inventariado, catálogo, regressões visuais e Alpha 02. Dependência das regras descobertas; não considerar concluído por aparência aproximada.

## Ciclo 05 — Studio, Editor V6, timeline, roteiro e bibliotecas

Objetivo: reconstruir o fluxo completo de montagem de cenas e vídeos, usando personagens do 04. Pré-requisito: domínio/rig/catálogo estáveis.

1. **Estúdio.** Projetos, fundo/objeto, transformações, texto/narrador/fala/pensamento, elenco, inspector Editor/Custom/Presets, expressões, Print e pasta, view, autosave. Gate: goldens de layout/fonte e controles, restore/undo.
2. **Editor V6 timeline e comandos.** Todos tracks/blocos, seek/play/snap, zoom/fit/compactar, intervalos, drag/resize/split/duplicate/delete, menus, atalhos e precedência de foco, estados persistentes, transições, intro/cards/GIF e falas bilíngues. Gate: fixtures por faixa, limite de mídia, drag/undo/cancel, timecode, 30fps/24 export sem arredondamento acumulado.
3. **Inspetores, elenco e presets.** Fundo, intro, objetos, elementos, vídeo/cards, rosto, presets, pose/gaze, biblioteca e picker, operações condicionais, source refresh. Gate: cada control ID e estado, undo/redo, seleção, efeitos e regressões.
4. **Roteiros e Base de Vídeos.** Projetos, fichas, JSON schema real e mapeamento vídeo ID/nome/número, categorias, metadados, pacote IA, exportação e importação de biblioteca, caminhos e asset links. Gate: fixtures válidas/inválidas, erros e ambiguidade, round-trip e nenhum dado perdido.
5. **Integração de edição audiovisual.** Preview sincronizado com áudio e vídeo, seek/cache, playhead, cancelamento e recuperação, texto DirectWrite/alternativa, render graph único. Gate: projeto representativo com elenco, múltiplas faixas, mídia e transições; preview p95 alvo 33,33ms, UI p95 13,33ms na máquina real; registrar lacunas sem prometer números.

Sistemas: Studio, Editor V6, Roteiros, Base de Vídeos, Biblioteca. Resolve ausência de edição completa e integra comportamento, não só tela. Entregáveis: Alpha 03 com workflow real e matriz granular de UX/funcionalidade.

## Ciclo 06 — Pipeline audiovisual e otimização de produção para RX 7600

Objetivo: exportar Full HD 30/24 FPS com fidelidade, estabilidade e máximo desempenho comprovado. Pré-requisito: cenas representativas e contratos 03–05; testes de hardware físico necessários para qualificação.

1. **Decode e superfície GPU.** D3D11VA/Media Foundation/FFmpeg e AMF candidatos, validar codecs efetivos, NV12/RGBA, seek e reordenação de PTS, interoperabilidade no mesmo adaptador; evitar readbacks. Gate: vídeo real de fixture, frame/áudio corretos, erro explícito, sem falsa afirmação zero-copy.
2. **Render graph e memória.** Atlas residente, culling, batching/instancing versus compute, buffers/fences, cache por revisão e orçamento DXGI, 2–4 buffers a medir, pools 4/6/8/10/12, AVX2 onde medido, streaming SATA. Gate: medição PIX/RGP, working set e VRAM no processo, fila limitada, sem crescimento com duração, device loss e recovery.
3. **Encode AMD AMF e CPU de referência.** H264 AMF prioridade, CPU fallback explícito, CPU/AMF no mesmo projeto/bitrate e qualidade, interop DX12/DX11, comparação 24/30 FPS, áudio 48kHz, CFR/PTS, AAC, HEVC/AV1 somente opcional justificado. Gate: qualidade PSNR/SSIM + avaliação de cabelo/contorno/texto, tempo end-to-end, bitrate, compatibilidade; não escolher por FPS isolado.
4. **Exportador integrado.** Intervalos, pasta, presets, ciclo boca, simplificação, progresso, cancelamento, relatório, validação, Turbo/seguro por capacidade equivalente, saída temporária, recuperação e erros. Gate: cada controle de exportação, cancellation em fases, overwrite, audio/video sync, sem arquivo inválido publicado.
5. **Benchmark e tuning 1080p.** 6000 quadros sintéticos equivalentes e projetos representativos curtos/longos; frio/quente, >=5 repetições, mediana/p95/p99, RAM/VRAM, SSD, energia/temperatura se disponível, comparar legado no mesmo PC. Meta de export superar Turbo em qualidade equivalente, não número arbitrário; meta de UI 75Hz e preview 30fps. Gate: relatório reproduzível e ADR de backend/encoder, limites e tradeoffs explícitos.

Sistemas: DX12, wgpu, DXGI, AMF, Media Foundation, FFmpeg, áudio, export. Resolve gargalos reais do hardware, não otimiza 4K. Entregáveis: Beta audiovisual, perfil target, métricas, export final integrado.

## Ciclo 07 — Paridade integral, qualidade, recuperação e distribuição Windows

Objetivo: fechamento de funcionalidades relevantes e release candidate. Pré-requisito: ciclos anteriores e inventário completo reconciliado, teste físico target, licenças.

1. **Auditoria por controle.** Reconciliar cada ID de função/controle/atalho/estado/fluxo e arquivo com inventário e testes, resolver itens órfãos, experimentais e substituições. Gate: 100% dos IDs relevantes validados ou substituição superior demonstrada, zero lacuna sem decisão; não inventar denominador.
2. **Logs DEV e manutenção.** Eventos/saúde, armazenamento e runtime, IPC equivalente, relatórios redigidos, quick checks, backups manuais verificar/restaurar/excluir, migração por cópia e validação. Gate: testes recuperação, privacidade, data loss e restore, nunca deletar backups automaticamente.
3. **Qualidade e segurança.** Stress prolongado Full HD, projetos grandes, concorrência, corrupção, inputs malformados, crash/device loss, pressão de RAM/VRAM, UI DPI/IME/teclado/acessibilidade, dependências e licenças. Gate: sem defeitos críticos, sem crescimento ilimitado e sem regressões visuais/funcionais.
4. **Distribuição Windows.** EXE/instalador ou pacote portátil, runtime/codec/avisos/SBOM, atualização e rollback, migração explícita sem tocar legado, logs mínimos, docs usuário. Gate: instalar/abrir/desinstalar/atualizar com dados preservados em ambiente Windows limpo, assinatura se disponível sem inventar certificado.
5. **Validação de aceitação.** Executar fluxos completos e benchmark de produção na RX7600/4600G/16GiB, revisão do usuário como usuário final, corrigir falhas, publicar RC e relatório final de paridade, status e documentação. Gate: projeto legado importado por cópia, todos fluxos críticos, export 1080p validado, aprovação de equivalência e nenhum problema bloqueante. Se faltar evidência, novo ciclo, não declarar concluído.

Sistemas: produto completo e infraestrutura de release. Benefício: software utilizável, confiável, sustentável. Entregáveis: RC Windows, matriz validada, fixtures, relatório desempenho e recuperação, distribuição documentada. Paridade é de capacidade/UX, não de arquitetura ou pixels de interface idênticos. 4K excluído por decisão explícita, sem perda de dimensões de recursos ou dados.
