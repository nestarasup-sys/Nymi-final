# Ciclo 04 — proposta revisada para aprovação

Pré-requisito: fechar gates remanescentes do Ciclo 03 sem bloquear trabalho independente. Windows x64/1080p, referência d7266a28 e inventário complementar Codex quando disponível. Cinco etapas:

1. **Robustez da fundação e catálogo de modelos.** Concluir validação GUI/locks/dependências e teste RX7600 quando disponível, importar modelos/slots/catálogo real de fontes sintéticas no formato Fabricador, IDs/versionamento e CAS, remover limites de atlas que bloqueiam recursos normais. Testes: round-trip, recuperação, 6k frames e arquivos inválidos, fonte intacta; gate: abrir modelo legado e editar partes.
2. **Modelos/Design/Poses DEV e rig anatômico.** Autoria por hierarquia, pivôs, joints, ponte de pele, ordem/visibilidade, cores e proporções, slots/duplicação, categorias/poses, conversão do formato legado. Testes: goldens de geometria, âncoras, ponte e transições; gate: pose autorada, persistida e reproduzida sem regressão.
3. **Roupas, olhos, rosto, cabeças extras e presets.** Importação grade/pares, cola/cortes, auditoria de roupa por pose, componentes faciais, pupilas, alignment, expressões/coleções, idle/blink/talk, extras. Testes: estados e controles por ID, visual e persistência; gate: fluxo completo de catálogo e aplicação.
4. **Cabelos DEV e animações.** Camadas, importação, mesh/warp, animadores cabelo/corpo/rosto, curvas e transições, bake revision-safe, atlas/cache, processamento GPU onde medido. Testes: comparação de pixels/âncoras, ordem e estabilidade, concorrência/memória; gate: animação reproduzível, sem substituir edição.
5. **Customizar integrado e Alpha 02.** Abas, aparência/cores, proporções, roupas/cabeça, presets, thumbs, overrides, continuidade para Studio/Editor; expandir matriz por controles e substituir explicitamente experimentos. Testes: criar modelo, pose, vestir, personalizar, salvar/reabrir e renderizar, pacote Windows, fixtures e relatório. Gate: demonstrar capacidades cobertas e registrar lacunas; sem declarar paridade total.

Aprovar o conjunto antes de executar. Não tratar CPU/software CI como GPU física. Próximos ciclos 05–07 continuam no roadmap; ajustar com evidência.
