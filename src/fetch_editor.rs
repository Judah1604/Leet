pub struct Editor {
    pub slug: &'static str,
    pub command: &'static str,
    pub args: &'static [&'static str],
}

const EDITORS: &[Editor] = &[
    Editor {
        slug: "zed",
        command: "zed",
        args: &["-a"],
    },
    Editor {
        slug: "vscode",
        command: "code",
        args: &["--reuse-window"],
    },
    Editor {
        slug: "cursor",
        command: "cursor",
        args: &["--reuse-window"],
    },
    Editor {
        slug: "neovim",
        command: "nvim",
        args: &[],
    },
    Editor {
        slug: "vim",
        command: "vim",
        args: &[],
    },
    Editor {
        slug: "sublime",
        command: "subl",
        args: &[],
    },
    Editor {
        slug: "helix",
        command: "hx",
        args: &[],
    },
    Editor {
        slug: "windsurf",
        command: "windsurf",
        args: &["--reuse-window"],
    },
    Editor {
        slug: "emacs",
        command: "emacs",
        args: &[],
    },
];

pub fn find_editor(slug: &str) -> Option<&'static Editor> {
    EDITORS.iter().find(|e| e.slug == slug)
}
