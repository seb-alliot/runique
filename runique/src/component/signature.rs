//! A replacement's parameters, compared with those of Runique.
use runique_i18n::keys::framework::build::error;
use tera::{ComponentArg, ComponentArgType, ComponentInfo};

use super::{
    parse::source,
    registry::{Component, key_of},
};
use crate::translation::tf;

pub(super) fn not_defined(component: &Component) -> String {
    tf(
        error::COMPONENT_NOT_DEFINED,
        &[key_of(component), component.name],
    )
}

pub(super) fn defines(content: &str, name: &str) -> bool {
    source::definitions(content)
        .iter()
        .any(|definition| definition.name == name)
}

/// Runique's signature is the contract: a parameter with no default is always
/// passed, one with a default only sometimes. An implicit one is not passed but
/// read from the page, when the theme has pages; that those showing the
/// component do hold it is seen when they are tried at startup.
pub(super) fn check_signature(
    component: &Component,
    expected: &ComponentInfo,
    given: &ComponentInfo,
) -> Result<(), String> {
    let key = key_of(component);
    let on_page = |param: &ComponentArg| {
        param
            .is_implicit()
            .then(|| (component.implicit)(param.name()))
            .flatten()
    };

    if given.rest_param().is_none() {
        let undeclared = names(
            expected
                .args()
                .iter()
                .filter(|p| arg(given, p).is_none() && on_page(p).is_none()),
        );
        if !undeclared.is_empty() {
            return Err(tf(error::COMPONENT_PARAM_NOT_DECLARED, &[key, &undeclared]));
        }
    }

    let not_passed = names(given.args().iter().filter(|p| {
        let passed = arg(expected, p).is_some_and(|passed| {
            passed.default().is_none() && (p.is_implicit() || !passed.is_implicit())
        });
        p.default().is_none() && !passed && on_page(p).is_none()
    }));
    if !not_passed.is_empty() {
        return Err(tf(error::COMPONENT_PARAM_NOT_PASSED, &[key, &not_passed]));
    }

    for param in given.args() {
        let passed = arg(expected, param)
            .map(ComponentArg::arg_type)
            .or_else(|| on_page(param).map(|implicit| implicit.arg_type));
        if let Some(passed) = passed {
            check_type(key, param, passed)?;
        }
    }
    Ok(())
}

/// The parameter of `info` that has the name of `param`.
fn arg<'a>(info: &'a ComponentInfo, param: &ComponentArg) -> Option<&'a ComponentArg> {
    info.args().iter().find(|a| a.name() == param.name())
}

pub(super) fn names<'a>(args: impl Iterator<Item = &'a ComponentArg>) -> String {
    args.map(|a| format!("`{}`", a.name()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Refuses what `component` is given for `param` when its declared type can't
/// take it; `passed` is `None` for a value of any type.
pub(super) fn check_type(
    component: &str,
    param: &ComponentArg,
    passed: Option<ComponentArgType>,
) -> Result<(), String> {
    match param.arg_type() {
        Some(typ) if !takes(typ, passed) => Err(tf(
            error::COMPONENT_PARAM_TYPE,
            &[component, param.name(), typ.as_str(), type_name(passed)],
        )),
        _ => Ok(()),
    }
}

pub(super) fn type_name(typ: Option<ComponentArgType>) -> &'static str {
    typ.map_or("any", |typ| typ.as_str())
}

/// Whether a parameter of type `typ` takes every value of type `passed`.
pub(crate) fn takes(typ: ComponentArgType, passed: Option<ComponentArgType>) -> bool {
    match passed {
        Some(passed) if typ == ComponentArgType::Number => matches!(
            passed,
            ComponentArgType::Number | ComponentArgType::Integer | ComponentArgType::Float
        ),
        Some(passed) => typ == passed,
        None => false,
    }
}
