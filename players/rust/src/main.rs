mod internal;
mod bot;

#[macro_use] extern crate scan_rules;

fn main() {
    internal::mainloop();
}