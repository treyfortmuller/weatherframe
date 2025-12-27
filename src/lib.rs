pub mod config;
pub mod service;

pub use crate::config::*;
pub use crate::service::*;

// TODO just try to use wkhtmltoimage CLI to generate my images, need a way to guarantee that they are 400x300
// This is almost working, we're just cutting off the bottom of the text but we're cropping correctly.
// wkhtmltoimage --width 400 --height 300 --disable-smart-width ./foo.html foo.png
