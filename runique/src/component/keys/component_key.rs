//! `ComponentKey`: what a replaceable component gives the registry.
use crate::component::registry::Component;

pub(in crate::component) mod sealed {
    pub trait Sealed {}
}

/// A component of Runique a project may replace: what `.with_component(…)`
/// takes. Each theme declares its own keys ([`form::Field`]; the components and
/// the blocks of `admin`).
pub trait ComponentKey: sealed::Sealed + Copy {
    #[doc(hidden)]
    fn component(self) -> Component;

    /// The name the replacement must define: `form.component.text`.
    fn name(self) -> &'static str {
        self.component().name
    }
}
