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

/// The entry of the file `templates/<theme>/<folder>/<name>.html`, whose path
/// gives the name `<theme>.<folder>.<name>`. The calling module has an
/// `implicit` function, the one of its theme.
macro_rules! entry {
    ($theme:literal, $folder:literal, $name:literal, $key:expr, $file:expr) => {
        crate::component::registry::Component {
            name: concat!($theme, ".", $folder, ".", $name),
            key: $key,
            file: $file,
            content: include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/templates/",
                $theme,
                "/",
                $folder,
                "/",
                $name,
                ".html"
            )),
            implicit,
        }
    };
}
pub(super) use entry;

/// Declares the keys of a folder, one line each: the variant, its place in
/// `ALL`, its entry and the name in its documentation. `was` gives the template
/// name a project used to replace it under.
macro_rules! component_keys {
    (
        $(#[$doc:meta])*
        $keys:ident in $theme:literal / $folder:literal {
            $( $(#[doc = $text:literal])+ $variant:ident => $name:literal $(was $file:literal)?, )+
        }
    ) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $keys {
            $(
                #[doc = concat!("`", $theme, ".", $folder, ".", $name, "`:", $($text,)+)]
                $variant,
            )+
        }

        impl $keys {
            pub(crate) const ALL: &'static [Self] = &[$(Self::$variant),+];
        }

        impl crate::component::keys::component_key::sealed::Sealed for $keys {}

        impl crate::component::ComponentKey for $keys {
            fn component(self) -> crate::component::registry::Component {
                match self {
                    $(
                        Self::$variant => entry!(
                            $theme,
                            $folder,
                            $name,
                            Some(concat!(
                                "component::keys::",
                                $theme,
                                "::",
                                stringify!($keys),
                                "::",
                                stringify!($variant)
                            )),
                            component_keys!(@file $($file)?)
                        ),
                    )+
                }
            }
        }
    };
    (@file) => { None };
    (@file $file:literal) => { Some($file) };
}
pub(super) use component_keys;
