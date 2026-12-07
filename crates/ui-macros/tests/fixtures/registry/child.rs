#![cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]

#[story(Widget)]
fn view() {}

#[trial]
fn changes() {}
#[path = "other.rs"]
mod other;

#[path = "."]
mod inline_alias {
    mod nested;
}
