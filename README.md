# Nymi

Editor desktop profissional de personagens, animação 2D, composição de cenas, timeline e produção audiovisual.

## Missão
Qualidade, estabilidade, fidelidade visual e desempenho medido acima da escolha de linguagem. Não confundir migração de framework com otimização do motor. Windows é a plataforma primária de validação inicial (decisão técnica provisória); manter o núcleo portável quando isso não prejudicar o produto.

## Estado em 27/11/2026
Fase 0 — auditoria e arquitetura. ZIP original extraído e CRC verificado: 1.739 arquivos, 49.976.778 bytes descompactados; revisão declarada d7266a28a9f796dfba810bf28d60d8bb8642ca06 (Dev-V2). SHA-256 do ZIP: 739dfced3cf9fcba0efeda1c4b081e4516b197ab2260db013d5fdf560fdcac5b. O ZIP original permanece referência imutável fora deste repositório público. A publicação integral está bloqueada até revisão de privacidade, licenças e recursos. Não foi feita alteração no código legado.

## Documentação
- [Auditoria e mapa funcional](docs/audit.md)
- [ADR 0001 — estratégia arquitetural e alternativas](docs/adr/0001-architecture.md)
- [Requisitos e plano de migração](docs/roadmap.md)
- [Protocolo de benchmarks e qualidade](docs/benchmarks.md)
- [Estado e continuidade](docs/status.md)

A documentação é criada incrementalmente. Não declarar desempenho, paridade ou implementação sem evidência. Nenhum framework de interface é definitivo antes do gate comparativo.

## Desenvolvimento
Branches por tarefa, PRs para mudanças estruturais, commits pequenos, testes e atualização do estado. Não publicar perfis reais, mídia privada, logs brutos, tokens ou ativos sem licença verificada. Não alterar ou migrar dados reais in-place. Utilizar fixtures sintéticas.

## Baseline e fundação
- [Perfil Turbo de produção](docs/baseline-turbo.md) — CPU/libopenh264, 1080p30, até 4 renderizadores; C++ experimental desligado.
- [Segurança e referência](docs/reference-security.md)
- [Gates da fase 00](docs/phase-00-gates.md)

## Implementação nova
- [Core nativo executável](core/README.md) — referência CPU C++20, não stack definitiva.
- [Código original parcial](reference/legacy/README.md) — isolado, hashes verificados, não buildable.
- [ADR 0002](docs/adr/0002-reference-core.md) — implementação paralela à auditoria; legado não restringe escolhas futuras.
