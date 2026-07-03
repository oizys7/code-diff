use crate::git_source;
use crate::state::*;
use crate::view;

pub struct DiffResult {
    pub left_path: String,
    pub right_path: String,
    pub old_text: String,
    pub new_text: String,
}

pub struct App {
    pub mode: Mode,
    pub git_config: GitConfig,
    pub folder_config: FolderConfig,
    // File list
    pub files: Vec<DiffFile>,
    pub selected_file_index: Option<usize>,
    pub branches: Vec<String>,
    pub commits_a: Vec<(String, String)>,
    pub commits_b: Vec<(String, String)>,
    pub error_message: Option<String>,
    pub current_diff: Option<DiffResult>,
    pub last_selected_file: Option<usize>,
    pub last_diff_pair: Option<(String, String)>,
    pub file_filter: FileStatusFilter,
}

impl Default for App {
    fn default() -> Self {
        Self {
            mode: Mode::Git,
            git_config: GitConfig::default(),
            folder_config: FolderConfig::default(),
            files: Vec::new(),
            selected_file_index: None,
            branches: Vec::new(),
            commits_a: Vec::new(),
            commits_b: Vec::new(),
            error_message: None,
            current_diff: None,
            last_selected_file: None,
            last_diff_pair: None,
            file_filter: FileStatusFilter::default(),
        }
    }
}

impl App {
    pub fn refresh_diff(&mut self) {
        let repo = &self.git_config.repo_path;
        let a = &self.git_config.commit_a;
        let b = &self.git_config.commit_b;
        if repo.is_empty() || a.is_empty() || b.is_empty() {
            self.last_diff_pair = None;
            return;
        }
        let pair = (a.clone(), b.clone());
        if self.last_diff_pair.as_ref() == Some(&pair) {
            return;
        }
        match git_source::diff_files(repo, a, b) {
            Ok(f) => {
                self.files = f;
                self.last_diff_pair = Some(pair);
                self.selected_file_index = None;
                self.current_diff = None;
                self.error_message = None;
            }
            Err(e) => {
                self.error_message = Some(e);
                self.files.clear();
                self.selected_file_index = None;
                self.current_diff = None;
            }
        }
    }

    pub fn refresh_diff_content(&mut self) {
        let idx = match self.selected_file_index {
            Some(i) => i,
            None => {
                self.current_diff = None;
                return;
            }
        };
        let file = match self.files.get(idx) {
            Some(f) => f,
            None => {
                self.current_diff = None;
                return;
            }
        };
        let repo = &self.git_config.repo_path;
        let a = &self.git_config.commit_a;
        let b = &self.git_config.commit_b;
        if repo.is_empty() || a.is_empty() || b.is_empty() {
            self.current_diff = None;
            return;
        }
        let left = git_source::file_content(repo, a, &file.path);
        let right = git_source::file_content(repo, b, &file.path);
        match (left, right) {
            (Ok(old), Ok(new)) => {
                self.current_diff = Some(DiffResult {
                    left_path: format!("{} ({})", file.path, a),
                    right_path: format!("{} ({})", file.path, b),
                    old_text: old,
                    new_text: new,
                });
                self.error_message = None;
            }
            (Err(e), _) => {
                self.current_diff = None;
                self.error_message = Some(format!("Cannot read '{}' at {}: {}", file.path, a, e));
            }
            (_, Err(e)) => {
                self.current_diff = None;
                self.error_message = Some(format!("Cannot read '{}' at {}: {}", file.path, b, e));
            }
        }
    }

    pub fn refresh_branches(&mut self) {
        if self.git_config.repo_path.is_empty() {
            self.branches.clear();
            return;
        }
        match git_source::list_branches(&self.git_config.repo_path) {
            Ok(b) => {
                self.branches = b;
                self.error_message = None;
            }
            Err(_) => {
                self.branches.clear();
            }
        }
        self.commits_a.clear();
        self.commits_b.clear();
        self.files.clear();
        self.last_diff_pair = None;
    }

    pub fn refresh_commits(&mut self, side: &str) {
        let repo = &self.git_config.repo_path;
        let (branch, commits, selected) = match side {
            "a" => (
                &self.git_config.branch_a,
                &mut self.commits_a,
                &mut self.git_config.commit_a,
            ),
            "b" => (
                &self.git_config.branch_b,
                &mut self.commits_b,
                &mut self.git_config.commit_b,
            ),
            _ => return,
        };
        selected.clear();
        if repo.is_empty() || branch.is_empty() {
            commits.clear();
            return;
        }
        match git_source::list_commits(repo, branch, 50) {
            Ok(c) => {
                *commits = c;
                self.error_message = None;
            }
            Err(e) => self.error_message = Some(e),
        }
        self.files.clear();
        self.last_diff_pair = None;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            // ── Top section: source selector (left) + file tree (right) ──
            let top_h = 200.0;
            ui.allocate_ui(egui::vec2(ui.available_width(), top_h), |ui| {
                ui.columns(2, |cols| {
                    view::source_selector::show(&mut cols[0], self);
                    view::file_list::show(&mut cols[1], self);
                });
            });

            ui.separator();

            // Detect file selection change -> refresh diff
            if self.selected_file_index != self.last_selected_file {
                self.last_selected_file = self.selected_file_index;
                self.refresh_diff_content();
            }

            // ── Bottom: diff view ──
            if let Some(ref diff) = self.current_diff {
                view::diff_panel::show(ui, diff);
            } else if self.selected_file_index.is_some() {
                ui.label("Reading file content…");
            } else {
                ui.label("Select a file to compare");
            }
        });
    }
}
