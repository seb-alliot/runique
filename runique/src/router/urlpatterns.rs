//! Macro `urlpatterns!`: keeps route declarations until application assembly.
//!
//! A declaration set can include admin views, which are separated from public
//! routes and mounted inside the admin boundary during `build()`.

pub use crate::router::register_url::{
    add_urls, register_name_url, register_pending, reverse, reverse_with_parameters,
};

#[macro_export]
macro_rules! urlpatterns {
    // Every route below ends with a comma: the entry adds one, left alone here
    // when the last route was already written with it.
    (@parse $routes:ident; $(,)?) => {};

    (@parse $routes:ident;
        admin $path:expr => $handler:expr,
        name = $name:expr,
        for_model = $model:ty,
        overrides = $view:expr,
        $($rest:tt)*
    ) => {
        $routes.add_admin_route::<$model>($path, $name, $handler, $view);
        $crate::urlpatterns!(@parse $routes; $($rest)*);
    };

    // `overrides` left out: a standalone page.
    (@parse $routes:ident;
        admin $path:expr => $handler:expr,
        name = $name:expr,
        for_model = $model:ty,
        $($rest:tt)*
    ) => {
        $routes.add_admin_route::<$model>(
            $path,
            $name,
            $handler,
            $crate::admin::AdminView::Standalone,
        );
        $crate::urlpatterns!(@parse $routes; $($rest)*);
    };

    (@parse $routes:ident; $path:expr => $handler:expr, name = $name:expr, $($rest:tt)*) => {
        $routes.add_named_route($path, $name, $handler);
        $crate::urlpatterns!(@parse $routes; $($rest)*);
    };

    (@parse $routes:ident; $path:expr => $handler:expr, $($rest:tt)*) => {
        $routes.add_route($path, $handler);
        $crate::urlpatterns!(@parse $routes; $($rest)*);
    };

    ($($routes:tt)*) => {{
        let mut __runique_routes = $crate::router::Routes::new();
        $crate::urlpatterns!(@parse __runique_routes; $($routes)*,);
        __runique_routes
    }};
}
