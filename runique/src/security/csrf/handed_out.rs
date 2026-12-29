//! Whether the token was given to the client while a request was answered.
use std::cell::Cell;

tokio::task_local! {
    /// Whether the request being answered has given its CSRF token to the
    /// client. Set by the CSRF middleware around the handler; outside of a
    /// request there is none.
    static TOKEN_HANDED_OUT: Cell<bool>;
}

/// Notes that the request's CSRF token leaves for the client (a form, a page,
/// a JSON answer). A visitor without a session only gets one when this is
/// called: the CSRF middleware then keeps the token in it. Does nothing
/// outside of a request.
pub(crate) fn note_token_handed_out() {
    let _ = TOKEN_HANDED_OUT.try_with(|handed_out| handed_out.set(true));
}

/// Whether the request being answered has handed its CSRF token out so far.
/// `false` outside of a request.
pub(crate) fn token_handed_out() -> bool {
    TOKEN_HANDED_OUT.try_with(Cell::get).unwrap_or(false)
}

/// Runs `handler`, and tells whether the request's CSRF token was handed out
/// meanwhile ([`note_token_handed_out`]).
pub(crate) async fn watch_token_hand_out<F: Future>(handler: F) -> (F::Output, bool) {
    TOKEN_HANDED_OUT
        .scope(Cell::new(false), async {
            let output = handler.await;
            (output, TOKEN_HANDED_OUT.with(Cell::get))
        })
        .await
}
