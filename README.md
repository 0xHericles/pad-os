# MIDI Lightshow

Ondas de luz partem do pad tocado enquanto o Ableton Live Lite recebe a nota para tocar o sample. O produto previsto é uma CLI instalável para macOS, com efeitos compartilhados e um adaptador por modelo de controlador. A Akai APC64 é a única candidata ao suporte inicial.

Este primeiro commit preserva a [prova de conceito em Python](prototype/apc64-v1/README.md). O simulador funciona sem equipamento. A comunicação com o controlador e a reprodução no Live ainda aguardam teste físico. O binário macOS e os comandos de produto estão no plano.

## Experimentar agora

Na raiz do repositório, com Python 3.10 ou mais recente, execute

```sh
cd prototype/apc64-v1
python3 -m unittest discover -s tests
python3 apc64_show.py
```

Abra [o simulador local](http://127.0.0.1:8787), toque em um pad e observe a onda. Experimente as cores, o pulso de fundo e os efeitos Ripple, Cross e Spiral. Encerre com Ctrl+C. O simulador dispensa pacotes MIDI. Um toque no navegador só aciona o efeito visual.

## Como o som chega ao Live na PoC

A PoC é a única responsável pelos LEDs da grade. No modo experimental de hardware, desative a superfície APC64 no Live e as entradas físicas que poderiam disparar a mesma faixa. Configure a faixa para escutar somente a entrada virtual de notas. Os passos e nomes de portas estão no [guia da APC64](prototype/apc64-v1/README.md).

Ao pressionar um pad físico, o aplicativo inicia o efeito e encaminha Note On pela porta virtual. Ao soltar, encaminha Note Off. Os frames de LEDs seguem pela saída física. O Live reproduz o áudio com o instrumento e o mapeamento definidos na faixa. Por padrão, o pad inferior esquerdo envia a nota 36 no canal 1. A coexistência com clip launching, Session View e faders da superfície nativa continua em aberto.

## Arquitetura proposta

| Componente | Responsabilidade |
| --- | --- |
| Motor de efeitos | Receber posição, intensidade e tempo do toque. Calcular ondas, cores e pulsos em coordenadas lógicas. |
| Adaptador por modelo | Declarar dimensões da grade, paleta, brilho e pulsos disponíveis. Traduzir eventos e frames para o protocolo específico do modelo e gerir entrada e saída do modo de controle. A PoC implementa a APC64 e ainda usa sua geometria e índices de cor dentro do motor. |
| Transporte MIDI | Enumerar e abrir portas, receber e enviar mensagens, criar a porta virtual e liberar recursos após erro, interrupção ou encerramento. |
| Roteamento para a DAW | Mapear o pad físico em nota/canal, parear Note On e Note Off e liberar notas pendentes. Somente mensagens de nota seguem para a DAW. |
| CLI e UI opcional | A CLI inicia e encerra a sessão. Um dashboard flat poderá mostrar a grade e ajustar os efeitos. A CLI final deve funcionar com o navegador fechado. |

A [documentação técnica da PoC](prototype/apc64-v1/NOTAS_TECNICAS.md) identifica as referências de protocolo da APC64. Cada modelo adicional precisará de capacidades, mapeamentos, testes e evidência próprios.

## Próximo marco no Mac

1. Em um set de teste do Live Lite, confirme que um único sample responde à nota 36 no canal 1. Registre a versão do Live, do macOS e do firmware.
2. Desative a superfície nativa da APC64, confira as portas físicas exatas e inicie a PoC pelo comando de hardware do guia. Confirme que o Live enxerga a porta virtual CoreMIDI e que a faixa só recebe por ela.
3. Pressione e solte uma vez o pad inferior esquerdo. O critério de aceite é uma onda na APC64, exatamente um ataque do sample e um par Note On/Off no Live. Segure o pad para verificar que o sample não redispara. O instrumento de teste deve permitir ouvir a soltura ou monitorar o Note Off.
4. Encerre com Ctrl+C, inclusive em uma rodada com o pad mantido pressionado. Confira a liberação da nota e das portas. Reative a superfície APC64 no Live e verifique o controle nativo de clipes e LEDs. Repita o ciclo para detectar porta duplicada ou nota presa.

Antes de distribuir um binário, valide também desconexão e reconexão USB, abertura parcial de portas e encerramento após falha. O handshake atual envia dois comandos de configuração antes de confirmar a identidade. Verificar no equipamento se a consulta de identidade pode ocorrer primeiro.

## Primeira distribuição planejada

| Comando planejado | Resultado esperado |
| --- | --- |
| `midi-lightshow doctor` | Diagnóstico de backend e configuração de roteamento. |
| `midi-lightshow ports` | Listagem das entradas e saídas MIDI com direção e nome exatos. |
| `midi-lightshow simulate` | Executar os efeitos sem equipamento nem acesso ao Live. |
| `midi-lightshow run` | Iniciar o adaptador e o roteamento escolhidos e encerrar a sessão liberando notas e portas. |

Após o teste de bancada, avaliar Go com um pequeno executável no Mac que abra CoreMIDI, crie a porta virtual e complete o ciclo de inicialização e encerramento. A escolha da linguagem e do formato do pacote instalável depende desse resultado. Os testes Python servem de referência para a futura implementação.
