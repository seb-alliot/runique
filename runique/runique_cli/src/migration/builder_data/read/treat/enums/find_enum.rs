use crate::migration::builder_data::read::treat::*;

pub(in crate::migration::builder_data::read::treat) fn find_enum<'a>(
    enums: &'a [EnumDef],
    name: &syn::Ident,
) -> Option<&'a EnumDef> {
    enums.iter().find(|e| e.name == *name)
}
