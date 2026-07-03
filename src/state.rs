#[derive(PartialEq)]
pub enum Mode {
    Git,
    Folder,
}

#[derive(Clone, Copy, PartialEq)]
pub enum FileStatus {
    Added,
    Modified,
    Deleted,
}

#[derive(Clone)]
pub struct FileStatusFilter {
    pub added: bool,
    pub modified: bool,
    pub deleted: bool,
}

impl Default for FileStatusFilter {
    fn default() -> Self {
        Self { added: true, modified: true, deleted: true }
    }
}

#[derive(Clone)]
pub struct DiffFile {
    pub path: String,
    pub status: FileStatus,
}

#[derive(Clone)]
pub struct GitConfig {
    pub repo_path: String,
    pub branch_a: String,
    pub commit_a: String,
    pub branch_b: String,
    pub commit_b: String,
}

impl Default for GitConfig {
    fn default() -> Self {
        Self {
            repo_path: String::new(),
            branch_a: String::new(),
            commit_a: String::new(),
            branch_b: String::new(),
            commit_b: String::new(),
        }
    }
}

#[derive(Clone)]
pub struct FolderConfig {
    pub dir_a: String,
    pub dir_b: String,
}

impl Default for FolderConfig {
    fn default() -> Self {
        Self {
            dir_a: String::new(),
            dir_b: String::new(),
        }
    }
}

// diff 选项，暂未实现。开发时取消注释即可启用。
// #[derive(Clone)]
// pub struct DiffOptions {
//     pub ignore_whitespace: bool,
//     pub ignore_blank_lines: bool,
//     pub ignore_formatting: bool,
// }

// impl Default for DiffOptions {
//     fn default() -> Self {
//         Self {
//             ignore_whitespace: false,
//             ignore_blank_lines: false,
//             ignore_formatting: false,
//         }
//     }
// }
