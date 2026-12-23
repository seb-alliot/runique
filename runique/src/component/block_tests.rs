//! The mechanism of the blocks, on a registry of its own: what it writes does
//! not depend on the blocks Runique has.
use runique_i18n::keys::framework::build::error;
use serde_json::json;
use tera::{ComponentArgType, Context, Tera};

use super::{
    BlockEntry, BlockKey, Component, ComponentKey, Implicit, Part, Replacements, block::MARKER,
    body, named, own, sealed::Sealed,
};
use crate::translation::tf;

#[derive(Clone, Copy)]
enum Piece {
    Word,
    Count,
    Row,
}

#[derive(Clone, Copy)]
enum Sample {
    Bar,
    Rows,
    Page,
}

fn page(name: &str) -> Option<Implicit> {
    match name {
        "csrf_token" => Some(Implicit {
            arg_type: ComponentArgType::String,
            every_page: true,
        }),
        "nav" => Some(Implicit {
            arg_type: ComponentArgType::Map,
            every_page: false,
        }),
        _ => None,
    }
}

fn entry(name: &'static str, key: &'static str, content: &'static str) -> Component {
    Component {
        name,
        key: Some(key),
        file: None,
        content,
        implicit: page,
    }
}

impl Sealed for Piece {}
impl ComponentKey for Piece {
    fn component(self) -> Component {
        match self {
            Piece::Word => entry(
                "sample.component.word",
                "Piece::Word",
                "{% component sample.component.word(word: string, @csrf_token: string) %}<b>{{ word }}{{ csrf_token }}</b>{% endcomponent %}",
            ),
            Piece::Count => entry(
                "sample.component.count",
                "Piece::Count",
                "{% component sample.component.count(count: number, size: integer = 1) %}<s>{{ count }}</s>{% endcomponent %}",
            ),
            Piece::Row => entry(
                "sample.component.row",
                "Piece::Row",
                "{% component sample.component.row(entry: map) %}<i>{{ entry.id }}</i>{% endcomponent %}",
            ),
        }
    }
}

impl Sealed for Sample {}
impl ComponentKey for Sample {
    fn component(self) -> Component {
        match self {
            Sample::Bar => entry(
                "sample.block.bar",
                "Sample::Bar",
                "{% component sample.block.bar(word: string, count: integer = 0) %}<p>{% components %}</p>{% endcomponent %}",
            ),
            Sample::Rows => entry(
                "sample.block.rows",
                "Sample::Rows",
                r#"{% component sample.block.rows(entries: array) {"loop": "entry"} %}{% for entry in entries %}{% components %}{% endfor %}{% endcomponent %}"#,
            ),
            Sample::Page => entry(
                "sample.block.page",
                "Sample::Page",
                "{% component sample.block.page(word: string, entries: array) %}<div>{% components %}</div>{% endcomponent %}",
            ),
        }
    }
}

impl BlockKey for Sample {
    fn parts(self) -> Vec<Part> {
        match self {
            Sample::Bar => vec![Piece::Word.into(), Piece::Count.into()],
            Sample::Rows => vec![Piece::Row.into()],
            Sample::Page => vec![Piece::Word.into(), Sample::Rows.into()],
        }
    }

    fn required(self) -> Vec<Part> {
        match self {
            Sample::Page => vec![Sample::Rows.into()],
            _ => Vec::new(),
        }
    }
}

fn pieces() -> [Component; 3] {
    [Piece::Word, Piece::Count, Piece::Row].map(ComponentKey::component)
}

fn blocks() -> [BlockEntry; 3] {
    [Sample::Bar, Sample::Rows, Sample::Page].map(BlockEntry::of)
}

/// The templates of the registry, checked and written as at startup.
fn written(project: &Replacements) -> Result<Vec<(Component, String)>, String> {
    project.check_compositions(&blocks())?;
    let written = project.write_blocks(&pieces(), &blocks())?;
    let pieces = pieces().map(|piece| (piece, project.content_of(&piece).to_string()));
    Ok(pieces.into_iter().chain(written).collect())
}

fn load(project: &Replacements) -> Tera {
    let mut tera = Tera::default();
    let written = written(project).unwrap();
    tera.add_raw_templates(
        written
            .iter()
            .map(|(component, content)| (component.name, content.as_str()))
            .chain(project.own_components()),
    )
    .unwrap();
    tera
}

/// The block `key` as a page shows it, `csrf_token` read from the page.
fn html(project: &Replacements, key: Sample, args: serde_json::Value) -> String {
    let args = Context::from_serialize(&args).unwrap();
    let mut page = Context::new();
    page.insert("csrf_token", "!");
    load(project)
        .render_component_with_implicits(key.name(), &args, &page, None, true)
        .unwrap()
}

