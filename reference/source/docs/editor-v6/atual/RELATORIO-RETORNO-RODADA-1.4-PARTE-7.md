# Relatório da rodada 1.4 — Parte 7

## 11. Fase G — IPC

- [Não feito] Em 1.4 não foi feita reconciliação atualizada de handlers, tabela canal a canal, checker scripts/architecture/check-ipc-validation.cjs nem fixture negativa; não há mudança no audit:architecture por esta fase.
- [Lido] Registro da 1.3 encontrou 132 ocorrências .handle() em electron/**/*.ts; 13 não continham chamada textual direta de assertTrustedSender. Doze tinham proteção indireta/guard próprio e uma era decorador de instrumentação. A contagem antiga de 180 incluía outros escopos e não foi reconciliada.
- [Não feito] Nome/canal individual daqueles 13 handlers e inventário completo de validação de dados não foram preservados no relatório 1.3 disponível; por isso a tabela solicitada canal→origem→dados é N/D, e não posso classificar handlers atuais sem nova investigação.
- [Não feito] O restante de ~48 casos entre 132 e 180 não foi classificado; .cjs/.js são uma hipótese de escopo, não uma contagem verificada.
- [Lido] A omissão real apontada no diagnóstico anterior era decorador/instrumentação, não um canal de usuário confirmado sem proteção. Não há evidência suficiente para afirmar risco de exploração nem para propor patch de canal específico.
- [Não feito] Checker e allowlist versionada permanecem pendentes; não executar implementação nesta tarefa de relatório.

## 12. Fases H e Z

- [Não feito] Fase H da rodada 1.4: sem useRenderCauseProbe, sem renders próprios por segundo/shallow-equal, sem harness de 10 edições reais e sem extensão de índices para balão/movimento. Não há resultado desta rodada.
- [Lido] Na 1.3, npm audit --omit=dev retornou 0 vulnerabilidades e npm audit completo encontrou 6 moderadas no toolchain de desenvolvimento. Não reexecutei audit aqui porque o pedido limitou novas verificações às verificações finais explicitadas e não pediu fase H.
- [Não feito] Fase Z: AGENTS-PROPOSTA.md não foi criado. Não foram consolidadas regras novas para AGENTS.md; o relatório registra evidências e pendências sem alterar regras do projeto.

## 13. Descobertas não previstas

| Severidade | Evidência | Corrigido? | Leitura/proposta |
|---|---|---|---|
| [Executado] Baixa | D0: 1/600 quadro difere; 18 pixels; delta máximo 1; foreground em x=260–493, y=1782–2096 | Não | Isolar camada interna em fixture maior se a reprodutibilidade visual virar requisito. Causa não provada. |
| [Executado] Média | D2: NUT2 alterou 1.764 pixels em seis amostras BGRA, delta até 72; MP4 amostrado frame 300 mudou 589.595 pixels | Sim, integração removida em 812e0c2b | Não reintroduzir sem identificar causa e zerar diferença acima do piso CFR. |
| [Executado] Média | D2: RSS amostrado de FFmpeg maior com NUT em 3/3 pares; soma dos processos também maior | Sim, candidato removido | Incluir memória no gate de transporte, não usar bytes evitados como substituto. |
| [Executado] Baixa | C3: tentativa de medição retornou exit 0, mas -v error suprimiu o marcador frames/bench e o runner rejeitou o resultado | Sim, runner ajustado para info; dados inválidos excluídos | Teste o protocolo observável do runner antes da série. Não foi falha do produto. |
| [Executado] Baixa | F1: 4 tentativas encontraram fixtures incompletas (faceAsset, flag, forma de cena única e cópia candidata) | Sim, referência final foi gravada sem sobrescrita | Harness sintético precisa imitar forma de captura por presença/ausência de vídeo. |
| [Executado] Média | C4: processExitCode externo ficou null nos 15 exports, embora job JSON passed=true, ffprobe e log de conclusão confirmem saída válida | Não | Melhorar coleta de exit code do harness numa fase futura; não classificar como falha do app. |
| [Executado] Média | Carimbos de parede no histórico do D2 (17:31–17:41 BRT) não se reconciliam com a bateria final registrada às 15:24–15:25 de 23/11/2026 | Não | N/D para causa. Tempos monotônicos de duração foram preservados; ordenar por timestamps de relógio sem corrigir proveniência é inseguro. |
| [Executado] Média | Disco C: tinha 7.597.674.496 B livres na checagem posterior, contra 59.197.665.280 B no início da rodada | Não | Planejar espaço e registrar nova checagem antes de outro dump; esta tarefa não criou dumps novos. |
| [Lido] Baixa | Git diff 860b8da6..HEAD mistura 7 commits de balões com medições/export; 47 arquivos, +11.586/−253 | Não | Não atribuir o crescimento inteiro à otimização do export. |
| [Executado] Baixa | D2 economizou bytes e CPU-s, mas ficou abaixo do gate de parede e piorou RSS/qualidade em NUT2 | Sim, código de integração revertido | Demonstra que bytes evitados não garantem export mais rápido ou seguro. |

## 14. Desvios do plano

- [Executado] D2 ficou no piloto de 40 s. Gate definido antes dos dados exigia ganho ≥5% tanto na mediana quanto no mínimo; resultados foram 3,28121574% e 2,74902872%. Também houve RSS maior em 3/3 e desvio visual; 200 s, 24 FPS, cancelamento e golden comparativo foram bloqueados conforme o gate.
- [Executado] O antigo critério “qualquer diferença de pixels reprova” foi substituído pelo piso CFR↔CFR conforme a própria regra da rodada 1.4. Em D1, controle teve diferença zero e NUT também zero, satisfazendo o critério.
- [Executado] F1 projetou o ruído D0 de 1/600 para até 1/90 quadro, teto de 18 pixels e delta 1. A tolerância é uma hipótese de fixture, não uma especificação visual geral do produto.
- [Executado] A2 versão antiga/nova deu diferença mediana +1,2649293509%, abaixo do gate de regressão de 2%, mas mudou também encoder (libx264→libopenh264). Portanto o teste não prova ruído puro nem isola a versão FFmpeg.
- [Executado] C4 teve 3 repetições por configuração, mas o perfil de 100 s dividiu em 6 partes em vez das 5 do plano, por duas metades e lotes de boca de 600 quadros. A comparação manteve a mesma segmentação entre braços; a conclusão foi limitada ao corte de 200 s.
- [Não feito] F2, E, G, H e Z não foram iniciadas nesta entrega. O escopo corrente foi produzir o relatório sem novas mudanças de código/dados nem iniciar outras fases. D0→F1/D1→D2 já executados; D2 falhou gates, encerrando apenas suas dependências.
- [Não feito] Não alterei .nvmrc, plano de energia, Defender, encoder padrão, workers padrão, configuração de UI, histórico Git ou destino de ZIP.
- [Suposição] Para o uso futuro do golden, manter piso CFR e registrar distribuição/bounding box por camada é melhor calibrado do que reprovar qualquer pixel; o limite final deve ser revisto após mais de uma captura sintética e um cenário de borda.
