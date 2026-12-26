//! Every piece in every state, for the photo that checks the look. The game never opens it.

use egui::{Align2, Rect, vec2};
use game_ui_kit::{Device, Page, Part, Pen, Prompt, Skin, State, ToastKind};

use super::skin::{self, INK, Look, PAPER, SUN};
use super::{TIER_ART, art};
use crate::game::World;

pub fn draw(p: &mut Page, w: &mut World) {
    let all = p.ui.max_rect();
    p.ui.painter().rect_filled(all, 0.0, skin::DUSK);
    let on = State { focus: 1.0, focused: true, ..Default::default() };
    let states = [
        ("normal", State::default()),
        ("em foco", on),
        ("apertado", State { press: 1.0, ..on }),
        ("bloqueado", State { disabled: true, ..Default::default() }),
        ("carregando", State { loading: true, ..Default::default() }),
    ];
    let prompt = Prompt { device: Device::Keyboard, name: "Enter".into() };
    let main = skin::main("Cavar");
    let place = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(all.min + vec2(x, y), vec2(w, h));
    p.draw("sheet", false, |pen: &mut Pen| {
        let mut look = Look;
        for (n, (name, st)) in states.iter().enumerate() {
            let x = 70.0 + n as f32 * 330.0;
            pen.text(all.min + vec2(x, 30.0), Align2::LEFT_CENTER, name, skin::small(pen.painter), PAPER);
            look.paint(pen, place(x, 64.0, 280.0, 100.0), &Part::Button { label: &main }, st);
            look.paint(pen, place(x, 196.0, 280.0, 60.0), &Part::Button { label: "Ao contrário" }, st);
        }
        for (n, (_, st)) in states.iter().take(2).enumerate() {
            let x = 70.0 + n as f32 * 900.0;
            look.paint(pen, place(x, 300.0, 840.0, 64.0), &Part::Slider { label: "Música", fraction: 0.5, value: "50%" }, st);
            look.paint(pen, place(x, 384.0, 840.0, 64.0), &Part::Toggle { label: "Menos movimento", on: n == 1 }, st);
            look.paint(pen, place(x, 468.0, 840.0, 64.0), &Part::Choice { label: "Relógio fora do diário", value: "25 segundos", index: 0, count: 3 }, st);
        }
        look.paint(pen, place(70.0, 570.0, 200.0, 58.0), &Part::Tab { label: "Jogo", selected: true }, &State::default());
        look.paint(pen, place(284.0, 570.0, 200.0, 58.0), &Part::Tab { label: "Som", selected: false }, &State::default());
        look.paint(pen, place(520.0, 576.0, 260.0, 44.0), &Part::Hint { prompt: &prompt, label: "começar já" }, &State::default());
        look.paint(pen, place(820.0, 570.0, 480.0, 54.0), &Part::Tip { text: "O diário sempre tem 25 segundos", reason: false }, &State::default());
        look.paint(pen, place(1330.0, 570.0, 500.0, 54.0), &Part::Tip { text: "Nenhuma resposta sua foi recusada", reason: true }, &State::default());
        for (n, (kind, text)) in [(ToastKind::Info, "Virou o dia: tem buraco novo"), (ToastKind::Good, "Resultado copiado"), (ToastKind::Bad, "Não consegui salvar")].into_iter().enumerate() {
            look.paint(pen, place(70.0 + n as f32 * 600.0, 650.0, 560.0, 54.0), &Part::Toast { text, kind, age: 1.0, left: 1.0 }, &State::default());
        }
        look.paint(pen, place(70.0, 750.0, 840.0, 80.0), &Part::Status { text: "Nenhum dia perdido neste mês" }, &State::default());
        look.paint(pen, place(970.0, 750.0, 840.0, 80.0), &Part::Status { text: "Não achei as perguntas" }, &State { error: true, ..Default::default() });
        for (n, name) in TIER_ART.iter().enumerate() {
            let r = place(70.0 + n as f32 * 150.0, 870.0, 130.0, 130.0);
            skin::slab(pen, r, INK, INK, SUN);
            art(pen, w, name, r.center(), 2.0);
        }
        for (n, name) in ["m_free", "m_archive", "m_reverse", "m_finds", "m_options", "m_exit", "pack_outro"].iter().enumerate() {
            art(pen, w, name, all.min + vec2(1040.0 + n as f32 * 120.0, 935.0), 2.0);
        }
    });
}
