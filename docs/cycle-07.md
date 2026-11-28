# Ciclo 07 — primeira rodada de implementação

Base: 1b51a38be30ba77dff42c4599bef50d88045b174, referência d7266a28 preservada. Autorização: pedido de continuidade do Ciclo 07. Escopo incremental, não conclusão dos cinco gates. A branch de revisão não substitui main ou Alpha 04.

| Frente | Entrega | Gate aberto |
|---|---|---|
| 1. Autoria Gacha | Duplicação com ID novo e revisão zero, aparência e referências fixadas; edição independente; botão no Customizar. Validação antecipada das ligações de roupa antes de publicar. | Ponte corporal, pares, cola/corte, montagem, atalhos, importação V15.2 e comparação visual equivalente. |
| 2. Temporal | Regressão do intervalo semiaberto de expressão e seek para trás no mesmo avaliador. | Boca/piscar/cabelo, sobreposição, intro/cards/GIF, áudio playback/seek e paridade 24/30 com legado. |
| 3. Hardware | Script de qualificação existente passa a repetir/alternar CPU/OpenH264, DX12/OpenH264 e DX12/AMF, verificando saída e relatório; falha explícita. | Execução na RX7600 física, fixture representativa, RAM de filhos, VRAM, qualidade e comparação Turbo. |
| 4. Confiabilidade | Cancelamento de ffprobe e verificação final antes de publicação; teste de processo e smoke de cancelamento que não aceita erro arbitrário. | Cancelamento em hash/cópia durante execução, filhos de processos, falta de espaço, recuperação de crash, backup externo, migração. |
| 5. Aceite | Testes adicionados e matriz anotada sem promoção de estados. | CI locked Windows, J1–J6 reais, capturas equivalentes, revisão do autor e pacote Alpha 05 aprovado. |

## Evidência e limites

O CI da base 67ce1616 passou (run 46100172721); qualificação e integridade de 1b51a38b passaram na consulta inicial, ecossistema pendente. O primeiro commit desta rodada c721b65c disparou os workflows Windows. Nenhum resultado de teste novo deve ser presumido. Ambiente da sessão não oferece toolchain Windows/RX7600; clone local não disponível. Inventário da árvore completa, leitura seletiva de documentos e arquivos relevantes, não leitura linha a linha da referência inteira. Matriz histórica 79 famílias, 64 partial, 15 not_implemented, 0 validated; nenhum estado promovido. Os testes Rust adicionados ainda dependem de execução em CI.

A duplicação não copia fichas, roteiros ou instâncias de cena: novo ID é independente, mantém a origem legada como proveniência. O controle foi inserido no painel de metadados existente; fidelidade visual ainda não aferida. A validação de hash sintática na publicação de roupa não substitui a verificação CAS no save. A publicação do MP4 tem um ponto de commit (hard link); cancelamento após esse ponto não desfaz o resultado. O probe encerra processo direto, não garante encerramento de descendentes. O script físico mede apenas working set do processo principal e verifica integridade, não equivalência visual nem qualidade de codec.

## Retomada

Revisar PR, confirmar CI da revisão exata, corrigir falhas, comparar capturas e concluir as lacunas acima. O [Ciclo 08 proposto](cycle-08-proposed.md) não está aprovado nem iniciado. Não publicar Alpha 05 com base somente no código.

## Segunda rodada — continuidade autorizada
- Revisão 468cc5da: [ecosystem Windows](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46100912422), [export curto](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46100912395), mídia e referência aprovados. Não qualifica hardware físico.
- 63b74540: Fabricador permite editar vínculo/centro/escala/rotação, copiar para âncora explícita, cortar horizontalmente sem sobrescrever asset (rotação relativa zero), ordenar na mesma camada e publicar revisão imutável. Guardas de rascunho. Recovery verifica digest de mídia; backup rejeita lock de publicação na raiz, CLI seleciona projeto externo; hash cancelável. Novos testes.
- 77ab861d: sequência cíclica CAS de 120 frames do warp compartilhado, pequena e limitada por orçamento de atlas; Studio guarda snapshot e materializa ciclo para Scene CPU/DX12. Fixture sintético 200s/6000 frames com cabelo, face, legendas e mídia real. Regressão compara hash do preview com snapshot e seek/loop. Não é animação de cabelo integral do legado: não acompanha head acceleration; projetos acima do orçamento recebem aviso explícito e export é rejeitado.
- Qualificação: workflow longo dedicado CPU; amostragem DXGI no processo de export, RAM aproximada de descendentes, SSIM/PSNR comparado ao primeiro CPU; reutilização de buffer readback. Resultados ainda pendentes. Script físico não foi executado.
- Escopo incompleto: cola/ponte e pares automáticos, import V15.2 integral, UI/áudio playback, equivalência visual e temporal, cancelamento com filhos, falta de espaço e recuperação de crash, hardware físico e Alpha 05. Não elevar estados na matriz.

- Importação React V15.2: campos narrativos e duração da seção, bytes originais CAS recuperáveis, relatório de recursos ainda não convertidos e bloqueio da produção incompleta. Não declara importação integral. Teste de round-trip da fonte e gate de produção.

- Vídeos sobrepostos: até quatro decodificadores concorrentes, ordem explícita e mesma composição no preview e exportador, teste de intervalo, orçamento e comparação de região codificada. Fixture longo inclui sobreposição. CI pendente; sem afirmação de paridade de cards ou layout interativo.

- Boca/piscar: amostras discretas e relógio de piscada portados dos contratos TypeScript fixados, composição independente de seek e faixa de exportação, olho sobre expressão sem alterar boca; teste golden de relógio. Padrão 30 frames, sem controles completos de export nem paridade de sprites combinados.

## Evidência de execução — continuidade de 28/11/2026

- 63b74540 e 77ab861d: ecossistema Windows aprovado, incluindo testes de autoria/recuperação e ciclo de cabelo da respectiva revisão.
- 255ace4c: [exportação curta](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46101506845) e [qualificação audiovisual longa](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46101506871) aprovadas. Log confirma 6000 quadros renderizados, 1920×1080, 30 FPS, 200 s, CPU OpenH264/AAC, 9.600.000 amostras de áudio, MP4 validado, SHA-256 e restauração do backup. [Artefato do relatório](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46101506871/artifacts/15246235487), SHA-256 do ZIP: 3559376e42a135b59360e2145fb3146aac03d6628a77c0f516b063ae8f92be87. Fixture sintético e runner hospedado: não equivale ao hardware físico, nem demonstra comparação Turbo.
- ab023cba: importação parcial V15.2 com fonte preservada; f5827643: sobreposição limitada de mídia; e47e3cd4: relógios determinísticos de boca/piscar. Integridade da referência aprovada na última revisão. Na consulta, [ecossistema](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46101815280), [export curto](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46101815203), [export longo](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46101815134) e [qualificação Windows](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46101819767) ainda em andamento. Não atribuir evidências anteriores à última revisão de código.

Gates restantes: autoria automatizada (pares, cola/ponte corporal e montagem), conversão integral V15.2, playback de áudio, intro/cards/GIF e equivalência temporal/visual completa; testes de filhos de processos, falta de espaço, crash e migração; benchmark físico e jornadas J1–J6 completas. Script de hardware agora inclui RAM aproximada de descendentes, telemetria DXGI e SSIM/PSNR diagnósticos, mas não foi executado no alvo. Sem promoção Alpha 05, sem merge de main, sem início do Ciclo 08. PR #1 permanece rascunho. Autorização por ciclo, sem pedir novas aprovações a cada tarefa interna; fechamento exige evidência, não apenas implementação.
