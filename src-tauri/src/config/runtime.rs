use serde_yaml_ng::Mapping;
use smartstring::alias::String;
use std::collections::HashSet;

#[derive(Default, Clone)]
pub struct IRuntime {
    pub config: Option<Mapping>,
    // 记录在订阅中（包括merge和script生成的）出现过的keys
    // 这些keys不一定都生效
    pub exists_keys: HashSet<String>,
}

impl IRuntime {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}