fn composed(compositions: Vec<(Sample, Vec<Part>)>) -> Replacements {
    let mut project = Replacements::default();
    for (key, parts) in compositions {
        project.compose(BlockEntry::of(key), parts);
    }
    project
}

fn refused(project: &Replacements) -> String {
    written(project).map(|_| ()).unwrap_err()
}

const STOCK: &str = "{% component shop.component.stock(word: string, @csrf_token: string, @guild: map = {}) %}<u>{{ word }}</u>{% endcomponent %}";

fn stock() -> Part {
    own("shop.component.stock", STOCK)
}

// ── What a block becomes ────────────────────────────────────────────────────

#[test]
fn a_block_calls_its_components_with_the_parameters_they_share() {
    let written = written(&Replacements::default()).unwrap();
    let bar = written
        .iter()
        .find(|(component, _)| component.name == "sample.block.bar")
        .unwrap();
    assert_eq!(
        bar.1,
        "{% component sample.block.bar(word: string, count: integer = 0) %}<p>\
         {{ <sample.component.word word /> }} {{ <sample.component.count count /> }}\
         </p>{% endcomponent %}"
    );
}

#[test]
fn a_block_shows_its_components_in_order() {
    let project = Replacements::default();
    assert_eq!(
        html(&project, Sample::Bar, json!({"word": "<x>"})),
        "<p><b>&lt;x&gt;!</b> <s>0</s></p>"
    );
}

#[test]
fn a_component_in_a_loop_gets_its_variable_and_a_block_holds_another() {
    let args = json!({"word": "w", "entries": [{"id": 1}, {"id": 2}]});
    assert_eq!(
        html(&Replacements::default(), Sample::Page, args),
        "<div><b>w!</b> <i>1</i><i>2</i></div>"
    );
}

#[test]
fn a_project_chooses_the_components_its_own_included() {
    let project = composed(vec![
        (Sample::Bar, vec![stock(), Piece::Word.into()]),
        (
            Sample::Page,
            vec![Sample::Rows.into(), named("shop.component.stock")],
        ),
    ]);
    assert_eq!(
        html(&project, Sample::Bar, json!({"word": "w"})),
        "<p><u>w</u> <b>w!</b></p>"
    );
    assert_eq!(
        html(&project, Sample::Page, json!({"word": "w", "entries": []})),
        "<div> <u>w</u></div>"
    );
    // The others keep Runique's composition.
    assert_eq!(
        html(&project, Sample::Rows, json!({"entries": [{"id": 1}]})),
        "<i>1</i>"
    );
}

#[test]
fn an_empty_composition_leaves_the_frame() {
    let project = composed(vec![(Sample::Bar, Vec::new())]);
    assert_eq!(html(&project, Sample::Bar, json!({"word": "w"})), "<p></p>");
}

#[test]
fn a_replaced_frame_and_a_replaced_component_keep_the_composition() {
    let mut project = Replacements::default();
    project.add(
        Sample::Bar.component(),
        "{% component sample.block.bar(word: string, count: integer = 0) %}{# {% components %} #}<q>{% components %}</q>{% endcomponent %}",
    );
    // Reads one parameter less: the call follows its own signature.
    project.add(
        Piece::Count.component(),
        "{% component sample.component.count(...rest) %}<hr>{% endcomponent %}",
    );
    assert_eq!(
        html(&project, Sample::Bar, json!({"word": "w"})),
        "<q><b>w!</b> <hr></q>"
    );
}

// ── What is refused ─────────────────────────────────────────────────────────

#[test]
fn a_block_composed_twice_is_refused() {
    let project = composed(vec![(Sample::Bar, Vec::new()), (Sample::Bar, Vec::new())]);
    assert_eq!(
        refused(&project),
        tf(error::BLOCK_COMPOSED_TWICE, &["Sample::Bar"])
    );
}

#[test]
fn a_component_of_the_project_is_defined_once_under_its_own_name() {
    let name = "shop.component.stock";
    let project = composed(vec![
        (Sample::Bar, vec![stock()]),
        (Sample::Rows, vec![stock()]),
    ]);
    assert_eq!(
        refused(&project),
        tf(error::COMPONENT_DEFINED_TWICE, &[name])
    );

    let project = composed(vec![(Sample::Bar, vec![own(name, "<u>")])]);
    assert_eq!(
        refused(&project),
        tf(error::COMPONENT_NOT_DEFINED, &[name, name])
    );

    for taken in ["admin.component.stock", "form.stock"] {
        let project = composed(vec![(Sample::Bar, vec![own(taken, STOCK)])]);
        assert_eq!(
            refused(&project),
            tf(error::COMPONENT_NAME_RESERVED, &[taken])
        );
    }
}

