//! Master 4.1: the connection to the project's database.
mod into_url;
mod open_connection;

pub(in crate::master) use open_connection::ApplyConnection;
pub(crate) use open_connection::Connection;
