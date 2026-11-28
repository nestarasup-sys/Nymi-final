> Documento histórico de requisitos iniciais. A identidade normativa e fronteiras atuais são [product-identity.md](product-identity.md) e [ADR 0008](adr/0008-character-first-ecosystem.md). Plataforma, metas e sequência de entrega agora são definidas em [target-hardware.md](target-hardware.md) e [cycles-03-07.md](cycles-03-07.md). Preservado para rastreabilidade; 4K e portabilidade não são metas.

# Requisitos e roteiro

## Funcionais
F01: criação de catálogos, rig, poses, roupas, cabelo, face, presets. F02: personagem customizado persistente, overrides e continuidade entre ferramentas. F03: Studio e Editor V6 com timeline, tracks, zoom, seleção, undo/redo, snapping e áudio. F04: transições, boca, expressão, piscadas e cabelo estático/dinâmico conforme contrato. F05: roteiro JSON V15.2, intro, GIF, cards, balões bilíngues, validação e round-trip. F06: bibliotecas, referências, recuperação de assets e portabilidade. F07: preview e MP4 com áudio, vídeo, cancelamento, progresso e validação. F08: salvar/abrir/duplicar/migrar, backups e recuperação após crash. F09: diagnósticos redigidos e ferramentas auxiliares.

## Não funcionais
Uma fonte de verdade para cena e tempo; preview/export sem divergência semântica. Não reduzir qualidade ou omitir efeitos silenciosamente. UI responsiva em 60 Hz (p95 frame <=16,7 ms como meta, não resultado); preview 30 FPS no hardware de referência. Memória e VRAM limitadas por orçamento, filas com backpressure; sem crescimento ilimitado com duração do projeto. Export reproduzível, cancelável, arquivo temporário validado antes de publicação. Offline, acessibilidade (teclado, DPI, IME, leitor de tela), segurança (entradas não confiáveis, paths, limites, least privilege), crash recovery, documentação e licença de dependências.

## Arquitetura alvo conceitual
app-shell -> application/commands -> domain (documento, catálogo, timeline, rig, undo) -> scene evaluator -> render graph -> preview surface / export offscreen -> media encoder. storage e assets por ID/hash e adaptadores versionados; media decoder/encoder e audio mixer separados; telemetry sem dados privados. Um único plano de quadro, cache por revisão, buffers reutilizáveis e upload incremental. Não acoplar UI à implementação de codec ou renderer.

## Fases (sem cronograma artificial)
0. Auditoria, segurança, referências, inventário e baseline executável.
1. Fixtures sintéticas, contratos de interoperabilidade, goldens, baseline Windows e laboratório Rust/C++/shells. Gate: relatório reproduzível e ADR de escolha.
2. Núcleo temporal/documento + render de sprites, texto, alpha, máscara; preview/export do mesmo frame, testes.
3. Importador e persistência, migração somente por cópia; catálogo e personagem, rig/poses/expressões e animação.
4. Mídia, áudio, vídeo, encoding CPU/GPU, transições, exportação completa e recuperação.
5. UI completa, Fabricador, Customizador, Studio, Editor V6, ferramentas auxiliares; UX e acessibilidade.
6. Testes de paridade, stress, crash, device loss, segurança, instalador assinado e release. Só retirar legado após equivalência demonstrada.

Cada fase tem PR, testes, critérios verificáveis e atualização de status. Defeitos críticos bloqueiam promoção. Branches curtas; CI mínima com build/test/format/lint; dependências fixadas e SBOM. Não declarar conclusão sem evidência. 
