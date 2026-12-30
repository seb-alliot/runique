//! The list page of one model.
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ColumnType, Condition, DbBackend, EntityTrait, Iterable, Order,
    PrimaryKeyToColumn, QueryFilter, QueryOrder, QuerySelect, QueryTrait, Select, Value,
    sea_query::{Alias, Asterisk, Expr, ExprTrait, Func, StringLen, WindowStatement},
};

use crate::{
    auth::{
        gate::{Authorized, List, decision::rights::ReadableColumns},
        model_meta::ModelMeta,
    },
    db::sql_dialect::{page_offset, search_condition, text_cast_type_of},
    schema::{
        ModelSchema,
        pk_type::{Pk, copy_pk},
    },
    utils::key_fields,
};

/// What the URL asks of a list page, as received. Nothing here is trusted:
/// every field goes through `ListConfig` before touching the query.
#[derive(Default)]
pub(crate) struct ListQuery {
    pub page: u64,
    pub sort_by: Option<String>,
    pub sort_dir: Option<String>,
    pub search: Option<String>,
    /// `(column, value)`, several per column: a row matches one of a column's
    /// values, and every column.
    pub filters: Vec<(String, String)>,
    /// The page size asked in the URL, kept only when it is one of
    /// [`PER_PAGE_OPTIONS`]: a free value would let a request pull the whole
    /// table in one page.
    pub per_page: Option<u64>,
    /// Values per page of the filter groups (`fsize`), bound to
    /// [`PER_PAGE_OPTIONS`] like `per_page`.
    pub filter_size: Option<u64>,
    /// The page each filter group shows (`fpage_{col}`). Any name is kept
    /// here; only the list's own filter columns ever read it.
    pub filter_pages: Vec<(String, u64)>,
}

/// The page sizes the list offers, and the only ones the URL may set.
pub const PER_PAGE_OPTIONS: [u64; 4] = [10, 25, 50, 100];

/// Values per filter group without a choice in the URL.
pub(crate) const FILTER_PAGE_SIZE: u64 = 10;

/// Values one column's filter accepts from the URL: past it, the rest is
/// ignored, so a forged query can't grow the `WHERE` without bound.
const FILTER_CHOSEN_MAX: usize = 100;

/// Shorter terms search nothing: one or two letters match almost every row
/// and scan the whole table, while the list searches as one types.
pub(crate) const SEARCH_MIN_LEN: usize = 3;

impl ListQuery {
    /// Reads the URL's query string. It only shapes the values: which column
    /// a name may reach is decided later, by `ListConfig`.
    pub(crate) fn from_params(params: Vec<(String, String)>, search_max_len: usize) -> Self {
        // A name sent twice: the last one counts, except for a filter's values.
        let non_empty = |key: &str| {
            params
                .iter()
                .rev()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
                .filter(|v| !v.is_empty())
        };
        let page = non_empty("page").and_then(|p| p.parse().ok()).unwrap_or(1);
        let per_page = non_empty("per_page")
            .and_then(|v| v.parse().ok())
            .filter(|v| PER_PAGE_OPTIONS.contains(v));
        let filter_size = non_empty("fsize")
            .and_then(|v| v.parse().ok())
            .filter(|v| PER_PAGE_OPTIONS.contains(v));
        let sort_by = non_empty("sort_by");
        let sort_dir = non_empty("sort_dir");
        let search = non_empty("search")
            .filter(|s| s.trim().chars().count() >= SEARCH_MIN_LEN)
            .map(|s| s.chars().take(search_max_len).collect());
        let mut filters: Vec<(String, String)> = Vec::new();
        let mut filter_pages = Vec::new();
        for (key, value) in params {
            if let Some(col) = key.strip_prefix("filter_")
                && !value.is_empty()
                && !filters.iter().any(|(c, v)| c == col && *v == value)
                && filters.iter().filter(|(c, _)| c == col).count() < FILTER_CHOSEN_MAX
            {
                filters.push((col.to_string(), value));
            } else if let Some(col) = key.strip_prefix("fpage_")
                && let Ok(n) = value.parse::<u64>()
                && n > 1
            {
                filter_pages.push((col.to_string(), n));
            }
        }

        Self {
            page,
            per_page,
            sort_by,
            sort_dir,
            search,
            filters,
            filter_size,
            filter_pages,
        }
    }

