# Cafundó

![Uma resposta rara achada no fundo do buraco](docs/fotos/rara.png)

Jogo de conhecimentos gerais em português do Brasil. São sete perguntas abertas, do tipo "Diga uma fruta", com 25 segundos cada. Você escreve o que quiser e aperta Enter: quanto mais rara a resposta certa, mais fundo o Bolota, um tatu-bola de capacete, cava no quintal, e mais pontos você ganha. O máximo é 700.

Um jogador, sem internet, no Windows. Feito em Rust, com Vulkan ou D3D12.

## Como se pontua

| Faixa | Pontos |
|---|---|
| Tá na cara | 10 |
| Raspou a terra | 30 |
| Cavou bonito | 60 |
| Lá nos cafundós | 85 |
| Relíquia | 100 |
| Ouro de tolo (parece rara, mas todo mundo lembra) | 15 |

Resposta recusada não encerra a rodada: dá para tentar outra enquanto houver pavio.

## Modos

- **Diário:** as mesmas sete perguntas para aquela data, uma tentativa, vira à meia-noite.
- **Livre:** partidas à vontade, sem repetir pergunta recente nem gastar as próximas do diário.
- **Arquivo:** os dias perdidos, sem contar para a sequência.
- **Infinito:** três lampiões e nenhum fim marcado. Pergunta sem resposta apaga um, resposta de 100 pontos acende um de volta, e o pavio encurta a cada pergunta. Acabou a luz, acabou o buraco.
- **Pacotes:** futebol, anime, jogos, Bíblia, filmes e séries, música, desenhos, história e mitos, comida e bebida, bichos e natureza, esportes, mundo digital e volta ao mundo, cada um com recorde e progresso próprios.
- **Ao contrário:** ganha quem der a resposta mais óbvia. O mundo vira do avesso e a placa muda de cor, para não haver engano.

![O Infinito, na segunda volta do chão, com um lampião apagado](docs/fotos/infinito.png)

Os Achados guardam a sequência, os recordes, as médias e as respostas mais raras. Recusou uma resposta certa? No fim da partida dá para contestar, escolher a faixa, e ela passa a valer dali em diante.

## Teclas

Tudo funciona só com o teclado, só com o mouse nos menus ou só com o controle, que abre um teclado na tela.

| Tecla | O que faz |
|---|---|
| Letras e Enter | escreve e manda a resposta |
| Enter ou Espaço | pula a animação e segue |
| Setas e Enter | anda pelos menus |
| Esc | pausa ou volta |

## Instalar

Baixe o `.zip` da [última versão](https://github.com/FelipeWASD83/cafundo/releases/latest), extraia numa pasta sua e abra `Cafundo.exe`. Não precisa instalar mais nada. O programa não tem assinatura digital, então o Windows pode avisar na primeira vez. Versão nova chega pelo botão de atualizar, dentro do jogo.

Para compilar, com Rust e Python:

```powershell
powershell -ExecutionPolicy Bypass -File tools\build.ps1
```

```powershell
python tools\package.py
```

```powershell
powershell -ExecutionPolicy Bypass -File tools\install.ps1
```

O último comando instala em `%LOCALAPPDATA%\Programs\Cafundo` e põe o atalho no Menu Iniciar. O progresso fica em `%LOCALAPPDATA%\Cafundo`, com cópia de segurança, e nenhuma versão nova apaga. Com `-Remove`, desinstala.

## Conteúdo

As perguntas, as respostas e os textos ficam em `data/`, separados do programa. Pacote novo é uma pasta em `data/pacotes`. De onde veio cada lista está em [FONTES.md](FONTES.md). As posições são estimativa, não pesquisa com gente.

**Cuidado com spoiler:** quem abre `data/` ou `tools/forge/` lê as perguntas e as respostas.

## Licença

O código é MIT, em [LICENSE](LICENSE). As listas e o dicionário de `data/` têm as licenças das fontes, em [data/LICENCA.md](data/LICENCA.md). As letras são SIL OFL 1.1.
