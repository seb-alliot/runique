use syn::visit::Visit;

/// Collects every invocation of the macro named `name` in a file, parsed
/// with `T`'s grammar.
pub(crate) struct MacroCollector<T> {
    name: &'static str,
    pub found: Vec<syn::Result<T>>,
}

impl<T> MacroCollector<T> {
    pub(crate) fn new(name: &'static str) -> Self {
        Self {
            name,
            found: Vec::new(),
        }
    }
}

impl<'ast, T: syn::parse::Parse> Visit<'ast> for MacroCollector<T> {
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if mac
            .path
            .segments
            .last()
            .is_some_and(|s| s.ident == self.name)
        {
            self.found.push(syn::parse2::<T>(mac.tokens.clone()));
        }
        syn::visit::visit_macro(self, mac);
    }
}