    /// The page the filter group of `col` shows, 1 when the URL names none.
    pub(crate) fn filter_page(&self, col: &str) -> u64 {
        self.filter_pages
            .iter()
            .rev()
            .find(|(c, _)| c == col)
            .map_or(1, |(_, n)| *n)
    }
}

/// Sets `col` to a value fixed here, on the rows checked or on one row.
/// The request only ever names the action, never the value.
#[derive(Clone)]
pub(crate) struct Action<E: EntityTrait> {
    pub(crate) col: E::Column,
    pub(crate) value: Value,
    pub(crate) label: String,
}

/// Alias of the value a filter offers.
pub(crate) const FILTER_VALUE: &str = "value";

/// Alias of the window column carrying the total on every row.
pub(crate) const TOTAL: &str = "__total";

/// Alias of the row's owner, read when some columns are for its eyes alone.
pub(crate) const ROW_OWNER: &str = "__owner";

/// Only what is declared here is shown or accepted from the URL
/// (e.g. `?sort_by=title&sort_dir=desc`); anything else is ignored.
///
#[doc = include_str!("../../../doc-tests/admin/list_config.md")]
#[derive(Clone)]
pub struct ListConfig<E: EntityTrait> {
    /// Columns shown, in this order.
    display: Vec<E::Column>,
    /// Columns linking to the detail page (empty: the first one shown).
    links: Vec<E::Column>,
    /// The only columns sortable from the URL.
    sortable: Vec<E::Column>,
    /// The default order, direction included.
    ordering: Vec<(E::Column, Order)>,
    /// `None`: the text columns shown; `Some(vec![])`: search disabled.
    search: Option<Vec<E::Column>>,
    /// The only columns filterable from the URL (empty: no filter).
    filter: Vec<E::Column>,
    /// The default number of items per page.
    per_page: Option<u64>,
    /// The default number of values per filter group.
    filter_size: Option<u64>,
    /// Text under the search bar
    pub(super) search_help: Option<String>,
    /// Shown in place of an empty value (`None`: the template's default).
    pub(super) empty_value: Option<String>,
    /// Declared in order: an action is named by its place in this list
    pub(super) actions: Vec<Action<E>>,
    /// The columns shown on one account's rows alone; `None`: every column
    /// is shown on every row. Set for a viewer, never declared.
    own_rows: Option<OwnCells<E>>,
}

/// Columns one account reads on its own rows, empty on the others.
#[derive(Clone)]
struct OwnCells<E: EntityTrait> {
    columns: Vec<E::Column>,
    owner_col: E::Column,
    owner: Pk,
}

impl<E: EntityTrait> OwnCells<E> {
    fn holds(&self, col: &E::Column) -> bool {
        self.columns.iter().any(|c| c.json_key() == col.json_key())
    }

    /// The account's rows.
    fn rows(&self) -> Condition {
        Condition::all().add(self.owner_col.eq(copy_pk(&self.owner)))
    }
}

impl<E: EntityTrait> Default for ListConfig<E> {
    fn default() -> Self {
        Self {
            display: Vec::new(),
            links: Vec::new(),
            sortable: Vec::new(),
            ordering: Vec::new(),
            search: None,
            filter: Vec::new(),
            per_page: None,
            filter_size: None,
            search_help: None,
            empty_value: None,
            actions: Vec::new(),
            own_rows: None,
        }
    }
}

