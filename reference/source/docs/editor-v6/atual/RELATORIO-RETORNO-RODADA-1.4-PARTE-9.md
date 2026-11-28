# Relatório da rodada 1.4 — Parte 9

## 18. Dados brutos

- [Executado] Os itens abaixo permanecem em out/editor-v6-stress/ (ignorado pelo Git). A tabela inclui artefatos brutos relevantes das baterias B, C, D0, D1 e D2; os dados C2–C4 também estão indexados pelo arquivo round14-c-artifact-index.json.
- [Executado] Nenhum dump ou relatório bruto foi editado para gerar este relatório. Para itens gigantes, tamanho e hash são os registrados no diário de execução; para JSON/MP4 menores, hash conferido por Get-FileHash -Algorithm SHA256 em 23/11/2026.

### B1 — três pares de diagnóstico

| Arquivo em out/ | Tamanho (B) | SHA-256 | Conteúdo |
|---|---:|---|---|
| [Executado] runs/round14-r1-off/stress-export-validation.json | 189.147 | 551F840E5F10AFCAFA6950A171DC55D7A594FF423D763FA285FB945E9D7B082F | B1 r1 off |
| [Executado] runs/round14-r1-on/stress-export-validation.json | 3.811.550 | 6ABFF3359025566D1312A535BFCAEE7A2D5EB9150A146B8D6F8A1C05FFF28C39 | B1 r1 on |
| [Executado] runs/round14-r2-off/stress-export-validation.json | 189.300 | 69F91A7E3708309C66D646AA4D93368AA2A449F04B6E739DAAB999750CF00FE5 | B1 r2 off |
| [Executado] runs/round14-r2-on/stress-export-validation.json | 3.839.812 | 6DB6D4DC5D58C71B9801A5F2AF85695B5B10E9FA63614630652E03CBF962B030 | B1 r2 on |
| [Executado] runs/round14-r3-off/stress-export-validation.json | 189.512 | 82F3686F003FBA4FF6B7125A108C0A1E14804AB242DB48AF6CE85ED9BD24B128 | B1 r3 off |
| [Executado] runs/round14-r3-on/stress-export-validation.json | 3.849.849 | DF733479C8BFCA17B879454AD48AE1878F81C44AC486C0B9D1FCC24CEAF473F7 | B1 r3 on |
| [Executado] round14-monitor/round14-finalization-summary.json | 1.058.633 | 0DAFF8021CD10FE9E379E6C5CCBA57F480DE68E53782BE381A6668A0100F36E5 | Resumo das seis medições e etapas |

### D0/D1 — dumps BGRA e replay

| Arquivo em out/ | Tamanho (B) | SHA-256 | Conteúdo |
|---|---:|---|---|
| [Executado] dumps/round14-d0-run1-w2/frames-with-video.bgra | 9.953.280.000 | 37e48ec1eb69639efaead8278bc9d7b3a5fbdc6c0ccf89e32df228d85d4ae2bf | D0 captura 1 |
| [Executado] dumps/round14-d0-run2-w2/frames-with-video.bgra | 9.953.280.000 | 647a42a925bb3aaf15947667f21d553d11c7f4b19d1c0602f5b128eb74ea331c | D0 captura 2 |
| [Executado] dumps/round14-d0-run3-w2/frames-with-video.bgra | 9.953.280.000 | 37e48ec1eb69639efaead8278bc9d7b3a5fbdc6c0ccf89e32df228d85d4ae2bf | D0 captura 3, igual à 1 |
| [Executado] runs/round14-d0-run1-w2/stress-export-validation.json | 1.036.432 | 2A4F9BEE94DDC7DF8E088BECC7DFFD8F04219F1D3D8DD52DE41171603A3AC280 | D0 run 1 |
| [Executado] runs/round14-d0-run2-w2/stress-export-validation.json | 1.333.175 | 1508FED799F911B1C3B6042B68D494520E59F655E24E303B3FC00FF5E58F7019 | D0 run 2 |
| [Executado] runs/round14-d0-run3-w2/stress-export-validation.json | 1.394.177 | 03B0EF302BB872B41CBBE6A32C41C20207A00C902FEE36AE0DE017BB9BE475A6 | D0 run 3 |
| [Executado] dumps/round14-d1-capture/frames-without-video.bgra | 4.976.640.000 | 4d026f73654d7a8ed1085cd6d0f2f68e6cf4f1842425dd65dfd67427dc7a8381 | 600 quadros, 1920×1080 BGRA |
| [Executado] dumps/round14-d1-capture/frames-with-video.bgra | 9.953.280.000 | 866b4edda378dc3592377439b5878223e82d440b8ffe3577f739f5bcdf66cd22 | 600 quadros, 1920×2160 BGRA |
| [Executado] dumps/round14-d1-capture/video-input-0.mp4 | 1.043.264 | 0D1834B2482C5EC94285F47B861A582C2B0021CAAEE127E9C716AC165D37B9D9 | Vídeo da captura |
| [Executado] runs/round14-d1-capture-01/stress-export-validation.json | 1.631.676 | 7E72FFAAD47178D6056B050983F8B45E2E761FAD5B12E51D6133BBBF03C232AB | Relatório da captura D1 |
| [Executado] runs/round14-d1-replay-02/d1-result.json | 64.117 | 54D73C9214766A0F17F7657A73C4B7F19451148AB4A9FF0AFDE5BD6AA8ED83B2 | Resultado de replay |
| [Executado] runs/round14-d1-replay-02/d1-run-map.json | 54.445 | 8C15614397F6FE6DA6497B882C0B77F63F6E85EFA8B2086E5BCBCB0CB6228FF1 | Mapa CFR/NUT |
| [Executado] runs/round14-d1-replay-02/d1-quality-comparison.json | 2.530 | C4AA382F9F0548D5BA8AD4F2334A8ED724114FA7AE83575723C3303F3E87F482 | Comparação de qualidade |

