// Empêche l'ouverture d'une fenêtre console sur Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    scribe_lib::run()
}
