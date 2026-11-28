# Relatório da rodada 1.4 — Parte 8

## 15. A pergunta central: o que fazer agora

### Gargalos medidos

- [Executado] Parede percebida mediana no perfil de 200 s: 168.797,2359 ms. B2 separa preparo pré-job + movimento em 46.844,149999999255 ms; render em 119.471,86 ms; finalização em 3.550,66 ms. Somados, esses valores usam medianas de fases e não correspondem a uma única repetição.
- [Executado] C3 produtor isolado: 61,65128 s para 6.000 quadros, com quatro workers. C2 consumidor isolado com vídeo: 56,831574 s projetados para 6.000 quadros, equivalentes a 105,6 FPS agregados na medição de 150 quadros/worker. A soma de tetos dá E=0,991721849814676 frente aos 119,47186 s do render real.
- [Executado] No corte real, FFmpeg representa 56,8466% dos CPU-s medidos; renderers 16,5984%; main 14,7259%; GPU 9,2811%; outros papéis (filhos, harness e utility) somam 2,5445% pelos valores publicados na tabela B2. Render ocupou em média 6,946 threads lógicas das 12 durante a amostra.
- [Não feito] Não há decomposição de parede real que atribua cada ms a captura do renderer, espera de pipe ou FFmpeg. A ordem exata entre produtor e consumidor no export real é N/D. E próximo de 1 é evidência de pouca sobreposição, não prova de que uma tarefa específica causou backpressure.
- [Executado] Ordem por fatia de parede medida: render 119,47186 s > preparação pré-job+movimento 46,84415 s > finalização 3,55066 s. A hipótese de disputa de CPU pode explicar pouca sobreposição, mas não foi isolada como causa única.

### Próximo ganho barato e seguro

- [Executado] No laboratório C2, alterar apenas o limite de threads de 6 para 2 no caminho com vídeo mudou a mediana de parede de 6.582,4493 para 6.036,0858 ms por 600 quadros (−546,3635 ms; −8,3003%) e CPU de 61,907 para 57,905 CPU-s (−4,002 CPU-s; −6,4645%).
- [Suposição] Escala linear simples ×10 para 6.000 quadros daria ~5,463635 s e ~40,02 CPU-s de redução. É apenas projeção de laboratório; o export completo pode não reproduzir o ganho.
- [Não feito] Não houve A/B de export integral com threads=2; a mudança não foi aplicada. A próxima ação de baixo custo é 3 pares alternados de 200 s com controle atual vs threads=2, com o mesmo encoder, qualidade, memória, 9 emendas, A/V e arquivo final validados. Só promover se ganho de parede for repetível sem regressão de qualidade/memória.

### Maior ganho observado e limites

- [Executado] C3 removeu decode/scale do vídeo mantendo a composição restante: −2.303,9010 ms e −19,830 CPU-s por 600 quadros; projeção linear ×10: 23,039010 s e 198,3 CPU-s em 6.000 quadros.
- [Suposição] Essa projeção é o maior ganho experimental que preservou parte relevante da composição, mas remover o decode do vídeo não gera conteúdo equivalente ao export solicitado. Ela localiza um estágio caro e não constitui otimização pronta.
- [Executado] Filtros/composição→raw reduziu 3.871,5454 ms e 40,906 CPU-s por grupo de 600 quadros no laboratório. A saída não contém a composição nem o encode esperado; não é ganho viável de produto.
- [Executado] NUT evitou 10.998.365.444 B lógicos no corte de 40 s (73,66660668%), mas reduziu parede apenas 3,28121574% pela mediana e 2,74902872% pelo mínimo, aumentou RSS em 3/3 pares e NUT2 teve divergência visual. A integração foi removida.

### A meta de 90 s e a experiência de export

- [Suposição] Chegar a 90 s depende de reduzir preparo e render juntos; não foi demonstrado que esta máquina consiga. A distância da mediana 168.797,2359 ms até 90.000 ms é 78.797,2359 ms.
- [Executado] O orçamento ilustrativo de 90 s exigiria reduzir preparação de 46.844,15 para 25 s (−21.844,15 ms) e render de 119.471,86 para 60 s (−59.471,86 ms), mantendo finalização ≤5 s. Nenhum desses cortes foi validado em export integral.
- [Não feito] Um alvo substituto “realista” em segundos não foi medido. Não inventar alvo intermediário: medir threads, F2 e uma otimização do preparo em comparação integral antes de reduzir a meta.
- [Suposição] Se 90 s continuar fora de alcance após essas medições, a experiência pode explicar claramente as etapas de preparo/render/finalização, mostrar avanço e estimativa por etapa e permitir cancelamento seguro. Isso é proposta de UX, não foi implementado nem testado nesta rodada.

### Medição que vale antes de uma implementação grande

