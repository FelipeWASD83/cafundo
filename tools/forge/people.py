"""Simulated players. Ages, regions, schooling and tastes are spread on purpose."""
GENERAL = """Dona Lourdes, 67, aposentada, interior do Ceará, católica, vê novela e cozinha todo dia
Seu Antônio, 72, ex-caminhoneiro, Goiás, ouve rádio e sertanejo antigo
Jéssica, 23, operadora de caixa, periferia de São Paulo, TikTok, funk e pagode
Rafael, 31, programador, Curitiba, joga videogame e lê sobre ciência
Maria Clara, 16, estudante do ensino médio, Recife, séries, k-pop e vestibular
João Pedro, 13, estudante, Belém, Free Fire, futebol e YouTube
Cleide, 48, diarista, Baixada Fluminense, evangélica, música gospel e receitas
Marcos, 44, pedreiro, Salvador, futebol, churrasco e axé
Beatriz, 28, enfermeira, Porto Alegre, viaja no fim de semana e lê romance
Tiago, 36, motorista de aplicativo, Belo Horizonte, ouve podcast e discute futebol
Sônia, 58, professora de português aposentada, Campinas, lê muito e faz palavras cruzadas
Wesley, 19, entregador, Manaus, funk, moto e academia
Patrícia, 41, contadora, Florianópolis, corrida de rua e séries
Seu Geraldo, 63, agricultor, interior de Minas, moda de viola e pescaria
Larissa, 26, publicitária, Rio de Janeiro, samba, praia e memes
Eduardo, 52, médico, São Paulo, vinho, viagem e história
Ivone, 55, dona de mercadinho, sertão da Paraíba, forró e novela
Caio, 21, universitário de história, Brasília, política, cinema e música brasileira
Rosângela, 39, cabeleireira, Cuiabá, sertanejo universitário e reality show
Davi, 10, aluno do quinto ano, Santos, Minecraft, dinossauros e desenho
Fernanda, 34, bióloga, Campo Grande, bichos, trilha e documentário
Otávio, 47, engenheiro, Vitória, carros, ferramentas e Fórmula 1
Neide, 61, costureira, interior de Pernambuco, igreja, crochê e televisão
Lucas, 24, músico, Natal, rock, MPB e festival
Vanessa, 30, advogada, Goiânia, livros, café e cachorro
Seu Zé, 69, pescador, litoral do Maranhão, reggae, bumba meu boi e dominó
Amanda, 18, vestibulanda, interior do Paraná, literatura, anime e biologia
Roberto, 50, bancário, Ribeirão Preto, futebol, economia e boteco
Kelly, 33, auxiliar de cozinha, Joinville, receita, novela turca e faxina
Henrique, 15, estudante, Teresina, xadrez, matemática e rap
Marlene, 74, dona de casa, interior de São Paulo, bingo, plantas e remédio caseiro
Diego, 29, policial, Aracaju, academia, filme de ação e churrasco
Tainá, 25, artesã, Santarém, cultura popular, rio e culinária do Norte
Gustavo, 38, geógrafo, Uberlândia, mapas, viagem e quiz
Priscila, 45, técnica de enfermagem, São Luís, igreja, família e WhatsApp
Yuri, 20, estudante de medicina, Fortaleza, anatomia, vôlei e humor
Elza, 60, bibliotecária, Pelotas, livros, música clássica e cinema antigo
Anderson, 35, mecânico, Contagem, carro antigo, heavy metal e cerveja
Bruna, 27, estilista, Blumenau, moda, maquiagem e viagem
Francisco, 42, professor de escola pública, Mossoró, ciência, cordel e futebol""".splitlines()

