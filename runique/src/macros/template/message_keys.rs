//! `message_keys!`: the messages a built-in template reads.

/// Declares a list of `(template variable, translation key)`, grouped by the
/// module of `runique_i18n::keys` holding the keys:
/// `login::label { "admin_login_title" => TITLE, }`. The variable is written
/// out, never made from the key: the templates read it.
macro_rules! message_keys {
    (
        $(#[$doc:meta])*
        pub const $list:ident = $folder:ident {
            $( $subject:ident :: $section:ident { $( $variable:literal => $key:ident, )+ } )+
        }
    ) => {
        message_keys!(@list $(#[$doc])* $list [
            $( $( ($variable, $folder $subject $section $key) )+ )+
        ]);
    };
    (@list $(#[$doc:meta])* $list:ident [
        $( ($variable:literal, $folder:ident $subject:ident $section:ident $key:ident) )+
    ]) => {
        $(#[$doc])*
        pub const $list: &[(&str, &str)] = &[
            $( ($variable, runique_i18n::keys::$folder::$subject::$section::$key), )+
        ];
    };
}
pub(crate) use message_keys;
