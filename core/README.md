# Nymi Core — referência executável 0.0.1

Implementação nova e independente do legado. C++20 apenas para este candidato CPU, disponível para compilação e sanitizers locais; não é decisão definitiva de linguagem, UI ou GPU. O contrato serve igualmente a Rust/wgpu e outros candidatos.

```sh
cmake -S core -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build --config Release
ctest --test-dir build -C Release --output-on-failure
# Linux, gerador single-config:
./build/nymi_core_demo demo.ppm
```

Funcional: tempo inteiro (perfil compatível 30 FPS/48 kHz), índice de eventos imutável, cursor incremental, intervalos [begin,end), camadas determinísticas, sprites RGBA8 com premultiplicação, alpha source-over, clipping, flip horizontal, escala nearest e um único caminho de avaliação/render. Rejeita intervalos inválidos, IDs repetidos, superfícies excessivas e bindings ausentes. A suíte compara 2.000 seeks aleatórios com uma varredura ingênua independente; testa também composição e igualdade de pixels após seek. Nenhum asset real.

Limitações intencionais: seek reverso reexecuta eventos; std::set pode alocar; Cursor possui cópia do índice; scene ainda não suporta rotação, filtros, máscaras, texto, rigs, vídeo, curvas, codec, GPU, color management, interface ou documentos do usuário. O limite individual de superfície/textura não é ainda orçamento global de memória. Color space codificado e nearest são apenas políticas de referência provisórias; não congelar como produto. Não é port do compositor WIC experimental.

A demo gera PPM sintético e mede somente a manutenção do conjunto ativo; não itera nem desenha um milhão de sprites e não é benchmark audiovisual. Resultados em ../benchmarks/results/core-reference-linux.json.
