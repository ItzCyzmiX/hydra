use crate::{
    engine::{Renderer, ctx::Ctx, engine::EngineResult},
    enums::Event,
};

pub trait Component<S> {
    fn create(state: &mut S, ctx: &mut Ctx<S>, _gfx: &mut Renderer) -> EngineResult<Self>
    where
        Self: Sized;

    fn on(&mut self, _state: &mut S, _ctx: &mut Ctx<S>, _event: &Event) -> EngineResult<()> {
        Ok(())
    }

    fn update(&mut self, _state: &mut S, _ctx: &mut Ctx<S>) -> EngineResult<()> {
        Ok(())
    }

    fn draw(&mut self, _state: &S, _gfx: &mut Renderer) -> EngineResult<()> {
        Ok(())
    }

    fn free(&mut self, _state: &mut S, _ctx: &mut Ctx<S>) -> EngineResult<()> {
        Ok(())
    }
}
