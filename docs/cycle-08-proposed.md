# Ciclo 08 — proposta de fechamento funcional e produção

Aguarda aprovação e avaliação dos gates ainda abertos no [Ciclo 07](cycle-07.md). Nenhuma etapa iniciada. Alvo Windows 11 x64/4600G/RX7600/16 GiB/SATA/Full HD; referência d7266a28 imutável.

1. Fabricador e Customizar: reconciliar controles por ID, fechar pares, cola/corte, pontes corporais e juntas; publicar versões e testar dois personagens/poses sem perda de overrides. Gate: J1–J3 por fixture e capturas Windows equivalentes.
2. Roteiros, Studio e Editor V6: round-trip V15.2, intro/cards/GIF, face/cabelo e áudio sincronizado, com rejeição explícita de recursos faltantes. Gate: J4–J6, goldens de frame e eventos a 24/30 FPS.
3. Persistência e recuperação: backup de projeto externo por cópia, teste de crash/reabertura, corrupção, falta de espaço e conflitos; migração nunca in-place. Gate: nenhum original alterado, restore verificado por inventário e hash.
4. Pipeline físico e performance: executar fixture representativa de 200 s, medir cinco repetições, RAM do grupo e VRAM DXGI, qualidade e tempo comparáveis ao legado. Gate: relatório reproduzível, sem fallback silencioso; se não houver hardware, manter gate aberto.
5. Consolidação Windows: CI locked, J1–J6, inventário visual, matriz granular, pacote portátil e notas de uso. Gate: revisão aprovada pelo autor, nenhum defeito crítico, sem release candidate se paridade/hardware/licenças ainda estiverem abertos.

Sugestão posterior: Ciclo 09 para distribuição, atualização/rollback, segurança e acessibilidade; Ciclo 10 para aceitação final e substituição do legado somente mediante evidências. Não iniciar ambos automaticamente.
