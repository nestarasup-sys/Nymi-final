# Inventário detalhado do hardware — relato do usuário

Dados detectados/relatados e fichas técnicas são fontes diferentes. Não há acesso direto a este PC. Os parâmetros de otimização estão em target-hardware.md. Não armazenar números de série, MAC, nome de máquina, EDID bruto ou dados pessoais; capacidade livre transitória não é requisito.

| Componente | Dados fornecidos |
|---|---|
| CPU | Ryzen 5 4600G with Radeon Graphics, AM4, x86-64, 6 núcleos/12 threads, 3,7 GHz base/até 4,2 GHz boost, 384 KB L1, 3 MB L2, 8 MB L3, 65 W TDP, iGPU Radeon 7 CUs até 1900 MHz. Frequência observada ~3,7 GHz, variável. |
| Placa-mãe/BIOS | BAZAM & PICHAU B450M-DA, B450, AM4, micro-ATX, AMI 5.17 de 15/10/2023. Especificações declaradas: 2 slots DDR4, até 64 GB, dual-channel, 1866–2933 MT/s, OC 3200+ dependente da configuração, 4 SATA III, 1 PCIe 3.0 x16, 2 PCIe 2.0 x1, Gigabit, ALC897 7.1. Ocupação física não verificada. |
| RAM | 2x8 GB DIMM DDR4, 2667 MT/s, canais A/B detectados, ~15,39 GiB utilizáveis. Dual-channel não confirmado, fabricante/part number Unknown não implica genérico. |
| GPU | AMD Radeon RX 7600 dedicada, 8 GB GDDR6, 128-bit, 32 CUs/2048 stream processors, 2,25 GHz game/até 2,66 GHz boost, 165 W referência, recomendação fonte 550 W. Driver reportado 32.0.32029.2010 de 17/11/2026; AdapterRAM legado de 4 GB não confiável, leitura 64-bit indica ~8 GB. Fabricante específico/refrigeração/conectores não verificados. |
| SSDs | C: MCR-RPRS-480, 480 GB nominal, D: ADATA SU650, 240 GB nominal, SATA, estado saudável reportado. Velocidades não medidas; sem limite de design por espaço livre atual. |
| Tela | 1920x1080, 75 Hz reportados; monitor ATHEN U2L 21, outro identificador HDMI detectado (53x30 cm) sem confirmação de segundo monitor. HDR, profundidade de cor, associação de modo a dispositivo e taxa máxima não confirmados. |
| Rede | Realtek 8811CU USB Wi-Fi 802.11ac, link observado 90 Mbps (não velocidade contratada); Realtek PCIe GbE e Bluetooth PAN desconectados quando consultados. Não é gargalo de projeto offline. |
| Áudio | AMD HDMI/streaming, dispositivo Windows High Definition Audio, ALC897 conforme ficha da placa. Periféricos não confirmados; usar dispositivo padrão e medir formato/latência via WASAPI se necessário. |
| Sistema | Windows 11 Pro x64, build 26300, linha 26H2 informada não confirmada; Get-ComputerInfo reportou Windows 10 Pro com mesmo build. UEFI, virtualização habilitada, hypervisor ativo; recurso responsável, TPM e Secure Boot não confirmados. Não alterar segurança/virtualização. |

Fontes externas de referência: [AMD CPU](https://www.amd.com/en/support/downloads/drivers.html/processors/ryzen/ryzen-4000-series/amd-ryzen-5-4600g.html), [AMD GPU](https://www.amd.com/en/products/graphics/desktops/radeon/7000-series/amd-radeon-rx-7600.html), [manual placa (fornecido pelo usuário)](https://hotsite.pichau.com.br/descricao/manual/mancer/Manual%20B450M-DA.pdf), [Windows release info (fornecido)](https://learn.microsoft.com/en-in/windows/release-health/windows11-release-information). Manual/versão de BIOS/driver/mode reportados não medidos pelo assistente.
