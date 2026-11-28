# Fase 00 — critérios de saída

| Gate | Estado | Evidência / pendência |
|---|---|---|
| Identidade do snapshot, CRC, inventário | PASS | 1739 arquivos; dois ZIPs idênticos; auditor agregado |
| Perfil efetivo de exportação | PASS | Turbo CPU/libopenh264; C++ experimental excluído; 5 testes de contrato |
| Varredura preliminar de segurança | PASS (preliminar) | sem matches de tokens/chaves; flags de privacidade; sem liberação pública |
| Revisão completa por arquivo, ativos e licenças | ABERTO | 479 entradas de lock; direitos e notices pendentes |
| Referência original privada durável | ABERTO | original intacto localmente, sem backup remoto |
| Contratos funcionais e paridade | PARCIAL | mapa de sistemas; 23 testes anteriores + 20 testes de export + 5 testes de contrato; suíte completa não executada |
| Ambiente legado reproduzível | ABERTO | Node 22.16 abaixo do mínimo, zod ausente; Windows/FFmpeg fixado necessários |
| Baseline Windows 6000 quadros | ABERTO | histórico disponível, novo teste ainda não executado |
| Infraestrutura de auditoria | PASS | cinco testes sintéticos, saída agregada |
| Fase 00 concluída | NÃO | manter status aberto até evidências dos gates restantes |

Próximo trabalho: revisar grupos de código e ativos por arquivo; inventário de formatos e fixtures; reconstrução controlada do ambiente Windows; testes completos e baseline. Não avançar para escolha definitiva de stack sem baseline.

## Progresso adicional
13 arquivos de código original publicados com hashes Git normalizados, importação integral e backup privado continuam abertos. Núcleo CPU de referência novo executável e testado em paralelo à auditoria. Gates de fase 00 não impedem experimentação e desenvolvimento não destrutivos. ADR 0002 registra a liberdade de substituição do legado.
