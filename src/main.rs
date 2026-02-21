use dioxus::desktop::{Config, WindowBuilder};
use dioxus::prelude::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(
            Config::default()
                .with_menu(None)
                .with_window(WindowBuilder::new().with_title("Data viewer")),
        )
        .launch(App);
    // dioxus::launch(App);
}

#[component]
fn App() -> Element {
    static CSS: Asset = asset!("/assets/main.css");
    rsx! {
        document::Stylesheet { href: CSS }
        LoadDataButton {file_path: "~"}
    }
}

#[component]
fn LoadDataButton(file_path: String) -> Element {
    let mut is_data_loaded = use_signal(|| false);
    rsx! {
        div {
            class: "bg-gray-200",
            button {
                onclick: move |_| {
                    is_data_loaded.set(!is_data_loaded());
                    if is_data_loaded() {
                    info!("Loading file {}", file_path);
                    } else {
                        info!("No data loaded.")
                    }
                },
                if is_data_loaded() { "Loaded data from file {file_path}"}
                else {
                    "Click to load data"
                }
            }
        }
    }
}