#[test]
fn an_unknown_component_is_refused() {
    let project = composed(vec![(Sample::Bar, vec![named("shop.component.stok")])]);
    assert_eq!(
        refused(&project),
        tf(
            error::BLOCK_COMPONENT_UNKNOWN,
            &["Sample::Bar", "shop.component.stok"]
        )
    );
}

#[test]
fn a_block_keeps_the_components_it_needs() {
    let project = composed(vec![(Sample::Page, vec![Piece::Word.into()])]);
    assert_eq!(
        refused(&project),
        tf(
            error::BLOCK_COMPONENT_REQUIRED,
            &["Sample::Page", "sample.block.rows"]
        )
    );
}

#[test]
fn a_block_in_itself_is_refused() {
    for parts in [vec![Sample::Rows.into()], vec![Sample::Page.into()]] {
        let project = composed(vec![(Sample::Rows, parts)]);
        assert_eq!(
            refused(&project),
            tf(error::BLOCK_IN_ITSELF, &["Sample::Rows"])
        );
    }
}

#[test]
fn a_frame_holds_its_marker_once() {
    for inside in [
        "<p></p>",
        "{% components %}{% components %}",
        "{# {% components %} #}",
    ] {
        let mut project = Replacements::default();
        let frame = format!(
            "{{% component sample.block.bar(word: string, count: integer = 0) %}}{inside}{{% endcomponent %}}"
        );
        project.add(Sample::Bar.component(), &frame);
        assert_eq!(
            refused(&project),
            tf(error::BLOCK_MARKER, &["Sample::Bar", MARKER]),
            "{inside}"
        );
    }
}

#[test]
fn a_component_that_requires_more_than_the_block_gives_is_refused() {
    let project = composed(vec![(Sample::Bar, vec![Piece::Row.into()])]);
    assert_eq!(
        refused(&project),
        tf(
            error::BLOCK_COMPONENT_PARAM,
            &["Sample::Bar", "sample.component.row", "`entry`"]
        )
    );
}

/// `sample.block.bar` made of a component of the project with `params`.
fn with_params(params: &str) -> String {
    let content = format!("{{% component shop.x({params}) %}}{{% endcomponent %}}");
    refused(&composed(vec![(
        Sample::Bar,
        vec![own("shop.x", &content)],
    )]))
}

#[test]
fn a_component_of_another_type_is_refused() {
    for params in ["word: map", "word: map = {}"] {
        assert_eq!(
            with_params(params),
            tf(
                error::BLOCK_COMPONENT_TYPE,
                &["Sample::Bar", "shop.x", "word", "map", "string"]
            ),
            "{params}"
        );
    }
}

/// Tera refuses `none` for a typed parameter: a block that gives it by default
/// would fail when it renders.
#[test]
fn a_typed_parameter_is_not_given_a_value_that_may_be_none() {
    let mut project = Replacements::default();
    project.add(
        Sample::Bar.component(),
        "{% component sample.block.bar(word: string = none, count: integer = 0) %}{% components %}{% endcomponent %}",
    );
    assert_eq!(
        refused(&project),
        tf(
            error::BLOCK_COMPONENT_TYPE,
            &[
                "Sample::Bar",
                "sample.component.word",
                "word",
                "string",
                "any"
            ]
        )
    );
}

#[test]
fn what_a_component_of_the_project_reads_from_the_page_has_a_default() {
    for params in ["@guild", "@nav: map"] {
        let name = if params == "@guild" {
            "`guild`"
        } else {
            "`nav`"
        };
        assert_eq!(
            with_params(params),
            tf(error::COMPONENT_PARAM_NOT_PASSED, &["shop.x", name])
        );
    }
    assert_eq!(
        with_params("@csrf_token: map"),
        tf(
            error::COMPONENT_PARAM_TYPE,
            &["shop.x", "csrf_token", "map", "string"]
        )
    );
}

/// A frame that names a loop its marker isn't in: the variable it promises
/// its components doesn't exist.
#[test]
fn the_loop_a_frame_names_is_the_one_its_marker_is_in() {
    let mut project = Replacements::default();
    project.add(
        Sample::Rows.component(),
        r#"{% component sample.block.rows(entries: array) {"loop": "entry"} %}{% components %}{% endcomponent %}"#,
    );
    let tera = load(&project);
    let written = written(&project).unwrap();
    let contents = written
        .iter()
        .map(|(component, content)| (component.key.unwrap(), content.as_str()));
    assert_eq!(
        body::check(&tera, contents),
        Err(tf(
            error::COMPONENT_VARIABLE_NOT_DECLARED,
            &["Sample::Rows", "`entry`"]
        ))
    );
}
