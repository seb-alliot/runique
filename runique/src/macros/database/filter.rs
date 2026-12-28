//! Macro `search_apply_op!`: maps Django operators to SeaORM conditions (eq, icontains, gte…).

// ─────────────────────────────────────────────────────────────────────────────
// search_apply_op! — maps a Django operator name to a SeaORM condition
// ─────────────────────────────────────────────────────────────────────────────

#[macro_export]
#[doc(hidden)]
macro_rules! search_apply_op {
    ($col:expr, eq,         $val:expr) => {
        $col.eq($val)
    };
    ($col:expr, exact,      $val:expr) => {
        $col.eq($val)
    };
    ($col:expr, ne,         $val:expr) => {
        $col.ne($val)
    };
    ($col:expr, gt,         $val:expr) => {
        $col.gt($val)
    };
    ($col:expr, lt,         $val:expr) => {
        $col.lt($val)
    };
    ($col:expr, gte,        $val:expr) => {
        $col.gte($val)
    };
    ($col:expr, lte,        $val:expr) => {
        $col.lte($val)
    };
    ($col:expr, like,       $val:expr) => {
        $col.like($val)
    };
    ($col:expr, ilike,      $val:expr) => {
        $crate::db::sql_dialect::ci_like($col, &$val.to_string(), false)
    };
    ($col:expr, not_like,   $val:expr) => {
        $col.not_like($val)
    };
    ($col:expr, not_ilike,  $val:expr) => {
        $crate::db::sql_dialect::ci_like($col, &$val.to_string(), true)
    };
    ($col:expr, contains,   $val:expr) => {
        $crate::db::sql_dialect::like_term($col, "%", &$val.to_string(), "%")
    };
    ($col:expr, icontains,  $val:expr) => {
        $crate::db::sql_dialect::ci_like_term($col, "%", &$val.to_string(), "%")
    };
    ($col:expr, startswith, $val:expr) => {
        $crate::db::sql_dialect::like_term($col, "", &$val.to_string(), "%")
    };
    ($col:expr, endswith,   $val:expr) => {
        $crate::db::sql_dialect::like_term($col, "%", &$val.to_string(), "")
    };
    ($col:expr, iexact,     $val:expr) => {
        $crate::db::sql_dialect::eq_ci($col, &$val.to_string())
    };
}

// ─────────────────────────────────────────────────────────────────────────────
// search_munch! — TT muncher: iterates through conditions separated by ','
//
// Normalization: the input always receives a final comma added by
// the multi-condition arm of `search!`. Each arm consumes an item + ',' and
// recursively calls itself on the rest.
// ─────────────────────────────────────────────────────────────────────────────

