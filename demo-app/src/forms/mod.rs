pub mod user;
pub use user::RegisterForm;

pub mod blog;
pub use blog::BlogForm;

pub mod email;
pub use email::EmailForm;

pub mod image;
pub use image::ImageForm;

pub mod login;
pub use login::LoginForm;

pub mod delete_account;
pub use delete_account::DeleteAccountForm;

pub mod contribution;
pub use contribution::ContributionForm;

pub mod components;
pub use components::ComponentsForm;

pub mod search_demo;
pub use search_demo::SearchDemoForm;

pub mod captcha;
pub use captcha::{PlaceContactForm, RotateContactForm, SlideContactForm};
