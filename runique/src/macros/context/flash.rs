//! Macros to simplify sending flash messages
//!
//! # Usage
//!
//! These macros take the `Message` variable as the first parameter
//! followed by one or more messages to send.
//!
//! # Examples
//!
//! ```rust
//! use runique::prelude::*;
//! use runique::{info, success};
//!
//! async fn create_user(mut message: Message) -> Response {
//!     // Single message
//!     success!(message => "User created successfully");
//!
//!     // Multiple messages
//!     success!(message => "User created", "Email sent", "Welcome!");
//!
//!     // Mixed messages
//!     success!(message => "Operation successful");
//!     info!(message => "Please check your email");
//!
//!     Redirect::to("/users").into_response()
//! }
//! ```
#![doc = include_str!("../../../doc-tests/flash_message/flash_usage.md")]

#[macro_export]
macro_rules! success {
    ($msg:expr => $content:expr) => {
        let _ = $msg.success($content).await;
    };
    ($msg:expr => $first:expr, $($rest:expr),+ $(,)?) => {
        let _ = $msg.success($first).await;
        $(
            let _ = $msg.success($rest).await;
        )+
    };
}

#[macro_export]
macro_rules! error {
    ($msg:expr => $content:expr) => {
        let _ = $msg.error($content).await;
    };
    ($msg:expr => $first:expr, $($rest:expr),+ $(,)?) => {
        let _ = $msg.error($first).await;
        $(
            let _ = $msg.error($rest).await;
        )+
    };
}

#[macro_export]
macro_rules! info {
    ($msg:expr => $content:expr) => {
        let _ = $msg.info($content).await;
    };
    ($msg:expr => $first:expr, $($rest:expr),+ $(,)?) => {
        let _ = $msg.info($first).await;
        $(
            let _ = $msg.info($rest).await;
        )+
    };
}

#[macro_export]
macro_rules! warning {
    ($msg:expr => $content:expr) => {
        let _ = $msg.warning($content).await;
    };
    ($msg:expr => $first:expr, $($rest:expr),+ $(,)?) => {
        let _ = $msg.warning($first).await;
        $(
            let _ = $msg.warning($rest).await;
        )+
    };
}

#[macro_export]
macro_rules! flash_now {
    ($msg_type:ident => $content:expr) => {
        {
            let template = vec![$crate::flash::FlashMessage::$msg_type($content)];
            template
        }
    };
    ($msg_type:ident => $first:expr, $($rest:expr),+ $(,)?) => {
        {
            let mut template = vec![$crate::flash::FlashMessage::$msg_type($first)];
            $(
                template.push($crate::flash::FlashMessage::$msg_type($rest));
            )+
            template
        }
    };
}

#[cfg(test)]
#[path = "tests/flash.rs"]
mod tests;
