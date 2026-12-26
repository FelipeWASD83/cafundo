# Interface do Cafundó

Segunda direção. A primeira (o baú da vó, em feltro) foi recusada em 26/12/2026: o pedido foi por algo mais perto do jogo original, sem copiar. O que ficou do pedido: pixel art, um mundo vertical contínuo que vai do claro ao escuro, uma descida de verdade a cada resposta. O que é nosso: o buraco, o tatu, o outro lado do mundo.

## HUD

O jogador decide uma coisa só: que resposta escrever, e se arrisca a rara ou garante a comum.

| Momento | O que decide | O que precisa ver |
|---|---|---|
| Lendo (3 s) | o que a pergunta aceita | pergunta e critério |
| Escrevendo (25 s) | qual resposta mandar | pergunta, o que está digitando, quanto tempo sobra |
| Recusou | corrigir ou trocar | o motivo, junto do campo |
| Você quis dizer | qual das duas | as opções, com o relógio parado |
| Queda | nada: é a hora do suspense | a própria resposta, e até onde o Bolota cava |
| Entre perguntas | seguir | faixa, pontos ganhos, total |
| Infinito | arriscar a rara, que devolve um lampião, ou garantir qualquer uma | quantos lampiões restam e o pavio, cada vez mais curto |

| Item | Fixo, quando muda ou ao pedir | Onde |
|---|---|---|
| Pergunta e critério | fixo | placa no alto, ao lado do Bolota |
| Campo de resposta | fixo | logo abaixo |
| Tempo | fixo, sem número: o pavio queima e a luz do capacete fecha | embaixo do campo e na cena inteira |
| Segundos em número | só nos últimos cinco | ponta do pavio |
| Rodada (1 a 7) | fixo | sete covas no alto; cada uma guarda o objeto que saiu dela |
| Lampiões e número da pergunta (Infinito) | fixo | no lugar das sete covas |
| Total | fixo | placa no alto da régua |
| Profundidade e recorde | fixo | régua do lado, com o recorde marcado |
| Motivo da recusa | quando muda | embaixo do pavio |
| Regra virada | fixo no modo Ao contrário | faixa amarela, placas creme no lugar das roxas, campo escuro, mundo de cabeça para baixo |
| Média, sequência, raras | só no resultado e nos Achados | fora da partida |

## Telas

| Tela | Vem de | Volta |
|---|---|---|
| Menu (o quintal em corte) | início | Esc pergunta se quer sair |
| Ao contrário (de onde vêm as perguntas) | menu | Esc |
| Infinito: três regras em ícone e frase curta, e de onde vêm as perguntas | menu | Esc |
| Mais pacotes: os que não cabem no menu | menu | Esc |
| Pacote: quanto já viu, recorde, cavar normal ou ao contrário | menu | Esc |
| Dias perdidos (calendário) | menu | Esc |
| Achados (números e respostas raras) | menu | Esc |
| Opções | menu e pausa | Esc |
| Partida | menu, pacote, calendário, ao contrário | Esc abre a pausa |
| Pausa | partida | Esc |
| Resultado, com a pergunta aberta ao lado | partida, calendário | Esc |
| Contestar, e escolher a faixa | resultado | Esc |

Toques até as ações mais repetidas: abrir o diário 1 (já vem em foco), responder 1 (Enter), pular a queda 1, próxima pergunta 1, jogar outra vez 1.

## Ideias

### O buraco do quintal até o outro lado do mundo
Pixel art. O chão do quintal é cortado de cima a baixo e cada cem pontos é uma camada: terra, formigueiro, fósseis, gruta, cristais, fogo e o outro lado. Claro e colorido em cima, escuro embaixo, com a luz do capacete. O objeto é a terra cavada.

### Elevador de prédio velho
Cada andar para baixo é mais esquecido: garagem, depósito, casa de máquinas. Corte de prédio em vista isométrica, luz fria de lâmpada. Perde o fim: não dá vontade de ver o que tem no porão.

### Caixa de brinquedo que não acaba
Um boneco afunda num baú de brinquedos de trinta anos. Muito colorida e chapada, tudo claro. Bonita, mas a profundidade não se lê, porque nada muda de luz.

**Fechada: o buraco.** É a única em que os pontos são uma distância que se vê, a raridade é um lugar com nome na língua (lá nos cafundós) e o modo Ao contrário já existe: quem cava até o outro lado chega de cabeça para baixo, e tem de voltar para casa.

