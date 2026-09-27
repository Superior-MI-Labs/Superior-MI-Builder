mod module;
mod program;
mod value;

pub use module::{
    CoreBlock, CoreEffectResult, CoreInput, CoreIrError, CoreModule, CoreOperation, CoreOutput,
    CoreRegion, CoreValueId,
};
pub use program::{CoreInputBinding, CoreInstance, CoreProgram, CoreStateSlot};
pub use value::RuntimeValue;