FANS = {
    "futebol": """Tonho, 55, torcedor de radinho, interior de São Paulo, lembra de time dos anos 80
Renan, 22, joga EA FC e vê Champions, Curitiba
Dona Cida, 60, corintiana, vê todo jogo na TV aberta
Léo, 14, joga bola na escola, fã do futebol europeu, Goiânia
Márcio, 38, joga pelada no domingo, flamenguista, Rio
Ana, 27, acompanha futebol feminino e o Inter, Porto Alegre
Severino, 48, torce para o Sport e vê Série B, Recife
Paulo, 33, faz bolão e cartola, Belo Horizonte
Júlio, 66, viu a Copa de 70, santista
Kauã, 18, segue página de meme de futebol, Salvador
Rodrigo, 42, coleciona figurinhas da Copa, Brasília
Sandra, 45, só acompanha a Seleção e o time do marido, Belém""",
    "anime": """Bruno, 36, viu Cavaleiros na Manchete e parou no Naruto
Yasmin, 17, lê mangá no celular e vê tudo da Crunchyroll
Felipe, 28, cresceu com TV Globinho e Naruto no SBT
Carol, 24, vai em evento, faz cosplay e gosta de romance
Igor, 13, vê só o que está na moda no TikTok
Marcela, 33, fã de Sailor Moon, Sakura e Ghibli
André, 41, da época de locadora e VHS, gosta de Akira
Vitor, 20, só shonen de luta
Lívia, 22, vê isekai, slice of life e terror
Daniel, 30, vê One Piece até hoje e discute em grupo
Nina, 15, gosta de Demon Slayer e Jujutsu
Hugo, 26, joga Pokémon e viu Digimon""",
    "jogos": """Alex, 42, jogava Atari, Mega Drive e fliperama no bar
Matheus, 15, joga Fortnite, Minecraft e Roblox
Camila, 27, joga The Sims, Stardew Valley e Nintendo Switch
Jonas, 34, da época da lan house, CS 1.6 e PS2 pirata
Pedro, 23, joga LoL e Valorant todo dia
Raquel, 31, gosta de RPG e jogo de história
Wagner, 38, jogava Winning Eleven e Bomba Patch
Enzo, 11, joga no celular, Free Fire e Brawl Stars
Thaís, 25, gosta de terror e vê gameplay no YouTube
Leandro, 45, coleciona cartucho de Super Nintendo
Igor, 29, joga souls, indie e PC
Bia, 19, joga Pokémon, Zelda e Mario Kart""",
    "biblia": """Irmã Neusa, 62, evangélica, lê a Bíblia toda manhã
Carlos, 35, catequista católico
Débora, 24, líder de louvor, Assembleia de Deus
Seu Osvaldo, 70, católico de missa de domingo
Samuel, 12, vai à escola dominical
Rute, 45, professora de escola bíblica, batista
Marcelo, 40, católico, conhece mais os Evangelhos e a Semana Santa
Ester, 19, participa de gincana bíblica de jovens
Joaquim, 55, presbiteriano, gosta de história do Antigo Testamento
Aparecida, 58, reza o terço e vê filme bíblico na TV
Lucas, 28, voltou para a igreja faz um ano, lê a NTLH
Natália, 32, viu as novelas bíblicas da Record""",
    "telas": """Sérgio, 47, da época da locadora, vê Tela Quente e Sessão da Tarde
Bianca, 21, maratona série na Netflix e segue página de filme
Vinícius, 29, viu todos da Marvel e de Star Wars no cinema
Dona Regina, 63, gosta de romance e de filme antigo na TV
Gabriel, 14, vê só o que está em alta, terror e super-herói
Cláudia, 38, gosta de comédia romântica e de série de médico
Murilo, 34, cinéfilo, vê Tarantino, Kubrick e filme do Oscar
Jéssica, 25, fã de Harry Potter, Crepúsculo e Stranger Things
Nelson, 55, gosta de faroeste, de ação e de 007
Tatiana, 31, viu Friends dez vezes e gosta de Grey's Anatomy
Leonardo, 19, discute Breaking Bad e Game of Thrones na internet
Rosana, 44, vê filme dublado com os filhos no sábado""",
    "musica": """Márcia, 45, ouve sertanejo e Roberto Carlos no carro
Kaique, 17, funk, trap e TikTok
Eliane, 58, MPB, bossa nova e vinil
Rogério, 40, roqueiro, metal e Legião Urbana
Isabela, 22, pop estrangeiro, k-pop e Anitta
Seu Dorival, 68, samba de raiz e seresta
Jefferson, 33, pagode dos anos 90 e churrasco
Luciana, 36, evangélica, canta no louvor da igreja
Zé Carlos, 50, forró, baião e São João
Aline, 27, axé, Carnaval e festa
Fábio, 31, toca violão, gosta de rock alternativo e indie
Marta, 53, ouvia rádio FM nos anos 80 e novela da Globo""",
    "desenhos": """Thiago, 33, cresceu com TV Globinho e Cartoon Network
Lorena, 20, viu Hora de Aventura, Gravity Falls e filme da Pixar
Marcos, 46, via He-Man, Thundercats e Caverna do Dragão no Xou da Xuxa
Pietro, 9, vê desenho no YouTube e na Netflix
Juliana, 37, mãe de duas crianças pequenas, sabe Peppa e Bluey de cor
Renato, 28, vê Os Simpsons, South Park e Rick and Morty
Dona Vera, 60, via Tom e Jerry e Pica-Pau com os filhos
Camila, 25, da época de iCarly, Hannah Montana e Padrinhos Mágicos
Otávio, 16, vê meme de desenho e Bob Esponja
Simone, 41, gostava de Pica-Pau, Smurfs e boneca
Rafaela, 30, fã de princesa da Disney e de Shrek
Caíque, 23, viu Ben 10, Jovens Titãs e Avatar""",
    "historia": """Professor Hélio, 52, dá aula de história em escola pública
Letícia, 18, estuda para o Enem
Artur, 26, joga Age of Empires e God of War e gosta de mitologia
Dona Célia, 65, vê documentário e novela de época
Bernardo, 13, leu Percy Jackson e gosta de Egito
Ricardo, 43, fã de Segunda Guerra, vê History Channel
Mônica, 35, advogada, acompanha política
Edson, 58, mecânico, viveu a ditadura e os planos econômicos
Clara, 22, universitária de letras, gosta de mitologia
Josué, 47, pastor, conhece o mundo antigo pela Bíblia
Patrícia, 30, viu novela e série de rainha e de viking
Murilo, 16, aprende história por vídeo na internet""",
    "comida": """Dona Zilda, 66, cozinha para a família toda e anota receita da televisão
Caio, 19, vive de lanche, delivery e miojo, Campinas
Marina, 29, vê reality de cozinha e testa receita nova, Recife
Seu Ademir, 58, feirante, conhece toda fruta e verdura, interior de Goiás
Juliana, 37, confeiteira, faz bolo de festa para fora
Otávio, 45, churrasqueiro de domingo, Porto Alegre
Nathália, 24, vegetariana, gosta de comida asiática, São Paulo
Raimunda, 52, cozinheira de restaurante por quilo, Belém
Hugo, 33, gosta de bar, petisco e cerveja artesanal, Curitiba
Bia, 14, faz brigadeiro e vê vídeo de comida no celular
Antônio, 71, mineiro da roça, fogão a lenha e queijo
Fabrício, 41, viaja a trabalho e prova comida de fora""",
    "natureza": """Vanessa, 34, bióloga, faz trilha no fim de semana
Davi, 10, sabe nome de dinossauro e de tubarão
Seu Zico, 68, pescador, conhece peixe e tempo, litoral do Maranhão
Larissa, 22, tem gato e cachorro e segue perfil de bicho, Rio
Joaquim, 57, agricultor, planta de tudo, Triângulo Mineiro
Renata, 40, cuida de um jardim e de suculentas, Florianópolis
Pedro, 16, vê documentário de animal no YouTube
Dona Aparecida, 73, entende de erva e chá de quintal
Luan, 27, acampa, observa o céu e gosta de astronomia, Brasília
Cristina, 49, professora de ciências do fundamental
Ítalo, 31, mergulha e surfa, Fortaleza
Márcia, 62, observa passarinho e viajou ao Pantanal""",
    "esportes": """Rogério, 48, vê Fórmula 1 desde a época do Senna
Camila, 26, jogou vôlei na escola e acompanha a seleção
Wallace, 21, segue NBA de madrugada, Belo Horizonte
Seu Nivaldo, 70, acompanha esporte pelo rádio e pela TV aberta
Thaís, 33, corre maratona e vê Olimpíada inteira
Bruno, 29, vê UFC e treina jiu-jítsu, Manaus
Letícia, 17, anda de skate e vê surfe
Paulo, 55, joga tênis e sinuca no clube, São Paulo
Débora, 40, professora de educação física
Enzo, 13, faz natação e vê desafio de esporte na internet
Valéria, 61, vê ginástica e patinação sempre que passa
Igor, 36, joga pôquer, boliche e pelada de basquete""",
    "internet": """Matheus, 24, desenvolvedor de software, Curitiba
Sofia, 15, vive no TikTok e sabe os memes da semana
Fábio, 46, usa computador desde a internet discada
Aline, 31, trabalha com redes sociais, São Paulo
Kauã, 12, vê youtuber o dia todo e joga no celular
Dona Teresa, 59, usa WhatsApp e Facebook e compra pela internet
Rodrigo, 38, monta PC e acompanha lançamento de peça
Gabi, 20, vê streamer na Twitch e usa Discord
Sandro, 43, técnico de informática de bairro
Luísa, 28, designer, usa muito aplicativo de criação, Recife
Vítor, 33, saudoso de Orkut e MSN, Goiânia
Ana Paula, 50, professora que aprendeu a dar aula pela internet""",
    "mundo": """Professora Célia, 54, dá aula de geografia
Henrique, 27, mochileiro, já cruzou a América do Sul
Bianca, 19, quer fazer intercâmbio e vê vlog de viagem
Seu Osvaldo, 69, viu o mundo pela Copa e pelo Globo Repórter
Murilo, 14, gosta de mapa e de bandeira
Priscila, 36, agente de viagens, Salvador
Carlos, 45, caminhoneiro, conhece cidade do Brasil inteiro
Yasmin, 23, fã de k-pop e de anime, sonha com a Ásia
Dr. Renato, 50, médico que viaja de férias para a Europa
Josiane, 41, missionária, morou fora, Manaus
Tales, 31, joga quiz de geografia na internet
Dona Irene, 63, fez excursão de ônibus e de cruzeiro""",
}


def crowd(pack):
    return GENERAL if pack == "gerais" else FANS[pack].splitlines()
