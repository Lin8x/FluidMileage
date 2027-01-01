//! Everything FluidMileage knows how to do, without any screens.
//!
//! The app shell opens one [`App`] and sends it JSON commands through [`App::call`].

mod app;
mod backup;
mod db;
mod export;
mod import;
mod money;
mod places;
mod recalc;
pub mod sample;
mod text;
mod totals;
mod track;
mod trips;
mod util;

pub use app::App;