### D2 — séries A/B

| Arquivo em out/ | Tamanho (B) | SHA-256 | Conteúdo |
|---|---:|---|---|
| [Executado] runs/round14-d2-40s-series-05/series-result.json | 62.408 | D5049915CD9F0D9890CE60445E1879557E62AE01C5439CADD513938B3B0CCA67 | Série dos seis jobs |
| [Executado] runs/round14-d2-40s-series-05/quality-comparison.json | 33.885 | 9A09087943157C7D1F7F1545C4D47A00577D341C06B7887781AFC220C3890E6C | Amostras de qualidade |
| [Executado] runs/round14-d2-40s-series-05/quality-comparison-pairs.json | 53.090 | 674EB9379CFC76FEC4DB3361BF8C0136D78A1ED23EEF54727985B1C527826504 | Pares comparados |
| [Executado] runs/round14-d2-40s-series-05/CFR1/stress-export-validation.json | 167.867 | 264C3119C012661E0C593EA24935A0EF8B18AC8240402D524126CA7010FF39C7 | Controle 1 |
| [Executado] runs/round14-d2-40s-series-05/CFR2/stress-export-validation.json | 168.318 | 672EFEF206C22AB5769610B794D6443CC7ECC3B1E752AE5FF8DC7FB98C1F811D | Controle 2 |
| [Executado] runs/round14-d2-40s-series-05/CFR3/stress-export-validation.json | 167.356 | E44B85644271956247443CB146835F049F923C5EF96D6770EBD4A5BBDEB58D5A | Controle 3 |
| [Executado] runs/round14-d2-40s-series-05/NUT1/stress-export-validation.json | 167.307 | F72B5247A2D84FBD22DAEC5A338217D29F4A16061DEE74F8FDEA606110DFFD0B | Candidato 1 |
| [Executado] runs/round14-d2-40s-series-05/NUT2/stress-export-validation.json | 164.408 | BD5AE3E87940C85CD53E46AAA7F180E92B0332A64B4E026845246732EE2ACDA9 | Candidato 2 |
| [Executado] runs/round14-d2-40s-series-05/NUT3/stress-export-validation.json | 164.792 | 70BCB84AAC996EDAA218A8B1C4B88443A36259E7DDC43F82B360C920BB03D284 | Candidato 3 |
- [Lido] A tabela continua na página seguinte com o índice de 61 artefatos C2–C4; esses dados incluem repetição e saída por worker, com caminho/tamanho/hash.
### Índice íntegro de evidências C2–C4

