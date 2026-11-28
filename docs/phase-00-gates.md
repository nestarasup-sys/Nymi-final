# Fase 00 — critérios de saída (atualizados após ciclo 01)

| Gate | Estado | Evidência / pendência |
|---|---|---|
| Identidade do snapshot, CRC, inventário | PASS | 1739 arquivos, SHA pinado |
| Referência publicada e preservada | PASS | ZIP público do usuário, 1725 arquivos extraídos, verificação CI e manifesto |
| Perfil real de exportação | PASS | Turbo CPU/libopenh264, C++ experimental excluído; histórico apenas |
| Varredura preliminar de segurança | PASS preliminar | 14 exclusões da cópia expandida; ZIP original público contém o conteúdo integral |
| Licenças de distribuição e avisos | ABERTO | revisão de ativos e dependências antes de release |
| Contratos funcionais e paridade | PARCIAL | matriz 12 contratos, 34 casos de movimento, 515 resultados locais, paridade sintética |
| Ambiente legado reproduzível | PARCIAL | Node v22.22.0 Windows e npm ci sem lifecycle scripts passaram; 584/586 testes, zero módulos ausentes; build desktop pendente |
| Baseline Windows 6000 quadros | ABERTO | histórico disponível, reprodução pendente |
| Infraestrutura nova | PASS | CI CPU Linux/Windows, ASan/UBSan, wgpu software, documentos e demo |
| Fundação de produção completa | NÃO | não bloquear experimentação independente; preservar gates |

O ZIP oficial não depende de repositórios antigos. Fase 00 e experimentação avançaram em paralelo; não interpretar pendências como impedimento à construção de código.
