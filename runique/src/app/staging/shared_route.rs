//! `SharedRoute`: keeps the cost of the middleware stack linear in its depth.
//!
//! Axum boxes a route again at every `Router::layer()`, and each box clones
//! what it wraps on every request (`Route::call`, then `from_fn`). The copy
//! goes all the way down, so a stack of N middlewares allocates in the order
//! of N² boxes per request. A `SharedRoute` between two middlewares stops the
//! copy there: cloning it is a counter, and it copies its own level only when
//! a request reaches it.
use std::{
    convert::Infallible,
    sync::Arc,
    task::{Context, Poll},
};

use axum::{
    body::Body,
    http::Request,
    response::Response,
    routing::{Route, future::RouteFuture},
};
use tower::{Layer, Service};

/// Wraps each route of the router in a [`SharedRoute`].
#[derive(Clone, Copy)]
pub(super) struct ShareRoute;

impl Layer<Route> for ShareRoute {
    type Service = SharedRoute;

    fn layer(&self, route: Route) -> SharedRoute {
        SharedRoute(Arc::new(route))
    }
}

/// A route behind a counter. An axum route is always ready and is cloned for
/// each request anyway, so answering from a copy made at call time changes
/// nothing to what it does.
#[derive(Clone)]
pub(super) struct SharedRoute(Arc<Route>);

impl Service<Request<Body>> for SharedRoute {
    type Response = Response;
    type Error = Infallible;
    type Future = RouteFuture<Infallible>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, req: Request<Body>) -> Self::Future {
        Route::clone(&self.0).call(req)
    }
}
