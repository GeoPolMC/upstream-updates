use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize)]
pub struct Release {
    pub id: String,
    pub version: String,
    pub published: i64,
}
impl Release {
    pub fn is_newer_than(&self, p: &Self) -> bool {
        self.id != p.id && (self.published, &self.id) > (p.published, &p.id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordering() {
        let a = Release {
            id: "a".into(),
            version: "1".into(),
            published: 1,
        };
        let b = Release {
            id: "b".into(),
            version: "2".into(),
            published: 2,
        };
        assert!(b.is_newer_than(&a));
        assert!(!a.is_newer_than(&b));
        assert!(!a.is_newer_than(&a));
    }
}