| Evidência | Caminho | Tamanho (B) | SHA-256 | Tipo |
|---|---|---:|---|---|
| [Executado] | out/editor-v6-stress/round14-c-artifact-index.json | 12.793 | E7BAE6F7ED78C16093741FD230289DFBBEF1755CCD44E95EB47C9425749389CB | Índice original |
| [Executado] | out/editor-v6-stress/dumps/round13-c2-03/frames-with-video.json | 2226 | 597F3B8C0CAD46B14AE13F9A11F36D6BBAE19701FC2B387C550297505A8A0585 | JSON de medição |
| [Executado] | out/editor-v6-stress/dumps/round13-c2-03/frames-without-video.bgra | 1244160000 | C6831D210157618B7906DDD65CA679D7A69ECBD7930D9266FB3EF0042590C589 | dump BGRA |
| [Executado] | out/editor-v6-stress/dumps/round13-c2-03/frames-without-video.json | 1572 | 63926B12D5EECCB83074712EB34F0CA7CA42CF9422094367995A8F12C72E9DC8 | JSON de medição |
| [Executado] | out/editor-v6-stress/dumps/round14-c2-active-video-01/frames-with-video.bgra | 2488320000 | 2DB2D7DE2BBED9AA2315F0D9456EC4887A1CEC15E2C6BD701BB8695B96A3881F | dump BGRA |
| [Executado] | out/editor-v6-stress/dumps/round14-c2-active-video-01/frames-with-video.json | 2250 | BC209C75C9EFF3295E8DC4C066516E8CCBBC37E02C02CFA72D308FDB436EFA74 | JSON de medição |
| [Executado] | out/editor-v6-stress/dumps/round14-c2-active-video-01/frames-without-video.bgra | 1244160000 | CC8D6308E7CFFD834B61A22698DC719792FC488D3554C233E1B25DAD8C56BC1E | dump BGRA |
| [Executado] | out/editor-v6-stress/dumps/round14-c2-active-video-01/frames-without-video.json | 1583 | BDB2163B75A073BDFD6D6AB20E926563F0C551BAAAF499D139A31934A61BEC87 | JSON de medição |
| [Executado] | out/editor-v6-stress/dumps/round14-c2-active-video-01/video-input-0.mp4 | 1043264 | 0D1834B2482C5EC94285F47B861A582C2B0021CAAEE127E9C716AC165D37B9D9 | MP4 |
| [Executado] | out/editor-v6-stress/dumps/round14-c2-active-video-rebased/frames-with-video.json | 4958 | E555DCAB34449137C6D50CD55CC2E498106D2A8CE3DCB8335A5D5A0F2F566161 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-c-lab/round14-c2-active-video-visibility.json | 3870 | BC73139898B2DB6BF29CB86703DCCB2549592CA19FB9FF40C337D5E556B26AD8 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-c-lab/round14-c2-summary.json | 290554 | 61018C4BAF2D8D6CB3BD0C78AEAE5CB50800060CBCE6DF022CC8D482EB849D84 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-c-lab/round14-c3-no-video-stage-summary.json | 22564 | 0BD4246AA712DD297C8387F5A2E152BA84C7D431207332BFEE62BB07939FA084 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-c-lab/round14-c3-stage-summary.json | 47180 | E122EF1AF33B10545F4B96918E40BC928B9B327C978B45C0E5072D71AE72454C | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-series.jsonl | 13995 | C01E5A45C2BA820684BB249DAF465C99F14EE21CCC060421298575B032215887 | System.Object[] |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w2-r1.process-monitor.json | 78218 | 79D50F8A5BC28DB2E28D1627A7904338D83A41E3313F1F90E2A8559F9C09D08E | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w2-r1.stdout.txt | 108261 | 81EAB733EF9ABB64CF0B4243FDD3FC2FFDB68639875432E189BFC4865D6C80CB | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w2-r2.process-monitor.json | 77376 | F496B1DCFEB75EC1C81736E7DB50D5542F6C9104E707DAEE04499C4023780C3D | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w2-r2.stdout.txt | 107968 | 537535A74F97518C3C586D53D6912F6CC2D16AEF6D993E6200C648AFD75A5A5C | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w2-r3.process-monitor.json | 78143 | 91A05D64485D995633B834DDA9021D595C577315A07BF39B6A587B1C65EC749C | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w2-r3.stdout.txt | 108240 | D3027719D59ACCC30D082CB2A60C9F4CB4FACB519B1385D102557C6C1443DCFF | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w3-r1.process-monitor.json | 72371 | 4B728702B7202885E3254A59C38560FC72FFCC5551E905B3C55603206FC9FC26 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w3-r1.stdout.txt | 108246 | 7E046E41B9D06DE35A28107E8AD7823CBA860553E2873DBC08DA5BD0BB356639 | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w3-r2.process-monitor.json | 70274 | DE759880642A0CB7A3593FB566AC4E1BD3766287009218B6F06AB843D611C8CD | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w3-r2.stdout.txt | 108434 | 3957696857C05A4F5EA7B3AEA719F3C9263AEA7BEDA5CF8B0E480187E45E67DF | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w3-r3.process-monitor.json | 71737 | E8A1780ACC1C095F267C2DB8E8EB0DEDC794E3AC0B40A71641ED2EBD8FCBB84E | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w3-r3.stdout.txt | 108361 | 6078380C173E979D85BF5BE75A3624B6505AF4E9BF26580228CA9123FC42AF46 | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w4-r1.process-monitor.json | 76048 | A3CC39942687AB9CF9F1691B145ADAE85B0089B54EBACEB8E00B35F21181FEC8 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w4-r1.stdout.txt | 108299 | 390843594B3CC49574B9958C771ABD393FEA257C3DDD60FE94929AA62B1E7049 | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w4-r2.process-monitor.json | 73253 | 0D51314F3F0C7FF3703ACD8F3DBAE4486881CA0D85674D2B4D4B4A5905CB9932 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w4-r2.stdout.txt | 108212 | 6CC8152E574D6D60C0A9F5AF1043BDD599A697D48557492C88AFDFA3CE3759C0 | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w4-r3.process-monitor.json | 76496 | 91708A9BF52E705CBA55A0A17F1075FB852E2C4BEA86AE34ED8B90003691A2A8 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-100s-w4-r3.stdout.txt | 108500 | D7A188EFFA5748FE2EF6827BE0D2949A7216463D26F888AEF58AC304F1BD3A21 | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-series.jsonl | 9218 | 741428EA0AA695A8DB5695AED24AAA343DA9E9A1875FDAD6D2412FD959E7DA39 | System.Object[] |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w3-r1.process-monitor.json | 133298 | 6E27834314A8FD64DBE829B6B24EF26E64E7F2C9B3EA81E7FA289BAB920D1BC7 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w3-r1.stdout.txt | 189941 | 2B703792492A84636ADE50B293FF0769C788732ACF2DC3B0EE998F80196F0DEA | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w3-r2.process-monitor.json | 132526 | 96DC7796E68FF771C19F4D72AAE188FC1E47FF278385E3D9166E53C59DE22FD6 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w3-r2.stdout.txt | 189943 | C9AF0B8E4F728F522F82B5FE9035B5777AE40EF927964C9B007D5F2B80782477 | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w3-r3.process-monitor.json | 134240 | C496DDD2E5F90832187DFA303AB31DB1E500ED648FB12E438A5B7F379622EBD7 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w3-r3.stdout.txt | 189721 | 6F7AC890B2BDFE90AB3CC55F6FB8BFB18A71DD7F4D490E9323729D46B922F2D4 | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w4-r1.process-monitor.json | 129545 | 462D00493F53BE60D2DBD7A873880909C55C1D0539AC2239FE3B1A992E0F64A1 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w4-r1.stdout.txt | 189590 | 23CBC33ED0D4768314AE3A710FD06B5E91EE3FD56E7D226C16A4FC516F00BC17 | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w4-r2.process-monitor.json | 127717 | E13BD51B3780D943C19659DAF56AA654D86B92A7E1412BAB79F8EBBF83264506 | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w4-r2.stdout.txt | 189928 | 9AA9B082FEDEE8B80D7A090C5C21068FC3387E1213126BA3F5DBA74CC7EE363F | log textual |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w4-r3.process-monitor.json | 126066 | B14D095397F1B19A6EEFE4F09F3A430C0495107033EA8529E0E4BDDE7013708E | JSON de medição |
| [Executado] | out/editor-v6-stress/round14-monitor/c4-200s-w4-r3.stdout.txt | 189855 | 52866A35A017A4F0102CA1283FDB31EC94C87DEB6C72CA294CF21CC78758834C | log textual |
| [Executado] | out/editor-v6-stress/runs/round14-c2-active-amf-01/encoder-comparison.json | 15964 | 09EA1C94948040FAC059FE7C1E9325FA6142572E13625D2AD23C7F3C7C5B5FC6 | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-100s-w2-r1/stress-export-validation.json | 108028 | F39B82881C07552521C6DAFB7528233721B86CD816C5A5395028038836ECD47F | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-100s-w2-r2/stress-export-validation.json | 107735 | 51A5951B5396B2216464FE466F16B1A2AEA36F4294350C568032E17A1A3D3631 | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-100s-w2-r3/stress-export-validation.json | 108007 | 90A36A8D6B55B345241C2DD675DB1D420FBD5DEC3B340087E499060ABB20097C | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-100s-w3-r1/stress-export-validation.json | 108016 | 20BA36904AB6B782B7A846654CF2A59923C0C67423FF48CBB18B8014260F92AF | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-100s-w3-r2/stress-export-validation.json | 108204 | 502DD433BE1068042692D1DA95BC5545ECD67E412A9CB21448930262E9A9EB57 | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-100s-w3-r3/stress-export-validation.json | 108131 | 21AD477535E6D367C57EC9E4625906CE25D36BF8F85D3ADF7AE0F9F4D52EAEF6 | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-100s-w4-r1/stress-export-validation.json | 108069 | E7E147459245ED7DF0083363A949EF6D9784D081CD46ABFBCBADB1BA43000DBC | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-100s-w4-r2/stress-export-validation.json | 107982 | 34D2DF3D192565D9AF9BFB64F37964A0F9AEEF35EC6536BC3E600CB9A65DC85C | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-100s-w4-r3/stress-export-validation.json | 108270 | C4CB626FA94FF2A08F3EDAC101188C8B2ADE5B49139D3E1BE07B1A4E38E60D9F | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-200s-w3-r1/stress-export-validation.json | 189711 | 85BDE76CA082F5F44C9BDDE823992184849DD1FAAF7E05A8F30958A435715F05 | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-200s-w3-r2/stress-export-validation.json | 189713 | ECB5137EFE84407DD90E4C2D1621E8249E2A252F94FA75B012EC1733DD72A4B9 | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-200s-w3-r3/stress-export-validation.json | 189491 | CCFFF50435545FE02BC92BC18E3C133C5C85963EA137E766C4CF960CDC13355A | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-200s-w4-r1/stress-export-validation.json | 189360 | 92595E93AB7D69B992F2AEC023A8837025170771876884226AF4BB14F6FA3914 | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-200s-w4-r2/stress-export-validation.json | 189698 | 5D3B0D4B4BB01B80982E4A759EC834B7C8CBC5E452911BFA3F6BD0BD776462AD | JSON de medição |
| [Executado] | out/editor-v6-stress/runs/round14-c4-200s-w4-r3/stress-export-validation.json | 189625 | 12C2DDB6C9D03A687FE898CE16EA866D73D0A81E12D8B1E15D29E31BFC08671A | JSON de medição |

