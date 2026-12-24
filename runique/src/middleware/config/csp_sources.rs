//! What one directive of the policy allows, turned on item by item.

const SELF: &str = "'self'";
const NONE: &str = "'none'";

/// The sources of one directive, passed via closure to the `with_*` methods of
/// [`CspConfig`](super::CspConfig).
///
/// It starts from what the directive already allows and only changes what is
/// asked: `'self'` stays until `.same_site(false)`.
///
/// ```rust,ignore
/// csp.with_images(|i| i.data(true).https(true))
///     .with_fonts(|f| f.from("https://fonts.gstatic.com"))
/// ```
#[derive(Clone, Debug)]
pub struct CspSources(Vec<String>);

impl CspSources {
    /// A directive never written starts from the site itself.
    pub(super) fn starting_from(list: Vec<String>) -> Self {
        if list.is_empty() {
            Self(vec![SELF.to_string()])
        } else {
            Self(list)
        }
    }

    /// Everything turned off is `'none'`: an empty directive would fall back
    /// on another one instead of blocking.
    pub(super) fn into_list(self) -> Vec<String> {
        if self.0.is_empty() {
            vec![NONE.to_string()]
        } else {
            self.0
        }
    }

    fn turn(mut self, source: &str, on: bool) -> Self {
        if !on {
            self.0.retain(|known| known != source);
            return self;
        }
        // `'none'` only means something alone.
        self.0.retain(|known| known != NONE);
        if !self.0.iter().any(|known| known == source) {
            self.0.push(source.to_string());
        }
        self
    }

    /// The site itself (`'self'`).
    #[must_use]
    pub fn same_site(self, on: bool) -> Self {
        self.turn(SELF, on)
    }

    /// Contents written in the page as `data:` addresses (base64 images, fonts).
    #[must_use]
    pub fn data(self, on: bool) -> Self {
        self.turn("data:", on)
    }

    /// Contents made by the page's scripts (`blob:` addresses).
    #[must_use]
    pub fn blob(self, on: bool) -> Self {
        self.turn("blob:", on)
    }

    /// Any site, as long as it is served over HTTPS.
    #[must_use]
    pub fn https(self, on: bool) -> Self {
        self.turn("https:", on)
    }

    /// `eval()` in the scripts (`'unsafe-eval'`): read by `with_scripts` only,
    /// browsers ignore it elsewhere.
    #[must_use]
    pub fn unsafe_eval(self, on: bool) -> Self {
        self.turn("'unsafe-eval'", on)
    }

    /// Adds one site, beside those already allowed. Repeatable.
    #[must_use]
    pub fn from(self, site: impl AsRef<str>) -> Self {
        self.turn(site.as_ref(), true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(sources: &[&str]) -> Vec<String> {
        sources.iter().map(ToString::to_string).collect()
    }

    fn sources(start: &[&str]) -> CspSources {
        CspSources::starting_from(list(start))
    }

    #[test]
    fn what_is_turned_on_joins_what_was_allowed() {
        let allowed = sources(&[SELF])
            .data(true)
            .blob(true)
            .https(true)
            .unsafe_eval(true)
            .from("https://cdn.example.com")
            .from(String::from("https://img.example.com"));
        assert_eq!(
            allowed.into_list(),
            list(&[
                SELF,
                "data:",
                "blob:",
                "https:",
                "'unsafe-eval'",
                "https://cdn.example.com",
                "https://img.example.com",
            ])
        );
    }

    #[test]
    fn what_is_turned_off_leaves_the_rest() {
        let allowed = sources(&[SELF, "data:", "https:"]).data(false);
        assert_eq!(allowed.into_list(), list(&[SELF, "https:"]));
        assert_eq!(
            sources(&[SELF]).data(false).into_list(),
            list(&[SELF]),
            "turning off what was off changes nothing"
        );
    }

    #[test]
    fn a_source_asked_twice_is_written_once() {
        let allowed = sources(&[SELF]).same_site(true).data(true).data(true);
        assert_eq!(allowed.into_list(), list(&[SELF, "data:"]));
    }

    #[test]
    fn none_gives_way_to_the_first_source_and_comes_back_after_the_last() {
        assert_eq!(sources(&[NONE]).into_list(), list(&[NONE]), "untouched");
        assert_eq!(
            sources(&[NONE])
                .from("https://video.example.com")
                .into_list(),
            list(&["https://video.example.com"])
        );
        assert_eq!(sources(&[SELF]).same_site(false).into_list(), list(&[NONE]));
    }

    #[test]
    fn a_directive_never_written_starts_from_the_site() {
        assert_eq!(sources(&[]).blob(true).into_list(), list(&[SELF, "blob:"]));
    }
}
