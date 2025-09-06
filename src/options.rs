use super::*;

#[derive(geng::asset::Load, Deserialize)]
#[load(serde = "toml")]
pub struct Options {
    pub fov: f32,
}