### Monitores B1 e comparações D0

| Evidência | Caminho | Tamanho (B) | SHA-256 | Conteúdo |
|---|---|---:|---|---|
| [Executado] | out/editor-v6-stress/round14-monitor/r1-off.process-monitor.json | 131.251 | AD12D247E8A585D03B32850CBBFA44DA67A8BFE211A9F91F6FE04F4EFEFF64A4 | B1 r1 off |
| [Executado] | out/editor-v6-stress/round14-monitor/r1-on.process-monitor.json | 135.255 | EB6969C9C931D4B68935398B0CE1FC2BA548AF268901B2492F59052AC6B5F22F | B1 r1 on |
| [Executado] | out/editor-v6-stress/round14-monitor/r2-off.process-monitor.json | 131.073 | CC9A89216331646876809BDC762F28FE4DBE4A561533E022DDDA0276C68E455C | B1 r2 off |
| [Executado] | out/editor-v6-stress/round14-monitor/r2-on.process-monitor.json | 133.116 | 295E2310132F4C1740601EC4E266FD629D8FB0174FDEB33F00647CFC9D98E25E | B1 r2 on |
| [Executado] | out/editor-v6-stress/round14-monitor/r3-off.process-monitor.json | 132.243 | 83A7E013220F915D4C2E55D1BA0EAFC338C4E67CFD3B9DEA93A6135DA4958662 | B1 r3 off |
| [Executado] | out/editor-v6-stress/round14-monitor/r3-on.process-monitor.json | 133.082 | CAFE5ECF4C33E53441472D172FEC2E5F9983A8BFEDFC4EDB55F6FDE1057AD5F7 | B1 r3 on |
| [Executado] | out/editor-v6-stress/round14-monitor/d0-run1-vs-run2.json | 242.769 | AD071159D56FC209678E23A0FD91BF0A87539CA02173028B12FAAC01945E9B2A | D0 comparação 1↔2 |
| [Executado] | out/editor-v6-stress/round14-monitor/d0-run1-vs-run3.json | 242.307 | C7DE432830F9BA8F0CB5EF3A340B5C28495A0B3FF532140CC5C3BD4020942D86 | D0 comparação 1↔3 |
| [Executado] | out/editor-v6-stress/round14-monitor/d0-run2-vs-run3.json | 242.769 | 6BA731C22718B75695BD522A65389A1FC725308505BC94F91D5A5A0D53426F27 | D0 comparação 2↔3 |

