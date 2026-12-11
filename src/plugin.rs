use crate::engine::Engine;
use core::any::Any;

pub trait Plugin: Any + Send + Sync {
    fn build(&self, engine: &mut Engine);
}
