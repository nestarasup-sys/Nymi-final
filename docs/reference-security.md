# Referência original — integridade, privacidade e licenças

Os dois ZIPs recebidos são idênticos byte a byte (mesmo SHA-256); nenhum foi modificado. O auditor somente lê o ZIP e verifica CRC, limites, duplicidades case-insensitive, caminhos absolutos/traversal, links simbólicos e criptografia. Publica contagens agregadas, nunca valores encontrados ou caminhos individuais. [Relatório agregado](../reference/audit-d7266a28.json).

1.739 arquivos / 49.976.778 bytes; 1.728 UTF-8; 11 mídia/comprimidos (seis fixtures golden comprimidas e cinco imagens/ícone/GIF); oito logs. Nenhum padrão pesquisado de token ou chave privada. Heurísticas desta rodada: 9 arquivos com possível caminho de perfil, 3 com e-mail e 3 com URL userinfo. Contagem é por arquivo, não ocorrência; padrões distintos da auditoria anterior. Falsos positivos e negativos possíveis; não há liberação para publicação.

## Licenças
479 entradas de dependência no lockfile, todas com metadados de licença. 337 MIT, 45 Apache-2.0, 40 ISC, 12 MPL-2.0 e 14 com LGPL entre as expressões declaradas, entre outras. São metadados declarados, não SBOM validada ou análise jurídica. Sem LICENSE raiz nem campo license no manifesto do app. O manifesto de distribuição FFmpeg exige variante LGPL e evita flags GPL/nonfree. Antes de release: inventariar avisos, fontes, binários reais e obrigações, verificar licenças de imagens/fontes/fixtures, escolher política do código próprio e separar dados pessoais. Nenhum ativo original publicado.

## Política de importação
A. Código: revisão por arquivo, excluir credenciais e dados de exemplo reais, preservar semântica e rastrear hash/alterações.
B. Logs e relatórios: não publicar brutos; apenas métricas redigidas.
C. Imagens, ícone, GIF, goldens: manter em quarentena até confirmar proveniência.
D. Scripts de publicação, atualização, migração: não executar automaticamente; auditar antes de reutilizar.
E. Original: manter ZIP intacto fora do Git público; cópia privada durável ainda pendente. Não confiar em armazenamento temporário da sessão. Não publicar o legado por conveniência nem declarar auditoria finalizada por regex.

Comando: `python tools/reference_audit.py /caminho/arquivo.zip`. Saída pública agregada; código e testes sintéticos versionados. Ferramenta não extrai arquivos e nunca concede liberação automática.
