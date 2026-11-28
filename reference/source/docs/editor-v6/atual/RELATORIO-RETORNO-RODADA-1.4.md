# Relatório de retorno — rodada 1.4

## Resumo executivo

- [Executado] A mediana de clique→arquivo disponível no corte de 200 s/6.000 quadros foi 168.797,2359 ms; 90.000 ms não foi alcançado.
- [Executado] A parede medida divide-se em render 119.471,86 ms, preparo pré-job + movimento 46.844,149999999255 ms e finalização 3.550,66 ms, usando medianas separadas.
- [Executado] FFmpeg somou 524,641 CPU-s (56,8466%); renderers 153,188 CPU-s (16,5984%); main 135,906 CPU-s (14,7259%); GPU 85,656 CPU-s (9,2811%).
- [Executado] NUT evitou 73,66660668% dos bytes lógicos no piloto de 40 s, mas só ganhou 3,28121574% de parede mediana, aumentou RSS em 3/3 pares e uma saída NUT divergiu visualmente. A integração foi removida em 812e0c2b.
- [Executado] C2 laboratório encontrou opção threads=2 com parede −8,3003% e CPU −6,4645% por grupo de 600 quadros com vídeo. [Não feito] Export integral com essa opção ainda não foi executado.
- [Suposição] Próxima rodada deve medir antes de implementar: A/B integral threads=2; depois F2 sem vídeo e longo se houver espaço livre suficiente. A meta de 90 s permanece sem prova de viabilidade.
- [Executado] As verificações finais em 23/11/2026 terminaram com exit code 0: typecheck, auditoria, Vitest V6, refactor, build e diff --check. Contagens constam na Parte 1, seção 3.
- [Executado] O relatório tem 11 arquivos no total, este índice e 10 partes. Cada arquivo foi salvo com até 300 linhas físicas; os dados brutos referenciados permanecem em out/ e não entram no Git.

## Conteúdo

1. [Parte 1 — identificação, marcos e verificações finais](RELATORIO-RETORNO-RODADA-1.4-PARTE-1.md) — seções 1–3, commits, máquina, flags, resultados por marcos e verificações.
2. [Parte 2 — fase A, ambiente e Git](RELATORIO-RETORNO-RODADA-1.4-PARTE-2.md) — seção 4, blobs, comparação FFmpeg, ambiente por bateria e inventário.
3. [Parte 3 — fase B e P](RELATORIO-RETORNO-RODADA-1.4-PARTE-3.md) — seções 5–6, relógios, paredes, CPU/RSS, preparo e orçamento.
4. [Parte 4 — fase C](RELATORIO-RETORNO-RODADA-1.4-PARTE-4.md) — seção 7, variantes v0–v4, custos por estágio, AMF e workers.
5. [Parte 5 — D0, F e F2](RELATORIO-RETORNO-RODADA-1.4-PARTE-5.md) — seção 8, determinismo, teste dourado e perfis ausentes.
6. [Parte 6 — D1, D2 e E](RELATORIO-RETORNO-RODADA-1.4-PARTE-6.md) — seções 9–10, critério NUT, A/B, decisão e WebCodecs.
7. [Parte 7 — G, H, Z, achados e desvios](RELATORIO-RETORNO-RODADA-1.4-PARTE-7.md) — seções 11–14, IPC, UI, retrospectiva, riscos encontrados e plano executado.
8. [Parte 8 — decisão e pendências](RELATORIO-RETORNO-RODADA-1.4-PARTE-8.md) — seções 15–17, recomendação, perguntas ao dono e incertezas.
9. [Parte 9 — dados brutos](RELATORIO-RETORNO-RODADA-1.4-PARTE-9.md) — seção 18, inventário de arquivos em out/, resumos das baterias, diff e trechos de produção.
10. [Parte 10 — dados brutos e JSON das execuções](RELATORIO-RETORNO-RODADA-1.4-PARTE-10.md) — seção 18, resumos de B1/A2/D0/D1/D2, linhas JSONL completas de C4, diff e trechos de produção.

## Status resumido

| Fase/marco | Status | Evidência curta |
|---|---|---|
| [Executado] M0 / baseline | concluída | Suite e diário iniciados; ver Parte 1 |
| [Executado] M1 / B e P | parcial | Etapas medidas; paralelismo de preparo e limpeza isolada N/D |
| [Executado] M2 / C | parcial | C1–C4 executadas, com variantes sem vídeo faltantes |
| [Executado] M3 / D0 e F1 | concluída | Piso de 1/600 quadro e golden sintético aprovado |
| [Executado] M4 / D1 e D2 | parcial, encerrada pelo gate | D1 passou; D2 curto falhou em velocidade/memória/qualidade; 200 s bloqueado |
| [Não feito] M5 / E | não iniciada | Sem benchmark WebCodecs |
| [Não feito] M6 / G | não iniciada | Sem checker IPC |
| [Não feito] M7 / H | não iniciada | Sem probe UI/índices nesta rodada |
| [Executado] M8 / Z | parcial | Relatório escrito; AGENTS-PROPOSTA.md ausente |
| [Executado] A | parcial | Peso/FFmpeg registrados; checklist incompleto |
| [Executado] B | parcial | Parede/CPU registradas; atribuição por worker incompleta |
| [Executado] P | parcial | Preparo >30 s; P3 inconclusiva |
| [Executado] C | parcial | Laboratórios e workers; lacunas listadas |
| [Executado] D0 | concluída | Capturas comparadas |
| [Executado] F | parcial | F1 executada; F2 não executada |
| [Executado] D1 | concluída | Replay pixel idêntico em 1.200 quadros |
| [Executado] D2 | abandonada após gate | Integração NUT removida |
| [Não feito] E/G/H/Z | não iniciadas | Sem implementação/teste adicional nesta entrega |

## Conclusão para a próxima decisão

- [Suposição] Recomendo mais medição, não uma implementação grande agora. Primeiro teste A/B integral de 200 s com threads=2; depois complete os perfis F2 e melhore proveniência/atribuição de processo.
- [Executado] M4 não foi considerado concluído como plano integral: D1 abriu D2; D2 foi executado em 40 s, falhou o gate pré-registrado e encerrou as validações dependentes. Nenhum export de 200 s NUT ocorreu.

## Referências de método

- [Lido] Plano: [RODADA-1.4-PLANO.md](RODADA-1.4-PLANO.md).
- [Lido] Diário de medições: [EXECUCAO-1.4.md](EXECUCAO-1.4.md).
- [Lido] Inventário de experimentos: [EXPERIMENTOS.md](EXPERIMENTOS.md).
- [Executado] Arquivos brutos grandes estão em out/editor-v6-stress/, com tamanho e SHA-256 listados na Parte 9. out/ é ignorado pelo Git; para entregar as medições a outro analista, essa pasta de evidências precisa acompanhá-lo.
- [Executado] Nenhum código, dado bruto, preset ou projeto foi alterado para compor o relatório. O PROMPT-AGENTE-RODADA-1.4.md não rastreado antes desta escrita foi preservado.