Teste do título trocado: tatu de capacete, ouro de tolo, muiraquitã e o Japão embaixo do quintal não servem em outro jogo.

## Menu

| Composição | Como é | Problema |
|---|---|---|
| A. Placa de parque | título à esquerda, coluna de opções embaixo | é a de sempre |
| B. Formigueiro em corte | o quintal em cima e as câmaras embaixo, ligadas por túneis; a do dia é a maior e fica no meio | precisa de rótulo em cada câmara |
| C. Poço deitado | uma fila de baldes, um por modo | nove baldes iguais viram lista |

**Fechada: a B.** O buraco do dia é a maior câmara, tem o Bolota e o único botão coral. Os outros modos são câmaras menores em volta, e os pacotes ficam embaixo, cada um com o quanto já foi visto.

## Sistema

Letra: família **Jersey** (10, 15 e 25, SIL OFL), desenhada em grade de pixel e usada só em múltiplos inteiros da grade, para casar com a cena. Tem todos os acentos do português e separa bem `a`, `o`, `í` e `ã`. Comparada com Pixelify Sans, que fica ilegível no tamanho de texto.

| Papel | Cor |
|---|---|
| Placa do modo normal | `#34163A` |
| Placa do modo Ao contrário e papel das respostas | `#FFF4DC` |
| Contorno e tinta no claro | `#241033` |
| Ação principal | `#D8402E` |
| Foco (mouse, teclado e controle) | `#2FD3B5`, moldura e seta |
| Número, recorde e aviso da regra virada | `#FFCF3F` |
| Recusa e fim do tempo | `#8E1F3C` com borda coral |
| Texto de apoio | `#CDB4DB` no escuro, `#703A5C` no claro |

Tamanhos em 1080 linhas: 30, 45, 50, 75 e 150 (só o placar). Um pixel do desenho vale 3 em 1080p e 4 em 1440p.

## Defeitos

Primeira volta, nas imagens de estudo: a letra Pixelify não se lia; as câmaras do menu tinham o mesmo peso; o título encostava nas nuvens; a régua ficava longe demais em 21:9; o balão do Bolota tapava a pergunta.

Primeira volta, no jogo rodando:

1. A dica "pausa" ficava acesa o tempo todo, e o Enter durante a queda abria a pausa.
2. O balão do Bolota entrava por cima da placa do resultado da rodada.
3. A placa da pergunta tapava a casa e escondia a etiqueta do recorde.
4. As telas de lista ficavam em cima do quintal inteiro, com o título disputando com a árvore e o varal.
5. Nos pacotes o ícone montava no nome.
6. O modo Ao contrário premiava com os mesmos objetos do modo normal.
7. Em toda tela de lista o foco começava no Voltar.
8. Com a interface em 200%, a pergunta empurrava o campo para fora da tela e o Próxima tapava o texto.

Segunda volta: a pausa só responde ao mouse, ao Esc e ao controle; o balão para antes da placa; coluna mais estreita; nas telas de lista a câmera desce para baixo do gramado; ícones com lugar próprio; cinco objetos da casa para o caminho de volta (meia, controle remoto, chinelo, pão e cafezinho); foco no conteúdo; medidas próprias para letra grande.

## Conferência

Feita em 26/12/2026, com as fotos do jogo em 3440 x 1440 e 1920 x 1080 e com a letra em 100% e 200%.

**Olhando a foto original**