#[macro_export]
#[doc(hidden)]
macro_rules! search_munch {
    // ── Base cases ──────────────────────────────────────────────────────────
    ($b:expr, $entity:ty;) => {};
    ($b:expr, $entity:ty; ,) => {};

    // ── list field (`checkbox` / `multichoice`): has / has_any / has_all ──
    // Before the general `Col op val` arm: a list field has no column.
    ($b:expr, $entity:ty; ! $col:ident has $val:expr , $($rest:tt)*) => {
        $b = $b.exclude(<<$entity as $crate::macros::database::list::HasLists>::List>::$col.has($val));
        $crate::search_munch!($b, $entity; $($rest)*);
    };
    ($b:expr, $entity:ty; ! $col:ident has_any $vals:expr , $($rest:tt)*) => {
        $b = $b.exclude(<<$entity as $crate::macros::database::list::HasLists>::List>::$col.has_any($vals));
        $crate::search_munch!($b, $entity; $($rest)*);
    };
    ($b:expr, $entity:ty; $col:ident has $val:expr , $($rest:tt)*) => {
        $b = $b.filter(<<$entity as $crate::macros::database::list::HasLists>::List>::$col.has($val));
        $crate::search_munch!($b, $entity; $($rest)*);
    };
    ($b:expr, $entity:ty; $col:ident has_any $vals:expr , $($rest:tt)*) => {
        $b = $b.filter(<<$entity as $crate::macros::database::list::HasLists>::List>::$col.has_any($vals));
        $crate::search_munch!($b, $entity; $($rest)*);
    };
    ($b:expr, $entity:ty; $col:ident has_all $vals:expr , $($rest:tt)*) => {
        $b = $b.filter(<<$entity as $crate::macros::database::list::HasLists>::List>::$col.has_all($vals));
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── join Relation — INNER JOIN ────────────────────────────────
    ($b:expr, $entity:ty; join $rel:ident , $($rest:tt)*) => {
        {
            use $crate::sea_orm::RelationTrait;
            $b = $b.join(
                <$entity as $crate::sea_orm::EntityTrait>::Relation::$rel.def()
            );
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── left_join Relation — LEFT JOIN ───────────────────────────
    ($b:expr, $entity:ty; left_join $rel:ident , $($rest:tt)*) => {
        {
            use $crate::sea_orm::RelationTrait;
            $b = $b.left_join(
                <$entity as $crate::sea_orm::EntityTrait>::Relation::$rel.def()
            );
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── mod::Col op val — filter on relation ─────────────────────
    ($b:expr, $entity:ty; $mod:ident :: $col:ident $op:ident $val:expr , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            $b = $b.filter(
                $crate::search_apply_op!($mod::Column::$col, $op, $val)
            );
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };
    // ── Col isnull ────────────────────────────────────────────────────────────
    ($b:expr, $entity:ty; $col:ident isnull , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            $b = $b.filter(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.is_null());
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── Col not_null ──────────────────────────────────────────────────────────
    ($b:expr, $entity:ty; $col:ident not_null , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            $b = $b.filter(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.is_not_null());
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── Col in [v1, v2] — Literal IN ────────────────────────────────────────
    ($b:expr, $entity:ty; $col:ident in [$($val:expr),+ $(,)?] , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            $b = $b.filter(
                <$entity as $crate::sea_orm::EntityTrait>::Column::$col.is_in(vec![$($val),+])
            );
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── Col not_in [v1, v2] — Literal NOT IN ────────────────────────────────
    ($b:expr, $entity:ty; $col:ident not_in [$($val:expr),+ $(,)?] , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            $b = $b.filter(
                <$entity as $crate::sea_orm::EntityTrait>::Column::$col.is_not_in(vec![$($val),+])
            );
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── Col in (expr) — Dynamic IN ─────────────────────────────────────────
    ($b:expr, $entity:ty; $col:ident in ($val:expr) , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            let __vals: ::std::vec::Vec<_> = (&$val).into_iter().cloned().collect();
            $b = $b.filter(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.is_in(__vals));
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── Col not_in (expr) — Dynamic NOT IN ─────────────────────────────────
    ($b:expr, $entity:ty; $col:ident not_in ($val:expr) , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            let __vals: ::std::vec::Vec<_> = (&$val).into_iter().cloned().collect();
            $b = $b.filter(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.is_not_in(__vals));
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── ?Col in (expr) — Conditional Dynamic IN (skipped if empty) ──────────
    ($b:expr, $entity:ty; ? $col:ident in ($val:expr) , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            let __vals: ::std::vec::Vec<_> = (&$val).into_iter().cloned().collect();
            if !__vals.is_empty() {
                $b = $b.filter(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.is_in(__vals));
            }
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── ?Col not_in (expr) — Conditional Dynamic NOT IN (skipped if empty) ──
    ($b:expr, $entity:ty; ? $col:ident not_in ($val:expr) , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            let __vals: ::std::vec::Vec<_> = (&$val).into_iter().cloned().collect();
            if !__vals.is_empty() {
                $b = $b.filter(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.is_not_in(__vals));
            }
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── Col range (a, b) — BETWEEN ───────────────────────────────────────────
    ($b:expr, $entity:ty; $col:ident range ($start:expr, $end:expr) , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            $b = $b.filter(
                $crate::sea_orm::Condition::all()
                    .add(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.gte($start))
                    .add(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.lte($end))
            );
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── Col not_range (a, b) — NOT BETWEEN ───────────────────────────────────
    ($b:expr, $entity:ty; $col:ident not_range ($start:expr, $end:expr) , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            $b = $b.filter(
                $crate::sea_orm::Condition::any()
                    .add(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.lt($start))
                    .add(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.gt($end))
            );
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── or(Col1 op val, Col2 op val) — multi-column OR ─────────────────────
    ($b:expr, $entity:ty; or($($col:ident $op:ident $val:expr),+ $(,)?) , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            let mut cond = $crate::sea_orm::Condition::any();
            $(
                cond = cond.add(
                    $crate::search_apply_op!(<$entity as $crate::sea_orm::EntityTrait>::Column::$col, $op, $val)
                );
            )+
            $b = $b.filter(cond);
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── ! Col op val — exclusion ──────────────────────────────────────────────
    ($b:expr, $entity:ty; ! $col:ident $op:ident $val:expr , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            $b = $b.exclude(
                $crate::search_apply_op!(<$entity as $crate::sea_orm::EntityTrait>::Column::$col, $op, $val)
            );
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── asc Col / desc Col — sorting ──────────────────────────────────────────────
    ($b:expr, $entity:ty; asc $col:ident , $($rest:tt)*) => {
        $b = $b.order_by_asc(<$entity as $crate::sea_orm::EntityTrait>::Column::$col);
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    ($b:expr, $entity:ty; desc $col:ident , $($rest:tt)*) => {
        $b = $b.order_by_desc(<$entity as $crate::sea_orm::EntityTrait>::Column::$col);
        $crate::search_munch!($b, $entity; $($rest)*);
    };

    // ── Col op val — general filter ───────────────────────────────────────────
    ($b:expr, $entity:ty; $col:ident $op:ident $val:expr , $($rest:tt)*) => {
        {
            use $crate::sea_orm::ColumnTrait;
            $b = $b.filter(
                $crate::search_apply_op!(<$entity as $crate::sea_orm::EntityTrait>::Column::$col, $op, $val)
            );
        }
        $crate::search_munch!($b, $entity; $($rest)*);
    };
}

// ─────────────────────────────────────────────────────────────────────────────
// search! — SeaORM filtering DSL, Django syntax
//
// Available operators (Col op val) :
//   eq, exact, ne, gt, lt, gte, lte
//   like, ilike, not_like, not_ilike
//   contains, icontains, startswith, endswith, iexact
//
// Special forms :
//   Col isnull           → IS NULL
//   Col not_null         → IS NOT NULL
//   Col in [v1, v2]       → IN (literal)
//   Col in (expr)         → IN (dynamic)
//   ?Col in (expr)        → IN (dynamic, skipped if empty)
//   Col not_in [v1, v2]  → NOT IN (literal)
//   Col not_in (expr)     → NOT IN (dynamic)
//   ?Col not_in (expr)    → NOT IN (dynamic, skipped if empty)
//   Col range (a, b)     → BETWEEN a AND b
//   Col not_range (a, b) → NOT BETWEEN
//   or(C1 op v, C2 op v) → multi-column OR
//   List has v           → list field (`checkbox`/`multichoice`) contains v
//   List has_any [v, w]  → contains at least one of them
//   List has_all [v, w]  → contains all of them
//   ! Col op val         → exclusion (NOT)
//   search!(Entity)      → fetch all without filter
// ─────────────────────────────────────────────────────────────────────────────

#[macro_export]
macro_rules! search {
    // ── @Form => ... (delegates to the associated Entity type via FormEntity) ──────────
    (@ $form:ty => $($tt:tt)+) => {{
        $crate::search!(<$form as $crate::forms::FormEntity>::Entity => $($tt)+)
    }};

    // ── Fetch all ─────────────────────────────────────────────────────────────
    ($entity:ty) => {{
        $crate::macros::database::objects::Objects::<$entity>::new().all()
    }};

    // ── list field alone — `has*` is handled by the muncher ─────────────────
    ($entity:ty => ! $col:ident has $val:expr) => {{
        let mut b = $crate::macros::database::objects::Objects::<$entity>::new().all();
        $crate::search_munch!(b, $entity; ! $col has $val ,);
        b
    }};
    ($entity:ty => ! $col:ident has_any $vals:expr) => {{
        let mut b = $crate::macros::database::objects::Objects::<$entity>::new().all();
        $crate::search_munch!(b, $entity; ! $col has_any $vals ,);
        b
    }};
    ($entity:ty => $col:ident has $val:expr) => {{
        let mut b = $crate::macros::database::objects::Objects::<$entity>::new().all();
        $crate::search_munch!(b, $entity; $col has $val ,);
        b
    }};
    ($entity:ty => $col:ident has_any $vals:expr) => {{
        let mut b = $crate::macros::database::objects::Objects::<$entity>::new().all();
        $crate::search_munch!(b, $entity; $col has_any $vals ,);
        b
    }};
    ($entity:ty => $col:ident has_all $vals:expr) => {{
        let mut b = $crate::macros::database::objects::Objects::<$entity>::new().all();
        $crate::search_munch!(b, $entity; $col has_all $vals ,);
        b
    }};

    // ── Col isnull ────────────────────────────────────────────────────────────
    ($entity:ty => $col:ident isnull) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait};
        $crate::macros::database::objects::Objects::<$entity>::new()
            .filter(<$entity as EntityTrait>::Column::$col.is_null())
    }};

    // ── Col not_null ──────────────────────────────────────────────────────────
    ($entity:ty => $col:ident not_null) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait};
        $crate::macros::database::objects::Objects::<$entity>::new()
            .filter(<$entity as EntityTrait>::Column::$col.is_not_null())
    }};

    // ── Col in [v1, v2] — Literal IN ────────────────────────────────────────
    ($entity:ty => $col:ident in [$($val:expr),+ $(,)?]) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait};
        $crate::macros::database::objects::Objects::<$entity>::new()
            .filter(<$entity as EntityTrait>::Column::$col.is_in(vec![$($val),+]))
    }};

    // ── Col not_in [v1, v2] — Literal NOT IN ────────────────────────────────
    ($entity:ty => $col:ident not_in [$($val:expr),+ $(,)?]) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait};
        $crate::macros::database::objects::Objects::<$entity>::new()
            .filter(<$entity as EntityTrait>::Column::$col.is_not_in(vec![$($val),+]))
    }};

    // ── Col in (expr) — Dynamic IN ─────────────────────────────────────────
    ($entity:ty => $col:ident in ($val:expr)) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait};
        let __vals: ::std::vec::Vec<_> = (&$val).into_iter().cloned().collect();
        $crate::macros::database::objects::Objects::<$entity>::new()
            .filter(<$entity as EntityTrait>::Column::$col.is_in(__vals))
    }};

    // ── Col not_in (expr) — Dynamic NOT IN ─────────────────────────────────
    ($entity:ty => $col:ident not_in ($val:expr)) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait};
        let __vals: ::std::vec::Vec<_> = (&$val).into_iter().cloned().collect();
        $crate::macros::database::objects::Objects::<$entity>::new()
            .filter(<$entity as EntityTrait>::Column::$col.is_not_in(__vals))
    }};

    // ── Col range (a, b) — BETWEEN ───────────────────────────────────────────
    ($entity:ty => $col:ident range ($start:expr, $end:expr)) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait, Condition};
        $crate::macros::database::objects::Objects::<$entity>::new()
            .filter(
                Condition::all()
                    .add(<$entity as EntityTrait>::Column::$col.gte($start))
                    .add(<$entity as EntityTrait>::Column::$col.lte($end))
            )
    }};

    // ── Col not_range (a, b) — NOT BETWEEN ───────────────────────────────────
    ($entity:ty => $col:ident not_range ($start:expr, $end:expr)) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait, Condition};
        $crate::macros::database::objects::Objects::<$entity>::new()
            .filter(
                Condition::any()
                    .add(<$entity as EntityTrait>::Column::$col.lt($start))
                    .add(<$entity as EntityTrait>::Column::$col.gt($end))
            )
    }};

    // ── or(Col1 op val, Col2 op val) — multi-column OR ─────────────────────
    ($entity:ty => or($($col:ident $op:ident $val:expr),+ $(,)?)) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait, Condition};
        let mut cond = Condition::any();
        $(
            cond = cond.add(
                $crate::search_apply_op!(<$entity as EntityTrait>::Column::$col, $op, $val)
            );
        )+
        $crate::macros::database::objects::Objects::<$entity>::new().filter(cond)
    }};

    // ── ! Col op val — exclusion ──────────────────────────────────────────────
    ($entity:ty => ! $col:ident $op:ident $val:expr) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait};
        $crate::macros::database::objects::Objects::<$entity>::new()
            .exclude($crate::search_apply_op!(<$entity as EntityTrait>::Column::$col, $op, $val))
    }};

    // ── Col op val — single condition ─────────────────────────────────────────
    ($entity:ty => $col:ident $op:ident $val:expr) => {{
        use $crate::sea_orm::{EntityTrait, ColumnTrait};
        $crate::macros::database::objects::Objects::<$entity>::new()
            .filter($crate::search_apply_op!(<$entity as EntityTrait>::Column::$col, $op, $val))
    }};

    // ── Multi-conditions (TT muncher) ─────────────────────────────────────────
    // Captures all the rest. Adds a final comma to normalize the muncher.
    ($entity:ty => $($tt:tt)+) => {{
        // Unused when every item is an ordering (`desc Col`).
        #[allow(unused_imports)]
        use $crate::sea_orm::{EntityTrait, ColumnTrait};
        let mut b = $crate::macros::database::objects::Objects::<$entity>::new().all();
        $crate::search_munch!(b, $entity; $($tt)+ ,);
        b
    }};
}

