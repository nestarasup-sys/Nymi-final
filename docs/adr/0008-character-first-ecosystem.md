# ADR 0008 — Ecossistema centrado em personagens, não na timeline

Estado: direção aceita a partir da definição explícita do autor; módulos e interfaces abaixo são arquitetura-alvo, não implementação. Substitui a interpretação global do ADR 0007 e os pesos de escolha centrados em exportação do ADR 0001. Não invalida seus contratos de cena, render ou persistência.

## Contexto e decisão

O `product::Document` atual contém duration, tracks, parts, keys e background. É um documento de composição temporal, não o modelo universal de Nymi. O Alpha 01 é uma fatia vertical do subsistema audiovisual, não a UI final. Não exigir timeline para catálogo, personagem ou roteiro. Manter código e testes existentes; extrair/reutilizar utilidades de armazenamento, avaliação, rig e render por contratos pequenos, quando necessário, sem renomeação destrutiva nem mudança de schema nesta revisão documental.

Arquitetura modular local, sem microserviços ou bancos separados por obrigação. Limites lógicos, dependências acíclicas, comandos transacionais e interfaces versionadas; escolha física de banco/manifestos e toolkit continua por evidência.

| Domínio lógico | Autoridade e dependências |
|---|---|
| Catálogo Fabricador | IDs estáveis de modelos/partes/poses/roupas/cabelos/face/presets, revisões, assets, metadados, anexos e regras de compatibilidade. Possui fontes publicadas; não depende de personagens ou vídeos para existir. |
| Personagens | ID, nome, metadados, aparência, referências ao catálogo e overrides individuais; CRUD, organização, thumbnails e revisão. Uma biblioteca canônica; Customizador e seletores são clientes do mesmo serviço. |
| Roteiros | ID, elenco referenciado, fichas ligadas a characterId, relações, textos, seções, mídia e origem de importação. Dono das informações narrativas; nunca sobrescreve visual do personagem implicitamente. |
| Studio / composição | Documento de cena, instâncias com IDs próprios, transforms, fundo/objetos, expressão/pose local, texto/prints. Referencia personagens/revisões e assets; não é obrigado a ter duração de vídeo. |
| Editor audiovisual | Documento de timeline, clipes, tempo/áudio, mídia, transições, cards/intro, instâncias do elenco e overrides; usa composição compartilhada e conversão explícita de roteiro. |
| Bibliotecas de mídia | Identidade, metadados e referências a recursos compartilhados, gestão de referências e disponibilidade. |
| Serviços comuns | CAS por hash, manifestos/versões, validação, migração por cópia, comandos, undo/recovery, cache, scheduler, rig, resolver de aparência e render. Sem dependência de UI, vídeo ou catálogo concreto nas primitivas inferiores. |
| Shell Nymi | Navegação entre áreas, seleção, estados de salvamento, acessibilidade, cancelamento e erros. Carregamento sob demanda para reduzir RAM; nenhuma área precisa abrir o editor para funcionar. |

Fluxo: Fabricador → revisão de catálogo → Personagem/Customizador → resolver de aparência (pose, paleta, roupa, cabelo, face, rig) → preview de personagem, Studio ou Editor V6. Roteiros referencia personagens e mídia, gerando instruções de composição/edição via adaptador explícito. Renderizador e codecs não são autoridade de dados. Preview/export usam o mesmo avaliador visual para entradas equivalentes; clocks de vídeo só no domínio temporal. Canvas de autoria e recursos preservam dimensões próprias, saída de vídeo Full HD.

## Identidade, continuidade e segurança

- IDs distintos para item de catálogo, personagem, ficha/roteiro, instância em cena, bloco e asset; hash do asset não substitui ID semântico. Nomes/slots são metadados, não identidade global. Mapear IDs do legado.
- Revisões e dependências rastreáveis: pin de snapshot onde o legado exige (pose antiga não é corrupção); atualizar referências explicitamente ou de acordo com regra funcional verificada, preservar overrides. Editor não grava na fonte por efeito colateral. Cache inclui revisões relevantes e resultados assíncronos têm guardas de obsolescência.
- Gestão de referências cruzadas: inventariar consumidores antes de exclusão/publicação, impedir perda silenciosa; políticas de bloqueio, confirmação, retenção de snapshot ou desvinculação devem respeitar o contrato legado e ser testadas. Não introduzir cascatas destrutivas. Salvar e recuperar por domínio, transação coordenada somente quando cruzar fronteiras.
- O mesmo personagem deve aparecer em Customizador, roster, Roteiros, Studio e Editor com identidade e aparência consistentes; diferenças de pose/expressão/override locais são intencionais. Nunca salvar uma imagem achatada como única representação editável do personagem.
- Export isolado e com limites; criação de personagem, navegação, salvar e áudio/preview interativo têm prioridade em uso simultâneo. GPU física não é condição para existir uma biblioteca de personagens; falha gráfica não deve corromper dados.

## Critérios arquiteturais revisados

Gates eliminatórios: jornadas J1–J6 de [identidade](../product-identity.md), paridade funcional/visual por área, integridade, acessibilidade, estabilidade, licenças e Windows alvo. Depois comparar, em cargas representativas: autoria/personalização e navegação (25%), preview/composição/export audiovisual (25%), estabilidade/memória/recuperação (25%), manutenção/segurança (15%), distribuição (10%). Pesos são proposta de engenharia, sem pontuação ou vencedor sem métricas. Medir catálogo grande, criação/edição de personagem, alteração de roupa/rosto/cabelo, troca de áreas, roteiro e export; não decidir toolkit só por FPS de vídeo. Rust/wgpu DX12 permanece candidato implementado; egui provisório, sem decisão final baseada só em timeline. Nenhuma meta técnica de hardware foi alterada.

## Consequência imediata

Ciclo 04 começa, após aprovação, pela base de domínios, shell multiárea e biblioteca de personagens, depois recursos de autoria e integração. Roteiros recebe contrato de fronteira agora e implementação dedicada no Ciclo 05 (antes da integração audiovisual), incluindo fichas e vínculo por ID. Ciclos 06/07 mantêm export profissional e aceitação de todas as áreas. Nenhum código Rust ou referência oficial é alterado pela presente decisão.

## Restrição de experiência visual (posterior)
A arquitetura lógica não determina reorganização de telas. Preservar navegação horizontal e gerenciamento de personagens dentro de Customizar; toolkit será avaliado por fidelidade a todas as interfaces reais, não só performance. [Protocolo visual](../visual/README.md).