impl<E: EntityTrait> ListConfig<E> {
    /// [`readable_only`](Self::readable_only) for the viewer of `proof`, whose
    /// own rows may show more columns: those are read on his rows alone, and
    /// sorted, searched and filtered as if the others held nothing.
    pub(crate) fn for_viewer(&self, proof: &Authorized<List, E>) -> Self
    where
        E: ModelMeta,
    {
        let Some((own, owner_col)) = proof.readable_on_own().zip(E::OWNER) else {
            return self.readable_only(proof.readable());
        };
        // A column of the key names the row in its links: it is shown on
        // every row or on none.
        let keys: Vec<&str> = key_fields::<E>().collect();
        let on_own_rows_only = |c: &E::Column| {
            let name = c.json_key();
            own.readable.allows(name) && !proof.readable().allows(name) && !keys.contains(&name)
        };
        let columns: Vec<E::Column> = E::Column::iter().filter(on_own_rows_only).collect();
        let seen = ReadableColumns::Only(
            E::Column::iter()
                .filter(|c| proof.readable().allows(c.json_key()) || on_own_rows_only(c))
                .map(|c| c.json_key().to_string())
                .collect(),
        );
        Self {
            own_rows: Some(OwnCells {
                columns,
                owner_col,
                owner: copy_pk(&own.owner),
            }),
            ..self.readable_only(&seen)
        }
    }

    /// The rows where `col` may be read, among those of the list.
    pub(super) fn rows_showing(&self, col: &E::Column) -> Condition {
        match &self.own_rows {
            Some(own) if own.holds(col) => own.rows(),
            _ => Condition::all(),
        }
    }

    /// `row` as its viewer may see it: the columns kept for his own rows
    /// emptied when it isn't one of them.
    pub(super) fn hide_from_others(&self, row: &mut serde_json::Value, owner: Option<&Pk>) {
        if let Some(own) = &self.own_rows
            && owner != Some(&own.owner)
            && let Some(fields) = row.as_object_mut()
        {
            for col in &own.columns {
                if let Some(cell) = fields.get_mut(col.json_key()) {
                    *cell = serde_json::Value::Null;
                }
            }
        }
    }

    /// This list as one user may run it: every column list cut to what the proof lets out.
    pub(crate) fn readable_only(&self, readable: &ReadableColumns) -> Self {
        Self {
            display: readable.preserve::<E>(&self.display),
            links: readable.preserve::<E>(&self.links),
            sortable: readable.preserve::<E>(&self.sortable),
            ordering: self
                .ordering
                .iter()
                .filter(|(c, _)| !readable.preserve::<E>(&[*c]).is_empty())
                .cloned()
                .collect(),
            search: self
                .search
                .as_ref()
                .map(|cols| readable.preserve::<E>(cols)),
            filter: readable.preserve::<E>(&self.filter),
            ..self.clone()
        }
    }

    pub fn display(mut self, cols: impl IntoIterator<Item = E::Column>) -> Self {
        self.display = cols.into_iter().collect();
        self
    }

    /// Whether `display` was declared.
    /// The options set on this list that no page reads yet.
    pub(super) fn options_without_effect(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if !self.links.is_empty() {
            names.push("links");
        }
        if self.search_help.is_some() {
            names.push("search_help");
        }
        if self.empty_value.is_some() {
            names.push("empty_value");
        }
        names
    }

    pub(super) fn has_display(&self) -> bool {
        !self.display.is_empty()
    }

    /// The columns shown, in their declared order.
    pub(super) fn display_columns(&self) -> &[E::Column] {
        &self.display
    }

    /// The columns filterable from the URL, in their declared order.
    pub(super) fn filter_columns(&self) -> &[E::Column] {
        &self.filter
    }

    /// The columns sortable from the URL, in their declared order: the only
    /// ones `resolve_sort` honours, so the only ones worth offering.
    pub(super) fn sortable_columns(&self) -> &[E::Column] {
        &self.sortable
    }

    /// The values the model itself gives `col`, as text (how `resolve_filters`
    /// compares them): the variants of an enum, both answers of a boolean.
    /// `None` for any other column, whose values are read from the rows.
    pub(crate) fn declared_values(
        backend: DbBackend,
        schema: &ModelSchema,
        col: E::Column,
    ) -> Option<Vec<String>> {
        if matches!(col.def().get_column_type(), ColumnType::Boolean) {
            let answers = match backend {
                DbBackend::Postgres => ["false", "true"],
                // Stored as a number.
                _ => ["0", "1"],
            };
            return Some(answers.map(str::to_string).to_vec());
        }
        let column = schema.columns.iter().find(|c| c.name == col.json_key())?;
        (!column.enum_variants.is_empty()).then(|| column.enum_variants.clone())
    }

