# ADR 0001 — Runtime nativo, drivers e clientes

**Estado proposto para a implementação.** A [missão de engenharia](../PRODUCT-MISSION.md) define a preferência tecnológica. Este registro aplica essa decisão à PoC já versionada.

## Decisão

Adotar Rust com workspace Cargo como direção padrão para o runtime, CLI, motor de efeitos e SDK de dispositivos. Começar com o mínimo de crates que mantenha separadas as dependências de hardware, de renderização e da interface. A seleção de versões e do backend MIDI deve considerar suporte real a endpoints virtuais, manutenção, licenças de dependências e ciclo de vida no macOS. Registrar alternativas e evidência em outro ADR se uma limitação concreta justificar a troca.

O runtime terá uma única fonte de estado. Ao receber um evento normalizado do SDK, encaminhar a nota musical independentemente da renderização. Usar filas limitadas e preservar Note Off ao substituir frames visuais obsoletos. Encapsular no driver a conversão entre coordenadas e bytes MIDI, inclusive a quantização da cor. Compartilhar o motor com o simulador. Versionar o protocolo local consumido pela CLI e pelo Studio.

## Consequências para a PoC

- O código Python continua como referência executável para eventos, cores e testes com portas simuladas. O produto distribuído deve rodar sem Python, Rust ou Node instalados pelo músico.
- A PoC lê notas e pinta a grade no mesmo ciclo. A fundação nativa precisa testar a autonomia da rota musical sob pressão no render e com o Studio fechado.
- Antes de autorizar saída física no driver nativo, comprovar identidade antes de qualquer comando que altere o modo. Validar no Mac o CoreMIDI, a criação e a remoção da porta virtual, a liberação de notas e a restauração do modo.
- O servidor HTTP e o painel da PoC são referências para o simulador. Projetar a API pública com eventos, erros e esquemas versionados, acesso por loopback, validação de origem e limites de tráfego.
- Validar o modo Performance no equipamento antes de avaliar o modo Native com o feedback de clipes do Live. Manter separados os resultados com mocks, simulador e hardware.
