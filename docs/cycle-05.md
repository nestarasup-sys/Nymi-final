# Ciclo 05 — ecossistema integrado e consolidação 04

Autorizado pelo usuário. Alvo Windows 11 x64, Ryzen 5 4600G, RX7600, 16 GiB, SSD SATA, Full HD 30 FPS / 24 FPS. Referência d7266a28 imutável. Rodada implementada nas cinco frentes; gates funcionais e visuais continuam abertos. Não é release.

## Entregas por frente
| Frente | Implementado | Limites |
|---|---|---|
| 1 — consolidar personagens | Raster mesh CPU compartilhado, snapshot de cabelo persistido, grades tronco 3×3/4×3, proteção de rascunho, import subset de roster com ID e registro original, torso masculino experimental | Ponte de pele, roupas articuladas, pares/cola/cortes, conversão integral, comparação visual e animação temporal continuam abertas |
| 2 — Roteiros | Domínio e gerações independentes, CRUD/duplicação, fichas e elenco por ID, abertura/TikTok, fala/pensamento PT/EN, início/duração, import/export nativo e subset NYMI_EDITOR_V6_REACT_V1, catálogo em cartões | V15.2 completo, intros/beats/vídeos no import, aplicação de posição e configurações legadas pendentes |
| 3 — Studio/Biblioteca | Workspace de cena estática, fundos, objetos, atores snapshot, posição/escala/espelho, overlay textual, print PNG sem legendas, importar/listar imagens | Render de texto no print, controle de pose/face, vínculo vivo, GIF, catálogo completo, autosave/undo e layout exato pendentes |
| 4 — Editor/Base | Split/duplicate/delete de partes-folha, undo/redo estrutural, Ctrl+K/D/Del, Shift+Z, Alt snap bypass, catálogo de vídeos/categorias e metadados, prévia de quadro FFmpeg com timeout | Split de curvas e grupos, inspetores, tipos de bloco, áudio/playback, thumbnails/filtros e pacote IA não completos |
| 5 — integração | Plano de produção com elenco, linhas, tempo e referências de vídeos; materialização de cena estática, shell oito áreas, diagnóstico básico Logs Dev; smoke integrado e capturas automatizadas adicionados | Ainda não gera vídeo com falas/áudio/clipes; sem comparação visual, hardware físico ou release |

## Revisões publicadas
499877d8 domínio ecosystem; fb7852c3 timeline e intercâmbio; 04c51b47 workspaces Alpha 03; 45e65f9d testes integração; 41602d46 raster cabelo; 234583d5 grade/rascunho; 468b593a prévia mídia; 30a98afa smoke integrado; d9b2305a cartões/capturas; f7038ff9 import roster/torso e CI mídia. Código em product/src e studio/alpha/src; [formato](ecosystem-format.md).

## Evidências confirmadas nesta consulta
- [Ciclo 04 final ee14616c](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097996745): product e alpha aprovados; 22 testes (2 cabelo, 11 personagem, 9 documento). [Qualificação](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097996749).
- [04c51b47](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098605885): product e alpha aprovados.
- [45e65f9d](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098647361): 27 testes (2+11+5+9), product e alpha aprovados.
- [41602d46](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098714648): 28 testes (2+11+6+9), product e alpha aprovados; igualdade pixel a pixel preview/snapshot sintéticos.
- [468b593a](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098826066): 29 testes (3 unitários, 11 personagens, 6 ecosystem, 9 documento), product e alpha aprovados, regressão de seek e smoke editor/personagem; [qualificação](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098826090). [Pacote intermediário](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098826066/artifacts/15244262562), 5.568.178 bytes; artefato ainda tem nome histórico nymi-alpha02-windows, binário Alpha 03.
- [Integridade f7038ff9](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080993) aprovada.
- [Smoke integrado 30a98afa](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098868736), [capturas d9b2305a](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098974580), [último código f7038ff9](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080932), [mídia real com FFmpeg fixado](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080935), [qualificação final](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080933): consultar resultados específicos; não atribuir sucesso anterior a código posterior.
- Capturas do legado: [12 PNG sintéticos](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097641877/artifacts/15243962415). Capturas novas automatizadas previstas para sete áreas, Editor V6 tem smoke anterior. Sem inspeção/comparação dos PNGs neste ambiente.

## Estado e gate
79 famílias mapeadas: 63 parciais, 16 não implementadas, zero validadas integralmente. Não equivale a percentual de produto. Prova sintética não certifica paridade. Runner Windows não é Ryzen/RX7600 físicos. A UI egui continua experimental. Não migrar arquivos reais in-place. Próximos cinco passos [Ciclo 06](cycle-06-proposed.md), aguardam aprovação.

## Atualização de evidência
- [30a98afa](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098868736): product e alpha aprovados, 29 testes, smoke integrado de personagem/roteiro/ficha/Studio/reabertura/plano de 90 frames, além dos smokes anteriores. [Alpha 03](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098868736/artifacts/15245015802), 5.583.978 bytes. SHA-256 do ZIP informado pelo upload: 058b22e637096954719ac287d3881d31b595223e10143ca3e4876ff59ec1f6b9.
- [Mídia f7038ff9](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080935): aprovada com FFmpeg legado fixado e hash verificado, clipe H.264 sintético 640×360/30 FPS, 60 frames/2 s; frames 0 e 30, 921600 bytes RGBA cada, hashes distintos. [Resultado](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080935/artifacts/15245010748). Não é reprodução contínua, áudio ou exportação Full HD de produção.
- [46098974580](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098974580): alpha=in_progress, product=success.
- [46099080932](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080932): product=in_progress, alpha=in_progress.
- [46099080933](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080933): windows=in_progress.
