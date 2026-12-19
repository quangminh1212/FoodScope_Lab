//! Page handlers. Each page has its own module here and a matching template in `templates/`.
//!
//! Handlers take the raw `{lang}` route segment, parse it with `Lang::parse`, and fall back to
//! `not_found::render()` (status 404) when it is not a known language.

pub mod about;
pub mod compare;
pub mod data;
pub mod disclaimer;
pub mod home;
pub mod index;
pub mod methodology;
pub mod not_found;
pub mod privacy;
pub mod product;
pub mod products;
pub mod search;
pub mod sources;
