#![windows_subsystem = "windows"]

mod osc;
mod text;

use dioxus::desktop::Config;
use dioxus::desktop::LogicalSize;
use dioxus::desktop::WindowBuilder;
use dioxus::prelude::*;

use crate::osc::*;
use crate::text::*;

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(
            Config::default().with_menu(None).with_window(
                WindowBuilder::new()
                    .with_maximizable(false)
                    .with_always_on_top(true)
                    .with_min_inner_size(LogicalSize::new(400, 200))
                    .with_title("VRChat Arabic"),
            ),
        )
        .launch(App);
}

#[component]
fn App() -> Element {
    let mut input_text = use_signal(String::new);
    let mut processed_text = use_signal(String::new);
    let mut status_msg = use_signal(String::new);
    let mut is_error = use_signal(|| false);
    let mut show_settings = use_signal(|| false);
    let mut make_sound = use_signal(|| true);

    let on_input = move |evt: Event<FormData>| {
        let val = evt.value().clone();
        let flipped = if text_is_rtl(&val) {
            process_rtl(&val)
        } else {
            val.clone()
        };
        input_text.set(val);
        processed_text.set(flipped);
        status_msg.set(String::new());
    };

    let mut on_send = move || {
        let text = processed_text.read().clone();
        if text.trim().is_empty() {
            status_msg.set("⚠ Nothing to send.".to_string());
            is_error.set(true);
            return;
        }
        match send_osc(&text, VRCHAT_OSC_IP, VRCHAT_OSC_PORT, *make_sound.read()) {
            Ok(()) => {
                is_error.set(false);
            }
            Err(e) => {
                status_msg.set(format!("✗ {e}"));
                is_error.set(true);
            }
        }
    };

    let on_clear = move |_| {
        input_text.set(String::new());
        processed_text.set(String::new());
        status_msg.set(String::new());
    };

    rsx! {
        style { {include_str!("../assets/tailwind.css")} }
        // document::Link { rel: "stylesheet", href: asset!("/assets/tailwind.css") }

        div {
            class: "w-screen h-screen bg-[#1a1a2e] text-slate-200 flex flex-col p-2 items-center justify-center",

            textarea {
                class: "w-full h-full min-h-28 bg-[#0f0f23] border border-[#4a4a6a] text-slate-100 rounded-xl p-2 text-base resize-y outline-none focus:border-violet-500 transition-colors leading-relaxed",
                style: "unicode-bidi: plaintext; direction: auto; font-family: inherit; resize: none;",
                placeholder: "Type here…",
                value: "{input_text}",
                oninput: on_input,
                onkeydown: move |evt| {
                    if evt.key() == Key::Enter {
                        on_send();
                    }
                },
            }

            div {
                class: "w-full flex gap-2 mt-2 flex-wrap",
                button {
                    class: "flex-1 min-w-32 text-white rounded-xl py-2 px-4 text-base font-semibold cursor-pointer tracking-wide transition-opacity hover:opacity-90 active:opacity-75",
                    style: "background: linear-gradient(135deg, #7c3aed, #4f46e5); border: none;",
                    onclick: move |_| on_send(),
                    "Send to VRChat ▶"
                }
                button {
                    class: "bg-[#2d2d4e] border border-[#4a4a6a] text-[#8888aa] rounded-xl py-2 px-4 text-sm cursor-pointer hover:text-slate-200 hover:border-slate-400 transition-colors",
                    onclick: on_clear,
                    "Clear"
                }
                button {
                    class: "bg-[#2d2d4e] border border-[#4a4a6a] text-[#8888aa] rounded-xl py-2 px-4 text-sm cursor-pointer hover:text-slate-200 hover:border-slate-400 transition-colors",
                    onclick: move |_| show_settings.toggle(),
                    "S"
                }
            }

            if *show_settings.read() {
                div {
                    class: "w-full flex justify-start items-center",
                    div {
                        class: "flex justify-start items-center gap-2 pt-2",
                        input {
                            r#type: "checkbox",
                            checked : *make_sound.read(),
                        }
                        button {
                            class: "text-sm cursor-pointer hover:text-slate-200 hover:border-slate-400 transition-colors",
                            onclick: move |_| { make_sound.toggle(); },
                            "Make sound"
                        }
                    }
                }
            }

            if !status_msg.read().is_empty() {
                div {
                    class: if *is_error.read() {
                        "mt-4 px-4 py-3 rounded-xl text-sm bg-red-950 text-red-400 border border-red-900"
                    } else {
                        "mt-4 px-4 py-3 rounded-xl text-sm bg-emerald-950 text-emerald-400 border border-emerald-900"
                    },
                    "{status_msg}"
                }
            }
        }
    }
}
