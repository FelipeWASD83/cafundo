# Cafundó

Jogo de conhecimentos gerais em português do Brasil: sete perguntas abertas por partida, e quanto mais rara a resposta certa, mais pontos e mais fundo o tatu Bolota cava. Só no PC, um jogador, sem internet. Rust, janela com Vulkan ou D3D12 (egui/wgpu).

## Regras que não se desfazem

- **Nunca contar as perguntas nem as respostas a quem conversa sobre o jogo.** O autor também joga, sem spoiler. Relatório fala em número, nunca em conteúdo.
- Nada copiado do Krillion, do Decola, do Brasillion nem do krillion-br. O tema antigo (baú da vó) foi recusado; o atual é o buraco do quintal, em pixel art.
- O jogo não inventa outros jogadores nem diz porcentagem: posição é estimativa, e a tela diz isso.
- Resposta certa recusada é o pior defeito. Mudou acento, erro de digitação ou lista: rodar `cafundo-check` inteiro.
- Dia já escrito em `data/calendario.json` não muda. `check calendar` só acrescenta.
- O progresso (`%LOCALAPPDATA%\Cafundo`) nunca é apagado por versão nova.
- Teste sempre escondido e mudo: `photos` e os testes não abrem janela; o jogo de verdade só por `tools/hidden.py`.
- Placa dedicada só para medir fps (`CAFUNDO_FAST_CARD=1`), e com ela livre.

## Onde está cada coisa

| Pasta | O que é |
|---|---|
| `crates/core` | regras, sem tela: banco, aceitação (`judge.rs`), pontos, partida, calendário, progresso |
| `crates/game` | janela, cena, som e telas |
| `crates/check` | conferência dos dados, digitação, jogadores simulados e calendário |
| `ui-kit` | peças de interface com mouse, teclado e controle |
| `data` | perguntas, respostas, textos, falas e calendário: o que muda sem mexer no programa |
| `tools/forge` | como as listas e a raridade são feitas |
| `tools/art` | os desenhos, em Python |
| `docs/ui` | direção visual e provas da interface |
| `docs/acervo` | capa, fundo, logo e ícone do Acervo, feitos por `tools/art/acervo.py` com um script de fora deste repositório |

Código e comentários em inglês; textos do jogo, changelog e commits em português.

## Comandos

```powershell
cargo test -p cafundo-core
```

```powershell
sh tools/test_ui.sh
```

```powershell
cargo run --release -p cafundo-check
```

```powershell
cargo run -p cafundo --bin photos -- C:\pasta 3440 1440 menu pergunta resultado
```

```powershell
powershell -ExecutionPolicy Bypass -File tools\build.ps1
```

```powershell
python tools\package.py
```

```powershell
powershell -ExecutionPolicy Bypass -File tools\install.ps1
```

`build.ps1` compila o programa que se entrega: sem depender do Visual C++ e sem caminho deste PC dentro dele. `package.py` monta `target/pacote` (com `zip`, também o arquivo da release). `install.ps1` copia para `%LOCALAPPDATA%\Programs\Cafundo` e cria o atalho; agente roda pelo terminal do sistema, porque o AppData que ele vê pode ser virtual.

**Modo Infinito:** `Mode::Endless` em `save.rs`, regras em `session.rs` (lampiões, pavio) e `pick::next` (qual pergunta vem); fica guardado à parte da partida comum. O chão depois dos 700 é o mesmo desenho com outras cores (`scene.rs`, `beyond`).

**Publicar** (decisão do dono): `tools\publicar-versao.ps1`, com o commit da versão já no GitHub. Compila, monta o `.zip`, confere e cria a release, de onde o jogo se atualiza (`crates/game/src/update.rs`).

## Refazer ou completar as listas

Tudo em `tools/forge`, nesta ordem: `run.py` (junta fontes, simula brasileiros e dá a posição), `export.py brief <id>` (ler) e `review/*.txt` (corrigir), `blind.py` (respostas dadas às cegas), `audit.py same` e `settle` (depois de rodada funda), `tell.py` (a linha que explica e a segunda opinião dos 100), `confirm.py` (fonte dos 100), `export.py` sem nada (escreve `data/`), `sources.py` (escreve `FONTES.md`). Sem gastar com API, por agentes da própria sessão: `refused.py ARQ --turn X` (mede e mostra o que um testador às cegas escreveu e o jogo recusou), `sheet.py write/read` (as linhas que explicam e a segunda opinião dos 100) e `ways.py` (outros jeitos de escrever, em `review/formas.txt`). Rodar `export.py` com ids na escrita apaga os outros: para gravar, sempre sem id.

**Pacote novo sem gastar com API** (foi assim com telas, música, desenhos, história, comida, natureza, esportes, mundo digital e volta ao mundo). Sem os arquivos grandes da Wikipédia, o `hand.py` confere os nomes pela lista de títulos já guardada (`.forge/lists/views.tsv`). O passo a passo: agentes da sessão escrevem em `.forge/agent/new` duas listas independentes (`a-PACOTE-NN.txt` e `b-PACOTE-NN.txt`) e as respostas de gente simulada (`c-PACOTE-NN.txt`), com as instruções que estão lá; `pages.py` baixa as páginas da Wikipédia sobre cada obra ou artista; `hand.py` junta tudo e grava o que o `export.py` lê, e `hand.py doubt` separa o que só uma mão escreveu e não tem fonte, para outro agente julgar. `rare-PACOTE.txt` guarda a resposta rara de doze fãs (instruções em `RARA.md`): é com ela que o conferidor compara o pacote novo com os antigos. O que falta na lista vem de outro agente (`FALTA.md`), passa por um juiz e entra por `ways.py`. Depois é o caminho de sempre: revisão, `sheet.py`, `ways.py` e `refused.py`.

`review/zz-juizo.txt` é a última palavra: a segunda leitura das linhas que contradiziam a própria resposta (errada saiu, linha ruim foi reescrita).

`.forge/` fica fora do git. **`.forge/work` e `.forge/llm.sqlite` custaram dinheiro e não se apagam.** Os arquivos grandes da Wikipédia (4 GB) foram apagados: `export.py` não precisa deles; para lista nova ou para `confirm.py`, baixar de novo com `fetch.py wikipedia` e `fetch.py wiktionary`. As chaves saem do arquivo apontado por `CAFUNDO_KEYS` (ou do `.env`, fora do git), com teto de gasto em `llm.py`, já atingido.

## Repositório público

Código em MIT; `data/` tem licença própria (`data/LICENCA.md`). Nada pessoal entra em arquivo, foto nem mensagem de commit, e foto da documentação sai sempre de `tools/no_spoiler.py`.

## Pacote novo

Uma pasta em `data/pacotes/<id>` com `pacote.json`, `perguntas/*.json` e, se quiser, `arte/icone.png` e outros desenhos. O programa acha sozinho.
