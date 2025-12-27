use std::process::Command;

#[derive(Clone)]
pub enum FileStatus {
    Modified,
    Deleted,
    Untracked,
}

impl FileStatus {
    pub fn label(&self) -> &'static str {
        match self {
            FileStatus::Modified => "[M]",
            FileStatus::Deleted => "[D]",
            FileStatus::Untracked => "[?]",
        }
    }
}

#[derive(Clone)]
pub struct FileEntry {
    pub path: String,
    pub status: FileStatus,
}

pub fn get_unstaged_files() -> Vec<FileEntry> {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .output()
        .expect("failed to execute git status");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut files = Vec::new();

    for line in stdout.lines() {
        if line.len() < 3 {
            continue;
        }
        let status = &line[0..2];
        let file_path = line[3..].to_string();

        let file_status = match status {
            " M" => Some(FileStatus::Modified),
            " D" => Some(FileStatus::Deleted),
            "??" => Some(FileStatus::Untracked),
            _ => None,
        };

        if let Some(s) = file_status {
            files.push(FileEntry { path: file_path, status: s });
        }
    }

    files
}

pub fn get_diff(file: &str) -> String {
    let output = Command::new("git")
        .args(["diff", file])
        .output()
        .expect("failed to execute git diff");

    let diff = String::from_utf8_lossy(&output.stdout).to_string();

    // untracked files have no diff, show file content instead
    if diff.is_empty() {
        let content = std::fs::read_to_string(file).unwrap_or_default();
        format!("(new file)\n{}", content)
    } else {
        diff
    }
}

pub fn add_files(files: &[String]) -> bool {
    let status = Command::new("git")
        .arg("add")
        .args(files)
        .status()
        .expect("failed to execute git add");

    status.success()
}
