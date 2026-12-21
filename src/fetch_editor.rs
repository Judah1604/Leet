pub struct Editor {
    pub slug: &'static str,
    pub command: &'static str,
    pub reuse: &'static [&'static str],
    pub new: &'static [&'static str],
}

const EDITORS: &[Editor] = &[
    Editor {
        slug: "zed",
        command: "zed",
        reuse: &["-a"],
        new: &["-n"],
    },
    Editor {
        slug: "vscode",
        command: "code",
        reuse: &["--reuse-window"],
        new: &["--new-window"],
    },
    Editor {
        slug: "cursor",
        command: "cursor",
        reuse: &["--reuse-window"],
        new: &["--new-window"],
    },
    Editor {
        slug: "neovim",
        command: "nvim",
        reuse: &[],
        new: &[],
    },
    Editor {
        slug: "vim",
        command: "vim",
        reuse: &[],
        new: &[],
    },
    Editor {
        slug: "sublime",
        command: "subl",
        reuse: &["--add"],
        new: &["--new-window"],
    },
    Editor {
        slug: "helix",
        command: "hx",
        reuse: &[],
        new: &[],
    },
    Editor {
        slug: "windsurf",
        command: "windsurf",
        reuse: &["--reuse-window"],
        new: &["--new-window"],
    },
    Editor {
        slug: "emacs",
        command: "emacs",
        reuse: &[],
        new: &[],
    },
    Editor {
        slug: "nano",
        command: "nano",
        reuse: &[""],
        new: &[""],
    },
    Editor {
        slug: "pycharm",
        command: "pycharm",
        reuse: &[""],
        new: &[""],
    },
];
pub fn find_editor(slug: &str) -> Option<&'static Editor> {
    EDITORS.iter().find(|e| e.slug == slug)
}
