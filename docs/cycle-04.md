# Ciclo 04 — ecossistema de personagens (28/11/2026 UTC)

Autorizado pelo usuário. Implementações nas cinco frentes; encerramento desta rodada com gates abertos, não conclusão integral de paridade. Referência d7266a28 intacta. Windows 11 x64, 4600G/RX7600, 16 GiB, SATA, 1080p/30 e opção 24. Nenhuma medição física.

| Frente | Entrega | Limites |
|---|---|---|
| 1 | Domínio independente, biblioteca, revisions/CAS, roster, shell 8 áreas | Outras áreas placeholders, navegação/drafts e thumbnails incompletos |
| 2 | Modelos/poses, slots, duplicação, import sidecars, joints/pivôs, atlas shelf | Ponte de pele, gênero, Design e operações completas pendentes |
| 3 | Roupas binding por pose, acessórios, cabelo, face, overrides, preset idle/blink/talk manual | Grade/pares/cola/corte, layering, transforms e UI exatos pendentes |
| 4 | Animação local, solver 120Hz, mesh 24×32, preview isolado | Warping integrado à composição/export, animadores completos pendentes |
| 5 | Alpha 02, personagem sem vídeo, snapshot 300 frames com origem | Studio/Roteiros não implementados; snapshot não é vínculo vivo; fidelidade visual pendente |

## Evidência verificada
- [Run 46097487141](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097487141), revisão aabebea8: produto 6 testes personagens + 9 documento; build GPU release; regressão seek 6000 frames; GUI DX12 smoke de editor (revisão 3) e personagem (criar, proporção, render, reabrir). [Alpha 02 intermediário](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097487141/artifacts/15243862757), 5.154.285 bytes. Software/CPU em runner não é RX7600 física.
- [Run 46097533963](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097533963), dd00e46a: 7+9, atlas 2048×1024 + sprites pequenos passa com menos de 3M pixels, pixel verificado; não benchmark VRAM.
- [Run 46097641840](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097641840), 2fa4dc2b: job product 8+9, sidecars e pose snapshot.
- [Run 46097739470](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097739470), 4d3bd21c: job product 9+9, wardrobe binding segue dimensões da pose.
- [Run 46097641877](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097641877): 12 screenshots legado em fixture sintética, duas poses e reabertura. [Artefato](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097641877/artifacts/15243962415). Sem inspeção dos PNGs nem comparação visual neste ambiente.
- 73 testes selecionados do código oficial (Node local, referência sem target Linux): body-joint-bridge, fabricator-visual-geometry, hair-motion-physics, hair-motion-presets, customizer-architecture, fabricator-canvas-interaction, character-contract-acceptance, wardrobe-joint-assembly. 73 passaram; não testes do novo produto.
- Revisão inicial GUI db74c710 falhou por move/borrow Rust; corrigida aabebea8, smoke aprovado. Novos runs 46097829566 (hair), 46097901824 (face/mesh), 46097996745 (última implementação ee14616c) ainda em execução na consulta de fechamento. Não atribuir resultados anteriores aos commits seguintes.
- Integridade da referência passou até ee14616c; qualification Windows passou em 4d3bd21c. Hardware físico, zero-copy, performance, exportação de produção e durabilidade integral ainda pendentes.

## Continuidade
Matriz 79 itens: 45 parciais / 34 não implementados / 0 validados integralmente. Inventário granular incompleto. [Formato](character-format.md), [visual](visual/README.md), [plano 05](cycle-05-proposed.md). Corrigir falhas dos runs recentes antes de promover pacote mais novo. Fechar gates 04 antes de declarar concluído, não supor que 05 está aprovado. 

### Atualização de evidência
- 2fa4dc2b, 4d3bd21c e 87507824: ambos jobs product e alpha aprovados. [Run 46097829566](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097829566): 2 testes de cabelo + 9 de personagens + 9 de documento = 20, todos passaram; GPU build e GUI smoke aprovados. [Pacote Alpha 02 testado mais recente nesta consulta](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097829566/artifacts/15244700422), revisão 87507824. Não inclui mesh UI/presets faciais e últimas operações de modelo.
- [Run 46097901824](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097901824), 983befe4: job product aprovado, 2+10+9=21 testes; GUI ainda em execução. ee14616c ainda em execução. Não promover pacote final sem ambos jobs aprovados.

## Consolidação durante o 05
[ee14616c](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097996745) product+alpha aprovados, 22 testes. Raster mesh integrado a preview e snapshots, grades de tronco e guard de rascunho acrescentados; import roster/torso experimental. [Evidências e pendências](cycle-05.md). Ponte de pele, roupa articulada, migração completa e paridade visual continuam gates abertos; não declarar 04 integralmente encerrado.
