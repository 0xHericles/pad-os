# Notas técnicas: APC64 e Ableton

## O que foi efetivamente confirmado

| Propriedade | Evidência | Implementação |
|---|---|---|
| Modelo específico: APC64 vendor `0x09E8`, product `0x0053` | Script `APC64/__init__.py` e captura `PROTOCOL-SPEC.md` | O dispositivo só é assumido após resposta de identidade MIDI com fabricante Akai `0x47` e produto `0x53`. |
| Grade DAW 8×8 = 0..63, índice 0 canto inferior esquerdo | `APC64/elements.py` (`create_matrix_identifiers(...flip_rows=True)`); `PROTOCOL-SPEC §5` | `pad_xy` / `xy_pad` usam essa orientação. |
| Pad input na DAW: Note On/Off no MIDI canal 7 (zero-based 6) | Script `APC64/elements.py` e captura de hardware `PROTOCOL-SPEC §5` | Filtro do bridge ignora qualquer outro canal, tecla, CC, SysEx, fader ou transport. |
| LED RGB: Note On no canal de comportamento, note=índice, velocity=índice de paleta | `APC64/midi.py`, `colors.py`, `PROTOCOL-SPEC §6` | Envia apenas mudanças por pad; nunca transmite LEDs à porta virtual do Live. |
| LED brilho pleno = canal zero-based 6; half = 0; pulse = 10; blink = 14 | `APC64/midi.py` | `Engine` usa de 0..6 para brilho da onda e 10 para pulso de fundo. |
| Cores vermelha=5, âmbar=9, amarela=13, verde=21, azul=45, branca=3 | `APC64/colors.py` | Paleta inclui cores desse script; HEX na UI é uma estimativa. |
| SysEx Akai `F0 47 00 53 cmd len_hi len_lo data... F7`; DAW on/off `cmd 0x1C`, Session `cmd 0x19` | `PROTOCOL-SPEC §§2–4` | Implementação mínima com 0x19, 0x1B, 0x1C; comando de identidade Universal 0x7E. |
| Custom Mode deixa configurar as cores dos pads e notas pelo Project Editor | Manual Akai §5.7; FAQ Akai | Serve para cores estáticas. Não é usado para ondas em tempo real. |
| Live 12 usa `ableton.v3` para APC64 e mapeia clip launching nos pads | `APC64/__init__.py`, `mappings.py` | Não modifica nem distribui o Remote Script de fábrica. |
| Remote Scripts do Live 11+ usam Python 3 e são instalados na User Library | Ajuda oficial da Ableton | Uma versão 2 pode integrar o motor ao script, mas exige validar APIs e manter sincronização com o estado de clipes. |

## Por que não instalar um Remote Script custom já na v1?

A APC64 possui script nativo complexo: Session/Overview/Note/Drum/Step/Custom, auto-arm, seleção de faixas, modos de pads, feedback LED e exibição. Um script que substitui esse código sem testar a **versão exata do Live Lite do usuário** pode quebrar o controle de clipes ou perder feedback em mudanças de banco. Dois processos independentes escrevendo no DAW LED port também entram em conflito.

**v1 = dono único da porta DAW + MIDI virtual exclusivo de notas para samples.** Esse caminho preserva os samples em uma faixa MIDI do Live e permite desligar o show sem alterar código nativo ou firmware. Ele **não preserva o lançamento de clipes/faders nativo**; para uma versão que preserve toda a integração, devemos criar/testar um derivado do script APC64 do Live 12.x em ambiente controlado, com snapshot de estado de clipes e overlay temporário.

## Matriz de mensagens usada

- `IN: 0x96, pad(0..63), velocity(1..127)`: pad pressionado, DAW port, canal 7.
- `IN: 0x86, pad, velocity`: pad solto; `0x96, pad, 0` também pode indicar soltura.
- `OUT: 0x96, pad, 45`: LED azul, pleno, índice de paleta 45 (confirmado no script).
- `OUT: 0x9A, pad, 5`: LED vermelho no modo de pulso nativo, índice 5.
- `OUT: 0x90, pad, 0`: LED desligado.
- `SysEx: F0 7E 7F 06 01 F7`: pedido de identidade.
- `SysEx: F0 47 00 53 1C 00 01 01 F7`: DAW on.
- `SysEx: F0 47 00 53 1C 00 01 00 F7`: DAW off.
- `SysEx: F0 47 00 53 19 00 01 00 F7`: seleciona Session view.

**Observação:** os canais `0`, `6`, `10` acima são **zero-based** no código MIDI, correspondendo aos canais MIDI 1, 7 e 11. Na APC64, a escolha de canal nas mensagens **saindo para os LEDs** determina comportamento; **não** é o mesmo uso musical da escolha de canal das notas **enviadas ao Live**.

## Segurança

- Com `--hardware`, a PoC solicita desligar o drum flag e seleciona Session View antes de receber a identidade. A entrada no modo DAW depende da resposta de identidade e da checagem de firmware.
- Sem acesso a áudio, plugins, dados pessoais, e sem comando de escrita de projetos `0x14` ou global `0x18`.
- Durante efeitos, somente a grade 8×8 é pintada. Outros botões, faders, display e seus LEDs não recebem escrita.
- Interrupção normal limpa 64 LEDs e solicita saída do modo DAW.
- Mudanças de modo enviadas pela APC64 suspendem a pintura da grade e liberam notas presas no Live.
- Falha abrupta não permite garantir cleanup: desconectar/reconectar USB é a recuperação segura.

## Fontes específicas

- Akai: https://cdn.inmusicbrands.com/akai/APC64/APC64%20-%20User%20Guide%20-%20v1.0.pdf
- Akai FAQ: https://support.akaipro.com/en/support/solutions/articles/69000844959-akai-pro-apc-64-frequently-asked-questions
- Live 12 APC64 Remote Script (espelho não oficial): https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/tree/main/APC64
- `APC64/midi.py`: https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/blob/main/APC64/midi.py
- `APC64/elements.py`: https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/blob/main/APC64/elements.py
- `APC64/colors.py`: https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/blob/main/APC64/colors.py
- `APC64/mappings.py`: https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/blob/main/APC64/mappings.py
- Observação real APC64 1.2.1.6: https://github.com/esazhin/apc64-control/blob/main/PROTOCOL-SPEC.md
- Ableton Remote Scripts: https://help.ableton.com/hc/en-us/articles/209072009-Installing-third-party-remote-scripts
