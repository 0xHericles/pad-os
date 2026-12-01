# APC64 Lightshow · Lumen Lab v1

Protótipo local e executável para **Akai APC64** com ondas reativas aos pads, cores indexadas, pulsos nativos e encaminhamento isolado de notas MIDI ao Ableton Live Lite.

> **Situação:** motor e interface testados sem hardware; saída MIDI real **não foi testada nesta APC64**. Os bytes do protocolo são específicos da APC64 e foram conferidos contra o script APC64 do Live 12 e uma investigação com APC64 real rodando firmware 1.2.1.6. Não há suporte presumido a APC mini, APC40 ou Launchpad.

## Teste imediato: sem equipamento e sem instalar pacotes

Requer Python **3.10 ou superior**.

```bash
cd prototype/apc64-v1
python3 apc64_show.py
```

Abra **http://127.0.0.1:8787** e toque nos pads virtuais. Mude os efeitos Ripple/Cross/Spiral, BPM e paleta. Use `Ctrl+C` para encerrar. **Neste modo, não há qualquer acesso ao MIDI, Ableton, samples ou hardware**.

## Arquitetura e limite importante

```text
APC64 (DAW USB MIDI)
      │                 ┌─ notas dos pads 0..63 (ch 7) ───────────────────┐
      ├─ MIDI input ────┤                                                │
      │                 └─ eventos visuais → ondas → LEDs (MIDI output)   │
      │                                                                  ▼
      │                    porta virtual de notas MIDI → Ableton Live Lite
      │                                              │
      │                                   Drum Rack / Simpler / samples
      └───────────── notas/áudio não retornam pela porta de LED
```

**A sessão MIDI física tem um único dono:** este aplicativo. Em modo light show, configure **Control Surface = None** para a APC64 no Live, pois o script nativo do Live também redesenha os LEDs. Não rode dois controladores de LED simultaneamente. O som do Ableton continua independente, mas **as funções nativas Session View, clip launching e faders não são preservadas automaticamente** nesta versão. Você precisa configurar as notas dos samples no Live, ou mapear clipes manualmente. Ao encerrar, o modo nativo da APC64 pode ser restaurado.

### O que vai para cada lado

| Fluxo | Conteúdo |
|---|---|
| APC64 → app | Somente pad Note On/Off, canal MIDI 7, notas 0–63, no porto DAW |
| App → APC64 | Somente LEDs da matriz via Note On com canal de comportamento e velocity de índice de cor; SysEx de identidade/DAW/pad mode |
| App → Live | **Somente** Note On/Off correspondente aos pads. Nunca envia mensagens de LED, SysEx, CC, transport, faders ou clock ao Live |
| Ableton → áudio | O Live reproduz os samples normalmente pela saída de áudio configurada por você |

## Teste real com o Ableton Live Lite

**1. Conecte a APC64 via USB** e confirme que o Ableton reconhece o modelo. Em `Settings/Preferences → Link, Tempo & MIDI`, na linha `Control Surface: APC64`, troque a superfície para **None** antes de usar o show. Desative Track/Remote/Sync das **entradas e saídas físicas APC64** para evitar disparos duplicados e disputas de LEDs. Não ative MPE.

**2. Instale o suporte MIDI** no computador onde a APC64 está conectada:

```bash
python3 -m pip install -r requirements-hardware.txt
python3 apc64_show.py --list-ports
```

Localize a **primeira porta DAW** em entradas e saídas. **Não** use `APC64 Notes`, `APC64 MIDI`, `APC64 Custom` ou `APC64 (Port 2/3/4)`. Os nomes exatos são diferentes entre Windows, macOS e Linux. O programa recusa nomes não pertencentes à APC64 e exige resposta de identidade do dispositivo.

**3. Crie o caminho das notas para o Live.**

- **macOS / Linux:** use `--midi-to virtual`, que cria uma porta chamada **APC64 Lightshow to Live**.
- **Windows:** instale o utilitário `loopMIDI` e crie uma porta de nome `APC64 Lightshow to Live`; use `--midi-to "APC64 Lightshow to Live"`. O python-rtmidi não cria portas virtuais pelo mesmo mecanismo no Windows.

Em Live → Link/Tempo/MIDI, habilite **Track: On** na **entrada virtual** `APC64 Lightshow to Live`; deixe Remote e MPE desligados para disparar Drum Rack/Simpler por notas. Se a porta não aparecer, reinicie o Live após iniciar o aplicativo. Configure uma faixa MIDI com `MIDI From: APC64 Lightshow to Live`, `Monitor: In` ou `Auto` + armação. Carregue seus samples no **Drum Rack / Simpler**, mapeados a partir da **nota MIDI 36** até 99 (64 pads possíveis). O mapeamento completo está em `mapa_pads.csv`. O aplicativo não altera seu set `.als` nem instala instrumentos.

**4. Inicie com as portas DAW EXATAS que apareceram no passo 2.** Exemplo com nomes ilustrativos, **não copie sem conferir**:

**macOS / Linux**

```bash
python3 apc64_show.py --hardware \
  --in-port 'APC64 DAW' --out-port 'APC64 DAW' \
  --midi-to virtual --ack-live-surface-off
```

