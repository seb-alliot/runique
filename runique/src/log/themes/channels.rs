//! `channels!`: declares the channels of a log category, one line each.
use tracing::Level;

/// When a channel left unset is turned on by `.env`, and at which level.
#[derive(Clone, Copy, PartialEq)]
pub(in crate::log) enum ChannelKind {
    /// `INFO` as soon as `RUNIQUE_ENV=dev` or `DEBUG=true`.
    Useful,
    /// `DEBUG`, with `DEBUG=true` only.
    Chatty,
    /// Never set: its lines have their own level, louder than that.
    AlwaysOn,
}

impl ChannelKind {
    pub(in crate::log) fn env_level(self, debug: bool) -> Option<Level> {
        match self {
            Self::Useful => Some(Level::INFO),
            Self::Chatty => debug.then_some(Level::DEBUG),
            Self::AlwaysOn => None,
        }
    }

    pub(in crate::log) fn dev_level(self) -> Option<Level> {
        (self != Self::AlwaysOn).then_some(Level::DEBUG)
    }
}

/// Declares a category: its channels, each with its [`ChannelKind`], then its
/// other settings. A channel gets its field, its setter, and its place in
/// `dev` and `fill`.
macro_rules! channels {
    (
        $(#[$doc:meta])*
        $category:ident {
            $( $(#[$channel_doc:meta])+ $channel:ident: $kind:ident, )+
        }
        $( settings { $( $(#[$setting_doc:meta])+ $setting:ident: $type:ty, )+ } )?
    ) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Default)]
        pub struct $category {
            $( $(#[$channel_doc])+ pub $channel: Option<tracing::Level>, )+
            $( $( $(#[$setting_doc])+ pub $setting: Option<$type>, )+ )?
        }

        impl $category {
            /// Creates a configuration with every channel unset.
            pub fn new() -> Self {
                Self::default()
            }
            $(
                #[doc = concat!("Sets the level of `", stringify!($channel), "`.")]
                ///
                $(#[$channel_doc])+
                #[must_use]
                pub fn $channel(mut self, level: tracing::Level) -> Self {
                    self.$channel = Some(level);
                    self
                }
            )+
            $( $(
                $(#[$setting_doc])+
                #[must_use]
                pub fn $setting(mut self, value: $type) -> Self {
                    self.$setting = Some(value);
                    self
                }
            )+ )?
            /// Turns every channel on at `Level::DEBUG`, except those that
            /// already speak louder than that when left unset.
            pub fn dev(mut self) -> Self {
                use $crate::log::themes::channels::ChannelKind;
                $( self.$channel = ChannelKind::$kind.dev_level().or(self.$channel); )+
                self
            }
            /// Gives the channels left unset the level `.env` asks for.
            pub(in crate::log) fn fill(&mut self, debug: bool) {
                use $crate::log::themes::channels::ChannelKind;
                $( self.$channel = self.$channel.or(ChannelKind::$kind.env_level(debug)); )+
            }
        }
    };
}
pub(super) use channels;
