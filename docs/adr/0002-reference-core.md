# ADR 0002 — referência executável antes do motor final

Aceita: iniciar implementação concreta de um núcleo CPU determinístico, separado do legado, para testar semântica, validar entradas e gerar goldens. C++20 foi escolhido para este experimento porque GCC e CMake estão disponíveis no ambiente; não constitui escolha definitiva para produção. O candidato GPU deve implementar o mesmo contrato de avaliação/render, sem inferir que o mais rápido em um teste de cursor é melhor para o produto.

O perfil Turbo do original é somente um ponto comparativo. Pode-se substituir codec, transporte, banco, UI, renderer, linguagem e formato de persistência desde que haja resultados superiores e migração/compatibilidade funcional verificadas. A exigência de baseline não impede progresso paralelo de implementação. O primeiro núcleo não tem dependência de Electron, Node, Qt ou WIC.

Decisão de produto: não manter restrições do legado por conveniência. Contratos públicos versionados e testes de paridade precedem substituições. Próximos passos: contrato de cena serializado, amostragem e cor, keyframes/pivot, fixture com sprites reais sintéticos, implementação GPU candidata e medição comparativa. Não confundir goldens sintéticos com fidelidade integral ao original.