**Windows / PowerShell** (ajuste nomes da lista):

```powershell
python apc64_show.py --hardware `
  --in-port "APC64" --out-port "APC64" `
  --midi-to "APC64 Lightshow to Live" --ack-live-surface-off
```

`--ack-live-surface-off` significa que você verificou que **o script APC64 nativo não está ativo** no Live. O programa pergunta a identidade MIDI antes de entrar no modo DAW e recusa firmware desconhecido por padrão.

**5. Teste físico:** acione um único pad. Deve surgir uma onda visual no hardware, aparecer o evento na tela (http://127.0.0.1:8787), e a faixa do Live deve receber uma nota/sample. Teste 4 pads distantes e segure dois ao mesmo tempo. `Ctrl+C` apaga a grade e envia o comando de saída do modo DAW. Para voltar à APC64 nativa, selecione `Control Surface: APC64` novamente no Live (input/output APC64 corretos).

### Usando samples já mapeados em outras notas

Padrão: pad físico **0 → MIDI note 36**, ..., pad **63 → MIDI note 99** no **canal 1**. Se seus samples ou clipes estão mapeados para as notas originais **0..63, canal 7**, use `--raw-notes`. Para mudar o início/canal em um Drum Rack, use `--base-note 24 --note-channel 2` (exemplo). Não mude esses parâmetros enquanto houver notas pressionadas.

### Firmware e recuperação

O formato de LED e o handshake foram observados em APC64 **firmware 1.2.1.6** por pesquisa independente. Outros firmwares exigem confirmação explícita via `--allow-unknown-firmware`, **sem garantia de operação**. Verifique atualizações no painel da Akai. Se o dispositivo ficar preso em modo DAW após interrupção abrupta, encerre o Live e o show, desconecte/reconecte o USB e só depois reative a superfície no Live.

O código deliberadamente **não contém** comandos SysEx 0x14 (escrita de projetos) ou 0x18 (escrita de configurações globais). Não altera a memória interna, samples, plugins, CV, firmware, mapeamento do Live ou configurações da interface de áudio.

### Limitações atuais

- O motor **não sincroniza automaticamente** o BPM com o transporte do Live; o valor é manual. O pulso de fundo usa canal nativo LED 10, cuja cadência é determinada pelo controlador.
- O Live Lite e o script original da APC64 **não podem controlar os mesmos LEDs simultaneamente** nesta arquitetura. Para manter Session View/clipes/faders nativos **e** sobrepor ondas é necessária uma extensão validada do script nativo (versão e API específicas do Live), não um segundo programa que disputa a porta.
- Prévia HTML mostra valores HEX **aproximados**. Na APC64 o protocolo de cores da grade usa índices **0–127**, não RGB arbitrário por pad. O tom exato de alguns índices é dependente de paleta/firmware.
- Só há suporte de entrada por pads em **Session View / DAW mode**; Note/Custom/Step geram MIDI em outras portas/gerências. Mudando de modo, o programa interrompe iluminação da grade e notas pendentes.
- Porta MIDI virtual criada por Python no macOS/Linux depende do suporte CoreMIDI/ALSA local. Windows exige uma porta virtual já existente.

## Testes automatizados

```bash
python3 -m unittest discover -s tests -v
```

Testes com Python sem equipamento verificam orientação 8×8, canais, frames, identidade, exclusão de SysEx perigoso, ondas e ponte de notas. **Não substituem teste com firmware, portas e Ableton reais.**

## Arquivos

- `apc64_show.py`: CLI e entrada principal
- `lightshow/engine.py`: motor reativo, paletas, pulsos e efeitos
- `lightshow/protocol.py`: protocolo APC64 e lista de comandos SysEx permitidos
- `lightshow/midi_io.py`: comunicação com APC64 e porta virtual de samples
- `lightshow/bridge.py`: filtro MIDI estrito de Note On/Off
- `lightshow/server.py`: API local e servidor para o painel
- `web/index.html`: simulador visual interativo
- `mapa_pads.csv`: notas 8×8 (index 0, canto inferior esquerdo)
- `tests/`: testes automatizados
- `NOTAS_TECNICAS.md`: referências e compatibilidade/decisões

## Fontes

1. [Akai APC64 User Guide, v1.0, seções 2.0, 5.6 e 5.7](https://cdn.inmusicbrands.com/akai/APC64/APC64%20-%20User%20Guide%20-%20v1.0.pdf)
2. [Akai Pro APC64 FAQ](https://support.akaipro.com/en/support/solutions/articles/69000844959-akai-pro-apc-64-frequently-asked-questions)
3. [Ableton: Installing third-party remote scripts](https://help.ableton.com/hc/en-us/articles/209072009-Installing-third-party-remote-scripts)
4. [Ableton Live 12.4 APC64 scripts, arquivos `midi.py`, `elements.py`, `colors.py`, `__init__.py` (espelho não oficial)](https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/tree/main/APC64)
5. [Protocolo APC64 observado em firmware 1.2.1.6, por esazhin](https://github.com/esazhin/apc64-control/blob/main/PROTOCOL-SPEC.md)

*Projeto independente, não afiliado à Akai ou Ableton. Revisado em 01/12/2026.*
