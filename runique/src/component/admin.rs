//! The components and the blocks of the admin: `admin.component.*` and
//! `admin.block.*`. A key exists once its template does.
use tera::ComponentArgType;

use super::{
    BlockEntry, BlockKey, Component as Entry, ComponentKey, Implicit, Part, sealed::Sealed,
};
use crate::admin::constants::ADMIN_MESSAGE_KEYS;

/// A component of the admin a project may replace. The replacement takes the
/// parameters of Runique's, or absorbs the ones it doesn't read with a last
/// `...rest`; the implicit ones (`@name`) are read from the page, and only
/// declared when used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Component {
    /// `admin.component.badge`: a word on a colored background.
    Badge,
}

/// A block of the admin: its frame is replaced by `.with_component(…)`, the
/// components in it by `.with_block(…)`. None yet: the pages of the admin
/// still assemble theirs with `{% dev_block %}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Block {}

/// The file `templates/admin/<folder>/<name>.html`, whose path gives the name
/// `admin.<folder>.<name>`, under the key `$key`.
macro_rules! admin_component {
    ($folder:literal, $name:literal, $key:literal) => {
        Entry {
            name: concat!("admin.", $folder, ".", $name),
            key: Some(concat!("component::admin::", $key)),
            file: None,
            content: include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/templates/admin/",
                $folder,
                "/",
                $name,
                ".html"
            )),
            implicit,
        }
    };
}

impl Component {
    const ALL: [Component; 1] = [Component::Badge];
}

impl Sealed for Component {}

impl ComponentKey for Component {
    fn component(self) -> Entry {
        match self {
            Component::Badge => admin_component!("component", "badge", "Component::Badge"),
        }
    }
}

impl Block {
    const ALL: [Block; 0] = [];
}

impl Sealed for Block {}

impl ComponentKey for Block {
    fn component(self) -> Entry {
        match self {}
    }
}

impl BlockKey for Block {
    fn parts(self) -> Vec<Part> {
        match self {}
    }
}

/// Every component of the theme.
pub(super) fn components() -> impl Iterator<Item = Entry> {
    Component::ALL.into_iter().map(ComponentKey::component)
}

/// Every block of the theme.
pub(super) fn blocks() -> Vec<BlockEntry> {
    Block::ALL.into_iter().map(BlockEntry::of).collect()
}

const fn everywhere(name: &'static str, arg_type: ComponentArgType) -> (&'static str, Implicit) {
    let every_page = true;
    (
        name,
        Implicit {
            arg_type,
            every_page,
        },
    )
}

/// Missing from the sign-in page, or from others: a replacement that reads it
/// without Runique's own doing so needs a default value.
const fn on_some_pages(name: &'static str, arg_type: ComponentArgType) -> (&'static str, Implicit) {
    let every_page = false;
    (
        name,
        Implicit {
            arg_type,
            every_page,
        },
    )
}

/// What the pages of the admin hold for the implicit parameters of a
/// component, the translated texts aside ([`ADMIN_MESSAGE_KEYS`]). A closed
/// list: a name goes from `on_some_pages` to `everywhere` with the code that
/// guarantees it.
const IMPLICITS: [(&str, Implicit); 20] = [
    everywhere("csrf_token", ComponentArgType::String),
    everywhere("csp_nonce", ComponentArgType::String),
    everywhere("lang", ComponentArgType::String),
    everywhere("current_path", ComponentArgType::String),
    everywhere("timezone", ComponentArgType::String),
    everywhere("icon_image", ComponentArgType::String),
    everywhere("og_image", ComponentArgType::String),
    everywhere("debug", ComponentArgType::Bool),
    everywhere("dev", ComponentArgType::Bool),
    everywhere("messages", ComponentArgType::Array),
    everywhere("static_runique", ComponentArgType::Map),
    everywhere("stylesheets", ComponentArgType::Array),
    everywhere("admin_prefix", ComponentArgType::String),
    everywhere("site_title", ComponentArgType::String),
    on_some_pages("current_user", ComponentArgType::Map),
    on_some_pages("nav", ComponentArgType::Map),
    on_some_pages("resources", ComponentArgType::Array),
    on_some_pages("current_resource", ComponentArgType::String),
    on_some_pages("current_page", ComponentArgType::String),
    on_some_pages("crumbs", ComponentArgType::Array),
];

/// The implicit parameter `name`, when a page of the admin may hold it: one
/// of [`IMPLICITS`], or a translated text, which only some pages have.
pub(super) fn implicit(name: &str) -> Option<Implicit> {
    let text = Implicit {
        arg_type: ComponentArgType::String,
        every_page: false,
    };
    IMPLICITS
        .into_iter()
        .find(|(variable, _)| *variable == name)
        .map(|(_, implicit)| implicit)
        .or_else(|| {
            ADMIN_MESSAGE_KEYS
                .iter()
                .any(|(variable, _)| *variable == name)
                .then_some(text)
        })
}
