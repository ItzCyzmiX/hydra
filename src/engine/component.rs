use crate::{
    engine::{Renderer, ctx::Ctx, engine::EngineResult},
    enums::Event,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentID(pub u64);

pub trait Component<S> {
    fn create(state: &mut S, ctx: &mut Ctx, _gfx: &mut Renderer) -> EngineResult<Self>
    where
        Self: Sized;

    fn on(&mut self, _state: &mut S, _ctx: &mut Ctx, _event: &Event) -> EngineResult<()> {
        Ok(())
    }

    fn update(&mut self, _state: &mut S, _ctx: &mut Ctx) -> EngineResult<()> {
        Ok(())
    }

    fn draw(&mut self, _state: &S, _gfx: &mut Renderer) -> EngineResult<()> {
        Ok(())
    }

    fn free(&mut self, _state: &mut S, _ctx: &mut Ctx) -> EngineResult<()> {
        Ok(())
    }
}
