pub struct Lang {
    pub slug: &'static str,
    pub ext: &'static str,
    pub comment: &'static str,
}

const LANGS: &[Lang] = &[
    Lang {
        slug: "javascript",
        ext: "js",
        comment: "//",
    },
    Lang {
        slug: "typescript",
        ext: "ts",
        comment: "//",
    },
    Lang {
        slug: "rust",
        ext: "rs",
        comment: "//",
    },
    Lang {
        slug: "python3",
        ext: "py",
        comment: "#",
    },
    Lang {
        slug: "c++",
        ext: "cpp",
        comment: "//",
    },
    Lang {
        slug: "java",
        ext: "java",
        comment: "//",
    },
    Lang {
        slug: "golang",
        ext: "go",
        comment: "//",
    },
    Lang {
        slug: "c",
        ext: "c",
        comment: "//",
    },
];

pub fn find_lang(query: &str) -> Option<&'static Lang> {
    LANGS.iter().find(|l| l.slug == query || l.ext == query)
}
