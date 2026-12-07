use super::SuID;

pub trait SuIDExtensions {
    fn contains_id(&self, id: SuID) -> bool;
    fn has_duplicates(&self) -> bool;
}
pub trait MutSuIDExtensions {
    fn remove_duplicates(&mut self) -> &[SuID];
}
pub trait SuIDstrValidation {
    fn validate_all(&self) -> bool;
}

impl SuIDstrValidation for [&str] {
    fn validate_all(&self) -> bool {
        self.iter().all(|id| SuID::validate(id).is_some())
    }
}

impl SuIDExtensions for [SuID] {
    fn has_duplicates(&self) -> bool {
        for (i, id) in self.iter().enumerate() {
            if self[i + 1..].contains(id) {
                return true;
            }
        }

        false
    }
    fn contains_id(&self, id: SuID) -> bool {
        if self.contains(&id) {
            return true;
        }
        false
    }
}
impl MutSuIDExtensions for [SuID] {
    fn remove_duplicates(&mut self) -> &[SuID] {
        let mut write = 0;

        for read in 0..self.len() {
            let id = self[read];

            if !self[..write].contains(&id) {
                self[write] = id;
                write += 1;
            }
        }

        &self[..write]
    }
}
