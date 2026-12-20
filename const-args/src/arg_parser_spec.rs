use crate::ArgSpec;

pub struct ArgParserSpec {
    pub(crate) arg_specs: &'static [ArgSpec],
    name: &'static str,
    version: &'static str,
    author: &'static str,
    about: &'static str,
    long_about: &'static str,
}

impl ArgParserSpec {
    pub const fn new(arg_specs: &'static [ArgSpec]) -> Self {
        Self { arg_specs, name: "", version: "", author: "", about: "", long_about: "" }
    }

    pub const fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub const fn version(mut self, version: &'static str) -> Self {
        self.version = version;
        self
    }

    pub const fn author(mut self, author: &'static str) -> Self {
        self.author = author;
        self
    }

    pub const fn about(mut self, about: &'static str) -> Self {
        self.about = about;
        self
    }

    pub const fn long_about(mut self, long_about: &'static str) -> Self {
        self.long_about = long_about;
        self
    }
}