    /// The values a filter offers for `col`: the distinct ones of the rows in
    /// `scope`, as text (how `resolve_filters` compares them), sorted, NULL
    /// left out, `page` of `size` of them. One more than `size` is read: its
    /// presence says a next page exists, without counting the values.
    pub(crate) fn filter_values(
        backend: DbBackend,
        scope: Condition,
        col: E::Column,
        page: u64,
        size: u64,
    ) -> Select<E> {
        let cast = Alias::new(text_cast_type_of(backend));
        E::find()
            .filter(scope)
            .filter(col.is_not_null())
            .select_only()
            .column_as(Expr::col((E::default(), col)).cast_as(cast), FILTER_VALUE)
            .distinct()
            .order_by_asc(Expr::col(Alias::new(FILTER_VALUE)))
            .offset(page_offset(page, size))
            .limit(size.saturating_add(1))
    }

    pub fn links(mut self, cols: impl IntoIterator<Item = E::Column>) -> Self {
        self.links = cols.into_iter().collect();
        self
    }

    pub fn sortable(mut self, cols: impl IntoIterator<Item = E::Column>) -> Self {
        self.sortable = cols.into_iter().collect();
        self
    }

    pub fn ordering(mut self, cols: impl IntoIterator<Item = (E::Column, Order)>) -> Self {
        self.ordering = cols.into_iter().collect();
        self
    }

    pub fn search(mut self, cols: impl IntoIterator<Item = E::Column>) -> Self {
        self.search = Some(cols.into_iter().collect());
        self
    }

    pub fn filter(mut self, cols: impl IntoIterator<Item = E::Column>) -> Self {
        self.filter = cols.into_iter().collect();
        self
    }

    pub fn per_page(mut self, per_page: u64) -> Self {
        self.per_page = Some(per_page);
        self
    }

    /// Values each filter group shows before its arrows, over the site's
    /// `filter_size` (at least 1).
    pub fn filter_size(mut self, size: u64) -> Self {
        self.filter_size = Some(std::cmp::max(size, 1));
        self
    }

    /// Values per page of the filter groups: the URL's choice (bound to
    /// [`PER_PAGE_OPTIONS`]), otherwise the model's, otherwise the site's.
    pub(crate) fn filter_page_size(&self, query: &ListQuery, site_default: u64) -> u64 {
        std::cmp::max(
            query
                .filter_size
                .unwrap_or_else(|| self.filter_size.unwrap_or(site_default)),
            1,
        )
    }

    pub fn search_help(mut self, text: impl Into<String>) -> Self {
        self.search_help = Some(text.into());
        self
    }

    pub fn empty_value(mut self, text: impl Into<String>) -> Self {
        self.empty_value = Some(text.into());
        self
    }

    pub fn action(
        mut self,
        col: E::Column,
        value: impl Into<Value>,
        label: impl Into<String>,
    ) -> Self {
        self.actions.push(Action {
            col,
            value: value.into(),
            label: label.into(),
        });
        self
    }

    /// The lists of this block that name the column `name`.
    pub(super) fn lists_using(&self, name: &str) -> Vec<&'static str> {
        let named = |cols: &[E::Column]| cols.iter().any(|c| c.json_key() == name);
        let mut lists = Vec::new();

        if named(&self.display) {
            lists.push("display");
        }

        if self.actions.iter().any(|a| a.col.json_key() == name) {
            lists.push("action");
        }

        if named(&self.links) {
            lists.push("links");
        }
        if named(&self.sortable) {
            lists.push("sortable");
        }
        if self.ordering.iter().any(|(c, _)| c.json_key() == name) {
            lists.push("ordering");
        }
        if let Some(search) = &self.search
            && named(search)
        {
            lists.push("search");
        }
        if named(&self.filter) {
            lists.push("filter");
        }
        lists
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        let mut list_error = Vec::new();
        for (field, cols) in [("links", &self.links), ("sortable", &self.sortable)] {
            for col in cols {
                if !self.display.iter().any(|c| c.json_key() == col.json_key()) {
                    list_error.push(crate::translation::tf(
                        runique_i18n::keys::framework::build::error::ADMIN_COLUMN_NOT_IN_DISPLAY,
                        &[field, col.json_key()],
                    ));
                }
            }
        }

