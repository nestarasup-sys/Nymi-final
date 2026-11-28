# Nymi Alpha 02 — Windows x64 (experimental)
 
[Pacote intermediário mais recente com smoke aprovado](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46097829566/artifacts/15244700422) (87507824). Inclui importação de pose/roupa e solver de cabelo; não inclui alterações posteriores de mesh UI/presets faciais e últimas operações de modelo. Consultar [relatório](../../docs/cycle-04.md) e CI antes de usar artefato mais recente.

Abrir EXE e Customizar; criar biblioteca de teste nova (padrão LOCALAPPDATA/Nymi-next/characters), nunca pasta de dados real do legado. Fabricador: criar modelo sintético ou importar cópia de project.json com parts e fonte; criar personagem com modelo, editar e salvar. Na revisão mais recente, pose.json e wardrobe.json podem ser importados por subset; modelo publicado cria revisão nova, troca explícita valida referências. Preview de cabelo isolado. Editor V6: Cena de personagem (teste) cria snapshot independente, não vínculo vivo; Novo exemplo/Abrir/Importar V6 JSON continuam experimentais. 

A aparência e dados de personagem independem de vídeo. Áreas sem implementação têm aviso. Não usar para produção, não presumir migração de dados entre alphas. RX7600/DX12 é alvo; smoke CI usa adaptador compatível, não hardware físico. CPU/compute ainda passam por readback/upload. Sem export equivalente, paridade visual ou migração final. 