- [Suposição] Prioridade: export completo de 200 s atual×threads=2 em 3 pares alternados, após recuperar espaço livre e registrar ambiente. C2 encontrou diferença de parede −8,3003% num cenário controlado; somente o export de 6.000 quadros revela se essa redução sobrevive ao preparo e à captura, com áudio/emendas/qualidade.
- [Suposição] Depois, executar F2 sem vídeo (~200 s) e longo (~10 min) com o mesmo método e contadores de quadros/corridas. Eles separam a parcela do vídeo e verificam escala/memória/write UNKNOWN.
- [Suposição] Se o corte completo seguir dominado por render/preparo, decompor decode/scale e preparar assets/transições por identidade em fixture/cópia verificada. WebCodecs só merece spike completo depois de FPS e CPU-s comparáveis ao consumidor atual.

### Uma semana de trabalho proposta

1. [Suposição] Dia 1: recuperar espaço, registrar ambiente/versões e confirmar baseline 200 s no método que salva comando, binário exato, exit code e MP4.
2. [Suposição] Dias 2–3: A/B alternado com threads=2 e controle atual; exigir 3 pares, intervalo mínimo 60 s, parede/CPU/RSS, qualidade, emendas e áudio.
3. [Suposição] Dia 4: perfil sem vídeo (~200 s); identificar custo de personagem, boca/cabelo e preparo sem vídeo.
4. [Suposição] Dia 5: perfil longo (~10 min), somente se espaço livre comportar dumps/saídas com margem; verificar memória e write UNKNOWN.
5. [Suposição] Dias 6–7: escolher uma única hipótese de preparo ou decode/scale; microbenchmark, A/B integral, decisão promote/remova/inconclusivo. Não reintegrar NUT como atalho.

## 16. Perguntas e decisões para o dono do produto

- [Não feito] Defender: autorizar ou não uma exclusão de out/ para as próximas baterias? A lista atual de exclusões não pôde ser lida sem administrador; nenhuma configuração foi alterada.
- [Não feito] Git: autorizar preparar uma cópia mirror/backup para calcular uma proposta de redução do histórico? ZIP histórico SHA-256 B9A5D49F9447C46FC86CAD297F89718FF6B8D95F39D539D5B6A629EB9224CC2F permanece em out/ local ignorado; nenhum arquivo foi movido.
- [Não feito] Export: manter o encoder libopenh264 e 4 workers enquanto a comparação com threads=2 aguarda? Nenhuma opção padrão foi alterada. Não há motivo técnico para tornar NUT padrão ou opt-in após o gate falho.
- [Não feito] Experiência de produto: priorizar progresso de etapas/cancelamento, modo rascunho ou proxy de vídeo? São mudanças visíveis e não foram implementadas.
- [Não feito] Dados temporários: decidir retenção e destino durável dos relatórios brutos históricos fora do Git; o relatório atual lista o que ficou em out/.

## 17. Pendências, riscos e incertezas

### Ordem por dependência

1. [Executado] Há 7.597.674.496 B livres na última checagem, bem menos que 59.197.665.280 B no início; revisar capacidade antes de novos dumps/exportações longas.
2. [Não feito] Recuperar a proveniência dos horários do D2 e salvar argv, caminho real do FFmpeg, versão, exit code e timestamp monotônico/UTC por job.
3. [Não feito] Executar A/B integral threads=2 vs 4; só depois decidir se há otimização de encoder/configuração.
4. [Não feito] Completar F2 sem vídeo e 10 min; estes dois perfis são necessários para custo específico do vídeo, escala e pipe UNKNOWN.
5. [Não feito] Isolar a diferença foreground D0 por subcamada e testar se a tolerância F1 é estável.
6. [Não feito] Completar validações que D2 bloqueou: 200 s, 9 emendas, 24 FPS, cancelamento, endpoints por saída e golden dos dois braços.
7. [Não feito] Fase E WebCodecs, Fase G checker IPC e Fase H probe/índices seguem fora do escopo executado nesta rodada.
8. [Não feito] Escrever AGENTS-PROPOSTA.md depois da retrospectiva; esta entrega não altera AGENTS.md.

### Riscos

- [Executado] Se o próximo teste gerar múltiplos BGRA de 16.588.800 B/quadro, o espaço atual pode impedir a conclusão. Confirmar espaço e apagar apenas temporários próprios após hash/verificação.
- [Executado] A2 não separa FFmpeg de encoder, e D2 tem discrepância de timestamp; comparações finas dependem de melhorar a rastreabilidade.
- [Executado] D0 tem um ruído foreground pequeno e D2 tem diferença visual maior no NUT2; qualidade é gate independente de velocidade.
- [Não feito] Os 13 handlers históricos sem assert textual ainda não têm tabela atual canal/dados, então a auditoria IPC permanece sem conclusão.

### Três maiores incertezas

1. [Não feito] Quanto da diferença histórica 163.760 ms→168.797,2359 ms vem de versão/encoder, projeto/ambiente ou variação de máquina: A2 conflitou versão e encoder.
2. [Não feito] Quanto do tempo de render real é bloqueio do pipe causado por produtor ou consumidor: E laboratorial aproxima 1, mas os intervalos de espera não foram coletados no mesmo export de 6.000 quadros.
3. [Não feito] Se o NUT2 alterou olhos por transporte/PTS/encoder ou por não determinismo do frame de origem: causa não isolada; o candidato já foi removido.