        if self.search_help.is_some() && self.search.as_ref().is_some_and(Vec::is_empty) {
            list_error.push(
                crate::translation::t(
                    runique_i18n::keys::framework::build::error::ADMIN_SEARCH_HELP_WITHOUT_SEARCH,
                )
                .into_owned(),
            );
        }

        for (i, action) in self.actions.iter().enumerate() {
            let name = action.col.json_key();
            if E::PrimaryKey::iter().any(|k| k.into_column().json_key() == name) {
                list_error.push(crate::translation::tf(
                    runique_i18n::keys::framework::build::error::ADMIN_ACTION_ON_PRIMARY_KEY,
                    &[action.label.to_string(), name.to_string()],
                ));
            }
            if !value_fits::<E>(action.col, &action.value) {
                list_error.push(crate::translation::tf(
                    runique_i18n::keys::framework::build::error::ADMIN_ACTION_VALUE_DOES_NOT_FIT,
                    &[action.label.to_string(), name.to_string()],
                ));
            }
            if self.actions[..i]
                .iter()
                .any(|a| a.col.json_key() == name && a.value == action.value)
            {
                list_error.push(crate::translation::tf(
                    runique_i18n::keys::framework::build::error::ADMIN_ACTION_VALUE_TWICE,
                    &[action.label.to_string(), name.to_string()],
                ));
            }
        }

        if !list_error.is_empty() {
            Err(list_error.join("\n"))
        } else {
            Ok(())
        }
    }

    pub(crate) fn resolve_sort(
        &self,
        sort_by: Option<&str>,
        sort_dir: Option<&str>,
    ) -> Vec<(E::Column, Order)> {
        let dir = match sort_dir {
            Some("desc") => Order::Desc,
            _ => Order::Asc,
        };
        if let Some(name) = sort_by
            && let Some(col) = self.sortable.iter().find(|c| c.json_key() == name)
        {
            vec![(*col, dir)]
        } else {
            self.ordering.clone()
        }
    }

    pub(crate) fn resolve_search(&self, backend: DbBackend, term: &str) -> Option<Condition> {
        let cols: Vec<E::Column> = match &self.search {
            Some(cols) => cols.clone(),
            None => self.display.iter().copied().filter(is_text::<E>).collect(),
        };
        let Some(own) = &self.own_rows else {
            return search_condition::<E>(backend, &cols, term);
        };
        let (on_own, on_all): (Vec<_>, Vec<_>) = cols.into_iter().partition(|c| own.holds(c));
        let on_all = search_condition::<E>(backend, &on_all, term);
        let on_own =
            search_condition::<E>(backend, &on_own, term).map(|found| own.rows().add(found));
        match (on_all, on_own) {
            (Some(all), Some(own)) => Some(Condition::any().add(all).add(own)),
            (all, own) => all.or(own),
        }
    }

    pub(crate) fn resolve_filters(
        &self,
        backend: DbBackend,
        filters: &[(String, String)],
    ) -> Option<Condition> {
        let cast = Alias::new(text_cast_type_of(backend));
        let mut cond = Condition::all();
        for col in &self.filter {
            let one_of = filters
                .iter()
                .filter(|(name, _)| name == col.json_key())
                .fold(Condition::any(), |any, (_, value)| {
                    any.add(
                        Expr::col((E::default(), *col))
                            .cast_as(cast.clone())
                            .eq(value.as_str()),
                    )
                });
            if !one_of.is_empty() {
                cond = cond.add(one_of).add(self.rows_showing(col));
            }
        }
        (!cond.is_empty()).then_some(cond)
    }
    /// Rows per page without a viewer's choice: the model's `per_page`,
    /// otherwise the site's. The bulk guard caps its ids to this.
    pub(crate) fn default_page_size(&self, site_default: u64) -> u64 {
        std::cmp::max(self.per_page.unwrap_or(site_default), 1)
    }

    /// Rows per page: the URL's choice (already bound to [`PER_PAGE_OPTIONS`]),
    /// otherwise [`default_page_size`](Self::default_page_size).
    pub(crate) fn page_size(&self, query: &ListQuery, site_default: u64) -> u64 {
        std::cmp::max(
            query
                .per_page
                .unwrap_or_else(|| self.default_page_size(site_default)),
            1,
        )
    }

    /// The rows the page draws from: the gate's scope, then search and filters.
    pub(crate) fn filtered(
        &self,
        backend: DbBackend,
        scope: Condition,
        query: &ListQuery,
    ) -> Select<E> {
        let mut select = E::find().filter(scope);
        if let Some(term) = &query.search
            && let Some(cond) = self.resolve_search(backend, term)
        {
            select = select.filter(cond);
        }
        if let Some(cond) = self.resolve_filters(backend, &query.filters) {
            select = select.filter(cond);
        }
        select
    }

    /// The page query: `filtered`, ordered, reduced to the columns shown, with
    /// the total of matching rows on every row.
    pub(crate) fn select(
        &self,
        backend: DbBackend,
        scope: Condition,
        query: &ListQuery,
    ) -> Select<E> {
        let mut select = self.filtered(backend, scope, query);
        for (col, order) in self.resolve_sort(query.sort_by.as_deref(), query.sort_dir.as_deref()) {
            select = match &self.own_rows {
                Some(own) if own.holds(&col) => select.order_by(
                    Expr::Case(Box::new(Expr::case(
                        own.rows(),
                        Expr::col((E::default(), col)),
                    ))),
                    order,
                ),
                _ => select.order_by(col, order),
            };
        }
        for key in E::PrimaryKey::iter() {
            select = select.order_by(key.into_column(), Order::Asc);
        }
        let mut select = select.select_only().columns(self.read_columns());
        if let Some(own) = &self.own_rows {
            select = select.column_as(own.owner_col, ROW_OWNER);
        }
        QueryTrait::query(&mut select).expr_window_as(
            Func::count(Expr::col(Asterisk)),
            WindowStatement::new(),
            Alias::new(TOTAL),
        );
        select
    }

    /// The columns read from the database: those shown, plus the primary key
    /// for the row links. Nothing else leaves the table.
    fn read_columns(&self) -> Vec<E::Column> {
        crate::utils::with_primary_key::<E>(self.display.clone())
    }
}

