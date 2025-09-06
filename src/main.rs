use geng::prelude::*;

struct Game {}

impl Game {
    pub fn new() -> Self {
        Self {}
    }
}

impl geng::State for Game {
    fn draw(&mut self, framebuffer: &mut ugli::Framebuffer) {
        ugli::clear(framebuffer, Some(Rgba::new(0.8, 0.8, 1.0, 1.0)), None, None);
    }
}

async fn run(geng: Geng) {
    geng.run_state(Game::new()).await;
}

fn main() {
    Geng::run("d2jam game", run);
}
