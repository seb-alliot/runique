//! `couples!`: what a variant of the data builder finds, each kind declared
//! once.

/// Declares the couples of a variant: the enum, the table each couple is
/// inside ([`Couple`](super::couple::Couple)), the couple each struct found
/// makes (`From`), and on each struct that holds
/// them (`read from`) one method per kind, handing its couples back.
///
/// - `whole`: a couple that is inside no table;
/// - `in_table`: inside the table its `table` names;
/// - `in_enum`: a value of the enum its `enum_name` names, asked for by it.
///
/// Each holder has a method `couples()` giving them all.
macro_rules! couples {
    (
        $(#[$doc:meta])*
        pub enum $Couples:ident read from [$($Holder:ident),+] $kinds:tt
    ) => {
        couples!(@enum $(#[$doc])* $Couples $kinds);
        $( couples!(@read $Holder $Couples $kinds); )+
    };
    (@enum $(#[$doc:meta])* $Couples:ident {
        $( whole { $( $(#[$whole_doc:meta])+ $Whole:ident($whole:ty) => $wholes:ident, )+ } )?
        in_table { $( $(#[$inside_doc:meta])+ $Inside:ident($inside:ty) => $insides:ident, )+ }
        $( in_enum { $( $(#[$value_doc:meta])+ $Value:ident($value:ty) => $values:ident, )+ } )?
    }) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq)]
        pub enum $Couples {
            $( $( $Whole($whole), )+ )?
            $( $Inside($inside), )+
            $( $( $Value($value), )+ )?
        }

        $( $( couples!(@from $Couples $Whole $whole); )+ )?
        $( couples!(@from $Couples $Inside $inside); )+
        $( $( couples!(@from $Couples $Value $value); )+ )?

        impl $crate::migration::utils::Couple for $Couples {
            fn table(&self) -> Option<&str> {
                match self {
                    $( $( $Couples::$Whole(_) => None, )+ )?
                    $( $Couples::$Inside(found) => Some(&found.table), )+
                    $( $( $Couples::$Value(_) => None, )+ )?
                }
            }
        }
    };
    (@from $Couples:ident $Kind:ident $found:ty) => {
        impl From<$found> for $Couples {
            fn from(found: $found) -> Self {
                $Couples::$Kind(found)
            }
        }
    };
    (@read $Holder:ident $Couples:ident {
        $( whole { $( $(#[$whole_doc:meta])+ $Whole:ident($whole:ty) => $wholes:ident, )+ } )?
        in_table { $( $(#[$inside_doc:meta])+ $Inside:ident($inside:ty) => $insides:ident, )+ }
        $( in_enum { $( $(#[$value_doc:meta])+ $Value:ident($value:ty) => $values:ident, )+ } )?
    }) => {
        impl $Holder {
            $( $(
                $(#[$whole_doc])+
                pub fn $wholes(&self) -> Vec<$whole> {
                    $crate::migration::utils::picked(self.couples(), |couple| match couple {
                        $Couples::$Whole(found) => Some(found),
                        _ => None,
                    })
                }
            )+ )?
            $(
                $(#[$inside_doc])+
                pub fn $insides(&self) -> Vec<$inside> {
                    $crate::migration::utils::picked(self.couples(), |couple| match couple {
                        $Couples::$Inside(found) => Some(found),
                        _ => None,
                    })
                }
            )+
            $( $(
                $(#[$value_doc])+
                pub fn $values(&self, enum_name: &str) -> Vec<$value> {
                    $crate::migration::utils::picked(self.couples(), |couple| match couple {
                        $Couples::$Value(found) if found.enum_name == enum_name => Some(found),
                        _ => None,
                    })
                }
            )+ )?
        }
    };
}
pub(crate) use couples;
