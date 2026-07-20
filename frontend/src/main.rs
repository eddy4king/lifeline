mod api;
mod app;
mod components;
mod dom;
mod geo;
mod map;
mod pages;
mod session;
mod ui;

use leptos::prelude::*;

use app::App;

fn main() {
    mount_to_body(App);
}
