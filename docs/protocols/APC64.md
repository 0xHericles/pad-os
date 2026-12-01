# APC64 · capacidades e validação do driver

A primeira bancada do PAD / OS usa a grade da APC64 em Session View no modo DAW. A PoC contém um modelo dessa configuração e testes com portas simuladas. A compatibilidade física com macOS, CoreMIDI e Ableton Live Lite continua pendente.

## Modos do equipamento

A Akai documenta o comportamento musical e o uso do Project Editor no manual v1.0.0. A especificação de protocolo mantida por esazhin distingue observações em uma unidade com firmware **1.2.1.6** de deduções feitas a partir de código. As observações abaixo se limitam a esse firmware. A coluna de evidência identifica o que sustenta cada linha. [Manual Akai, §§ 5.1–5.8](https://cdn.inmusicbrands.com/akai/APC64/APC64%20-%20User%20Guide%20-%20v1.0.pdf) · [Pesquisa comunitária, §§ 4–8](https://github.com/esazhin/apc64-control/blob/main/PROTOCOL-SPEC.md)

| Contexto do equipamento | Capacidade e evidência | Cobertura da PoC e pendência |
| --- | --- | --- |
| DAW | A pesquisa comunitária observou resposta de identidade Akai/APC64 e a entrada e saída do modo DAW. | Reconhece fabricante `0x47`, produto `0x53` e firmware. Conferir identidade, portas e retorno ao estado nativo no Mac. |
| Session | A Akai descreve o lançamento de clipes. Na captura comunitária, os pads 0–63 chegam no canal MIDI 7. O ensaio específico de dinâmica registrou velocidade fixa 127 e ausência de aftertouch. A saída para LEDs usa Note On com índice de paleta e canal de comportamento. | A PoC encaminha a velocidade recebida e pinta por diferenças. Confirmar a orientação dos quatro cantos, variação de velocidade, cores e intensidades. A captura comunitária de orientação identifica o canto inferior esquerdo em Custom e deixa a orientação em DAW para confirmação. |
| Note / Chord | O manual descreve notas e acordes. A captura comunitária detectou velocidade variável e aftertouch polifônico na porta Notes e descreve a grade sob controle do equipamento. | A PoC suspende a pintura ao receber a mudança para fora de Session. Verificar liberação das notas e retomada ao regressar. |
| Drum | O manual descreve a grade 4×4 ao selecionar uma faixa de bateria em Note Mode. A identificação de Drum como modo 5 na pesquisa comunitária vem do código estudado. | O Drum Rack usado pela PoC recebe notas pela porta virtual quando a APC64 está em Session. A cobertura de Drum nativo exige teste próprio. |
| Step / Project | O manual descreve sequenciamento e gestão de projetos. A pesquisa observou notificações de mudança para essas telas. | O runtime futuro precisa suspender a renderização da grade e manter os dados persistentes do músico intactos. |
| Custom | O Project Editor configura mapeamentos e cores. A pesquisa observou eventos da porta Custom com velocidade e aftertouch conforme o projeto. | Sem driver de edição de projetos na PoC. Confirmar quais capacidades são somente de leitura durante a performance. |
| Standalone do equipamento | O manual descreve sequenciamento e saídas MIDI/CV sem Live. | O teste de bancada precisa distinguir essa configuração física do modo Standalone do PAD / OS, no qual o runtime controla o dispositivo sem o Live. |

O relatório comunitário observou brilho pleno no canal zero-based 6 e apenas parte da paleta. A tabela completa de canais de pulsação e intermitência veio de código de terceiros. Os tons exibidos pelo simulador são aproximados. O perfil do futuro driver deve distinguir cada capacidade por modo e firmware. [Evidência por mensagem, § 6](https://github.com/esazhin/apc64-control/blob/main/PROTOCOL-SPEC.md)

## Divergência de inicialização

A PoC envia os comandos de drum flag (`0x1B`) e seleção de view (`0x19`) antes de consultar a identidade. Ela verifica a resposta antes de entrar em modo DAW (`0x1C`). O teste com firmware desconhecido cobre a rejeição anterior a essa entrada. Para cumprir a missão, o driver nativo deve consultar a identidade primeiro, verificar modelo e firmware e só então emitir comandos que alterem o dispositivo. Testar em portas simuladas o caso de identidade ausente ou divergente e verificar na bancada a resposta à consulta isolada. Manter os comandos de gravação de projeto e globais (`0x14` e `0x18`) fora do emissor de performance. [Inicialização da PoC](../../prototype/apc64-v1/lightshow/midi_io.py) · [Testes da PoC](../../prototype/apc64-v1/tests/test_hardware_mock.py)

## Primeiro aceite físico

1. Registrar firmware e versões de macOS e Live Lite. Usar um set descartável e um sample na nota 36, canal 1.
2. Confirmar identidade e portas. Desativar a superfície APC64 no Live. Configurar a faixa para a porta virtual dedicada, com Track habilitado e sem uma segunda entrada do mesmo controlador. A Ableton documenta separadamente a superfície e a recepção de notas por porta. [Configurações MIDI do Live](https://help.ableton.com/hc/en-us/articles/209774205-Live-s-MIDI-Settings)
3. Tocar o pad do canto inferior esquerdo uma vez, segurar e soltar. Confirmar **uma onda física, um único ataque do sample e um Note Off correspondente**. Registrar posição, velocidade e par de notas.
4. Repetir encerrando com o pad pressionado. Verificar liberação de notas e portas. Reativar a superfície original e conferir clipes e feedback dos LEDs. Registrar desconexão e reconexão em ensaio separado.

O Native Mode proposto exigirá outra bancada para comparar o proxy MIDI bidirecional e o adaptador Remote Script, com um único processo responsável pela escrita física de LEDs. O resultado do ensaio de Performance Mode deve ser reportado separadamente. Dados identificáveis e capturas brutas permanecem fora do repositório.
