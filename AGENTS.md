# Engenharia de PAD / OS

Use a [missão original](docs/PRODUCT-MISSION.md) para o escopo e o [roadmap](docs/ROADMAP.md) para o estado. Atualize o marco correspondente quando houver implementação ou evidência nova. Mantenha os resultados do simulador e os ensaios físicos identificados separadamente.

- Mantenha o motor independente de MIDI físico. CLI e Studio consomem o runtime. A soltura de notas tem prioridade sobre a renderização.
- Implemente capacidades e protocolo de cada modelo dentro do driver. No driver nativo, valide a identidade antes de enviar comandos que alterem o modo. Testes que adquirem hardware dependem de habilitação explícita.
- Preserve a PoC em `prototype/apc64-v1/` como referência. Execute `python3 -m unittest discover -s tests` nesse diretório e valide o fluxo afetado pela mudança.
- Para cada marco nativo, compile, formate, execute lint e testes e exercite o caminho usado pelo músico. Registre ambiente e metodologia para medições. Alegações de suporte físico e instalação dependem de validação.
- O destino autorizado é o repositório privado `0xHericles/pad-os`. Exclua credenciais, seriais, capturas sem redação, arquivos pessoais, material de terceiros sem permissão e scripts proprietários do Live.
