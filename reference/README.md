# Referência oficial

O ZIP em docs/native-gacha-editor-v6-source-d7266a28-20261127.zip é a única fonte oficial. SHA-256 739dfced3cf9fcba0efeda1c4b081e4516b197ab2260db013d5fdf560fdcac5b. Git blob c923e8b7486034d8836792693035caad77af211c, 10.179.372 bytes. Não usar Native-gacha desatualizado.

reference/source é a cópia expandida de trabalho, produzida por tools/import_snapshot.py e pela ação Import pinned reference, com manifesto SHA-256 de cada arquivo incluído. O script verifica os 33 hashes históricos e o CRC antes de extrair. Não executa scripts do legado. Exclui logs, três documentos com caminhos locais e três testes com padrões de URL userinfo; 1.725 de 1.739 arquivos no ensaio local. O ZIP mantém o conteúdo integral. A ausência de correspondência por regex não comprova ausência de segredos. Não duplicar credenciais. Workflows antigos dentro de reference/source/.github não são workflows ativos da raiz.

Para verificação ou extração integral local (fora do Git, sem executar o legado):
```sh
python tools/prepare_reference.py
python tools/prepare_reference.py --output reference-private/original
```
Para preparar a árvore pública em uma cópia que ainda não possua reference/source:
```sh
python tools/import_snapshot.py
```
O caminho reference/legacy mantém apenas o manifesto histórico e instruções. Os 33 módulos duplicados foram removidos após confirmação de hashes idênticos; o histórico Git permanece. CI Reference integrity confirmou 1725 blobs, dos quais 1001 normalizados para LF. A árvore nova core/ é independente do legado. Não modificar o ZIP.
