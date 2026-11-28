# Ciclo 06 — exportação Full HD e consolidação

Autorização: cinco passos do Ciclo 06. Referência oficial d7266a28, intacta. Alvo Windows 11 x64, Ryzen 5 4600G, RX 7600 8 GB, 16 GB RAM, SSD SATA; 1920×1080, 24/30 FPS. Sem 4K. Rodada implementada, gates de paridade e hardware abertos; não é conclusão integral do ciclo.

## 1. Consolidação funcional e visual
- Backup verificado por SHA-256 e restauração em nova pasta, sem sobrescrever original; escopo da raiz selecionada, não projetos externos. Logs Dev possui ações assíncronas; teste de corrupção e restauração.
- Comparação manual de capturas reais de CI: [legado 12 PNGs](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097641877/artifacts/15243962415), 1104×681; [Alpha 03 sete PNGs](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46098974580/artifacts/15244238177), 1024×768. Inspeção individual de Customizar, Studio e Fabricador. Fixtures e escala diferentes: não é teste pixel a pixel.
- Customizar: coleção de cartões em duas colunas, miniaturas assíncronas com cache limitado, área de prévia maior, banner e módulos magenta, controles de zoom. Studio: ferramentas à esquerda, elenco à direita, inspetor flutuante. Navegação horizontal com marca e paleta do legado. Commits ca71813d, 67ce1616. Capturas comparativas da revisão nova ainda pendentes.
- Fabricador: ponte corporal, roupas articuladas (pares/cola/corte), todos os slots, montagem/camadas/juntas e migração integral V15.2 continuam abertos.

## 2. Motor audiovisual
- product/src/audiovisual.rs: plano CAS versionado, vídeo imutável local, legendas PT/EN rasterizadas com Segoe UI instalado, compartilhamento preview/Print/export; ainda não replica todos os balões/estilos.
- product/src/ecosystem.rs: roteiro/Studio materializam clipes, falas temporizadas, metadados e snapshots. e7669f1a preserva chaves de movimento e variantes faciais; troca de face por intervalos; não é sincronismo labial automático.
- Timeline a 30 FPS, saída 24/30, amostras 48 kHz; corte de parte folha preserva amostras inteiras da curva smoothstep com limite de 10 mil chaves. Grupos, intro/cards/GIF, sobreposição de vídeo, reprodução contínua com áudio e deformação capilar temporal ainda pendentes. Recursos não resolvidos explicitamente bloqueiam exportação quando sinalizados; não alegar render de projeto legado completo.

## 3. Otimização
- 17cdc39f: reutiliza raster base quando comandos e fundo iguais; cache de quadro final quando composição inteira estática, fila limitada e Arc. DX12 usa atlas residente e ainda faz readback. tools/windows/qualify-export.ps1 compara CPU/OpenH264, DX12/OpenH264 e DX12/AMF; registra tempo e working set do CLI, não grupo de processos completo.
- Relatório da revisão e7669f1a mostra 31 renders base para 60 quadros a 30 FPS (29 evitados), 25/48 a 24 FPS e 16/30 no intervalo. Reutilização final 0, pois vídeo muda. Não extrapolar para projetos reais.

## 4. Exportação
- product/src/export.rs e project-cli export: FFmpeg LGPL fixado na CI, entrada RGBA contínua, H.264 OpenH264 ou AMF explicitamente selecionado, AAC estéreo 48 kHz, 12 Mbps, BT.709 limited, 24/30, intervalo, progress/cancel, relatório JSON. FFprobe valida candidato, SHA256, publicação atômica por hardlink sem sobrescrever arquivo. Interface Alpha 04 em studio/alpha/src/export_ui.rs; seleção de FFmpeg local, CPU para composição na GUI; DX12 export CLI experimental.
- [CI inicial](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099701044) e [artefato](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099701044/artifacts/15245071692): 60/48/30 quadros, 2210/1755/1198 ms. Cancelamento após 2 quadros sem MP4 incompleto.
- [CI e7669f1a](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099988404) e [artefato](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099988404/artifacts/15244664863): 1681/1309/974 ms; 60/48/30 quadros; áudio esperado 96000/96000/48000 amostras, decodificado 96256/96256/48128 (padding AAC). RMS ~2041; erro médio absoluto por byte 0,019390625 na região da legenda preview vs H.264. Apenas fixture curta sintética, não equivalência com legado. Não inferir ganho percentual entre runners.
- Comparação Turbo CPU 4 renderizadores de 200s com áudio/cabelo/face não executada em hardware físico; baseline histórico 158,484 s não diretamente comparável. AMF não validado; sem fallback silencioso. Nenhuma conclusão sobre velocidade na RX7600.

## 5. Qualificação
- [Ciclo 05 final](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099080932) aprovado. [Alpha 04 intermediária ec73d562](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099883413) product e alpha aprovados, inclui 6000-frame seek e três smokes GUI. [Pacote](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099883413/artifacts/15244689892).
- Falhas E0277 em teste de split e variável shadow no Print corrigidas em 2889b5aa e ec73d562; build intermediário posterior aprovado.
- [e7669f1a](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099988399) product e alpha concluídos com sucesso, incluindo seek e três smokes GUI. [Pacote e7669f1a aprovado](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46099988399/artifacts/15245112553). [Última revisão 67ce1616](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46100172721) em CI na última consulta. Não substituir pacote aprovado por revisão pendente.
- Matriz 79 famílias: 64 partial, 15 not_implemented, 0 validated. Não é percentual de produto. Gates de UI/fluxos J1–J6, migração, hardware e comparação real continuam abertos.
- Próxima rodada: [Ciclo 07 proposto](cycle-07-proposed.md), sujeita à aprovação conjunta. Não declarar substituição de produção.