/// Text in the database: the only columns searched when `search` is not declared.
fn is_text<E: EntityTrait>(col: &E::Column) -> bool {
    matches!(
        col.def().get_column_type(),
        ColumnType::Char(_) | ColumnType::String(_) | ColumnType::Text
    )
}

/// The model itself says whether `value` converts to the column's Rust type,
/// enum variants included, on every engine. The column's declared bounds come
/// on top: a decimal's precision and scale, a text's length. Never NULL.
fn value_fits<E: EntityTrait>(col: E::Column, value: &Value) -> bool {
    if *value == value.as_null() {
        return false;
    }
    let mut probe = <E::ActiveModel as ActiveModelTrait>::default();
    if probe.try_set(col, value.clone()).is_err() {
        return false;
    }
    match (col.def().get_column_type(), value) {
        (ColumnType::Decimal(len), Value::Decimal(Some(d))) => decimal_fits(*len, d),
        (ColumnType::String(StringLen::N(n)), Value::String(Some(s))) => {
            s.chars().count() <= *n as usize
        }
        _ => true,
    }
}

/// A price fits its column exactly: no more decimals than its scale, no more
/// integer digits than precision minus scale. Otherwise each engine would
/// round or keep it its own way.
fn decimal_fits(len: Option<(u32, u32)>, d: &sea_orm::prelude::Decimal) -> bool {
    let Some((precision, scale)) = len else {
        return true;
    };
    let integer_digits = d.trunc().abs().to_string().trim_start_matches('0').len() as u32;
    d.scale() <= scale && integer_digits <= precision.saturating_sub(scale)
}

#[cfg(feature = "sqlite")]
#[cfg(test)]
#[path = "tests/list.rs"]
mod tests;