### MP4 D1 e D2

| Evidência | Caminho | Tamanho (B) | SHA-256 | Conteúdo |
|---|---|---:|---|---|
| [Executado] | out/editor-v6-stress/runs/round14-d1-replay-02/cfr1.mp4 | 12.171.900 | 3DE78FD311DA1BE6483D0996266C26F428E9402EF2C82A6F170034A3037CE726 | CFR replay; hash comum aos quatro finais |
| [Executado] | out/editor-v6-stress/runs/round14-d1-replay-02/cfr1-part-0.mp4 | 3.417.504 | C66EA490E18287452FCB6DC5A53D1A4EE36B8E8E9F1A9FCF3C9E50A99665F303 | Parte sem vídeo; hash comum aos braços |
| [Executado] | out/editor-v6-stress/runs/round14-d1-replay-02/cfr1-part-1.mp4 | 8.754.600 | 9BB215B9038610A0890A3F6E776FC624B22479889E5578AD91B1AFF09E029DB7 | Parte com vídeo; hash comum aos braços |
| [Executado] | out/editor-v6-stress/runs/round14-d2-40s-series-05/CFR1/FYN & RONAN — UM CASAL PERIGOSO - a1d6bc86-f471-4eb6-bb00-e4ec69586251.mp4 | 12.559.608 | 0BD7782897845E65A86DB8A07E7F9A0D2D167B3DCA47159509DAE579D6C05D5F | CFR1 |
| [Executado] | out/editor-v6-stress/runs/round14-d2-40s-series-05/CFR2/FYN & RONAN — UM CASAL PERIGOSO - 756d66e3-471c-4137-a9d8-f3649261b6f9.mp4 | 12.559.635 | 515F61028AC4B786850CD51D263C2AFCFAFF54133804DD15FF040DD4E8E91F67 | CFR2 |
| [Executado] | out/editor-v6-stress/runs/round14-d2-40s-series-05/CFR3/FYN & RONAN — UM CASAL PERIGOSO - 6101c63b-728d-43bb-b536-c8fc9cc65303.mp4 | 12.559.612 | 08BB3861112B53980C051E5F503DED428B943C388D6E721EC5D9C91F59CA6E89 | CFR3 |
| [Executado] | out/editor-v6-stress/runs/round14-d2-40s-series-05/NUT1/FYN & RONAN — UM CASAL PERIGOSO - 37b2fce1-f2c8-4bb9-82ec-ebc3609a2129.mp4 | 12.559.457 | BC264376B922D3FC98E381F631B6ABF28618C0EE56EABBFAD0953EA316C3DADD | NUT1 |
| [Executado] | out/editor-v6-stress/runs/round14-d2-40s-series-05/NUT2/FYN & RONAN — UM CASAL PERIGOSO - a4f53d93-39d8-47af-a05a-3cf4be31afe0.mp4 | 12.562.354 | 10237611DCF1648853E3737583B895B1564BC86AB7874329E12B9952F7DF67ED | NUT2 |
| [Executado] | out/editor-v6-stress/runs/round14-d2-40s-series-05/NUT3/FYN & RONAN — UM CASAL PERIGOSO - 0788d6b2-e050-41ce-a372-82e67d9a48f3.mp4 | 12.559.617 | FA9BB30131C5C942BA14501F11679C512BA1BC64FB48B8F4081FCF0169ADF4B0 | NUT3 |