// ─────────────────────────────────────────────────────────────────────────────
// search_cond! — returns a sea_orm::Condition for use in existing query builders
//
// Unlike `search!` which wraps an Objects query builder, `search_cond!` returns
// a raw Condition to merge into an already-in-progress query.
//
// Every arm takes the live `&DatabaseConnection` as its first argument, even the
// two IN/NOT_IN arms that don't need it — a mixed signature (some arms with db,
// some without) makes the macro ambiguous to the parser, since a bare `$entity:ty`
// leading token cannot be told apart from a `$db:expr` one before the second `=>`.
//
//   db => all_columns icontains val      → OR ILIKE across all columns
//   db => or("col" icontains val, ...)   → OR ILIKE across named columns
//   db => ?Col in (expr)                 → IN (dynamic, no-op Condition if empty)
//   db => ?Col not_in (expr)             → NOT IN (dynamic, no-op Condition if empty)
// ─────────────────────────────────────────────────────────────────────────────

#[macro_export]
macro_rules! search_cond {
    // ── all_columns icontains val — runtime LIKE across every column ──────────
    ($db:expr => $entity:ty => all_columns icontains $val:expr) => {{
        use $crate::sea_orm::{EntityTrait, Iterable, IdenStatic};
        use $crate::sea_orm::sea_query::ExprTrait;
        // Pattern lowered in Rust + LOWER() on the column → case-insensitive match.
        // The value is bound through a typed expression so sea-query emits the
        // backend-correct placeholder ($1 on Postgres, ? on MySQL/SQLite). The
        // cast target itself is NOT portable (sea-query never translates it),
        // hence the runtime lookup via `text_cast_type` (CHAR on MySQL,
        // TEXT elsewhere).
        let __cast_ty = $crate::db::sql_dialect::text_cast_type($db);
        let __val = $crate::db::sql_dialect::like_pattern("%", &$val.to_lowercase(), "%");
        let mut __cond = $crate::sea_orm::Condition::any();
        for col in <$entity as EntityTrait>::Column::iter() {
            __cond = __cond.add(
                $crate::sea_orm::sea_query::Expr::expr($crate::sea_orm::sea_query::Func::lower(
                    $crate::sea_orm::sea_query::Expr::col($crate::sea_orm::sea_query::Alias::new(col.as_str()))
                        .cast_as($crate::sea_orm::sea_query::Alias::new(__cast_ty)),
                ))
                .like(__val.clone()),
            );
        }
        __cond
    }};

    // ── or("col1" icontains val, "col2" icontains val, ...) ──────────────────
    ($db:expr => $entity:ty => or($($col:literal icontains $val:expr),+ $(,)?)) => {{
        use $crate::sea_orm::sea_query::ExprTrait;
        let __cast_ty = $crate::db::sql_dialect::text_cast_type($db);
        let mut __cond = $crate::sea_orm::Condition::any();
        $(
            {
                let __v = $crate::db::sql_dialect::like_pattern("%", &$val.to_lowercase(), "%");
                __cond = __cond.add(
                    $crate::sea_orm::sea_query::Expr::expr($crate::sea_orm::sea_query::Func::lower(
                        $crate::sea_orm::sea_query::Expr::col($crate::sea_orm::sea_query::Alias::new($col))
                            .cast_as($crate::sea_orm::sea_query::Alias::new(__cast_ty)),
                    ))
                    .like(__v),
                );
            }
        )+
        __cond
    }};

    // ── ?Col in (expr) — Conditional IN (no-op Condition if empty) ───────────
    ($db:expr => $entity:ty => ? $col:ident in ($val:expr)) => {{
        use $crate::sea_orm::ColumnTrait;
        let _ = $db;
        let __vals: ::std::vec::Vec<_> = (&$val).into_iter().cloned().collect();
        if !__vals.is_empty() {
            $crate::sea_orm::Condition::all()
                .add(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.is_in(__vals))
        } else {
            $crate::sea_orm::Condition::all()
        }
    }};

    // ── ?Col not_in (expr) — Conditional NOT IN (no-op Condition if empty) ───
    ($db:expr => $entity:ty => ? $col:ident not_in ($val:expr)) => {{
        use $crate::sea_orm::ColumnTrait;
        let _ = $db;
        let __vals: ::std::vec::Vec<_> = (&$val).into_iter().cloned().collect();
        if !__vals.is_empty() {
            $crate::sea_orm::Condition::all()
                .add(<$entity as $crate::sea_orm::EntityTrait>::Column::$col.is_not_in(__vals))
        } else {
            $crate::sea_orm::Condition::all()
        }
    }};
}
