mod git;
mod ui;

use ui::RatatuiSelector;

fn main() {
    let files = git::get_unstaged_files();

    if files.is_empty() {
        println!("No files to add.");
        return;
    }

    let selector = RatatuiSelector;
    let selected_files = selector.select_files(&files);

    if selected_files.is_empty() {
        println!("No files selected.");
        return;
    }

    if git::add_files(&selected_files) {
        println!("Added {} file(s)", selected_files.len());
    } else {
        eprintln!("git add failed");
    }
}
