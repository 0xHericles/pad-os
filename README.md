# PAD / OS

PAD / OS é um runtime local de performance para controladores MIDI programáveis. A primeira aplicação combina ondas disparadas nos pads da Akai APC64 com samples no Ableton Live Lite. A proposta é que músicos possam criar e compartilhar shows, e que desenvolvedores acrescentem efeitos, drivers e clientes usando contratos públicos.

A especificação de produto está preservada [na missão original, seções 0–24](docs/PRODUCT-MISSION.md). O [roadmap M0–M5](docs/ROADMAP.md) acompanha a execução. O repositório privado previsto é `0xHericles/pad-os`.

## O que dá para usar hoje

A base executável é a [PoC Python da APC64](prototype/apc64-v1/README.md). Ela permite tocar a grade virtual 8×8, escolher paletas e experimentar ondas radiais, em cruz e em espiral. O modo físico experimental tem saídas separadas para LEDs e notas musicais. Os 14 testes usam simulação e portas MIDI substitutas.

Na raiz do repositório, com Python 3.10 ou superior:

```sh
cd prototype/apc64-v1
python3 -m unittest discover -s tests
python3 apc64_show.py
```

Abra [o simulador local](http://127.0.0.1:8787/) e toque em um pad. O simulador encerra com Ctrl+C. A interface desta PoC serve como referência de comportamento. O binário `pad`, o Studio e a instalação via Homebrew estão no roadmap.

## Como o produto vai funcionar

O runtime nativo terá a posse do dispositivo e do relógio. Cada toque físico alimentará dois caminhos independentes. O roteador encaminhará as notas à DAW, priorizando a soltura mesmo sob carga. O motor combinará as camadas do show em um frame lógico, e o driver converterá esse frame para a paleta e os comportamentos que o hardware aceita. O simulador deve usar o mesmo motor.

| Parte do produto | Experiência prevista |
| --- | --- |
| CLI e runtime | Rodar shows com o Studio fechado. A CLI `pad` vai diagnosticar o ambiente, identificar dispositivos, criar, validar e executar shows e acionar blackout. |
| Shows e packs | Descrever relógio, camadas, gatilhos, cenas e mapeamentos em um formato versionado. Compartilhar performances como `.padpack` com manifesto validado. |
| Studio | Editar e acompanhar shows usando a API local HTTP/WebSocket. As seis áreas previstas são Performance, Effects, Timeline, Mappings, Packs e Diagnostics. A grade é o foco visual, com fundo de papel, bordas finas e detalhes pastel. |
| Device SDK | Cada driver declara sua grade, entradas, saídas, paleta e recursos. A APC64 é o primeiro alvo físico. Identidade, firmware, modo e protocolo exigem evidência específica para cada controlador. |
| Distribuição | Runtime nativo com preferência por Rust/Cargo e Studio em Svelte/TypeScript. macOS vem primeiro, seguido de Windows e Linux. A validação de cada plataforma antecede a divulgação de suporte. |

## Ableton e validação física

A missão prevê quatro modos. **Simulator** funciona com um dispositivo virtual. **Standalone** dá ao runtime o controle físico sem DAW. **Performance** separa o feedback de LEDs das notas que chegam ao Live pela porta virtual. **Native** é uma investigação de como preservar clipes, faders e feedback do Live, por proxy ou adaptador de Remote Script, com um único responsável pela saída física.

A PoC exige desativar a superfície nativa da APC64 no Live para experimentar a ponte de notas. O primeiro aceite em bancada é pressionar e soltar um pad, observar uma onda, ouvir exatamente um ataque do sample, verificar o Note Off e voltar ao controle nativo sem repetição nem nota presa. A [matriz de evidências da APC64](docs/protocols/APC64.md) registra o que ainda requer teste físico. A [decisão de arquitetura](docs/adr/0001-runtime-nativo.md) orienta a fundação nativa.
