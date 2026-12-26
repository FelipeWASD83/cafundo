//! Photos of the running game, with no window: `photos FOLDER [WIDTH HEIGHT] [moment...]`.
//! Every photo has its layout beside it, for the check of the interface.

use cafundo::demo;
use cafundo::game::Game;
use cafundo::show::Host;
use cafundo_core::bank::Tier;
use cafundo_core::save::Mode;
use cafundo_core::session::Phase;

fn make(moment: &str) -> Game {
    let today = demo::today();
    let mut g = match moment {
        "menu_novo" => demo::fresh(),
        "resultado" => demo::result(Mode::Daily(today), false),
        "resultado_livre" | "contestar" => demo::result(Mode::Free, false),
        "resultado_avesso" => demo::result(Mode::Free, true),
        _ => demo::veteran(),
    };
    let w = &mut g.world;
    match moment {
        "pausa" | "pergunta" | "digitando" | "fim_do_tempo" | "recusada" | "quis_dizer" | "caindo" | "faixa_10" | "faixa_30" | "faixa_60" | "faixa_85" | "faixa_100" | "faixa_15" | "sem_resposta" => {
            w.play(&mut g.kit, Mode::Daily(today), false);
        }
        // The same screen in the busiest layer and far below, where the scene is dark.
        "digitando_cheio" => return demo::halfway(2),
        // The hole with no bottom: at its start, where the ground comes back, and in each of the other colours.
        "infinito_1" => return demo::endless("gerais", 3),
        "infinito_volta" => return at_depth(demo::endless("futebol", 8), 698.0),
        "infinito_2" => return at_depth(demo::endless("musica", 12), 1010.0),
        "infinito_3" => return at_depth(demo::endless("desenhos", 20), 1720.0),
        "infinito_4" => return at_depth(demo::endless("historia", 25), 2240.0),
        "infinito_apagou" => return demo::endless("telas", 9),
        "infinito_fim" => return demo::endless_result("jogos"),
        "digitando_fundo" => return demo::halfway(6),
        "avesso" | "avesso_100" | "avesso_3" => w.play(&mut g.kit, Mode::Free, true),
        m if m.starts_with("pacote_") => {
            w.pack = m["pacote_".len()..].to_owned();
            g.kit.open("pack");
        }
        m if m.starts_with("jogo_") => w.play(&mut g.kit, Mode::Pack(m["jogo_".len()..].to_owned()), false),
        "pacotes" => g.kit.open("packs"),
        "infinito" | "infinito_guardado" => {
            if moment == "infinito_guardado" {
                g = demo::endless("jogos", 8);
                g.world.go_home(&mut g.kit);
            }
            g.kit.open("endless");
        }
        "contrario" => g.kit.open("reverse"),
        "arquivo" => g.kit.open("archive"),
        "achados" | "raras" => {
            w.finds_tab = usize::from(moment == "raras");
            g.kit.open("finds");
        }
        "opcoes" | "opcoes_som" | "opcoes_tela" | "opcoes_sobre" => {
            w.tab = ["opcoes", "opcoes_som", "opcoes_tela", "opcoes_sobre"].iter().position(|m| *m == moment).unwrap_or(0);
            g.kit.open("options");
        }
        "contestar" => g.kit.open("contest"),
        "pecas" => g.kit.go("sheet"),
        _ => {}
    }
    g
}

fn at_depth(mut g: Game, depth: f32) -> Game {
    g.world.scene.depth = depth;
    g
}

/// Answer of this step for the question on the screen.
fn answer(g: &Game, tier: Tier) -> Option<String> {
    let s = g.world.session.as_ref()?;
    let q = s.question(&g.world.bank)?;
    Some(q.answers.iter().rfind(|a| a.tier == tier)?.name.clone())
}