1. Borrado, no menu aparece primeiro o botão coral "Cavar" ao lado do Bolota; jogando, a faixa creme do campo colada na placa da pergunta; na resposta, o achado (o muiraquitã verde) e o botão coral; no resultado, a folha creme das melhores respostas e o placar.
2. No menu a segunda coisa é o título. No resto do menu ninguém disputa com o botão: é o único coral da tela. Jogando, a segunda é o Bolota, e a régua da direita fica fina e escura de propósito.
3. Sem o título continua sendo um tatu de capacete cavando um quintal: ipê, varal, caixa-d'água, antena, terra cortada em camadas.
4. O `defeso` também é pixel art brasileira, mas é barco e rio, visto de lado na água. Nenhum outro do mesmo autor tem o corte da terra nem roxo com coral.
5. No jogo são quatro placas: pergunta (contraste com a cena), campo, sete rodadas e pontos (agrupam o que é da partida). Não há placa dentro de placa.
6. As sete rodadas são ícones, o tempo é um pavio e a altura dos pontos é a régua. "Quanto mais rara a resposta, mais fundo você cava" ficou em texto porque é a regra do jogo, em uma frase.
7. Botão tem relevo de duas alturas e muda no foco com moldura e seta verde-água. Rótulo não tem relevo. As câmaras do menu são buracos com ícone e todas são clicáveis.
8. Em 21:9 a cena ocupa a largura toda e as nove câmaras ocupam 85% dela. Pergunta, campo, pavio, Bolota e régua ficam juntos na metade central.
9. Não há depuração, coordenada, emoji nem letra no lugar de ícone. A dica do controle usa ícone próprio.
10. Dos 27 vícios: 1 a 3, a câmara do dia tem três vezes a área das outras e os pacotes levam número no lugar de frase; 4, a recusa tem placa vinho e som próprios; 5 e 6, textos de apoio alinhados com o título deles; 7, item 8 acima; 8, a segunda linha das câmaras só existe quando há número; 9 e 25, a pele é roxo-terra, coral e verde-água; 10 e 11, letra Jersey e botão desenhado; 12, o teste clica em tudo; 13, 400 ms e depois 110 ms; 14, a menor letra mede 23,2 px; 15, atrás do menu há só a cena parada; 16, todo texto de jogo está em placa, e o título tem contorno grosso; 17, um diálogo escurece o que está atrás; 18, item 9; 19, não há manual: o menu diz a regra em uma linha e cada pergunta diz embaixo o que vale; 20, o resultado tem placar de 150 px, som e recorde; 21, todo ícone de escolha tem nome (a engrenagem e a porta mostram o nome no foco); 22, a régua mostra o recorde e a pergunta diz o que vale; 23, verde-água é só foco, coral só ação e amarelo só número; 24, o quintal ocupa as pontas; 26, composição B, em câmaras; 27, "Cavar" aparece uma vez. **O que ainda se nota:** nas duas pontas do ultrawide, no resultado, sobra cena sem informação, e fica assim porque é o buraco cavado.

**Medindo**

11. `ui_check.py`, refeito na 1.1.0 com as telas do Infinito e dos pacotes: HUD do Infinito 62 ok e 0 falha, menu 39 e 0, Achados 104 e 0, tela do Infinito 54 e 0, Pacotes 36 e 0. Código de saída 0 nas três. Quando a folha usa a área de texto da primeira cena para as três, acusa o placar, que cresce de "0" para "300": medido com a área de cada foto, passa.
12. Pior contraste da HUD: 4,19:1 na seta do botão de responder (ícone, pede 3:1), igual em cena clara, escura e cheia, porque está sempre sobre o coral. O pior texto fica acima de 4,5:1 nas três.
13. Em 1920 x 1080 nada corta; a pergunta mais comprida quebra em duas linhas. Em 200% o menu troca de arranjo (o dia em faixa, os outros em duas filas), o subtítulo e o Bolota do resultado saem para dar lugar, e tudo cabe.
14. O jogo é só em português. O teste das peças mede cada texto na caixa dele, em 21 telas e com a letra de 80% a 200% e não acusa nenhum corte; a pergunta comprida ganha reticências só na lista do resultado, e inteira na folha ao lado.

**Usando**

15. O teste percorre 20 lugares só com teclado (956 ações), só com mouse (1082) e só com controle (962), e volta de todos. O controle tem teclado na tela para escrever.
16. Ao voltar, o foco cai na câmara, na linha ou na aba de onde saiu.
17. Segurar o direcional repete depois de 400 ms, a cada 110 ms. Apertar no meio da queda pula para o resultado da rodada, e o toque não vaza para o botão seguinte. Trocar de entrada no meio só troca o ícone da dica.
18. Tem: volume geral, música e efeitos, tela cheia, limite de quadros, tamanho da interface, menos movimento (tremor, faísca e queda) e relógio fora do diário. **Faltam de propósito:** idioma (as perguntas são sobre o Brasil e só existem em português), vozes e legenda (não há fala), sensibilidade (não há câmera), qualidade (na placa de teste, em 3440 x 1440, a tela mais pesada, no fundo do Infinito, faz 93 quadros por segundo), resolução (usa sempre a do monitor), HUD mínima (a HUD já é pergunta, campo, tempo e pontos), trocar teclas (é digitar, Enter e Esc) e modo daltônico (cada faixa tem desenho e nome próprios).
