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
                // .with_menu(None)
                .with_window(WindowBuilder::new().with_title("Data viewer")),
        )
        .launch(App);
    // dioxus::launch(App);
}

#[derive(Clone, Copy)]
struct DataViewerState {
    file_path: Signal<String>,
    is_data_loaded: bool,
}

#[component]
fn App() -> Element {
    static CSS: Asset = asset!("/assets/tailwind.css");
    let inital_file_path = use_signal(|| "".to_string());
    use_context_provider(|| DataViewerState {
        file_path: inital_file_path,
        is_data_loaded: false,
    });
    rsx! {
        document::Stylesheet { href: CSS }
        div{
            class: "bg-black min-h-screen w-screen text-white",
            LoadedFileDisplayBar {}
            DisplayDataTable {}
        }
    }
}

#[component]
fn LoadedFileDisplayBar() -> Element {
    rsx!(
        div {
            class: "flex flex-row gap-4 justify-center py-2",
            LoadDataButton {}
            LoadedFilePath {}
        }
    )
}

#[component]
fn LoadDataButton() -> Element {
    rsx! {
            div {
                class: "bg-gray-700 px-2",
                button {
                onclick: move |_| {consume_context::<DataViewerState>().file_path.set(MAIN_CSS.to_string());
                consume_context::<DataViewerState>().is_data_loaded = true;},
                "Load data file"
            }
        }
    }
}

#[component]
fn LoadedFilePath() -> Element {
    let file_path = consume_context::<DataViewerState>().file_path.to_string();
    rsx! {
        div {
            "{file_path}"
        }
    }
}


#[component]
fn DisplayDataTable() -> Element {
    let cell_css = "p-2 border border-slate-400 text-center";
    rsx! {
        div {
            class: "w-screen border border-slate-400",
            table {
                class: "min-w-full",
                thead {
                    tr {
                        th {
                            class: cell_css,
                            "Name"
                        },
                        th {
                            class: cell_css,
                            "City"
                        }
                    }
                },
                tbody {
                    tr {
                        td {
                            class: cell_css,
                            "Dhruva"
                        },
                        td {
                            class: cell_css,
                            "Pune"
                        }
                    }
                }
            }
        }
    }
}