fn stage(host: &mut Host, moment: &str) {
    let long = |host: &mut Host| {
        host.run(3.2);
    };
    match moment {
        "digitando" | "digitando_fundo" | "digitando_cheio" | "avesso" => {
            long(host);
            host.run(6.0);
            let w = &mut host.game.world;
            w.field.insert("quase lembrei");
        }
        "fim_do_tempo" => {
            long(host);
            host.run(22.3);
            host.game.world.field.insert("tava na pon");
        }
        "recusada" => {
            long(host);
            host.run(1.0);
            host.game.world.field.insert("xícara voadora");
            host.game.world.submit();
            host.run(0.5);
        }
        "quis_dizer" => {
            long(host);
            let g = &mut host.game;
            let names: Vec<cafundo_core::judge::Hit> = (3..6).map(cafundo_core::judge::Hit::Ranked).collect();
            if let Some(s) = &mut g.world.session {
                s.phase = Phase::Asking(names);
            }
        }
        "pausa" => {
            long(host);
            host.game.kit.open("pause");
        }
        "sem_resposta" | "infinito_apagou" => {
            long(host);
            host.run(27.0);
        }
        m if m.starts_with("faixa_") || m == "caindo" || m == "avesso_100" || m == "avesso_3" => {
            long(host);
            let tier = m.strip_prefix("faixa_").and_then(|p| p.parse().ok()).and_then(Tier::from_points).unwrap_or(Tier::Bottom);
            let tier = if m == "avesso_100" { Tier::Lid } else { tier };
            // Goes to a question that has this step.
            for _ in 0..7 {
                let name = if m == "avesso_100" { host.game.world.session.as_ref().and_then(|s| s.question(&host.game.world.bank)).map(|q| q.answers[0].name.clone()) } else { answer(&host.game, tier) };
                if let Some(name) = name {
                    host.game.world.field.insert(&name);
                    host.game.world.submit();
                    break;
                }
                host.game.world.submit();
                host.run(29.0);
                let g = &mut host.game;
                g.world.next(&mut g.kit);
                host.run(3.2);
            }
            host.run(if m == "caindo" { 0.55 } else { 2.6 });
        }
        _ => host.run(0.8),
    }
    host.run(0.25);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let folder = std::path::PathBuf::from(args.first().expect("folder"));
    std::fs::create_dir_all(&folder).expect("folder");
    let numbers: Vec<u32> = args[1..].iter().map_while(|a| a.parse().ok()).collect();
    let size = if numbers.len() == 2 { [numbers[0], numbers[1]] } else { [3440, 1440] };
    let mut moments: Vec<&str> = args[1 + numbers.len()..].iter().map(String::as_str).collect();
    if moments.is_empty() {
        moments = vec!["menu", "pergunta", "digitando", "fim_do_tempo", "faixa_100", "resultado"];
    }
    let env = |k: &str| std::env::var(k).ok();
    for moment in moments {
        let mut game = make(moment);
        if let Some(scale) = env("UI_SCALE").and_then(|v| v.parse().ok()) {
            game.world.save.options.scale = scale;
        }
        let mut host = Host::new(game, size).expect("no graphics card");
        stage(&mut host, moment);
        println!("{moment}: {} on {}", host.game.kit.place(), host.card());
        host.photo().save(folder.join(format!("{moment}.png"))).expect("could not save");
        std::fs::write(folder.join(format!("{moment}.layout.json")), host.game.kit.layout_json()).expect("could not save");
        if env("FPS").is_some() {
            measure(&mut host, moment);
        }
    }
}

/// Time of whole frames, card included, one after the other.
fn measure(host: &mut Host, moment: &str) {
    let mut times: Vec<f64> = (0..300)
        .map(|_| {
            let start = std::time::Instant::now();
            host.frame(vec![], 1.0 / 60.0);
            host.finish();
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!("{moment}: {}x{} median {:.2} ms ({:.0} fps), slowest 1% {:.2} ms, {}", host.size[0], host.size[1], times[150], 1000.0 / times[150], times[297], host.card());
}
